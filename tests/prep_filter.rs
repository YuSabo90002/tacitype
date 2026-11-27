//! E5: sentences with a character outside ひらがな・カタカナ・漢字・長音符・々・
//! 和文の句読点と括弧類（、。？！…「」『』（）・） are excluded whole and counted as
//! `disallowed_char`; sentences of allowed characters stay. Runs without assets: the
//! analyzer here is a stand-in that makes one morpheme per character.

use std::path::PathBuf;

use tacitype::corpus::bunsetsu::Morph;
use tacitype::corpus::romaji::RomajiTable;
use tacitype::corpus::text::{ALLOWED_PUNCT, is_allowed_sentence, katakana_to_hiragana};
use tacitype::corpus::{Analyzer, REASON_DISALLOWED_CHAR, prepare_files};

/// One morpheme per character: punctuation as 補助記号, everything else as 名詞.
struct PerChar;

impl Analyzer for PerChar {
    fn analyze(&mut self, sentence: &str) -> anyhow::Result<Vec<Morph>> {
        Ok(sentence
            .chars()
            .map(|c| {
                let s = c.to_string();
                if ALLOWED_PUNCT.contains(&c) {
                    let sub = if "「『（".contains(c) { "括弧開" } else { "句点" };
                    Morph::new(&s, &s, &["補助記号", sub, "*", "*", "*", "*"], &s)
                } else {
                    let r = katakana_to_hiragana(&s);
                    Morph::new(&s, &r, &["名詞", "普通名詞", "一般", "*", "*", "*"], &s)
                }
            })
            .collect())
    }
}

fn table() -> RomajiTable {
    RomajiTable::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv"))
        .expect("default table")
}

const ALLOWED: &[&str] = &[
    "きょうはいいてんきだ。",
    "カタカナとひらがな。",
    "漢字と々の文、「括弧」『二重』（丸）・中黒…？！",
    "ラーメンを食べた。",
];

const DISALLOWED: &[(&str, &str)] = &[
    ("英字", "今日はEnglishの日。"),
    ("数字", "会議は3時から。"),
    ("URL", "詳しくはhttps://example.com/を見る。"),
    ("絵文字", "楽しい一日だった😊。"),
    ("全角英字", "新しいＰＣを買った。"),
    ("全角数字", "会議は３時から。"),
    ("空白", "あいう えお。"),
    ("全角空白", "あいう　えお。"),
    ("半角記号", "あいう?。"),
    ("半角カナ", "ｱｲｳ。"),
];

#[test]
fn allowed_characters_pass() {
    for s in ALLOWED {
        assert!(is_allowed_sentence(s), "{s}");
    }
}

#[test]
fn each_disallowed_category_is_rejected() {
    for (what, s) in DISALLOWED {
        assert!(!is_allowed_sentence(s), "{what}: {s}");
    }
}

#[test]
fn excluded_sentences_are_counted_and_allowed_ones_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("in.txt");
    // One paragraph: kept, excluded (英字), kept (context_break), then one paragraph per
    // remaining category, each followed by a kept sentence.
    let mut text = String::from("あいうえお。きょうはEnglishのひ。かきくけこ。\n");
    for (_, s) in &DISALLOWED[1..] {
        text.push_str(s);
        text.push_str("さしすせそ。\n");
    }
    std::fs::write(&path, text).unwrap();

    let prepared = prepare_files(&[path], &mut PerChar, &table()).unwrap();
    let s = &prepared.summary;
    assert_eq!(s.excluded_by_reason.get(REASON_DISALLOWED_CHAR), Some(&(DISALLOWED.len() as u64)));
    assert_eq!(s.excluded_total, DISALLOWED.len() as u64);
    let kept: Vec<&str> = prepared.sentences.iter().map(|x| x.text.as_str()).collect();
    let mut expected = vec!["あいうえお。", "かきくけこ。"];
    expected.extend(std::iter::repeat_n("さしすせそ。", DISALLOWED.len() - 1));
    assert_eq!(kept, expected);
    assert_eq!(s.sentences, expected.len() as u64);
    // No kept sentence contains a character of an excluded one.
    for x in &prepared.sentences {
        assert!(is_allowed_sentence(&x.text));
    }
    // The sentence right after an excluded one in the same paragraph breaks the context.
    assert!(!prepared.sentences[0].context_break);
    assert!(prepared.sentences[1].context_break);
    assert!(prepared.sentences[2..].iter().all(|x| x.context_break));
    // index counts kept sentences only.
    let idx: Vec<u64> = prepared.sentences.iter().map(|x| x.index).collect();
    assert_eq!(idx, (0..expected.len() as u64).collect::<Vec<_>>());
}

#[test]
fn excluded_sentence_is_dropped_whole_not_trimmed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("in.txt");
    std::fs::write(&path, "まえのぶん。あいう1えお。\n").unwrap();
    let prepared = prepare_files(&[path], &mut PerChar, &table()).unwrap();
    assert_eq!(prepared.sentences.len(), 1);
    assert_eq!(prepared.sentences[0].text, "まえのぶん。");
    assert_eq!(prepared.summary.excluded_by_reason[REASON_DISALLOWED_CHAR], 1);
}
