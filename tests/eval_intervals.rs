//! sekkai M009 E2 (held-out), E3: `tacitype eval` writes the Wilson 95% intervals of
//! the misdecision rate (`early_wrong / early_flushed`) and the early commit rate
//! (`early_flushed / gold_bunsetsu`) in `metrics.csv` (`misdecision_rate_lo95`,
//! `misdecision_rate_hi95`, `early_commit_rate_lo95`, `early_commit_rate_hi95`; empty
//! when the denominator is 0) and in `run.json`'s `metrics` (`[lo, hi]` or null), and
//! takes `--threshold-nats` and `--hold` over the configuration file (out of range:
//! exit code 2, nothing written).
//!
//! E2 (the user's ruling): 「誤確定率と早期確定率の 95% の Wilson 区間を、eval の `run.json`
//! と `metrics.csv` に出す（今は誤確定率だけ、標準出力だけ）。テストで固定する。」
//!
//! Everything but the last test runs without assets. The last one needs them: run
//! `scripts/fetch-assets.sh`, then
//! `cargo test --release --test eval_intervals -- --include-ignored --test-threads=1`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use tacitype::assets::Model;
use tacitype::bench::CpuInfo;
use tacitype::corpus::{GoldBunsetsu, PrepSummary, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::eval::metrics::{self, METRICS_HEADER, METRICS_HEADER_KEYSTROKE, Metrics, metrics_csv_row, wilson_95};
use tacitype::eval::{self, EvalJudge, EvalRun};
use tacitype::sim::{Candidates, Comma, Conditions, Decision, Learn, RightReading, Rule, SimConfig, Step, install_romaji};

const INTERVAL_COLUMNS: [&str; 4] =
    ["misdecision_rate_lo95", "misdecision_rate_hi95", "early_commit_rate_lo95", "early_commit_rate_hi95"];

const METRICS_KEYS: [&str; 12] = [
    "gold_bunsetsu",
    "early_flushed",
    "early_wrong",
    "forced_flushed",
    "early_commit_rate",
    "misdecision_rate",
    "misdecision_rate_wilson95",
    "early_commit_rate_wilson95",
    "lag_keys_mean",
    "lag_keys_median",
    "lag_keys_p95",
    "forced_flush_share",
];

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn cfg(step: Step, hold: u8) -> SimConfig {
    SimConfig {
        model: Model::Xsmall,
        step,
        rule: Rule::M002,
        right_reading: RightReading::Preedit,
        decision: Decision { threshold_nats: 3.0, strong_nats: 1.39, hold, right_context: 3, comma: Comma::Plain },
        conditions: Conditions { homophones: true, reselected: true, disagreement: true, unknown_word: true },
        candidates: Candidates { nbest: 10, segment_k: 5 },
        learn: Learn { instant_min_count: 2 },
        counting: tacitype::sim::Counting::Gold,
        punct: tacitype::sim::Punct::Count,
        provenance: BTreeMap::new(),
    }
}

/// Metrics with the given counts (only the counts matter for the intervals).
fn counts(gold_bunsetsu: u64, early_flushed: u64, early_wrong: u64) -> Metrics {
    let r = |a: u64, b: u64| if b == 0 { f64::NAN } else { a as f64 / b as f64 };
    Metrics {
        gold_bunsetsu,
        early_flushed,
        early_wrong,
        forced_flushed: gold_bunsetsu - early_flushed,
        correct_total: gold_bunsetsu - early_wrong,
        early_commit_rate: r(early_flushed, gold_bunsetsu),
        misdecision_rate: r(early_wrong, early_flushed),
        misdecision_rate_all: r(early_wrong, gold_bunsetsu),
        rule_of_three_upper: r(3, early_flushed),
        final_accuracy: r(gold_bunsetsu - early_wrong, gold_bunsetsu),
        mean_preedit_chars: f64::NAN,
        reeval_p95_ms: None,
        excluded_sentences: 0,
        keystroke: None,
    }
}

fn pct2(v: f64) -> String {
    format!("{:.2}", v * 100.0)
}

fn col<'a>(header: &str, row: &'a str, name: &str) -> &'a str {
    let i = header.split(',').position(|h| h == name).unwrap_or_else(|| panic!("no column {name}"));
    row.split(',').nth(i).unwrap()
}

// ---------------------------------------------------------------- (a) known counts

#[test]
fn known_counts_give_the_documented_intervals() {
    // docs/public-corpus.md: the first 500 Tatoeba sentences, early_flushed 243,
    // early_wrong 4 → 0.64 % – 4.16 %; all sentences, 4247 gold, 243 early → 5.06 % – 6.46 %.
    let (lo, hi) = wilson_95(4, 243).unwrap();
    assert_eq!((pct2(lo), pct2(hi)), ("0.64".to_string(), "4.16".to_string()));
    let (lo, hi) = wilson_95(243, 4247).unwrap();
    assert_eq!((pct2(lo), pct2(hi)), ("5.06".to_string(), "6.46".to_string()));

    let m = counts(4247, 243, 4);
    let (mis, early) = metrics::intervals(&m);
    assert_eq!(mis, wilson_95(4, 243));
    assert_eq!(early, wilson_95(243, 4247));
}

// ---------------------------------------------------------------- (b) metrics.csv

#[test]
fn both_headers_end_with_the_four_interval_columns() {
    for header in [METRICS_HEADER, METRICS_HEADER_KEYSTROKE] {
        let h: Vec<&str> = header.split(',').collect();
        assert_eq!(&h[h.len() - 4..], INTERVAL_COLUMNS, "{header}");
    }
}

#[test]
fn csv_interval_columns_are_the_unrounded_wilson_values() {
    let m = counts(4247, 243, 4);
    let (mlo, mhi) = wilson_95(4, 243).unwrap();
    let (elo, ehi) = wilson_95(243, 4247).unwrap();
    for (step, header) in [(Step::Bunsetsu, METRICS_HEADER), (Step::Keystroke, METRICS_HEADER_KEYSTROKE)] {
        let row = metrics_csv_row("main", &cfg(step, 3), &m);
        assert_eq!(row.split(',').count(), header.split(',').count());
        assert_eq!(col(header, &row, "misdecision_rate_lo95"), format!("{mlo}"));
        assert_eq!(col(header, &row, "misdecision_rate_hi95"), format!("{mhi}"));
        assert_eq!(col(header, &row, "early_commit_rate_lo95"), format!("{elo}"));
        assert_eq!(col(header, &row, "early_commit_rate_hi95"), format!("{ehi}"));
        // Parsed back, the same values as wilson_95.
        assert_eq!(col(header, &row, "misdecision_rate_lo95").parse::<f64>().unwrap(), mlo);
        assert_eq!(col(header, &row, "early_commit_rate_hi95").parse::<f64>().unwrap(), ehi);
    }
}

#[test]
fn csv_interval_columns_are_empty_when_the_denominator_is_0() {
    // No early flush: the misdecision interval is empty, the early commit one is not.
    let m = counts(10, 0, 0);
    let (elo, ehi) = wilson_95(0, 10).unwrap();
    for (step, header) in [(Step::Bunsetsu, METRICS_HEADER), (Step::Keystroke, METRICS_HEADER_KEYSTROKE)] {
        let row = metrics_csv_row("main", &cfg(step, 3), &m);
        assert_eq!(col(header, &row, "misdecision_rate_lo95"), "", "{row}");
        assert_eq!(col(header, &row, "misdecision_rate_hi95"), "", "{row}");
        assert_eq!(col(header, &row, "early_commit_rate_lo95"), format!("{elo}"));
        assert_eq!(col(header, &row, "early_commit_rate_hi95"), format!("{ehi}"));
    }
    // No gold bunsetsu: all four are empty.
    let m = counts(0, 0, 0);
    for (step, header) in [(Step::Bunsetsu, METRICS_HEADER), (Step::Keystroke, METRICS_HEADER_KEYSTROKE)] {
        let row = metrics_csv_row("main", &cfg(step, 3), &m);
        for c in INTERVAL_COLUMNS {
            assert_eq!(col(header, &row, c), "", "{c} in {row}");
        }
        assert!(!row.contains("NaN"), "{row}");
    }
}

#[test]
fn metrics_json_has_the_twelve_keys_and_nulls() {
    let v = metrics::metrics_json(&counts(4247, 243, 4));
    let keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    let mut expected = METRICS_KEYS.to_vec();
    expected.sort_unstable();
    let mut got = keys.clone();
    got.sort_unstable();
    assert_eq!(got, expected);
    let (mlo, mhi) = wilson_95(4, 243).unwrap();
    let (elo, ehi) = wilson_95(243, 4247).unwrap();
    assert_eq!(v["misdecision_rate_wilson95"], serde_json::json!([mlo, mhi]));
    assert_eq!(v["early_commit_rate_wilson95"], serde_json::json!([elo, ehi]));
    assert_eq!(v["early_wrong"], 4);
    // No keystroke columns: the lag statistics are null.
    for k in ["lag_keys_mean", "lag_keys_median", "lag_keys_p95", "forced_flush_share"] {
        assert!(v[k].is_null(), "{k}: {v}");
    }

    let v = metrics::metrics_json(&counts(0, 0, 0));
    for k in ["early_commit_rate", "misdecision_rate", "misdecision_rate_wilson95", "early_commit_rate_wilson95"] {
        assert!(v[k].is_null(), "{k}: {v}");
    }
    assert_eq!(v["gold_bunsetsu"], 0);
    let v = metrics::metrics_json(&counts(10, 0, 0));
    assert!(v["misdecision_rate_wilson95"].is_null());
    assert_eq!(v["early_commit_rate_wilson95"], serde_json::json!([wilson_95(0, 10).unwrap().0, wilson_95(0, 10).unwrap().1]));
}

// ---------------------------------------------------------------- (c) run.json through run_eval

/// One segment per character, always decided (the judge of tests/eval_atomic.rs).
#[derive(Default)]
struct Mock {
    memo: bool,
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        let segments = req
            .reading
            .char_indices()
            .map(|(i, ch)| {
                let end = i + ch.len_utf8();
                let surface =
                    req.fixed.iter().find(|f| f.end == end).and_then(|f| f.surface.clone()).unwrap_or_else(|| ch.to_string());
                SegmentView {
                    start: i,
                    end,
                    reading: ch.to_string(),
                    surface,
                    margin: 10.0,
                    agree: true,
                    homophone_gap: f64::INFINITY,
                    unknown: false,
                    candidates: Vec::new(),
                    unconstrained_differs: req.detect.then_some(false),
                }
            })
            .collect();
        Ok(Response {
            segments,
            draft: Vec::new(),
            fallback_used: false,
            surviving_candidates: 1,
            memo: self.memo,
            elapsed: Duration::from_millis(1),
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(vec![SpanCandidate { start: 0, end: reading.len(), surface: reading.to_string() }])
    }
}

impl EvalJudge for Mock {
    fn set_scoring_memo(&mut self, on: bool) {
        self.memo = on;
    }
}

const KANA: [(&str, &str); 5] = [("か", "ka"), ("き", "ki"), ("く", "ku"), ("け", "ke"), ("こ", "ko")];

/// `n` one-paragraph-each sentences of `len` kana bunsetsu and a period.
fn corpus(n: usize, len: usize) -> Vec<Sentence> {
    (0..n)
        .map(|i| {
            let mut b: Vec<(&str, &str)> = (0..len).map(|j| KANA[(i + j) % 5]).collect();
            b.push(("。", "."));
            Sentence {
                file: "mock.txt".to_string(),
                index: i as u64,
                paragraph: i as u64,
                context_break: false,
                text: b.iter().map(|x| x.0).collect(),
                bunsetsu: b
                    .iter()
                    .map(|(r, k)| GoldBunsetsu { surface: r.to_string(), reading: r.to_string(), keys: k.to_string() })
                    .collect(),
            }
        })
        .collect()
}

fn run_eval_into(sentences: &[Sentence], c: &SimConfig, out: &Path) -> (eval::EvalReport, serde_json::Value) {
    install_romaji(&manifest().join("config/romaji.tsv")).expect("install config/romaji.tsv");
    let summary = PrepSummary {
        files: vec!["mock.txt".to_string()],
        sentences: 0,
        excluded_total: 0,
        excluded_by_reason: BTreeMap::new(),
    };
    let cpu = CpuInfo::detect();
    let report = eval::run_eval(
        &mut Mock::default(),
        &EvalRun { sentences, summary: &summary, cfg: c, cpu: &cpu, sweep_limit: 500, out, started: Instant::now() },
    )
    .unwrap();
    let run = serde_json::from_slice(&std::fs::read(out.join("run.json")).unwrap()).unwrap();
    (report, run)
}

/// `v` (read back from a file) is `[lo, hi]` of `i`, or null for `None`. serde_json's
/// parser may be one ulp off the written shortest form, so the values are compared to
/// 1e-15 (relative above 1).
fn assert_interval(v: &serde_json::Value, i: Option<(f64, f64)>) {
    match i {
        None => assert!(v.is_null(), "{v}"),
        Some((lo, hi)) => {
            let a = v.as_array().unwrap_or_else(|| panic!("not an array: {v}"));
            assert_eq!(a.len(), 2, "{v}");
            assert_close(&a[0], lo);
            assert_close(&a[1], hi);
        }
    }
}

fn assert_close(v: &serde_json::Value, x: f64) {
    let y = v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"));
    assert!((y - x).abs() <= 1e-15 * x.abs().max(1.0), "{y} != {x}");
}

#[test]
fn run_json_metrics_carry_the_intervals_of_the_main_run() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("eval");
    let c = cfg(Step::Keystroke, 1);
    let (report, run) = run_eval_into(&corpus(6, 4), &c, &out);
    let m = &report.metrics;
    assert!(m.early_flushed > 0 && m.gold_bunsetsu > m.early_flushed, "{m:?}");

    // The existing keys stay.
    for k in ["config", "model", "cpu", "sentences", "steps", "elapsed_s", "main_elapsed_s", "sweep"] {
        assert!(run.get(k).is_some(), "{k} in {run}");
    }
    let mm = &run["metrics"];
    let mut keys: Vec<&str> = mm.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    let mut expected = METRICS_KEYS.to_vec();
    expected.sort_unstable();
    assert_eq!(keys, expected);

    assert_eq!(mm["gold_bunsetsu"], m.gold_bunsetsu);
    assert_eq!(mm["early_flushed"], m.early_flushed);
    assert_eq!(mm["early_wrong"], m.early_wrong);
    assert_eq!(mm["forced_flushed"], m.forced_flushed);
    assert_close(&mm["early_commit_rate"], m.early_commit_rate);
    assert_close(&mm["misdecision_rate"], m.misdecision_rate);
    assert_interval(&mm["misdecision_rate_wilson95"], wilson_95(m.early_wrong, m.early_flushed));
    assert_interval(&mm["early_commit_rate_wilson95"], wilson_95(m.early_flushed, m.gold_bunsetsu));
    let k = m.keystroke.as_ref().expect("keystroke run");
    assert_close(&mm["lag_keys_mean"], k.lag_keys_mean);
    assert_eq!(mm["lag_keys_median"].as_u64(), k.lag_keys_median);
    assert_eq!(mm["lag_keys_p95"].as_u64(), k.lag_keys_p95);
    assert_close(&mm["forced_flush_share"], k.forced_flush_share);

    // metrics.csv carries the same intervals.
    let csv = std::fs::read_to_string(out.join("metrics.csv")).unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines[0], METRICS_HEADER_KEYSTROKE);
    let (mlo, mhi) = wilson_95(m.early_wrong, m.early_flushed).unwrap();
    let (elo, ehi) = wilson_95(m.early_flushed, m.gold_bunsetsu).unwrap();
    assert_eq!(col(lines[0], lines[1], "misdecision_rate_lo95"), format!("{mlo}"));
    assert_eq!(col(lines[0], lines[1], "misdecision_rate_hi95"), format!("{mhi}"));
    assert_eq!(col(lines[0], lines[1], "early_commit_rate_lo95"), format!("{elo}"));
    assert_eq!(col(lines[0], lines[1], "early_commit_rate_hi95"), format!("{ehi}"));
}

#[test]
fn run_json_metrics_are_null_when_nothing_flushed_early() {
    // One-bunsetsu sentences: every gold bunsetsu flushes by force at the period.
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("eval");
    let (report, run) = run_eval_into(&corpus(3, 1), &cfg(Step::Keystroke, 3), &out);
    let m = &report.metrics;
    assert_eq!(m.early_flushed, 0, "{m:?}");
    assert!(m.gold_bunsetsu > 0);
    let mm = &run["metrics"];
    assert!(mm["misdecision_rate"].is_null(), "{mm}");
    assert!(mm["misdecision_rate_wilson95"].is_null(), "{mm}");
    assert_interval(&mm["early_commit_rate_wilson95"], wilson_95(0, m.gold_bunsetsu));
    let csv = std::fs::read_to_string(out.join("metrics.csv")).unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(col(lines[0], lines[1], "misdecision_rate_lo95"), "");
    assert_eq!(col(lines[0], lines[1], "misdecision_rate_hi95"), "");
}

// ---------------------------------------------------------------- (d) CLI refusals

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(manifest())
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .args(args)
        .output()
        .expect("run tacitype")
}

#[test]
fn out_of_range_threshold_or_hold_exits_2_and_writes_nothing() {
    let config = manifest().join("config/default.toml");
    for bad in [
        &["--hold", "5"][..],
        &["--hold", "0"][..],
        &["--hold", "-1"][..],
        &["--threshold-nats", "-1"][..],
        &["--threshold-nats", "nan"][..],
        &["--threshold-nats", "inf"][..],
        &["--threshold-nats=-0.5"][..],
    ] {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        let corpus = dir.path().join("corpus.jsonl");
        let mut args =
            vec!["eval", "--corpus", corpus.to_str().unwrap(), "--config", config.to_str().unwrap(), "--out", out.to_str().unwrap()];
        args.extend_from_slice(bad);
        let o = run(&args);
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(2), "eval {bad:?}: {err}");
        assert!(!out.exists(), "eval {bad:?}: nothing may be written");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "eval {bad:?}");
    }
    // In range, the settings pass and eval stops later (no prep summary), not with 2.
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let out = dir.path().join("out");
    let o = run(&[
        "eval", "--corpus", corpus.to_str().unwrap(), "--config", config.to_str().unwrap(), "--out", out.to_str().unwrap(),
        "--hold", "4", "--threshold-nats", "4.0",
    ]);
    assert_ne!(o.status.code(), Some(2), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(!o.status.success());
}

#[test]
fn help_lists_the_new_options() {
    let o = run(&["eval", "--help"]);
    let help = String::from_utf8_lossy(&o.stdout);
    assert!(help.contains("--threshold-nats <F64>"), "{help}");
    assert!(help.contains("--hold <N>"), "{help}");
}

// ---------------------------------------------------------------- walking skeleton (assets)

fn ok(args: &[&str]) {
    let out = run(args);
    assert!(
        out.status.success(),
        "tacitype {args:?} failed: {}\nstdout:\n{}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
#[ignore = "needs assets"]
fn eval_on_samples_takes_the_overrides_and_writes_the_intervals() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let romaji = manifest().join("config/romaji.tsv");
    ok(&["prep", "samples", "--out", corpus.to_str().unwrap(), "--romaji", romaji.to_str().unwrap()]);
    let config = manifest().join("config/default.toml");
    let out = dir.path().join("eval");
    ok(&[
        "eval", "--corpus", corpus.to_str().unwrap(), "--config", config.to_str().unwrap(), "--out", out.to_str().unwrap(),
        "--counting", "eng", "--punct", "attach", "--hold", "4", "--threshold-nats", "4.0", "--sweep-limit", "1",
    ]);
    let run: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("run.json")).unwrap()).unwrap();
    assert_eq!(run["config"]["decision"]["hold"], 4);
    assert_eq!(run["config"]["decision"]["threshold_nats"].as_f64(), Some(4.0));
    assert_eq!(run["config"]["counting"], "eng");
    assert_eq!(run["config"]["punct"], "attach");
    let mm = &run["metrics"];
    let n = |k: &str| mm[k].as_u64().unwrap_or_else(|| panic!("{k}: {mm}"));
    let (gold, early, wrong) = (n("gold_bunsetsu"), n("early_flushed"), n("early_wrong"));
    assert!(gold > 0);
    assert_interval(&mm["misdecision_rate_wilson95"], wilson_95(wrong, early));
    assert_interval(&mm["early_commit_rate_wilson95"], wilson_95(early, gold));
    let csv = std::fs::read_to_string(out.join("metrics.csv")).unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(col(lines[0], lines[1], "hold"), "4");
    assert_eq!(col(lines[0], lines[1], "threshold_nats"), "4");
    let (elo, ehi) = wilson_95(early, gold).unwrap();
    assert_eq!(col(lines[0], lines[1], "early_commit_rate_lo95"), format!("{elo}"));
    assert_eq!(col(lines[0], lines[1], "early_commit_rate_hi95"), format!("{ehi}"));
}
