//! `metrics::compute` and the eval tables, checked with a mock judge through
//! `sim::run` (no assets). E3, E13, SC11 (E19), and the summary requirement.

use std::collections::BTreeMap;
use std::time::Duration;

use tacitype::assets::Model;
use tacitype::corpus::{GoldBunsetsu, PrepSummary, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::eval::metrics::{self, METRICS_HEADER, metrics_csv_row};
use tacitype::eval::{self, write_tables};
use tacitype::sim::{Rule, RightReading, Step, 
    Candidates, Comma, Conditions, Decision, ForceReason, Learn, LearnedSets, SimConfig, SimLog, StepRecord, run,
};

// ---------------------------------------------------------------- mock judge

/// Splits the reading into lexicon tokens (longest match, else one character) and
/// outputs each token's lexicon surface with a high margin.
struct Mock {
    lex: BTreeMap<String, String>,
}

impl Mock {
    fn new(entries: &[(&str, &str)]) -> Mock {
        Mock { lex: entries.iter().map(|(r, s)| (r.to_string(), s.to_string())).collect() }
    }

    fn tokens(&self, chunk: &str, base: usize, out: &mut Vec<(usize, usize, String)>) {
        let mut pos = 0;
        while pos < chunk.len() {
            let rest = &chunk[pos..];
            let best = self.lex.keys().filter(|k| rest.starts_with(k.as_str())).max_by_key(|k| k.len());
            let (len, surface) = match best {
                Some(k) => (k.len(), self.lex[k].clone()),
                None => {
                    let c = rest.chars().next().unwrap();
                    (c.len_utf8(), c.to_string())
                }
            };
            out.push((base + pos, base + pos + len, surface));
            pos += len;
        }
    }
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        let mut toks = Vec::new();
        let mut start = 0;
        for f in req.fixed {
            self.tokens(&req.reading[start..f.end], start, &mut toks);
            start = f.end;
        }
        self.tokens(&req.reading[start..], start, &mut toks);
        let segments = toks
            .into_iter()
            .map(|(s, e, mut surface)| {
                if let Some(fs) = req.fixed.iter().find(|f| f.end == e).and_then(|f| f.surface.clone()) {
                    surface = fs;
                }
                SegmentView {
                    start: s,
                    end: e,
                    reading: req.reading[s..e].to_string(),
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
            memo: false,
            elapsed: Duration::from_millis(1),
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(vec![SpanCandidate { start: 0, end: reading.len(), surface: reading.to_string() }])
    }
}

// ---------------------------------------------------------------- helpers

fn cfg(hold: u8) -> SimConfig {
    SimConfig {
        model: Model::Xsmall,
        step: Step::Bunsetsu,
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

fn sent(index: u64, paragraph: u64, context_break: bool, bunsetsu: &[(&str, &str)]) -> Sentence {
    Sentence {
        file: "mock.txt".to_string(),
        index,
        paragraph,
        context_break,
        text: bunsetsu.iter().map(|b| b.1).collect(),
        bunsetsu: bunsetsu
            .iter()
            .map(|(r, s)| GoldBunsetsu { surface: s.to_string(), reading: r.to_string(), keys: String::new() })
            .collect(),
    }
}

fn sim(mock: &mut Mock, sentences: &[Sentence], cfg: &SimConfig) -> SimLog {
    run(mock, sentences, cfg, &LearnedSets::default()).expect("sim run")
}

fn col<'a>(row: &'a str, name: &str) -> &'a str {
    let i = METRICS_HEADER.split(',').position(|h| h == name).unwrap_or_else(|| panic!("no column {name}"));
    row.split(',').nth(i).unwrap()
}

fn summary(by_reason: &[(&str, u64)]) -> PrepSummary {
    PrepSummary {
        files: vec!["mock.txt".to_string()],
        sentences: 0,
        excluded_total: by_reason.iter().map(|r| r.1).sum(),
        excluded_by_reason: by_reason.iter().map(|(r, c)| (r.to_string(), *c)).collect(),
    }
}

/// Four bunsetsu; with hold 1 the first three flush early and the last is forced at
/// the paragraph end.
fn four(gold: [&str; 4]) -> Sentence {
    sent(0, 0, false, &[("あ", gold[0]), ("い", gold[1]), ("う", gold[2]), ("え", gold[3])])
}

fn mock4() -> Mock {
    Mock::new(&[("あ", "亜"), ("い", "胃"), ("う", "宇"), ("え", "絵")])
}

// ---------------------------------------------------------------- E3

#[test]
fn surfaces_match_after_nfc_so_nfd_output_equals_nfc_gold() {
    // The mock outputs NFD (か + U+3099); the gold is NFC が.
    let nfd = "\u{304B}\u{3099}";
    let mut mock = Mock::new(&[("が", nfd), ("く", "区")]);
    let log = sim(&mut mock, &[sent(0, 0, false, &[("が", "が"), ("く", "区")])], &cfg(1));
    assert!(log.gold.iter().all(|g| g.correct), "{:#?}", log.gold);
    let m = metrics::compute(&log, 0);
    assert_eq!(m.correct_total, 2);
    assert_eq!(m.final_accuracy, 1.0);
}

#[test]
fn case_and_width_are_not_folded() {
    // Output "a" vs gold "A" (case), output "Ａ" vs gold "A" (full width),
    // output "ｶ" vs gold "カ" (half-width kana).
    let mut mock = Mock::new(&[("あ", "a"), ("い", "Ａ"), ("う", "ｶ"), ("え", "絵")]);
    let log = sim(&mut mock, &[four(["A", "A", "カ", "絵"])], &cfg(1));
    let correct: Vec<bool> = log.gold.iter().map(|g| g.correct).collect();
    assert_eq!(correct, [false, false, false, true]);
    let m = metrics::compute(&log, 0);
    assert_eq!(m.correct_total, 1);
    assert_eq!(m.early_wrong, 3);
}

// ---------------------------------------------------------------- E13

#[test]
fn rates_use_gold_bunsetsu_and_csv_is_unrounded() {
    let mut mock = mock4();
    // 胃 is wrong (gold 意); it flushes early.
    let log = sim(&mut mock, &[four(["亜", "意", "宇", "絵"])], &cfg(1));
    assert_eq!(log.gold.len(), 4);
    let forced: Vec<bool> = log.gold.iter().map(|g| g.forced).collect();
    assert_eq!(forced, [false, false, false, true]);

    let m = metrics::compute(&log, 2);
    assert_eq!(m.gold_bunsetsu, 4);
    assert_eq!(m.early_flushed, 3);
    assert_eq!(m.early_wrong, 1);
    assert_eq!(m.forced_flushed, 1);
    assert_eq!(m.correct_total, 3);
    assert_eq!(m.early_commit_rate, 3.0 / 4.0);
    assert_eq!(m.misdecision_rate, 1.0 / 3.0);
    assert_eq!(m.misdecision_rate_all, 1.0 / 4.0);
    assert_eq!(m.rule_of_three_upper, 1.0);
    assert_eq!(m.final_accuracy, 3.0 / 4.0);
    assert_eq!(m.excluded_sentences, 2);

    let row = metrics_csv_row("main", &cfg(1), &m);
    assert_eq!(row.split(',').count(), METRICS_HEADER.split(',').count());
    assert_eq!(col(&row, "label"), "main");
    assert_eq!(col(&row, "model"), "xsmall");
    assert_eq!(col(&row, "hold"), "1");
    assert_eq!(col(&row, "comma"), "plain");
    assert_eq!(col(&row, "misdecision_rate"), "0.3333333333333333");
    assert_eq!(col(&row, "misdecision_rate_all"), "0.25");
    assert_eq!(col(&row, "early_commit_rate"), "0.75");
    assert_eq!(col(&row, "rule_of_three_upper"), "1");
    assert_eq!(col(&row, "early_flushed"), "3");
    assert_eq!(col(&row, "excluded_sentences"), "2");

    // Rounding is display only.
    let table = metrics::format_table(&m);
    assert!(table.contains("33.33%"), "{table}");
    assert!(!table.contains("0.3333333333333333"), "{table}");
}

#[test]
fn zero_denominators_are_nan_and_blank_in_csv() {
    let log = SimLog { segments: Vec::new(), gold: Vec::new(), steps: Vec::new() };
    let m = metrics::compute(&log, 0);
    for v in [m.early_commit_rate, m.misdecision_rate, m.misdecision_rate_all, m.rule_of_three_upper, m.final_accuracy, m.mean_preedit_chars] {
        assert!(v.is_nan());
    }
    assert_eq!(m.reeval_p95_ms, None);
    let row = metrics_csv_row("main", &cfg(3), &m);
    for c in ["early_commit_rate", "misdecision_rate", "misdecision_rate_all", "rule_of_three_upper", "final_accuracy", "mean_preedit_chars", "reeval_p95_ms"] {
        assert_eq!(col(&row, c), "", "{c} in {row}");
    }
    assert_eq!(col(&row, "gold_bunsetsu"), "0");
}

fn step(step: u64, preedit_chars: usize, elapsed_us: u64, memo: bool) -> StepRecord {
    StepRecord { step, sentence: 0, preedit_chars, elapsed_us, memo, key: None, kana: None, pending: None, judged: None, preedit_keys: None, flushes: None }
}

#[test]
fn p95_is_nearest_rank_and_none_with_memo() {
    // 20 steps, 1..=20 ms: nearest rank ceil(0.95 * 20) = 19 → 19 ms.
    let steps: Vec<StepRecord> = (1..=20).map(|i| step(i, (i % 3) as usize + 1, i * 1000, false)).collect();
    let mean = steps.iter().map(|s| s.preedit_chars as f64).sum::<f64>() / 20.0;
    let mut log = SimLog { segments: Vec::new(), gold: Vec::new(), steps };
    let m = metrics::compute(&log, 0);
    assert_eq!(m.reeval_p95_ms, Some(19.0));
    assert_eq!(m.mean_preedit_chars, mean);
    // 21 steps: ceil(19.95) = 20.
    log.steps.push(step(21, 1, 21_000, false));
    assert_eq!(metrics::compute(&log, 0).reeval_p95_ms, Some(20.0));
    // Unsorted input; sub-millisecond values stay unrounded.
    log.steps = vec![step(0, 1, 1500, false), step(1, 1, 250, false)];
    assert_eq!(metrics::compute(&log, 0).reeval_p95_ms, Some(1.5));
    log.steps[1].memo = true;
    assert_eq!(metrics::compute(&log, 0).reeval_p95_ms, None);
}

// ---------------------------------------------------------------- SC11

#[test]
fn forced_flushes_are_never_early() {
    let mut mock = Mock::new(&[("か。", "火。"), ("か、", "火、"), ("き", "木")]);
    let cases: Vec<(&str, Vec<Sentence>, SimConfig)> = vec![
        // Every bunsetsu carries a period.
        ("period", vec![sent(0, 0, false, &[("か。", "火。"), ("か。", "火。"), ("か。", "火。")])], cfg(1)),
        // Comma treated as a period.
        ("comma", vec![sent(0, 0, false, &[("か、", "火、"), ("か、", "火、")])], {
            let mut c = cfg(1);
            c.decision.comma = Comma::Period;
            c
        }),
        // Paragraph end with no period (E19): hold 3 keeps both until the end.
        ("paragraph_end", vec![sent(0, 0, false, &[("き", "木"), ("き", "木")])], cfg(3)),
        // A line break (new paragraph) between two sentences.
        ("newline", vec![sent(0, 0, false, &[("き", "木"), ("き", "木")]), sent(1, 1, false, &[("き", "木")])], cfg(3)),
        // The next sentence of the paragraph follows an excluded sentence.
        ("context_break", vec![sent(0, 0, false, &[("き", "木"), ("き", "木")]), sent(1, 0, true, &[("き", "木")])], cfg(3)),
    ];
    for (name, sentences, c) in cases {
        let log = sim(&mut mock, &sentences, &c);
        assert!(log.gold.iter().all(|g| g.forced), "{name}: {:#?}", log.gold);
        assert!(log.segments.iter().all(|s| s.forced && s.force_reason.is_some()), "{name}");
        let m = metrics::compute(&log, 0);
        assert_eq!(m.early_flushed, 0, "{name}");
        assert_eq!(m.early_commit_rate, 0.0, "{name}");
        assert_eq!(m.forced_flushed, m.gold_bunsetsu, "{name}");
        assert!(m.misdecision_rate.is_nan(), "{name}");
        let row = metrics_csv_row("main", &c, &m);
        assert_eq!(col(&row, "early_commit_rate"), "0", "{name}");
        assert_eq!(col(&row, "misdecision_rate"), "", "{name}");
    }

    // The reasons the simulator records for those cases.
    let log = sim(&mut mock, &[sent(0, 0, false, &[("き", "木"), ("き", "木")])], &cfg(3));
    assert!(log.segments.iter().all(|s| s.force_reason == Some(ForceReason::ParagraphEnd)));
    let log = sim(
        &mut mock,
        &[sent(0, 0, false, &[("き", "木")]), sent(1, 0, true, &[("き", "木")])],
        &cfg(3),
    );
    assert_eq!(log.segments[0].force_reason, Some(ForceReason::ContextBreak));
}

#[test]
fn a_forced_wrong_bunsetsu_is_not_an_early_misdecision_but_is_listed() {
    let mut mock = mock4();
    // 絵 is wrong (gold 江) and forced at the paragraph end.
    let log = sim(&mut mock, &[four(["亜", "胃", "宇", "江"])], &cfg(1));
    let m = metrics::compute(&log, 0);
    assert_eq!(m.early_flushed, 3);
    assert_eq!(m.early_wrong, 0);
    assert_eq!(m.misdecision_rate, 0.0);
    assert_eq!(m.correct_total, 3);
    let list = eval::misdecisions_csv(&log);
    let lines: Vec<&str> = list.lines().collect();
    assert_eq!(lines[0], "file,sentence,index,reading,gold,output,forced,flushed_step");
    assert_eq!(lines.len(), 2, "{list}");
    assert!(lines[1].starts_with("mock.txt,0,3,え,江,絵,true,"), "{list}");
}

#[test]
fn exclusions_always_appear_in_metrics_and_exclusions_csv() {
    let dir = tempfile::tempdir().unwrap();
    let mut mock = mock4();
    let c = cfg(1);
    let log = sim(&mut mock, &[four(["亜", "意", "宇", "絵"])], &c);
    let s = summary(&[("disallowed_char", 2), ("no_reading", 1), ("unmapped_kana", 0)]);
    let m = write_tables(dir.path(), &c, &log, &s).unwrap();
    assert_eq!(m.excluded_sentences, 3);

    let metrics_csv = std::fs::read_to_string(dir.path().join("metrics.csv")).unwrap();
    let lines: Vec<&str> = metrics_csv.lines().collect();
    assert_eq!(lines, [METRICS_HEADER, metrics_csv_row("main", &c, &m).as_str()]);
    assert_eq!(col(lines[1], "excluded_sentences"), "3");

    let ex = std::fs::read_to_string(dir.path().join("exclusions.csv")).unwrap();
    assert_eq!(ex, "reason,count\ndisallowed_char,2\nno_reading,1\nunmapped_kana,0\ntotal,3\n");

    let mis = std::fs::read_to_string(dir.path().join("misdecisions.csv")).unwrap();
    assert_eq!(mis.lines().count(), 2, "{mis}");
    assert!(mis.lines().nth(1).unwrap().starts_with("mock.txt,0,1,い,意,胃,false,"), "{mis}");

    // Zero exclusions are still printed.
    let dir2 = tempfile::tempdir().unwrap();
    write_tables(dir2.path(), &c, &log, &summary(&[("disallowed_char", 0)])).unwrap();
    let ex = std::fs::read_to_string(dir2.path().join("exclusions.csv")).unwrap();
    assert_eq!(ex, "reason,count\ndisallowed_char,0\ntotal,0\n");
    let metrics_csv = std::fs::read_to_string(dir2.path().join("metrics.csv")).unwrap();
    assert_eq!(col(metrics_csv.lines().nth(1).unwrap(), "excluded_sentences"), "0");

    // An inconsistent summary is refused rather than printed.
    let mut bad = summary(&[("disallowed_char", 2)]);
    bad.excluded_total = 5;
    assert!(write_tables(tempfile::tempdir().unwrap().path(), &c, &log, &bad).is_err());
}

#[test]
fn eval_stops_without_the_summary_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let s = four(["亜", "胃", "宇", "絵"]);
    std::fs::write(&corpus, format!("{}\n", serde_json::to_string(&s).unwrap())).unwrap();
    let out = dir.path().join("eval");
    let args = tacitype::cli::EvalArgs {
        corpus: corpus.clone(),
        config: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/default.toml"),
        model: None,
        out: out.clone(),
        step: None,
        rule: None,
        right_reading: None,
        counting: None,
        punct: None,
        threshold_nats: None,
        hold: None,
        romaji: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv"),
        sweep_limit: 500,
    };
    let err = eval::run_cli(&args).expect_err("eval without a summary must fail");
    assert!(format!("{err:#}").contains("summary.json"), "{err:#}");
    assert!(!out.exists(), "nothing may be written without the summary");

    // The binary exits non-zero too.
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .args(["eval", "--corpus", corpus.to_str().unwrap(), "--out", out.to_str().unwrap()])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(!out.exists());
}
