//! E4: kana → romaji keystrokes from the romaji table file, checked in both directions.

use std::path::PathBuf;

use sweet_engine::romaji::{Table, parse_rules};
use tacitype::corpus::romaji::{RomajiTable, Unmapped};

fn default_tsv() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv");
    std::fs::read_to_string(&path).expect("config/romaji.tsv")
}

fn default_table() -> RomajiTable {
    RomajiTable::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv"))
        .expect("load default table")
}

/// The forward direction, straight from sweet-engine over the same file.
fn forward(tsv: &str, keys: &str) -> String {
    Table::new(&parse_rules(tsv)).to_hiragana(keys)
}

#[test]
fn e4_examples_with_default_table() {
    let t = default_table();
    let tsv = default_tsv();
    for (kana, keys) in [
        ("かんい", "kanni"),
        ("さんま", "sanma"),
        ("こんや", "konnya"),
        ("ほん", "honn"),
        ("きって", "kitte"),
        ("あっ", "axtu"),
        ("らーめん", "ra-menn"),
    ] {
        assert_eq!(t.to_keys(kana).as_deref(), Ok(keys), "{kana}");
        assert_eq!(forward(&tsv, keys), kana, "round trip of {keys}");
    }
}

#[test]
fn n_before_na_row_and_vowel_uses_nn() {
    let t = default_table();
    assert_eq!(t.to_keys("ほんの").as_deref(), Ok("honnno"));
    assert_eq!(t.to_keys("てんいん").as_deref(), Ok("tenninn"));
    assert_eq!(t.to_keys("しんぶん").as_deref(), Ok("sinbunn"));
}

#[test]
fn sokuon_doubles_next_consonant_or_falls_back() {
    let t = default_table();
    assert_eq!(t.to_keys("まっちゃ").as_deref(), Ok("mattya"));
    assert_eq!(t.to_keys("ずっと").as_deref(), Ok("zutto"));
    // Before a vowel nothing can be doubled.
    assert_eq!(t.to_keys("っあ").as_deref(), Ok("xtua"));
}

#[test]
fn punctuation_and_long_vowel_round_trip() {
    let t = default_table();
    let tsv = default_tsv();
    let reading = "「こーひー」、『ほん』（いち）・あ…？！。";
    let keys = t.to_keys(reading).expect("keys");
    assert_eq!(keys, "[ko-hi-],z[honz](iti)/az.?!.");
    assert_eq!(forward(&tsv, &keys), reading);
}

#[test]
fn every_single_kana_of_the_table_round_trips() {
    let t = default_table();
    let tsv = default_tsv();
    let rules = parse_rules(&tsv);
    for r in rules.iter().filter(|r| r.next.is_empty()) {
        let Ok(keys) = t.to_keys(&r.output) else { panic!("{} has no keys", r.output) };
        assert_eq!(forward(&tsv, &keys), r.output, "{} → {keys}", r.output);
    }
}

#[test]
fn unmapped_kana_is_an_error() {
    let t = default_table();
    assert_eq!(t.to_keys("ゐる"), Err(Unmapped("ゐ".into())));
}

#[test]
fn replaced_table_changes_the_keys() {
    let tsv = default_tsv();
    let default = RomajiTable::from_tsv(&tsv);
    assert_eq!(default.to_keys("しんさ").as_deref(), Ok("sinsa"));

    // A table without the `si` row and without the n + consonant rows.
    let custom: String = tsv
        .lines()
        .filter(|l| !l.starts_with("si\t"))
        .filter(|l| !(l.starts_with('n') && l.contains("\tん\t")))
        .map(|l| format!("{l}\n"))
        .collect();
    let replaced = RomajiTable::from_tsv(&custom);
    let keys = replaced.to_keys("しんさ").expect("keys");
    assert_eq!(keys, "shinnsa");
    assert_eq!(forward(&custom, &keys), "しんさ");
    assert_ne!(Ok(keys), default.to_keys("しんさ"));
}
