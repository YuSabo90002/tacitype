//! Checks the machine-readable summary table of `docs/public-corpus.md` (M003 SC3, SC4, N3).
//!
//! The table sits under the heading `## 要約の表` and has one row per item:
//! `| key | M003 主設定（打鍵単位） | M002 規則（打鍵単位） | M001 方式（文節単位） |`, `-` where an
//! item does not apply. The M003 column is the flush-time rule measured in M003; the other two
//! columns are the M002 records on the same input (base `476a1f6`). This test recomputes the
//! Wilson interval with `tacitype::eval::metrics::wilson_95`, the rates from the counts (at the
//! number of decimals written in the document), checks the conclusion wording against the
//! M003 E8/E9 rules, the pinned source against `scripts/fetch-tatoeba.sh`, the count
//! identities, the comparison columns and their provenance, the sweep size, and the required
//! statements (gold-boundary approximation, licence, zenz overlap). No assets, no network.

use std::collections::BTreeMap;
use std::path::PathBuf;

use tacitype::eval::metrics::wilson_95;

const M003: usize = 0;
const M002: usize = 1;
const M001: usize = 2;
const COLS: [usize; 3] = [M003, M002, M001];
const HEADER: [&str; 4] = ["key", "M003 主設定（打鍵単位）", "M002 規則（打鍵単位）", "M001 方式（文節単位）"];
const CRITERION_MIN_EARLY: u64 = 600;
const LIMIT: f64 = 0.005;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn doc() -> String {
    std::fs::read_to_string(manifest().join("docs/public-corpus.md")).expect("read docs/public-corpus.md")
}

/// The lines of the section under `heading`, up to the next `## ` heading.
fn section<'a>(doc: &'a str, heading: &str) -> Vec<&'a str> {
    let mut lines = doc.lines().skip_while(|l| l.trim() != heading);
    assert!(lines.next().is_some(), "見出し「{heading}」がない");
    lines.take_while(|l| !l.starts_with("## ")).collect()
}

/// Rows of the summary table: key -> [m003, m002, m001].
fn table(doc: &str) -> BTreeMap<String, [String; 3]> {
    let mut rows = BTreeMap::new();
    let mut started = false;
    for line in section(doc, "## 要約の表") {
        let t = line.trim();
        if !t.starts_with('|') {
            if started {
                break;
            }
            continue;
        }
        let cells: Vec<String> = t.trim_matches('|').split('|').map(|c| c.trim().trim_matches('`').to_string()).collect();
        assert_eq!(cells.len(), 4, "表の行は 4 列: {t}");
        if !started {
            assert_eq!(cells, HEADER, "表の見出しの行");
            started = true;
            continue;
        }
        if cells[0].starts_with("---") {
            continue;
        }
        let dup = rows.insert(cells[0].clone(), [cells[1].clone(), cells[2].clone(), cells[3].clone()]);
        assert!(dup.is_none(), "項目の重複: {}", cells[0]);
    }
    assert!(!rows.is_empty(), "要約の表が空");
    rows
}

struct Summary(BTreeMap<String, [String; 3]>);

impl Summary {
    fn s(&self, key: &str, col: usize) -> &str {
        &self.0.get(key).unwrap_or_else(|| panic!("項目 {key} がない"))[col]
    }
    fn u(&self, key: &str, col: usize) -> u64 {
        let v = self.s(key, col);
        v.parse().unwrap_or_else(|_| panic!("{key} は整数でない: {v}"))
    }
    fn f(&self, key: &str, col: usize) -> f64 {
        let v = self.s(key, col);
        v.parse().unwrap_or_else(|_| panic!("{key} は数でない: {v}"))
    }
    fn na(&self, key: &str, col: usize) -> bool {
        self.s(key, col) == "-"
    }
}

/// Formats `v` with as many decimals as `written` has.
fn same_digits(written: &str, v: f64) -> String {
    let decimals = written.split_once('.').map(|(_, d)| d.len()).unwrap_or(0);
    format!("{v:.decimals$}")
}

fn script_value(name: &str) -> String {
    let script = std::fs::read_to_string(manifest().join("scripts/fetch-tatoeba.sh")).expect("read fetch-tatoeba.sh");
    let prefix = format!("{name}=\"");
    let line = script.lines().find(|l| l.starts_with(&prefix)).unwrap_or_else(|| panic!("{name} がスクリプトにない"));
    line[prefix.len()..].trim_end_matches('"').to_string()
}

#[test]
fn source_matches_the_pinned_snapshot() {
    let t = Summary(table(&doc()));
    for col in COLS {
        assert_eq!(t.s("bz2_sha256", col), script_value("TATOEBA_SHA256"));
        assert_eq!(t.s("source_url", col), script_value("TATOEBA_URL"));
        assert_eq!(t.s("last_modified", col), "Sat, 31 Oct 2026 06:41:22 GMT");
        let text = t.s("text_sha256", col);
        assert!(text.len() == 64 && text.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()), "text_sha256: {text}");
        // M003 SC3: the same input as M002.
        assert_eq!(t.s("text_sha256", col), t.s("text_sha256", M002), "text_sha256 は M002 と同じ入力");
        assert_eq!(t.u("lines", col), 5000, "行数は M002 と同じ 5000");
    }
}

#[test]
fn columns_name_their_rule_step_and_provenance() {
    let t = Summary(table(&doc()));
    assert_eq!([t.s("rule", M003), t.s("rule", M002), t.s("rule", M001)], ["m003", "m002", "m002"]);
    assert_eq!([t.s("step", M003), t.s("step", M002), t.s("step", M001)], ["keystroke", "keystroke", "bunsetsu"]);
    assert!(t.s("measured_in", M003).contains("M003"), "M003 の列の出所: {}", t.s("measured_in", M003));
    for col in [M002, M001] {
        let src = t.s("measured_in", col);
        assert!(src.contains("M002") && src.contains("476a1f6"), "比較の列の出所（M002、base 476a1f6）: {src}");
    }
    for col in COLS {
        assert!(!t.s("load", col).is_empty() && !t.na("load", col), "測定時の負荷の記載");
    }
}

#[test]
fn counts_are_consistent() {
    let t = Summary(table(&doc()));
    for col in COLS {
        let reasons = ["disallowed_char", "no_reading", "romaji_mismatch", "surface_mismatch", "unmapped_kana"];
        let by_reason: u64 = reasons.iter().map(|r| t.u(&format!("excluded_{r}"), col)).sum();
        let excluded = t.u("excluded_sentences", col);
        assert_eq!(by_reason, excluded, "理由別の和 = 除外文数");
        // prep splits a line into sentences, so the identity is over split sentences.
        assert_eq!(t.u("adopted_sentences", col) + excluded, t.u("split_sentences", col), "採用 + 除外 = 分けた文数");
        assert!(t.u("split_sentences", col) >= t.u("lines", col), "分けた文数 >= 取得行数");
        let early = t.u("early_flushed", col);
        let gold = t.u("gold_bunsetsu", col);
        assert!(t.u("early_wrong", col) <= early && early <= gold);
        let rate = t.s("early_commit_rate_pct", col);
        assert_eq!(rate, same_digits(rate, 100.0 * early as f64 / gold as f64), "早期確定率 = 早期確定数 ÷ 正解文節数");
        if early > 0 {
            let mis = t.s("misdecision_rate_pct", col);
            let want = 100.0 * t.u("early_wrong", col) as f64 / early as f64;
            assert_eq!(mis, same_digits(mis, want), "誤確定率 = 誤確定数 ÷ 早期確定数");
        }
        let limit = t.u("sweep_limit", col);
        assert_eq!(t.u("sweep_sentences", col), limit.min(t.u("adopted_sentences", col)), "掃引の文数 = min(上限, 採用文数)");
        let (main, all) = (t.f("main_elapsed_s", col), t.f("elapsed_s", col));
        assert!(0.0 < main && main <= all, "0 < main_elapsed_s <= elapsed_s");
        t.f("reeval_p95_ms", col);
        t.f("final_accuracy_pct", col);
    }
    for key in ["lines", "split_sentences", "adopted_sentences", "excluded_sentences", "gold_bunsetsu"] {
        for col in [M002, M001] {
            assert_eq!(t.s(key, M003), t.s(key, col), "{key} は 3 列で同じコーパス");
        }
    }
    // Keystroke-only columns are filled for both keystroke runs and absent for bunsetsu.
    for key in ["lag_keys_mean", "lag_keys_median", "lag_keys_p95", "forced_flush_share_pct"] {
        for col in [M003, M002] {
            t.f(key, col);
        }
        assert!(t.na(key, M001), "{key} は文節単位では -");
    }
    for col in [M003, M002] {
        t.u("lag_keys_median", col);
        t.u("lag_keys_p95", col);
    }
}

fn allowed_below(t: &Summary, col: usize) -> bool {
    let early = t.u("early_flushed", col);
    match wilson_95(t.u("early_wrong", col), early) {
        Some((_, hi)) => early >= CRITERION_MIN_EARLY && hi < LIMIT,
        None => false,
    }
}

#[test]
fn wilson_interval_and_conclusion_follow_the_rules() {
    let doc = doc();
    let t = Summary(table(&doc));
    for col in COLS {
        let early = t.u("early_flushed", col);
        let (lo, hi) = wilson_95(t.u("early_wrong", col), early).expect("早期確定 0 件では区間がない");
        let (wlo, whi) = (t.s("wilson_lo_pct", col), t.s("wilson_hi_pct", col));
        assert_eq!(wlo, same_digits(wlo, lo * 100.0), "Wilson の下限");
        assert_eq!(whi, same_digits(whi, hi * 100.0), "Wilson の上限");
        let conclusion = t.s("conclusion", col);
        if early < CRITERION_MIN_EARLY {
            // M003 E9: fewer than 600 early flushes states no conclusion.
            assert!(conclusion.contains("件数不足"), "600 未満は「件数不足」: {conclusion}");
            assert!(conclusion.contains("0.5% 未満とは言えない"), "600 未満: {conclusion}");
        } else if hi >= LIMIT {
            // M003 E8: the upper bound decides.
            assert!(!conclusion.contains("件数不足"), "{conclusion}");
            assert!(conclusion.contains("0.5% 未満とは言えない"), "上限 >= 0.5%: {conclusion}");
        } else {
            assert!(conclusion.contains("0.5% 未満") && !conclusion.contains("とは言えない"), "{conclusion}");
        }
    }
    if !COLS.iter().any(|&c| allowed_below(&t, c)) {
        // Nowhere in the document may "0.5% 未満" stand without "とは言えない".
        assert_eq!(doc.matches("0.5% 未満").count(), doc.matches("0.5% 未満とは言えない").count(), "「0.5% 未満」と言い切っている");
    }
    // The conclusion section repeats the M003 main-setting verdict.
    let conclusion_section = section(&doc, "## 結論").join("\n");
    assert!(conclusion_section.contains(t.s("misdecision_rate_pct", M003)), "結論に M003 の誤確定率がない");
}

#[test]
fn comparison_notes_are_present() {
    let doc = doc();
    let cmp = section(&doc, "## M002 規則・M001 方式との比較").join("\n");
    for phrase in [
        // where the comparison columns come from
        "base `476a1f6`",
        "再実行していない",
        "`--rule m002`",
        // reeval_p95_ms and detect
        "detect",
        "`reeval_p95_ms`",
        "新規則が不利に見える",
        // wall clock and load
        "`main_elapsed_s`",
        "負荷",
    ] {
        assert!(cmp.contains(phrase), "比較の節に記述がない: {phrase}");
    }
}

#[test]
fn required_statements_are_present() {
    let doc = doc();
    let t = Summary(table(&doc));
    for phrase in [
        // M002 N2 (still binding)
        "他人の書いた代わりのコーパス",
        "学習効果は測っていない",
        "本人のログでの測定は [docs/author-log.md](author-log.md) にあり",
        // source and licence
        "Tatoeba",
        "https://tatoeba.org",
        "CC BY 2.0 FR",
        "本文は同梱しない",
        // zenz overlap
        "不明（ありうる）",
        // findings
        "保留は正解文節の数で数える",
        "構造上の上限",
        "目安の 50 ms",
        "停止条件ではない",
        // M003 N4: left context
        "直近 40 文字に切り詰められる",
        "docs/sweet-ime-gaps.md",
    ] {
        assert!(doc.contains(phrase), "記述がない: {phrase}");
    }
    // M003 SC4 / N3: the gold-boundary approximation, near the positioning and the conclusion.
    for heading in ["## この数字の位置づけ", "## 結論"] {
        let sec = section(&doc, heading).join("\n");
        for phrase in ["正解の文節境界で数えている", "楽な近似", "IME"] {
            assert!(sec.contains(phrase), "{heading} に N3 の記述がない: {phrase}");
        }
    }
    let pos = section(&doc, "## この数字の位置づけ").join("\n");
    assert!(pos.contains("`completed`") && pos.contains("推論の右端"), "completed の推論の右端の記述がない");
    // The sweep heading area states its sentence count.
    let n = t.u("sweep_sentences", M003);
    let sweep = section(&doc, "## 新規則の掃引（主設定とは別の部分集合）").join("\n");
    assert!(sweep.contains(&format!("掃引は先頭 {n} 文")), "「掃引は先頭 {n} 文」がない");
    // Reproduction commands.
    for cmd in ["scripts/fetch-tatoeba.sh --out", "tacitype prep", "tacitype eval", "--sweep-limit 500", "--rule m002", "--step bunsetsu --rule m002"] {
        assert!(doc.contains(cmd), "再現の手順に {cmd} がない");
    }
    // The T003 subset section stays.
    assert!(doc.contains("## 右の読みの 2 案（部分集合）"));
}
