//! `tacitype prep` end to end (SC3, E6, E7 order) plus the gold-bunsetsu rules.
//!
//! The grouping tests run on hand-written POS sequences. Tests marked
//! `#[ignore = "needs assets"]` run the binary with Sudachi; run them with
//! `cargo test --test prep_cli -- --include-ignored` after `scripts/fetch-assets.sh`.

use std::path::{Path, PathBuf};
use std::process::Command;

use sweet_engine::romaji::{Table, parse_rules};
use tacitype::corpus::bunsetsu::{Morph, bunsetsu_strings};
use tacitype::corpus::{
    REASON_DISALLOWED_CHAR, Sentence, read_jsonl, read_summary, summary_path,
};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// ---------------------------------------------------------------- grouping rules

fn m(surface: &str, reading: &str, pos: &str, base: &str) -> Morph {
    let pos: Vec<&str> = pos.split(',').collect();
    Morph::new(surface, reading, &pos, base)
}

fn surfaces(morphs: &[Morph]) -> Vec<String> {
    bunsetsu_strings(morphs).into_iter().map(|(s, _)| s).collect()
}

#[test]
fn taberu_te_iru_is_one_bunsetsu() {
    let ms = [
        m("ご飯", "ごはん", "名詞,普通名詞,一般,*,*,*", "ご飯"),
        m("を", "を", "助詞,格助詞,*,*,*,*", "を"),
        m("食べ", "たべ", "動詞,一般,*,*,下一段-バ行,連用形-一般", "食べる"),
        m("て", "て", "助詞,接続助詞,*,*,*,*", "て"),
        m("いる", "いる", "動詞,非自立可能,*,*,上一段-ア行,終止形-一般", "いる"),
        m("。", "。", "補助記号,句点,*,*,*,*", "。"),
    ];
    assert_eq!(surfaces(&ms), ["ご飯を", "食べている。"]);
    let readings: Vec<String> = bunsetsu_strings(&ms).into_iter().map(|(_, r)| r).collect();
    assert_eq!(readings, ["ごはんを", "たべている。"]);
}

#[test]
fn tonde_itta_is_one_bunsetsu() {
    let ms = [
        m("鳥", "とり", "名詞,普通名詞,一般,*,*,*", "鳥"),
        m("が", "が", "助詞,格助詞,*,*,*,*", "が"),
        m("飛ん", "とん", "動詞,一般,*,*,五段-バ行,連用形-撥音便", "飛ぶ"),
        m("で", "で", "助詞,接続助詞,*,*,*,*", "で"),
        m("行っ", "いっ", "動詞,非自立可能,*,*,五段-カ行,連用形-促音便", "行く"),
        m("た", "た", "助動詞,*,*,*,助動詞-タ,終止形-一般", "た"),
    ];
    assert_eq!(surfaces(&ms), ["鳥が", "飛んで行った"]);
}

#[test]
fn kuten_joins_previous_and_open_bracket_joins_next() {
    let ms = [
        m("「", "「", "補助記号,括弧開,*,*,*,*", "「"),
        m("猫", "ねこ", "名詞,普通名詞,一般,*,*,*", "猫"),
        m("が", "が", "助詞,格助詞,*,*,*,*", "が"),
        m("来", "き", "動詞,非自立可能,*,*,カ行変格,連用形-一般", "来る"),
        m("た", "た", "助動詞,*,*,*,助動詞-タ,終止形-一般", "た"),
        m("。", "。", "補助記号,句点,*,*,*,*", "。"),
        m("」", "」", "補助記号,括弧閉,*,*,*,*", "」"),
        m("と", "と", "助詞,格助詞,*,*,*,*", "と"),
        m("（", "（", "補助記号,括弧開,*,*,*,*", "（"),
        m("私", "わたし", "代名詞,*,*,*,*,*", "私"),
        m("）", "）", "補助記号,括弧閉,*,*,*,*", "）"),
    ];
    // 来 is 非自立可能 but follows が, not a 連用形 or て／で, so it starts a bunsetsu.
    assert_eq!(surfaces(&ms), ["「猫が", "来た。」と", "（私）"]);
}

#[test]
fn noun_runs_numbers_and_formal_suru_merge() {
    let ms = [
        m("開始", "かいし", "名詞,普通名詞,サ変可能,*,*,*", "開始"),
        m("時刻", "じこく", "名詞,普通名詞,一般,*,*,*", "時刻"),
        m("を", "を", "助詞,格助詞,*,*,*,*", "を"),
        m("三", "さん", "名詞,数詞,*,*,*,*", "三"),
        m("十", "じゅう", "名詞,数詞,*,*,*,*", "十"),
        m("分", "ふん", "接尾辞,名詞的,助数詞,*,*,*", "分"),
        m("後", "ご", "名詞,普通名詞,副詞可能,*,*,*", "後"),
        m("に", "に", "助詞,格助詞,*,*,*,*", "に"),
        m("連絡", "れんらく", "名詞,普通名詞,サ変可能,*,*,*", "連絡"),
        m("し", "し", "動詞,非自立可能,*,*,サ行変格,連用形-一般", "する"),
        m("た", "た", "助動詞,*,*,*,助動詞-タ,終止形-一般", "た"),
    ];
    assert_eq!(surfaces(&ms), ["開始時刻を", "三十分後に", "連絡した"]);
}

#[test]
fn o_go_suru_merges_and_prefix_joins_next_word() {
    let ms = [
        m("お", "お", "接頭辞,*,*,*,*,*", "お"),
        m("待ち", "まち", "動詞,一般,*,*,五段-タ行,連用形-一般", "待つ"),
        m("し", "し", "動詞,非自立可能,*,*,サ行変格,連用形-一般", "する"),
        m("ます", "ます", "助動詞,*,*,*,助動詞-マス,終止形-一般", "ます"),
        m("ご", "ご", "接頭辞,*,*,*,*,*", "ご"),
        m("案内", "あんない", "名詞,普通名詞,サ変可能,*,*,*", "案内"),
        m("を", "を", "助詞,格助詞,*,*,*,*", "を"),
        m("する", "する", "動詞,非自立可能,*,*,サ行変格,終止形-一般", "する"),
    ];
    // ご案内 + を: the する after a particle is its own bunsetsu.
    assert_eq!(surfaces(&ms), ["お待ちします", "ご案内を", "する"]);
}

#[test]
fn dependent_word_attaches_only_after_renyou_or_te() {
    let ms = [
        m("本", "ほん", "名詞,普通名詞,一般,*,*,*", "本"),
        m("が", "が", "助詞,格助詞,*,*,*,*", "が"),
        m("ある", "ある", "動詞,非自立可能,*,*,五段-ラ行,終止形-一般", "有る"),
        m("降り", "ふり", "動詞,一般,*,*,五段-ラ行,連用形-一般", "降る"),
        m("そう", "そう", "形状詞,助動詞語幹,*,*,*,*", "そう"),
        m("だ", "だ", "助動詞,*,*,*,助動詞-ダ,終止形-一般", "だ"),
        m("高い", "たかい", "形容詞,一般,*,*,形容詞,連体形-一般", "高い"),
        m("よう", "よう", "形状詞,助動詞語幹,*,*,*,*", "よう"),
    ];
    assert_eq!(surfaces(&ms), ["本が", "ある", "降りそうだ", "高い", "よう"]);
}

// ---------------------------------------------------------------- the binary

fn run_prep(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(cwd)
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .arg("prep")
        .args(args)
        .output()
        .expect("run tacitype prep");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "prep failed: {}\nstdout:\n{stdout}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

fn romaji_arg() -> String {
    manifest().join("config/romaji.tsv").display().to_string()
}

#[test]
#[ignore = "needs assets"]
fn samples_meet_size_contents_and_round_trip() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("corpus.jsonl");
    let stdout = run_prep(
        &manifest(),
        &["samples", "--out", out.to_str().unwrap(), "--romaji", &romaji_arg()],
    );
    let sentences = read_jsonl(&out).unwrap();
    let summary = read_summary(&summary_path(&out)).unwrap();

    // Size and layout of the sample corpus.
    let bunsetsu: usize = sentences.iter().map(|s| s.bunsetsu.len()).sum();
    assert!(sentences.len() >= 80, "{} sentences", sentences.len());
    assert!(bunsetsu >= 400, "{bunsetsu} bunsetsu");
    assert!(summary.files.len() >= 2);
    assert!(summary.files.iter().any(|f| f.starts_with("samples/sub/")), "{:?}", summary.files);
    let mut sorted = summary.files.clone();
    sorted.sort();
    assert_eq!(summary.files, sorted);
    assert!(sentences.iter().map(|s| s.paragraph).max().unwrap() > 1);
    assert_eq!(summary.sentences, sentences.len() as u64);
    // At least one sentence per exclusion category (英字, 数字, URL, 絵文字, 全角英数字).
    assert!(summary.excluded_by_reason[REASON_DISALLOWED_CHAR] >= 5);
    assert_eq!(summary.excluded_total, summary.excluded_by_reason.values().sum::<u64>());

    // Stdout reports the exclusion total and each reason.
    assert!(stdout.contains(&format!("除外した文: {}", summary.excluded_total)), "{stdout}");
    for (reason, n) in &summary.excluded_by_reason {
        assert!(stdout.contains(&format!("{reason}: {n}")), "{stdout}");
    }

    // Required contents.
    let all: Vec<&str> = sentences.iter().map(|s| s.text.as_str()).collect();
    assert!(all.contains(&"記者が取材した記事を読んだ。"));
    for c in ['？', '！', '、', '「', '『', '（', '…', '・', 'ー'] {
        assert!(all.iter().any(|s| s.contains(c)), "no sentence with {c}");
    }
    let surfaces: Vec<&str> =
        sentences.iter().flat_map(|s| s.bunsetsu.iter().map(|b| b.surface.as_str())).collect();
    assert!(surfaces.iter().any(|s| s.starts_with("食べている")), "食べている");
    assert!(surfaces.iter().any(|s| s.starts_with("飛んで行った")), "飛んで行った");

    // Per sentence: bunsetsu surfaces rebuild the text; 句点 never starts a bunsetsu.
    for s in &sentences {
        let joined: String = s.bunsetsu.iter().map(|b| b.surface.as_str()).collect();
        assert_eq!(joined, s.text);
        for b in &s.bunsetsu {
            assert!(!b.surface.starts_with(['。', '、', '？', '！']), "{}", s.text);
            assert!(!b.surface.ends_with(['「', '『', '（']), "{}", s.text);
        }
    }

    // AC4: every gold bunsetsu's keys convert back to its reading with sweet-engine.
    let tsv = std::fs::read_to_string(manifest().join("config/romaji.tsv")).unwrap();
    let table = Table::new(&parse_rules(&tsv));
    for s in &sentences {
        for b in &s.bunsetsu {
            assert_eq!(table.to_hiragana(&b.keys), b.reading, "{} in {}", b.keys, s.text);
        }
    }
    // Particles keep their kana (は／へ／を), long vowels stay ー.
    let gold: Vec<_> = sentences.iter().flat_map(|s| s.bunsetsu.iter()).collect();
    assert!(gold.iter().any(|b| b.surface == "朝は" && b.reading == "あさは" && b.keys == "asaha"));
    assert!(gold.iter().any(|b| b.surface == "町へ" && b.reading == "まちへ" && b.keys == "matihe"));
    assert!(gold.iter().any(|b| b.surface == "窓を" && b.reading == "まどを" && b.keys == "madowo"));
    assert!(gold.iter().any(|b| b.reading == "らーめんを" && b.keys == "ra-menwo"));
    assert!(gold.iter().any(|b| b.reading == "こーひーと" && b.keys == "ko-hi-to"));
}

#[test]
#[ignore = "needs assets"]
fn two_runs_are_byte_identical() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a/corpus.jsonl");
    let b = tmp.path().join("b/corpus.jsonl");
    for out in [&a, &b] {
        run_prep(&manifest(), &["samples", "--out", out.to_str().unwrap(), "--romaji", &romaji_arg()]);
    }
    assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    assert_eq!(
        std::fs::read(summary_path(&a)).unwrap(),
        std::fs::read(summary_path(&b)).unwrap()
    );
}

#[test]
#[ignore = "needs assets"]
fn outside_repo_inputs_blank_lines_empty_and_excluded_files_and_order() {
    // Everything lives in a temporary directory outside the repository.
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let corpus = root.join("corpus");
    std::fs::create_dir_all(corpus.join("b-dir")).unwrap();
    std::fs::write(corpus.join("c.txt"), "最後の文です。\n").unwrap();
    std::fs::write(corpus.join("a.txt"), "\n\n犬が走る。猫が寝る。\n\n\n鳥が鳴く。\n\n").unwrap();
    std::fs::write(corpus.join("b-dir/x.txt"), "").unwrap();
    std::fs::write(corpus.join("b-dir/y.txt"), "ABCです。\n123です。\n").unwrap();
    std::fs::write(corpus.join(".hidden.txt"), "隠しファイルの文。\n").unwrap();
    std::fs::create_dir_all(root.join("extra")).unwrap();
    std::fs::write(root.join("extra/first.txt"), "雨が降る。\n").unwrap();

    let out = root.join("out/corpus.jsonl");
    let first = root.join("extra/first.txt");
    let stdout = run_prep(
        root,
        &[
            first.to_str().unwrap(),
            corpus.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--romaji",
            &romaji_arg(),
        ],
    );
    let sentences: Vec<Sentence> = read_jsonl(&out).unwrap();
    let summary = read_summary(&summary_path(&out)).unwrap();

    // Argument order first, then the directory by file name; dot files skipped; empty
    // and fully excluded files are listed and do not stop the run.
    let files: Vec<String> = [
        first.clone(),
        corpus.join("a.txt"),
        corpus.join("b-dir/x.txt"),
        corpus.join("b-dir/y.txt"),
        corpus.join("c.txt"),
    ]
    .iter()
    .map(|p| p.display().to_string())
    .collect();
    assert_eq!(summary.files, files);

    let texts: Vec<&str> = sentences.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["雨が降る。", "犬が走る。", "猫が寝る。", "鳥が鳴く。", "最後の文です。"]);
    // Blank lines make no sentence and no paragraph: paragraphs count non-empty lines
    // across files (first.txt: 0; a.txt: 1, 2; y.txt: 3, 4; c.txt: 5).
    let paragraphs: Vec<u64> = sentences.iter().map(|s| s.paragraph).collect();
    assert_eq!(paragraphs, [0, 1, 1, 2, 5]);
    let index: Vec<u64> = sentences.iter().map(|s| s.index).collect();
    assert_eq!(index, [0, 1, 2, 3, 4]);
    assert!(sentences.iter().all(|s| !s.context_break));
    assert_eq!(sentences[0].file, first.display().to_string());

    assert_eq!(summary.sentences, 5);
    assert_eq!(summary.excluded_total, 2);
    assert_eq!(summary.excluded_by_reason[REASON_DISALLOWED_CHAR], 2);
    assert!(stdout.contains("除外した文: 2"), "{stdout}");
    assert!(stdout.contains("disallowed_char: 2"), "{stdout}");
}

#[test]
#[ignore = "needs assets"]
fn romaji_option_replaces_the_table() {
    let tmp = tempfile::tempdir().unwrap();
    let input = tmp.path().join("in.txt");
    std::fs::write(&input, "新聞を読んだ。\n").unwrap();
    // Without the `si` row and the n + consonant rows.
    let tsv = std::fs::read_to_string(manifest().join("config/romaji.tsv")).unwrap();
    let custom: String = tsv
        .lines()
        .filter(|l| !l.starts_with("si\t"))
        .filter(|l| !(l.starts_with('n') && l.contains("\tん\t")))
        .map(|l| format!("{l}\n"))
        .collect();
    let custom_path = tmp.path().join("custom.tsv");
    std::fs::write(&custom_path, &custom).unwrap();

    let keys = |table: &str, name: &str| -> Vec<String> {
        let out = tmp.path().join(name);
        run_prep(
            tmp.path(),
            &[input.to_str().unwrap(), "--out", out.to_str().unwrap(), "--romaji", table],
        );
        read_jsonl(&out).unwrap()[0].bunsetsu.iter().map(|b| b.keys.clone()).collect()
    };
    let default = keys(&romaji_arg(), "default.jsonl");
    let replaced = keys(custom_path.to_str().unwrap(), "custom.jsonl");
    assert_eq!(default, ["sinbunwo", "yonda."]);
    assert_eq!(replaced, ["shinnbunnwo", "yonnda."]);
}
