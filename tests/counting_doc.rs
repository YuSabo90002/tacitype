//! Checks the section `## 数え方の比較（M005）` of `docs/public-corpus.md` (sekkai M005 SC3,
//! SC5, SC7, E4, E5, N1, N3).
//!
//! The section holds one table with the columns
//! `| 句読点の扱い | 数え方 | hold | 早期確定 | 誤確定 | 誤確定率 | Wilson 下限 | Wilson 上限 | 文末の正解率 |`
//! (rates in percent). Rows are identified by (句読点の扱い, 数え方, hold): the M003 reference
//! row (`count`, `gold`, 3), and the Tatoeba full-corpus rows `attach` × `gold` / `eng` /
//! `stable:3` at hold 3, plus `attach` × `eng` at hold 4 only when E5 (1) and (2) decide
//! nothing. This test recomputes the rates and Wilson 95 % intervals from the counts with
//! `tacitype::eval::metrics::wilson_95` (at the number of decimals written), applies the E5
//! order on the unrounded intervals (E4: closed intervals overlap when they share a point),
//! and checks that the result agrees with the single `- sekkai の既定: …` line (the T007
//! interface). It also checks the three input sha256 lines and the SC5 statements (74.4 %,
//! 20.9 %, their denominator 86 and the `count` treatment). No assets, no network.

use std::path::PathBuf;

use tacitype::eval::metrics::wilson_95;

const HEADING: &str = "## 数え方の比較（M005）";
const HEADER: [&str; 9] = ["句読点の扱い", "数え方", "hold", "早期確定", "誤確定", "誤確定率", "Wilson 下限", "Wilson 上限", "文末の正解率"];
const DEFAULT_PREFIX: &str = "- sekkai の既定: ";

fn doc() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/public-corpus.md");
    std::fs::read_to_string(path).expect("read docs/public-corpus.md")
}

/// The lines of the section, up to the next `## ` heading.
fn section(doc: &str) -> Vec<String> {
    let mut lines = doc.lines().skip_while(|l| l.trim() != HEADING);
    assert!(lines.next().is_some(), "見出し「{HEADING}」がない");
    lines.take_while(|l| !l.starts_with("## ")).map(str::to_string).collect()
}

#[derive(Debug, Clone)]
struct Row {
    punct: String,
    counting: String,
    hold: u64,
    early: u64,
    wrong: u64,
    mis: String,
    lo: String,
    hi: String,
    final_acc: String,
}

impl Row {
    fn interval(&self) -> (f64, f64) {
        wilson_95(self.wrong, self.early).expect("早期確定 0 件では区間がない")
    }
}

fn rows(sec: &[String]) -> Vec<Row> {
    let start = sec.iter().position(|l| l.trim().starts_with('|')).expect("節に表がない");
    let cells = |l: &str| -> Vec<String> { l.trim().trim_matches('|').split('|').map(|c| c.trim().trim_matches('`').to_string()).collect() };
    assert_eq!(cells(&sec[start]), HEADER, "表の見出しの行");
    let mut out = Vec::new();
    for line in sec.iter().skip(start + 1) {
        if !line.trim().starts_with('|') {
            break;
        }
        let c = cells(line);
        assert_eq!(c.len(), HEADER.len(), "表の行は {} 列: {line}", HEADER.len());
        if c[0].starts_with("---") || c[0].starts_with(":--") {
            continue;
        }
        let int = |i: usize| -> u64 { c[i].parse().unwrap_or_else(|_| panic!("{} は整数でない: {}", HEADER[i], c[i])) };
        out.push(Row {
            punct: c[0].clone(),
            counting: c[1].clone(),
            hold: int(2),
            early: int(3),
            wrong: int(4),
            mis: c[5].clone(),
            lo: c[6].clone(),
            hi: c[7].clone(),
            final_acc: c[8].clone(),
        });
    }
    assert!(!out.is_empty(), "表が空");
    out
}

fn find<'a>(rows: &'a [Row], punct: &str, counting: &str, hold: u64) -> Option<&'a Row> {
    let hits: Vec<&Row> = rows.iter().filter(|r| r.punct == punct && r.counting == counting && r.hold == hold).collect();
    assert!(hits.len() <= 1, "行の重複: {punct} {counting} hold {hold}");
    hits.first().copied()
}

/// Formats `v` with as many decimals as `written` has.
fn same_digits(written: &str, v: f64) -> String {
    let decimals = written.split_once('.').map(|(_, d)| d.len()).unwrap_or(0);
    format!("{v:.decimals$}")
}

/// E4: two closed intervals overlap when they share at least one point.
fn overlaps(a: (f64, f64), b: (f64, f64)) -> bool {
    a.0 <= b.1 && b.0 <= a.1
}

/// The E5 step that decides, with the (K, H) it implies; `None` when no step decides.
/// The hold-4 row is consulted only when (1) and (2) decide nothing.
fn e5(rows: &[Row]) -> Option<(u8, u64, u64)> {
    let base = find(rows, "attach", "gold", 3).expect("attach の gold（hold 3）の行がない").interval();
    let eng = find(rows, "attach", "eng", 3).expect("attach の eng（hold 3）の行がない");
    if overlaps(eng.interval(), base) {
        return Some((1, 1, 3));
    }
    let stable = find(rows, "attach", "stable:3", 3).expect("attach の stable:3（hold 3）の行がない");
    if overlaps(stable.interval(), base) {
        return Some((2, 3, 3));
    }
    let hold4 = find(rows, "attach", "eng", 4).expect("(1)・(2) で決まらないのに hold 4 の eng の行がない");
    if overlaps(hold4.interval(), base) { Some((3, 1, 4)) } else { None }
}

#[test]
fn table_has_the_reference_and_the_measured_rows() {
    let rows = rows(&section(&doc()));
    let reference = find(&rows, "count", "gold", 3).expect("参考の M003 の行（count・gold・hold 3）がない");
    assert_eq!((reference.early, reference.wrong), (3483, 194), "参考の行は M003 の早期確定 3483・誤確定 194");
    assert_eq!((reference.mis.as_str(), reference.lo.as_str(), reference.hi.as_str()), ("5.57", "4.86", "6.38"));
    for counting in ["gold", "eng", "stable:3"] {
        assert!(find(&rows, "attach", counting, 3).is_some(), "attach の {counting}（hold 3）の行がない");
    }
    for r in &rows {
        let known = (r.punct == "count" && r.counting == "gold" && r.hold == 3)
            || (r.punct == "attach" && r.hold == 3 && ["gold", "eng", "stable:3"].contains(&r.counting.as_str()))
            || (r.punct == "attach" && r.counting == "eng" && r.hold == 4);
        assert!(known, "想定しない行: {r:?}");
    }
}

#[test]
fn rates_and_wilson_intervals_recompute() {
    for r in rows(&section(&doc())) {
        assert!(r.wrong <= r.early, "誤確定 <= 早期確定: {r:?}");
        assert_eq!(r.mis, same_digits(&r.mis, 100.0 * r.wrong as f64 / r.early as f64), "誤確定率 = 誤確定 ÷ 早期確定: {r:?}");
        let (lo, hi) = r.interval();
        assert_eq!(r.lo, same_digits(&r.lo, 100.0 * lo), "Wilson の下限: {r:?}");
        assert_eq!(r.hi, same_digits(&r.hi, 100.0 * hi), "Wilson の上限: {r:?}");
        let acc: f64 = r.final_acc.parse().unwrap_or_else(|_| panic!("文末の正解率は数でない: {}", r.final_acc));
        assert!((0.0..=100.0).contains(&acc), "文末の正解率は百分率: {acc}");
    }
}

#[test]
fn the_sekkai_default_follows_the_e5_order() {
    let sec = section(&doc());
    let rows = rows(&sec);
    let defaults: Vec<&String> = sec.iter().filter(|l| l.starts_with(DEFAULT_PREFIX)).collect();
    assert_eq!(defaults.len(), 1, "「{DEFAULT_PREFIX}」の行がちょうど 1 行");
    let line = defaults[0].as_str();
    let has_hold4 = find(&rows, "attach", "eng", 4).is_some();
    match e5(&rows) {
        Some((n, k, h)) => {
            let want = format!("{DEFAULT_PREFIX}`stable_k = {k}`・`hold = {h}`（E5 の ({n})）");
            assert_eq!(line, want, "E5 の順で区間の重なりから導いた既定");
            // hold 4 is measured only when (1) and (2) decide nothing.
            assert_eq!(has_hold4, n == 3, "hold 4 の eng の行は (1)・(2) で決まらなかったときだけ");
        }
        None => {
            // No E5 step decides: only a user ruling (or none) may stand here.
            assert!(has_hold4, "E5 で決まらないなら hold 4 の行が要る");
            let ruled = line.starts_with(&format!("{DEFAULT_PREFIX}`stable_k = ")) && line.contains("（ユーザーの裁定 ");
            assert!(ruled || line == format!("{DEFAULT_PREFIX}なし（NEEDS-USER）"), "E5 で決まらないときの行: {line}");
        }
    }
    let body = sec.join("\n");
    assert!(body.contains("E5"), "E5 の判定の文がない");
    assert!(body.contains("IME の数え方の近似"), "tacitype の stable:K が IME の数え方の近似であることの記述がない");
}

#[test]
fn input_sha256_lines_are_full_hashes() {
    let sec = section(&doc());
    for name in ["bz2", "テキスト", "corpus.jsonl"] {
        let prefix = format!("- 入力の sha256（{name}）: ");
        let line = sec.iter().find(|l| l.starts_with(&prefix)).unwrap_or_else(|| panic!("「{prefix}」の行がない"));
        let hash = line[prefix.len()..].trim().trim_matches('`');
        assert!(hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()), "sha256 は 64 桁: {hash}");
    }
}

#[test]
fn optimism_paragraph_states_denominator_and_treatment() {
    let doc = doc();
    let pos = {
        let mut lines = doc.lines().skip_while(|l| l.trim() != "## この数字の位置づけ");
        assert!(lines.next().is_some(), "「## この数字の位置づけ」がない");
        lines.take_while(|l| !l.starts_with("## ")).collect::<Vec<_>>().join("\n")
    };
    for phrase in ["86 回のうち 64 回（74.4%）", "86 回のうち 18 回（20.9%）", "句読点の扱い `count`", "85 回のうち 0 回", "evidence-pitfalls.md"] {
        assert!(pos.contains(phrase), "楽観分の段落に記述がない: {phrase}");
    }
    assert!(!doc.contains("7.3%"), "古い楽観分 7.3% の文が残っている");
}
