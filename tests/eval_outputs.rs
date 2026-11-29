//! The additional comparisons and graphs of `tacitype eval` (SC6, E13, N3).
//!
//! The first tests use a mock judge through `sim::run` (no assets). The last one runs
//! `tacitype prep samples` → `tacitype eval` with the real xsmall model; it needs the
//! assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test eval_outputs -- --include-ignored --test-threads=1`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use tacitype::assets::Model;
use tacitype::corpus::{GoldBunsetsu, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::eval::compare::{self, PointSummary};
use tacitype::eval::metrics::METRICS_HEADER_KEYSTROKE as METRICS_HEADER;
use tacitype::eval::plot;
use tacitype::sim::{Rule, RightReading, Step, Candidates, Comma, Conditions, Decision, GoldRecord, Learn, SimConfig, SimLog};

// ---------------------------------------------------------------- mock judge

/// One segment per character, surface = reading, a fixed margin; the draft splits the
/// reading into two-character pieces.
struct Mock {
    margin: f64,
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        let segments = req
            .reading
            .char_indices()
            .map(|(s, c)| {
                let e = s + c.len_utf8();
                let surface = req
                    .fixed
                    .iter()
                    .find(|f| f.end == e)
                    .and_then(|f| f.surface.clone())
                    .unwrap_or_else(|| c.to_string());
                SegmentView {
                    start: s,
                    end: e,
                    reading: c.to_string(),
                    surface,
                    margin: self.margin,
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
            memo: true,
            elapsed: Duration::from_millis(1),
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        let chars: Vec<(usize, char)> = reading.char_indices().collect();
        Ok(chars
            .chunks(2)
            .map(|ch| {
                let start = ch[0].0;
                let end = ch.last().map(|(i, c)| i + c.len_utf8()).unwrap();
                SpanCandidate { start, end, surface: reading[start..end].to_string() }
            })
            .collect())
    }
}

fn cfg() -> SimConfig {
    SimConfig {
        model: Model::Xsmall,
        step: Step::Bunsetsu,
        rule: Rule::M002,
        right_reading: RightReading::Preedit,
        decision: Decision { threshold_nats: 3.0, strong_nats: 1.39, hold: 3, right_context: 3, comma: Comma::Plain },
        conditions: Conditions { homophones: true, reselected: true, disagreement: true, unknown_word: true },
        candidates: Candidates { nbest: 10, segment_k: 5 },
        learn: Learn { instant_min_count: 2 },
        counting: tacitype::sim::Counting::Gold,
        punct: tacitype::sim::Punct::Count,
        provenance: BTreeMap::new(),
    }
}

fn sentence(index: u64, bunsetsu: &[(&str, &str)]) -> Sentence {
    Sentence {
        file: "mock.txt".to_string(),
        index,
        paragraph: 0,
        context_break: false,
        text: bunsetsu.iter().map(|b| b.1).collect(),
        bunsetsu: bunsetsu
            .iter()
            .map(|(r, s)| GoldBunsetsu { surface: s.to_string(), reading: r.to_string(), keys: String::new() })
            .collect(),
    }
}

fn gold(reading: &str, surface: &str, forced: bool, correct: bool) -> GoldRecord {
    GoldRecord {
        file: "mock.txt".to_string(),
        sentence: 0,
        index: 0,
        paragraph: 0,
        reading: reading.to_string(),
        surface: surface.to_string(),
        output: surface.to_string(),
        correct,
        forced,
        flushed_step: 0,
        boundary_ok: false,
        candidate_hit: false,
        extended: false,
        detected_in_grace: false,
        complete_step: None,
        chars_flushed_step: None,
    }
}

fn rows(csv: &str) -> Vec<Vec<String>> {
    csv.lines().map(|l| l.split(',').map(str::to_string).collect()).collect()
}

fn column(csv: &str, name: &str) -> Vec<String> {
    let r = rows(csv);
    let i = r[0].iter().position(|h| h == name).unwrap_or_else(|| panic!("no column {name} in {csv}"));
    r[1..].iter().map(|row| row[i].clone()).collect()
}

// ---------------------------------------------------------------- mock tests

#[test]
fn points_vary_one_knob_in_a_fixed_order_and_dedupe_identical_runs() {
    let sentences = vec![sentence(0, &[("あい", "あい"), ("うえ", "うえ"), ("おか", "おか"), ("きく", "きく")])];
    let mut mock = Mock { margin: 5.0 };
    let base = cfg();
    let mut seen = Vec::new();
    let c = compare::run_points(&mut mock, &sentences, &base, &mut |k, i, n| seen.push(format!("{k} {i}/{n}")))
        .unwrap();
    assert_eq!(c.hold.iter().map(|p| p.decision.hold).collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!(c.comma.iter().map(|p| p.decision.comma).collect::<Vec<_>>(), vec![Comma::Plain, Comma::Period]);
    assert_eq!(c.right_context.iter().map(|p| p.decision.right_context).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
    let ts: Vec<f64> = c.tradeoff.iter().map(|p| p.decision.threshold_nats).collect();
    assert_eq!(ts, (0..=16).map(|i| i as f64 * 0.5).collect::<Vec<_>>());
    // Every other knob stays at the base value.
    for p in c.hold.iter().chain(&c.comma).chain(&c.right_context).chain(&c.tradeoff) {
        let d = &p.decision;
        let changed = [
            d.hold != base.decision.hold,
            d.comma != base.decision.comma,
            d.right_context != base.decision.right_context,
            d.threshold_nats != base.decision.threshold_nats,
        ];
        assert!(changed.iter().filter(|c| **c).count() <= 1, "{d:?}");
        assert_eq!(d.strong_nats, base.decision.strong_nats);
    }
    assert_eq!(seen.len(), 3 + 2 + 4 + 17);
    assert_eq!(seen[0], "hold 1/3");
    assert_eq!(seen.last().unwrap(), "tradeoff 17/17");

    // hold 3, comma plain, right context 3 and threshold 3.0 are the base point.
    assert_eq!(c.hold[2], c.comma[0]);
    assert_eq!(c.hold[2], c.right_context[3]);
    assert_eq!(c.hold[2], c.tradeoff[6]);
}

#[test]
fn a_point_without_early_flushes_has_empty_misdecision_rates_and_no_graph_point() {
    // margin 5.0: thresholds above 5 decide nothing, so everything flushes by force.
    let sentences = vec![sentence(0, &[("あい", "あい"), ("うえ", "うえ"), ("おか", "おか"), ("きく", "きく")])];
    let mut mock = Mock { margin: 5.0 };
    let c = compare::run_points(&mut mock, &sentences, &cfg(), &mut |_, _, _| {}).unwrap();
    let csv = compare::tradeoff_csv(&c.tradeoff);
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines[0], compare::TRADEOFF_HEADER);
    assert_eq!(lines.len(), 18);
    let early = column(&csv, "early_flushed");
    let mis = column(&csv, "misdecision_rate");
    let mis_all = column(&csv, "misdecision_rate_all");
    let upper = column(&csv, "rule_of_three_upper");
    let mut drawn = 0;
    for (i, p) in c.tradeoff.iter().enumerate() {
        if p.decision.threshold_nats > 5.0 {
            assert_eq!(early[i], "0", "threshold {}", p.decision.threshold_nats);
        }
        if early[i] == "0" {
            assert_eq!((mis[i].as_str(), mis_all[i].as_str(), upper[i].as_str()), ("", "", ""));
        } else {
            drawn += 1;
            assert_eq!(mis[i], "0");
            assert!(upper[i].parse::<f64>().unwrap() > 0.0);
        }
    }
    assert!(drawn > 0 && drawn < 17, "{csv}");
    let svg = plot::tradeoff_svg(&c.tradeoff).unwrap();
    assert!(svg.trim_start().starts_with("<svg"), "{svg}");
    assert_eq!(svg.matches("<circle").count(), drawn, "one filled circle per drawn point");
}

#[test]
fn comparison_csvs_count_over_gold_bunsetsu_unrounded() {
    let mut log = SimLog { segments: Vec::new(), gold: Vec::new(), steps: Vec::new() };
    // Early & wrong & detected, early & wrong & undetected, forced & wrong & detected,
    // and three correct ones (one extended twice with the same word).
    let mut a = gold("あ", "亜", false, false);
    a.detected_in_grace = true;
    a.extended = true;
    a.boundary_ok = true;
    let b = gold("い", "胃", false, false);
    let mut c = gold("う", "宇", true, false);
    c.detected_in_grace = true;
    let mut d = gold("え", "絵", false, true);
    d.candidate_hit = true;
    d.extended = true;
    d.boundary_ok = true;
    let mut e = gold("え", "絵", true, true);
    e.extended = true;
    e.boundary_ok = true;
    let f = gold("お", "尾", true, true);
    log.gold = vec![a, b, c, d, e, f];
    log.steps = [1usize, 2, 3, 7, 3, 9]
        .iter()
        .enumerate()
        .map(|(i, &n)| tacitype::sim::StepRecord {
            step: i as u64,
            sentence: 0,
            preedit_chars: n,
            elapsed_us: 1,
            memo: true,
            key: None,
            kana: None,
            pending: None,
            judged: None,
            preedit_keys: None,
            flushes: None,
        })
        .collect();
    let p = PointSummary::from_log(&cfg().decision, &log);
    assert_eq!((p.detected_in_grace, p.undetected_after_grace), (1, 1), "only early wrong bunsetsu, split in two");
    assert_eq!((p.preedit_median, p.preedit_p95, p.preedit_max), (Some(3), Some(9), Some(9)));

    let hold = compare::hold_csv(std::slice::from_ref(&p));
    assert_eq!(hold.lines().next().unwrap(), compare::HOLD_HEADER);
    assert_eq!(column(&hold, "misdecision_rate"), vec![(2.0_f64 / 3.0).to_string()]);
    assert_eq!(column(&hold, "misdecision_rate_all"), vec![(2.0_f64 / 6.0).to_string()]);
    assert_eq!(column(&hold, "mean_preedit_chars"), vec![(25.0_f64 / 6.0).to_string()]);
    assert_eq!(column(&hold, "detected_in_grace"), vec!["1"]);
    assert_eq!(column(&hold, "undetected_after_grace"), vec!["1"]);

    let comma = compare::comma_csv(std::slice::from_ref(&p));
    assert_eq!(comma.lines().next().unwrap(), compare::COMMA_HEADER);
    assert_eq!(column(&comma, "comma"), vec!["plain"]);
    assert_eq!(column(&comma, "preedit_median"), vec!["3"]);
    assert_eq!(column(&comma, "preedit_max"), vec!["9"]);

    let boundary = compare::boundary_csv((7, 3), &log);
    assert_eq!(
        boundary,
        format!("source,gold_bunsetsu,boundary_ok,boundary_accuracy\ndraft,7,3,{}\nzenz,6,3,0.5\n", 3.0_f64 / 7.0)
    );
    assert_eq!(compare::candidates_csv(&log), format!("gold_bunsetsu,candidate_hit,candidate_hit_rate\n6,1,{}\n", 1.0_f64 / 6.0));
    assert_eq!(compare::extended_csv(&log), "gold_bunsetsu,extended,extended_rate\n6,3,0.5\n");
    assert_eq!(compare::extended_words_csv(&log), "reading,surface,count\nえ,絵,2\nあ,亜,1\n");

    let rc = compare::right_context_csv(std::slice::from_ref(&p));
    assert_eq!(column(&rc, "final_accuracy"), vec!["0.5"]);
    let svg = plot::right_context_svg(std::slice::from_ref(&p)).unwrap();
    assert!(svg.trim_start().starts_with("<svg") && svg.contains("<rect"), "{svg}");
}

#[test]
fn draft_boundaries_count_gold_bunsetsu_whose_both_ends_are_draft_boundaries() {
    // Draft pieces: [あい][うえ][お]. Gold: [あい][う][えお] → only あい matches.
    let sentences = vec![sentence(0, &[("あい", "あい"), ("う", "う"), ("えお", "えお")]), sentence(1, &[])];
    let mut mock = Mock { margin: 5.0 };
    assert_eq!(compare::draft_boundaries(&mut mock, &sentences).unwrap(), (3, 1));
}

// ---------------------------------------------------------------- real model

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tacitype(args: &[&str]) -> (String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(manifest())
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .args(args)
        .output()
        .expect("run tacitype");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "tacitype {args:?} failed: {}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status);
    (stdout, stderr)
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
#[ignore = "needs assets"]
fn eval_writes_every_comparison_csv_and_graph() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let corpus_s = corpus.to_str().unwrap();
    let romaji = manifest().join("config/romaji.tsv");
    let config = manifest().join("config/default.toml");
    tacitype(&["prep", "samples", "--out", corpus_s, "--romaji", romaji.to_str().unwrap()]);
    let outs = [dir.path().join("eval1"), dir.path().join("eval2")];
    let mut stderr = String::new();
    for out in &outs {
        let (_, e) = tacitype(&[
            "eval", "--corpus", corpus_s, "--config", config.to_str().unwrap(), "--model", "xsmall", "--out",
            out.to_str().unwrap(),
        ]);
        stderr = e;
    }
    let out = &outs[0];
    assert!(stderr.contains("tradeoff 7/17"), "progress per setting point on stderr: {stderr}");

    let sentences = tacitype::corpus::read_jsonl(&corpus).unwrap();
    let gold_total: usize = sentences.iter().map(|s| s.bunsetsu.len()).sum();
    let gold_s = gold_total.to_string();

    let expect = |name: &str, header: &str, n: usize| -> String {
        let text = read(&out.join(name));
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], header, "{name} header");
        assert_eq!(lines.len(), n + 1, "{name} rows:\n{text}");
        text
    };
    let hold = expect("hold.csv", compare::HOLD_HEADER, 3);
    assert_eq!(column(&hold, "hold"), vec!["1", "2", "3"]);
    let comma = expect("comma.csv", compare::COMMA_HEADER, 2);
    assert_eq!(column(&comma, "comma"), vec!["plain", "period"]);
    let boundary = expect("boundary.csv", compare::BOUNDARY_HEADER, 2);
    assert_eq!(column(&boundary, "source"), vec!["draft", "zenz"]);
    assert_eq!(column(&boundary, "gold_bunsetsu"), vec![gold_s.clone(), gold_s.clone()]);
    let cands = expect("candidates.csv", compare::CANDIDATES_HEADER, 1);
    assert_eq!(column(&cands, "gold_bunsetsu"), vec![gold_s.clone()]);
    let ext = expect("extended.csv", compare::EXTENDED_HEADER, 1);
    let ext_n: usize = column(&ext, "extended")[0].parse().unwrap();
    let words = read(&out.join("extended-words.csv"));
    assert_eq!(words.lines().next().unwrap(), "reading,surface,count");
    let word_total: usize = rows(&words)[1..].iter().map(|r| r.last().unwrap().parse::<usize>().unwrap()).sum();
    assert_eq!(word_total, ext_n, "the word list covers every extended bunsetsu");
    let tradeoff = expect("tradeoff.csv", compare::TRADEOFF_HEADER, 17);
    assert_eq!(
        column(&tradeoff, "threshold_nats"),
        (0..=16).map(|i| (i as f64 * 0.5).to_string()).collect::<Vec<_>>()
    );
    let rc = expect("right-context.csv", compare::RIGHT_CONTEXT_HEADER, 4);
    assert_eq!(column(&rc, "right_context"), vec!["0", "1", "2", "3"]);
    for v in column(&rc, "final_accuracy") {
        assert!((0.0..=1.0).contains(&v.parse::<f64>().unwrap()), "{v}");
    }

    for svg in ["tradeoff.svg", "right-context.svg"] {
        let text = read(&out.join(svg));
        assert!(text.trim_start().starts_with("<svg"), "{svg}");
        assert!(text.contains("<circle") || text.contains("<polyline") || text.contains("<rect"), "{svg}");
    }

    // The re-evaluation p95 of metrics.csv comes from the memo-free main run.
    let metrics = read(&out.join("metrics.csv"));
    let header: Vec<&str> = METRICS_HEADER.split(',').collect();
    let row: Vec<&str> = metrics.lines().nth(1).unwrap().split(',').collect();
    let p95 = row[header.iter().position(|h| *h == "reeval_p95_ms").unwrap()];
    assert!(p95.parse::<f64>().unwrap() > 0.0, "{metrics}");
    let steps: Vec<tacitype::sim::StepRecord> =
        read(&out.join("steps.jsonl")).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert!(steps.iter().all(|s| !s.memo), "the main run uses no memo");

    // The new files contain no time column, so two runs are identical (E15).
    for f in [
        "hold.csv", "comma.csv", "boundary.csv", "candidates.csv", "extended.csv", "extended-words.csv",
        "tradeoff.csv", "tradeoff.svg", "right-context.csv", "right-context.svg",
    ] {
        assert_eq!(read(&out.join(f)), read(&outs[1].join(f)), "{f} differs between runs");
    }
}
