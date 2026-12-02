//! Checks `docs/author-log.md`, the record of the author's own sekkai log measurement
//! (sekkai M009 SC1, SC2, SC3, E1, E4〜E9, N3〜N6).
//!
//! Between `<!-- author-table:begin -->` and `<!-- author-table:end -->` (inside one
//! ```` ```text ```` fence) the document holds the standard output of `scripts/measure-log.sh`
//! as the author pasted it: the 2 version lines, `ログ:`, `代理指標:`, `文:`, an empty line,
//! the table (header, separator and exactly the 7 settings in order), an empty line, the
//! `判断:` line and the estimate line, and nothing else (no per-sentence rows, E6・N3). This
//! test recomputes the Wilson intervals with `tacitype::eval::metrics::wilson_95`, the verdict
//! column and the `判断:` line from the counts with the gate / E5 / selection rules on the
//! unrounded values (N4), the estimate line, and checks the required statements. No assets,
//! no log, no network.

use std::path::PathBuf;

use tacitype::eval::metrics::wilson_95;

const BEGIN: &str = "<!-- author-table:begin -->";
const END: &str = "<!-- author-table:end -->";
const SETTINGS: [&str; 7] = ["base", "threshold-4.0", "threshold-5.0", "threshold-6.0", "hold-4", "stable-2", "stable-3"];
const HEADER: [&str; 17] = [
    "設定",
    "counting",
    "punct",
    "threshold_nats",
    "hold",
    "sentences",
    "early_flushed",
    "early_wrong",
    "誤確定率",
    "誤確定率 95% 区間",
    "早期確定率",
    "早期確定率 95% 区間",
    "lag_keys_mean",
    "lag_keys_median",
    "lag_keys_p95",
    "forced_flush_share",
    "判定",
];
/// counting, punct, threshold_nats, hold of each setting (E3).
const FLAGS: [(&str, &str, &str, &str); 7] = [
    ("eng", "attach", "3.0", "3"),
    ("eng", "attach", "4.0", "3"),
    ("eng", "attach", "5.0", "3"),
    ("eng", "attach", "6.0", "3"),
    ("eng", "attach", "3.0", "4"),
    ("stable:2", "attach", "3.0", "3"),
    ("stable:3", "attach", "3.0", "3"),
];
const BASE_GATE: u64 = 2000;
const SETTING_GATE: u64 = 1500;

fn doc() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/author-log.md");
    std::fs::read_to_string(path).expect("read docs/author-log.md")
}

/// The lines between the two markers, without the opening ```` ```text ```` and closing fence.
fn block(doc: &str) -> Vec<String> {
    assert_eq!(doc.matches(BEGIN).count(), 1, "始まりの目印は 1 つ");
    assert_eq!(doc.matches(END).count(), 1, "終わりの目印は 1 つ");
    let inner = doc.split_once(BEGIN).unwrap().1.split_once(END).unwrap().0;
    let mut lines: Vec<String> = inner.lines().map(str::to_string).collect();
    while lines.first().is_some_and(|l| l.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    assert_eq!(lines.first().map(String::as_str), Some("```text"), "目印の中は ```text で始まる");
    assert_eq!(lines.last().map(String::as_str), Some("```"), "目印の中は ``` で終わる");
    lines[1..lines.len() - 1].to_vec()
}

fn cells(line: &str) -> Vec<String> {
    assert!(line.starts_with("| ") && line.ends_with(" |"), "表の行の形: {line}");
    line[2..line.len() - 2].split(" | ").map(str::to_string).collect()
}

#[derive(Debug)]
struct Row {
    cells: Vec<String>,
    sentences: u64,
    early_flushed: u64,
    early_wrong: u64,
    lag: [Option<f64>; 3],
}

struct Record {
    rows: Vec<Row>,
    judge: String,
    estimate: String,
    sentences_line: u64,
}

fn opt(v: &str) -> Option<f64> {
    if v == "-" {
        None
    } else {
        Some(v.parse().unwrap_or_else(|_| panic!("数でない: {v}")))
    }
}

fn int(v: &str) -> u64 {
    v.parse().unwrap_or_else(|_| panic!("整数でない: {v}"))
}

fn is_rev(v: &str) -> bool {
    v.len() == 40 && v.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

fn pct(v: &str) -> bool {
    v.strip_suffix('%').is_some_and(|n| n.split_once('.').is_some_and(|(a, b)| !a.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && b.len() == 2 && b.chars().all(|c| c.is_ascii_digit())))
}

/// Parses the block into its fixed shape; panics on any extra or missing line.
fn record(doc: &str) -> Record {
    let lines = block(doc);
    assert_eq!(lines.len(), 5 + 1 + 2 + SETTINGS.len() + 1 + 2, "目印の中の行の数（決まった行だけ）: {lines:#?}");
    let tacitype = lines[0].strip_prefix("tacitype: ").expect("1 行目は tacitype: の版");
    let tacitype = tacitype.strip_suffix(" (dirty)").unwrap_or(tacitype);
    assert!(is_rev(tacitype), "tacitype の rev: {tacitype}");
    let sekkai = lines[1].strip_prefix("sekkai: ").expect("2 行目は sekkai: の版");
    assert!(is_rev(sekkai), "sekkai の rev: {sekkai}");
    let cargo = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    assert!(cargo.contains(&format!("rev = \"{sekkai}\"")), "sekkai の rev が Cargo.toml の固定と違う: {sekkai}");

    let log = lines[2].strip_prefix("ログ: ファイル ").expect("3 行目は ログ:");
    let parts: Vec<&str> = log.split(" / ").collect();
    assert_eq!(parts.len(), 4, "ログ: の形: {log}");
    int(parts[0]);
    for (p, label) in parts[1..].iter().zip(["行 ", "段落 ", "流した文節 "]) {
        int(p.strip_prefix(label).unwrap_or_else(|| panic!("ログ: に {label}がない: {log}")));
    }
    let proxy = lines[3].strip_prefix("代理指標: erased_rate ").expect("4 行目は 代理指標:");
    let (erased, partly) = proxy.split_once(" / partly_erased_rate ").expect("代理指標: の形");
    assert!(pct(erased) && pct(partly), "代理指標の率: {proxy}");
    let sentences_line = int(lines[4].strip_prefix("文: ").expect("5 行目は 文:"));
    assert_eq!(lines[5], "", "6 行目は空行");

    assert_eq!(cells(&lines[6]), HEADER, "表の見出しの行");
    assert_eq!(lines[7], format!("|{}", "---|".repeat(HEADER.len())), "表の区切りの行");
    let mut rows = Vec::new();
    for (i, name) in SETTINGS.iter().enumerate() {
        let c = cells(&lines[8 + i]);
        assert_eq!(c.len(), HEADER.len(), "列の数: {}", lines[8 + i]);
        assert_eq!(c[0], *name, "設定の順");
        let (counting, punct, threshold, hold) = FLAGS[i];
        assert_eq!([c[1].as_str(), c[2].as_str(), c[3].as_str(), c[4].as_str()], [counting, punct, threshold, hold], "{name} の設定（E3）");
        rows.push(Row {
            sentences: int(&c[5]),
            early_flushed: int(&c[6]),
            early_wrong: int(&c[7]),
            lag: [opt(&c[12]), opt(&c[13]), opt(&c[14])],
            cells: c,
        });
    }
    let after = 8 + SETTINGS.len();
    assert_eq!(lines[after], "", "表の後は空行");
    let judge = lines[after + 1].strip_prefix("判断: ").expect("判断: の行").to_string();
    let estimate = lines[after + 2].strip_prefix("基準 2000 件までのおよその文数: ").expect("見積もりの行").to_string();
    Record { rows, judge, estimate, sentences_line }
}

fn interval(i: Option<(f64, f64)>) -> String {
    match i {
        Some((lo, hi)) => format!("{:.2}% – {:.2}%", lo * 100.0, hi * 100.0),
        None => "-".to_string(),
    }
}

/// The verdict column and the `判断:` text recomputed from the counts (gate, E5, selection).
fn decide(rows: &[Row]) -> (Vec<String>, String) {
    let base = &rows[0];
    let base_ok = base.early_flushed >= BASE_GATE;
    let base_iv = wilson_95(base.early_wrong, base.early_flushed);
    let mut verdicts = vec!["基準".to_string()];
    let mut candidates = Vec::new();
    for (i, row) in rows.iter().enumerate().skip(1) {
        let v = if base_ok && row.early_flushed >= SETTING_GATE {
            match (wilson_95(row.early_wrong, row.early_flushed), base_iv) {
                (Some((_, hi)), Some((lo, _))) if hi < lo => {
                    candidates.push(i);
                    "候補"
                }
                _ => "差は言えない",
            }
        } else {
            "量が足りない"
        };
        verdicts.push(v.to_string());
    }
    let key = |i: usize| -> [f64; 4] {
        let l = rows[i].lag;
        [l[0].unwrap_or(f64::INFINITY), l[1].unwrap_or(f64::INFINITY), l[2].unwrap_or(f64::INFINITY), i as f64]
    };
    let pick = candidates.iter().copied().min_by(|&a, &b| key(a).partial_cmp(&key(b)).unwrap());
    if let Some(p) = pick {
        verdicts[p] = "候補（選択）".to_string();
    }
    let judge = if let Some(p) = pick {
        format!("変える（{}）", SETTINGS[p])
    } else if verdicts[1..].iter().any(|v| v != "量が足りない") {
        "変えない（差は言えない）".to_string()
    } else {
        "判断できない（量が足りない）".to_string()
    };
    (verdicts, judge)
}

#[test]
fn block_has_only_the_fixed_lines() {
    let r = record(&doc());
    assert_eq!(r.rows.len(), 7);
    assert_eq!(r.sentences_line, r.rows[0].sentences, "文: は base の sentences");
    for row in &r.rows {
        assert!(row.early_wrong <= row.early_flushed, "early_wrong <= early_flushed: {:?}", row.cells);
        for (col, v) in [(8, &row.cells[8]), (10, &row.cells[10]), (15, &row.cells[15])] {
            assert!(v == "-" || pct(v), "{} 列の率の形: {v}", HEADER[col]);
        }
        let mean = &row.cells[12];
        assert!(mean == "-" || mean.split_once('.').is_some_and(|(_, d)| d.len() == 2), "lag_keys_mean は小数 2 桁: {mean}");
    }
}

#[test]
fn intervals_match_the_counts() {
    let r = record(&doc());
    for row in &r.rows {
        assert_eq!(row.cells[9], interval(wilson_95(row.early_wrong, row.early_flushed)), "{} の誤確定率の区間", row.cells[0]);
        let rate = if row.early_flushed == 0 { "-".to_string() } else { format!("{:.2}%", 100.0 * row.early_wrong as f64 / row.early_flushed as f64) };
        assert_eq!(row.cells[8], rate, "{} の誤確定率", row.cells[0]);
    }
}

#[test]
fn verdicts_and_decision_follow_the_rules() {
    let r = record(&doc());
    let (verdicts, judge) = decide(&r.rows);
    for (row, v) in r.rows.iter().zip(&verdicts) {
        assert_eq!(&row.cells[16], v, "{} の判定", row.cells[0]);
    }
    assert_eq!(r.judge, judge, "判断: の行が規則どおりでない（N4）");
    // E9: this plan does not change the defaults; a "変える" table would have stopped the task.
    assert!(!r.judge.starts_with("変える"), "判断が「変える」: {}", r.judge);
    // The decision section repeats the line.
    assert!(doc().contains(&format!("`判断: {}`", r.judge)), "判断の節に表の判断の行がない");
}

#[test]
fn estimate_follows_the_rule() {
    let r = record(&doc());
    let base = &r.rows[0];
    let want = if base.early_flushed >= 1 { (2000 * base.sentences).div_ceil(base.early_flushed).to_string() } else { "-".to_string() };
    assert_eq!(r.estimate, want, "見積もりの行");
}

#[test]
fn required_statements_are_present() {
    let doc = doc();
    for phrase in [
        // procedure and provenance (E7, N5, E10)
        "nix develop -c scripts/measure-log.sh",
        "scripts/log-table.sh",
        "作者が `scripts/measure-log.sh` を流した標準出力を写した",
        "エージェントは作者のログもその派生物も",
        "--counting eng --punct attach --threshold-nats 3.0 --hold 3",
        "--sweep-limit 1",
        "終了コード 2",
        "run-logs/",
        "測定日 2026-12-02",
        "docs/public-corpus.md",
        // the 3-step rule and its gates (E5)
        "量の門",
        "2000 以上",
        "1500 以上",
        "区間の重なり",
        "`候補（選択）`",
        // E9 and N1
        "config.txt の既定",
        "手順書も変えない",
        "確定キーを足さず",
        "従来の確定方式に切り替えない",
        // latency and proxies (E4)
        "`lag_keys_mean`・`lag_keys_median`・`lag_keys_p95`",
        "`forced_flush_share`",
        "`erased_rate`",
        "`partly_erased_rate`",
        "判断には使わない",
        // required amount (E1)
        "2000〜2500 件",
        "1500 件以上",
        "2500〜5000 文",
        "12000〜20000 文節",
        // approximations and biases
        "正解の文節境界で数える近似",
        "最終文字列を正解にする偏り",
        "件数を増やしてもこの偏りは消えない",
        "`stable:K` は sekkai の `stable_k` の近似",
        "文の独立を仮定した近似",
        "設計効果",
        "McNemar",
        "3/n",
        // left context (SC3, E8, N6)
        "MAX_CONTEXT_CHARS",
        "M009 では変えない",
        "長さを振った効果を区間で言えない",
        "版の公開",
        "固定し直し",
        "sekkai の crates は変えていない",
        // what is kept (E6)
        "文ごとの行は残さない",
    ] {
        assert!(doc.contains(phrase), "記述がない: {phrase}");
    }
    assert!(!doc.contains("0 件だから良い"), "0 件を良いと言い切っている（N4）");
}
