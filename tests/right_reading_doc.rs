//! Checks the section `## 右の読みの 2 案（部分集合）` of `docs/public-corpus.md` (M003 T003,
//! SYNTHESIS U1).
//!
//! The section holds a `| key | preedit | completed |` table (one item per row) measured on
//! the same Tatoeba subset, the line before the table says whether rates are percentages
//! (`百分率`) or fractions (`小数`), and a `既定: preedit|completed` line follows the table.
//! This test checks that both columns used the same number of sentences (at most 500),
//! recomputes the rates and the Wilson 95 % interval with `tacitype::eval::metrics::wilson_95`
//! (at the number of decimals written), applies the U1 rule (the lower misdecision rate only
//! when the intervals do not overlap, `preedit` otherwise) and checks that the choice equals
//! the `既定:` line, `config/default.toml`'s `right_reading` and `RightReading`'s
//! `#[default]`. No assets, no network.

use std::collections::BTreeMap;
use std::path::PathBuf;

use tacitype::eval::metrics::wilson_95;
use tacitype::sim::{RightReading, SimConfig};

const HEADING: &str = "## 右の読みの 2 案（部分集合）";
const PREEDIT: usize = 0;
const COMPLETED: usize = 1;
const SUBSET_MAX: u64 = 500;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(manifest().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// The lines of the section, from its heading up to the next `## ` heading.
fn section(doc: &str) -> Vec<String> {
    let mut lines = doc.lines().skip_while(|l| l.trim() != HEADING);
    assert!(lines.next().is_some(), "見出し「{HEADING}」がない");
    lines.take_while(|l| !l.starts_with("## ")).map(str::to_string).collect()
}

struct Table {
    rows: BTreeMap<String, [String; 2]>,
    /// 100 for percentages, 1 for fractions.
    scale: f64,
    /// Index (in the section) of the line after the table.
    end: usize,
}

fn table(sec: &[String]) -> Table {
    let start = sec.iter().position(|l| l.trim().starts_with('|')).expect("節に表がない");
    let header: Vec<&str> = sec[start].trim().trim_matches('|').split('|').map(str::trim).collect();
    assert_eq!(header, ["key", "preedit", "completed"], "表の見出しは | key | preedit | completed |");
    let before = sec[..start].iter().rev().find(|l| !l.trim().is_empty()).expect("表の直前の行がない");
    let scale = match (before.contains("百分率"), before.contains("小数")) {
        (true, false) => 100.0,
        (false, true) => 1.0,
        _ => panic!("表の直前の 1 行で率の書き方（百分率か小数か）を示していない: {before}"),
    };
    let mut rows = BTreeMap::new();
    let mut end = start;
    for (i, line) in sec.iter().enumerate().skip(start + 1) {
        let t = line.trim();
        if !t.starts_with('|') {
            break;
        }
        end = i + 1;
        let cells: Vec<String> = t.trim_matches('|').split('|').map(|c| c.trim().trim_matches('`').to_string()).collect();
        assert_eq!(cells.len(), 3, "表の行は 3 列: {t}");
        if cells[0].starts_with("---") {
            continue;
        }
        let dup = rows.insert(cells[0].clone(), [cells[1].clone(), cells[2].clone()]);
        assert!(dup.is_none(), "項目の重複: {}", cells[0]);
    }
    Table { rows, scale, end }
}

impl Table {
    fn s(&self, key: &str, col: usize) -> &str {
        &self.rows.get(key).unwrap_or_else(|| panic!("項目 {key} がない"))[col]
    }
    fn u(&self, key: &str, col: usize) -> u64 {
        let v = self.s(key, col);
        v.parse().unwrap_or_else(|_| panic!("{key} は整数でない: {v}"))
    }
    fn f(&self, key: &str, col: usize) -> f64 {
        let v = self.s(key, col);
        v.parse().unwrap_or_else(|_| panic!("{key} は数でない: {v}"))
    }
}

/// Formats `v` with as many decimals as `written` has.
fn same_digits(written: &str, v: f64) -> String {
    let decimals = written.split_once('.').map(|(_, d)| d.len()).unwrap_or(0);
    format!("{v:.decimals$}")
}

fn name(r: RightReading) -> &'static str {
    match r {
        RightReading::Preedit => "preedit",
        RightReading::Completed => "completed",
    }
}

/// U1: the lower misdecision rate only when the Wilson intervals do not overlap
/// (one upper bound below the other lower bound); `preedit` otherwise.
fn u1_choice(t: &Table) -> RightReading {
    let interval = |col| wilson_95(t.u("early_wrong", col), t.u("early_flushed", col)).expect("早期確定 0 件では区間がない");
    let (p, c) = (interval(PREEDIT), interval(COMPLETED));
    // Disjoint with completed lower → completed; disjoint with preedit lower, or
    // overlapping → preedit.
    if c.1 < p.0 { RightReading::Completed } else { RightReading::Preedit }
}

fn documented_default(sec: &[String], t: &Table) -> String {
    let lines: Vec<&String> = sec[t.end..].iter().filter(|l| l.starts_with("既定:")).collect();
    assert_eq!(lines.len(), 1, "表の後に「既定:」の行がちょうど 1 つ");
    lines[0].trim_start_matches("既定:").trim().trim_matches('`').to_string()
}

#[test]
fn both_readings_use_the_same_subset() {
    let t = table(&section(&read("docs/public-corpus.md")));
    let n = t.u("sentences", PREEDIT);
    assert_eq!(n, t.u("sentences", COMPLETED), "両案の文数が同じ");
    assert!(0 < n && n <= SUBSET_MAX, "部分集合の文数は 1..=500: {n}");
    assert_eq!(t.s("gold_bunsetsu", PREEDIT), t.s("gold_bunsetsu", COMPLETED), "両案の正解文節数が同じ");
    for col in [PREEDIT, COMPLETED] {
        let early = t.u("early_flushed", col);
        assert!(t.u("early_wrong", col) <= early && early <= t.u("gold_bunsetsu", col));
        for key in ["final_accuracy", "forced_flush_share", "reeval_p95_ms", "main_elapsed_s"] {
            assert!(t.f(key, col).is_finite(), "{key} は有限の数");
        }
    }
}

#[test]
fn rates_and_wilson_intervals_recompute() {
    let t = table(&section(&read("docs/public-corpus.md")));
    for col in [PREEDIT, COMPLETED] {
        let (early, wrong, gold) = (t.u("early_flushed", col), t.u("early_wrong", col), t.u("gold_bunsetsu", col));
        let rate = t.s("early_commit_rate", col);
        assert_eq!(rate, same_digits(rate, t.scale * early as f64 / gold as f64), "早期確定率 = 早期確定数 ÷ 正解文節数");
        let mis = t.s("misdecision_rate", col);
        assert_eq!(mis, same_digits(mis, t.scale * wrong as f64 / early as f64), "誤確定率 = 誤確定数 ÷ 早期確定数");
        let (lo, hi) = wilson_95(wrong, early).expect("早期確定 0 件では区間がない");
        let (wlo, whi) = (t.s("wilson_lo", col), t.s("wilson_hi", col));
        assert_eq!(wlo, same_digits(wlo, t.scale * lo), "Wilson の下限");
        assert_eq!(whi, same_digits(whi, t.scale * hi), "Wilson の上限");
    }
}

#[test]
fn default_follows_the_u1_rule_everywhere() {
    let sec = section(&read("docs/public-corpus.md"));
    let t = table(&sec);
    let choice = u1_choice(&t);
    assert_eq!(documented_default(&sec, &t), name(choice), "「既定:」の行が U1 の規則の選択と一致");

    let text = read("config/default.toml");
    let value: toml::Value = text.parse().expect("valid TOML");
    assert_eq!(value.get("right_reading").and_then(toml::Value::as_str), Some(name(choice)), "config/default.toml の right_reading");

    let loaded = SimConfig::load(&manifest().join("config/default.toml")).expect("load config/default.toml");
    assert_eq!(loaded.right_reading, choice);

    let without: String = text.lines().filter(|l| !l.starts_with("right_reading ")).map(|l| format!("{l}\n")).collect();
    assert_ne!(without, text, "right_reading の行を外せていない");
    let cfg: SimConfig = toml::from_str(&without).expect("config without right_reading");
    assert_eq!(cfg.right_reading, choice, "right_reading を書かない設定の値（#[default]）");
    assert_eq!(RightReading::default(), choice);
}

#[test]
fn section_states_its_approximation_and_size() {
    let sec = section(&read("docs/public-corpus.md"));
    let t = table(&sec);
    let body = sec.join("\n");
    let n = t.u("sentences", PREEDIT);
    assert!(body.contains(&format!("先頭 {n} 文")), "節に使った文数「先頭 {n} 文」がない");
    assert!(body.contains("正解の文節境界"), "正解の文節境界で数える近似（M003 N3）の記述がない");
    assert!(body.contains("IME が知り得ない"), "IME が知り得ない近似であることの記述がない");
}
