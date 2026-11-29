//! `eval`'s output order and atomic writes (M002 E11) and the sweep limit (E12),
//! through `eval::run_eval` with a mock judge (no assets).

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use tacitype::assets::Model;
use tacitype::bench::CpuInfo;
use tacitype::corpus::{GoldBunsetsu, PrepSummary, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::eval::metrics::METRICS_HEADER_KEYSTROKE;
use tacitype::eval::{self, EvalJudge, EvalRun};
use tacitype::sim::{Rule, RightReading, Candidates, Comma, Conditions, Decision, Learn, SimConfig, Step, install_romaji};

// ---------------------------------------------------------------- mock judge

/// One segment per character, always decided. With `fail_in_sweep`, every judge call
/// made while the scoring memo is on (the comparison points) fails.
#[derive(Default)]
struct Mock {
    memo: bool,
    fail_in_sweep: bool,
    /// Readings passed to `draft`, in call order.
    drafts: Vec<String>,
    /// Judge calls with the memo on.
    sweep_calls: usize,
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        if self.memo {
            self.sweep_calls += 1;
            if self.fail_in_sweep {
                anyhow::bail!("mock: failure in the sweep");
            }
        }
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
        self.drafts.push(reading.to_string());
        Ok(vec![SpanCandidate { start: 0, end: reading.len(), surface: reading.to_string() }])
    }
}

impl EvalJudge for Mock {
    fn set_scoring_memo(&mut self, on: bool) {
        self.memo = on;
    }
}

// ---------------------------------------------------------------- helpers

fn cfg(hold: u8) -> SimConfig {
    SimConfig {
        model: Model::Xsmall,
        step: Step::Keystroke,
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

const KANA: [(&str, &str); 5] = [("か", "ka"), ("き", "ki"), ("く", "ku"), ("け", "ke"), ("こ", "ko")];

/// `n` one-paragraph-each sentences; sentence `i` starts with a distinct bunsetsu so
/// the draft readings identify it.
fn corpus(n: usize) -> Vec<Sentence> {
    (0..n)
        .map(|i| {
            let b = [KANA[i % 5], KANA[(i / 5) % 5], ("。", ".")];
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

fn summary() -> PrepSummary {
    PrepSummary {
        files: vec!["mock.txt".to_string()],
        sentences: 0,
        excluded_total: 1,
        excluded_by_reason: [("disallowed_char".to_string(), 1)].into_iter().collect(),
    }
}

fn install() {
    install_romaji(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv"))
        .expect("install config/romaji.tsv");
}

fn eval_into(mock: &mut Mock, sentences: &[Sentence], c: &SimConfig, limit: u64, out: &Path) -> anyhow::Result<eval::EvalReport> {
    install();
    let summary = summary();
    let cpu = CpuInfo::detect();
    eval::run_eval(
        mock,
        &EvalRun { sentences, summary: &summary, cfg: c, cpu: &cpu, sweep_limit: limit, out, started: Instant::now() },
    )
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn no_temp_files(out: &Path) {
    for e in std::fs::read_dir(out).unwrap() {
        let name = e.unwrap().file_name().into_string().unwrap();
        assert!(!name.ends_with(".tmp"), "temporary file {name} left in {}", out.display());
    }
}

// ---------------------------------------------------------------- E11

#[test]
fn a_run_that_fails_in_the_sweep_leaves_no_metrics_or_run_json() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("eval");
    let sentences = corpus(6);
    let mut mock = Mock { fail_in_sweep: true, ..Mock::default() };
    let err = eval_into(&mut mock, &sentences, &cfg(1), 500, &out).expect_err("the sweep fails");
    assert!(format!("{err:#}").contains("failure in the sweep"), "{err:#}");
    assert!(mock.sweep_calls > 0, "the failure happened in the sweep");
    assert!(!mock.memo, "the memo is switched off again");
    // The main run's other outputs may exist; the last two do not.
    assert!(out.join("steps.jsonl").is_file());
    assert!(!out.join("metrics.csv").exists());
    assert!(!out.join("run.json").exists());
    no_temp_files(&out);
}

#[test]
fn a_failed_run_keeps_the_previous_files_and_a_rerun_replaces_them() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("eval");
    let sentences = corpus(6);

    // A previous complete run.
    let mut ok = Mock::default();
    eval_into(&mut ok, &sentences, &cfg(1), 500, &out).unwrap();
    let prev_metrics = read(&out.join("metrics.csv"));
    let prev_run = read(&out.join("run.json"));

    // A failed run with another configuration leaves both byte for byte.
    let mut bad = Mock { fail_in_sweep: true, ..Mock::default() };
    assert!(eval_into(&mut bad, &sentences, &cfg(2), 500, &out).is_err());
    assert_eq!(read(&out.join("metrics.csv")), prev_metrics);
    assert_eq!(read(&out.join("run.json")), prev_run);
    no_temp_files(&out);

    // A successful rerun starts over and writes the new contents.
    let mut ok = Mock::default();
    eval_into(&mut ok, &sentences, &cfg(2), 500, &out).unwrap();
    let metrics = String::from_utf8(read(&out.join("metrics.csv"))).unwrap();
    assert_ne!(metrics.as_bytes(), &prev_metrics[..]);
    let lines: Vec<&str> = metrics.lines().collect();
    assert_eq!(lines[0], METRICS_HEADER_KEYSTROKE);
    let hold = METRICS_HEADER_KEYSTROKE.split(',').position(|h| h == "hold").unwrap();
    assert_eq!(lines[1].split(',').nth(hold), Some("2"));
    let run: serde_json::Value = serde_json::from_slice(&read(&out.join("run.json"))).unwrap();
    assert_eq!(run["config"]["decision"]["hold"], 2);
    no_temp_files(&out);
}

#[test]
fn metrics_and_run_json_are_written_after_the_sweep_outputs() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("eval");
    let sentences = corpus(3);
    let mut ok = Mock::default();
    let report = eval_into(&mut ok, &sentences, &cfg(1), 500, &out).unwrap();
    let mtime = |f: &str| std::fs::metadata(out.join(f)).unwrap().modified().unwrap();
    for f in ["steps.jsonl", "gold.jsonl", "log.jsonl", "exclusions.csv", "misdecisions.csv", "hold.csv", "tradeoff.svg", "right-context.svg"] {
        assert!(mtime(f) <= mtime("metrics.csv"), "{f} after metrics.csv");
    }
    assert!(mtime("metrics.csv") <= mtime("run.json"));

    let run: serde_json::Value = serde_json::from_slice(&read(&out.join("run.json"))).unwrap();
    for k in ["config", "model", "cpu", "sentences", "steps", "elapsed_s", "main_elapsed_s", "sweep"] {
        assert!(run.get(k).is_some(), "{k} in {run}");
    }
    assert!(run["elapsed_s"].as_f64().unwrap() >= run["main_elapsed_s"].as_f64().unwrap());
    assert_eq!(run["elapsed_s"].as_f64().unwrap(), report.elapsed_s);
    assert_eq!(run["sweep"]["limit"], 500);
    assert_eq!(run["sweep"]["sentences"], 3);
    assert_eq!(run["config"]["step"], "keystroke");
}

// ---------------------------------------------------------------- E12

#[test]
fn the_sweep_limit_counts_adopted_sentences_from_the_start() {
    let sentences = corpus(7);
    // The helper.
    let first = |limit: u64| eval::sweep_sentences(&sentences, limit).iter().map(|s| s.index).collect::<Vec<_>>();
    assert_eq!(first(1), [0]);
    assert_eq!(first(3), [0, 1, 2]);
    assert_eq!(first(7), (0..7).collect::<Vec<_>>());
    assert_eq!(first(500), (0..7).collect::<Vec<_>>());
    assert_eq!(first(u64::MAX), (0..7).collect::<Vec<_>>());

    // Through eval: the draft-only boundaries and the points use the first 3, the
    // main run every sentence.
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("eval");
    let mut mock = Mock::default();
    let report = eval_into(&mut mock, &sentences, &cfg(1), 3, &out).unwrap();
    assert_eq!(report.sweep_sentences, 3);
    let expected: Vec<String> =
        sentences[..3].iter().map(|s| s.bunsetsu.iter().map(|b| b.reading.as_str()).collect()).collect();
    assert_eq!(mock.drafts, expected);
    let run: serde_json::Value = serde_json::from_slice(&read(&out.join("run.json"))).unwrap();
    assert_eq!(run["sweep"]["limit"], 3);
    assert_eq!(run["sweep"]["sentences"], 3);
    assert_eq!(run["sentences"], 7);
    let gold_lines = String::from_utf8(read(&out.join("gold.jsonl"))).unwrap().lines().count();
    assert_eq!(gold_lines, 7 * 3, "the main run covers every sentence");
    let hold = String::from_utf8(read(&out.join("hold.csv"))).unwrap();
    for line in hold.lines().skip(1) {
        assert_eq!(line.split(',').nth(1), Some("9"), "hold points count the first 3 sentences: {hold}");
    }

    // A limit above the sentence count uses them all.
    let out2 = dir.path().join("eval2");
    let mut mock = Mock::default();
    let report = eval_into(&mut mock, &sentences, &cfg(1), 8, &out2).unwrap();
    assert_eq!(report.sweep_sentences, 7);
    assert_eq!(mock.drafts.len(), 7);
    let run: serde_json::Value = serde_json::from_slice(&read(&out2.join("run.json"))).unwrap();
    assert_eq!((run["sweep"]["limit"].as_u64(), run["sweep"]["sentences"].as_u64()), (Some(8), Some(7)));
}
