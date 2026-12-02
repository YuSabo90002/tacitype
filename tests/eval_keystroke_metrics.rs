//! The keystroke columns of `metrics.csv` (M002 SC2, E4, E5) and `wilson_95`, with
//! hand-built logs and a mock judge through the keystroke driver (no assets).

use std::collections::BTreeMap;
use std::time::Duration;

use tacitype::assets::Model;
use tacitype::corpus::{GoldBunsetsu, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::eval::metrics::{self, METRICS_HEADER, METRICS_HEADER_KEYSTROKE, metrics_csv_row, wilson_95};
use tacitype::sim::{Rule, RightReading, 
    Candidates, Comma, Conditions, Decision, GoldRecord, Learn, LearnedSets, SimConfig, SimLog, Step, StepRecord,
    install_romaji, run,
};

// ---------------------------------------------------------------- mock judge

/// One segment per character, surface = reading, margin 10 (always decided).
struct Mock;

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
            memo: false,
            elapsed: Duration::from_millis(5),
        })
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        Ok(vec![SpanCandidate { start: 0, end: reading.len(), surface: reading.to_string() }])
    }
}

// ---------------------------------------------------------------- helpers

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

/// A sentence; each bunsetsu is (reading, keys). The gold surface is the reading.
fn sent(index: u64, paragraph: u64, bunsetsu: &[(&str, &str)]) -> Sentence {
    Sentence {
        file: "mock.txt".to_string(),
        index,
        paragraph,
        context_break: false,
        text: bunsetsu.iter().map(|b| b.0).collect(),
        bunsetsu: bunsetsu
            .iter()
            .map(|(r, k)| GoldBunsetsu { surface: r.to_string(), reading: r.to_string(), keys: k.to_string() })
            .collect(),
    }
}

fn sim(sentences: &[Sentence], hold: u8) -> SimLog {
    install_romaji(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv"))
        .expect("install config/romaji.tsv");
    run(&mut Mock, sentences, &cfg(Step::Keystroke, hold), &LearnedSets::default()).expect("sim run")
}

fn col<'a>(row: &'a str, name: &str) -> &'a str {
    let i = METRICS_HEADER_KEYSTROKE.split(',').position(|h| h == name).unwrap_or_else(|| panic!("no column {name}"));
    row.split(',').nth(i).unwrap()
}

fn gold(index: u32, forced: bool, correct: bool, complete: u64, flushed: u64) -> GoldRecord {
    GoldRecord {
        file: "mock.txt".to_string(),
        sentence: 0,
        index,
        paragraph: 0,
        reading: "か".to_string(),
        surface: "か".to_string(),
        output: "か".to_string(),
        correct,
        forced,
        flushed_step: flushed,
        boundary_ok: true,
        candidate_hit: false,
        extended: false,
        detected_in_grace: false,
        complete_step: Some(complete),
        chars_flushed_step: Some(flushed),
    }
}

fn kstep(step: u64, judged: bool, preedit_chars: usize, preedit_keys: usize, elapsed_us: u64) -> StepRecord {
    StepRecord {
        step,
        sentence: 0,
        preedit_chars,
        elapsed_us: if judged { elapsed_us } else { 0 },
        memo: false,
        key: Some("k".to_string()),
        kana: Some(String::new()),
        pending: Some(String::new()),
        judged: Some(judged),
        preedit_keys: Some(preedit_keys),
        flushes: None,
    }
}

fn lags(log: &SimLog) -> Vec<u64> {
    log.gold.iter().map(|g| g.chars_flushed_step.unwrap() - g.complete_step.unwrap()).collect()
}

// ---------------------------------------------------------------- header

#[test]
fn keystroke_header_keeps_the_m001_columns_first_and_adds_seven() {
    // Both headers end with the four Wilson interval columns (sekkai M009 E2).
    let intervals = ["misdecision_rate_lo95", "misdecision_rate_hi95", "early_commit_rate_lo95", "early_commit_rate_hi95"];
    let m001: Vec<&str> = METRICS_HEADER.split(',').collect();
    let ks: Vec<&str> = METRICS_HEADER_KEYSTROKE.split(',').collect();
    assert_eq!(m001.len(), 24);
    assert_eq!(&m001[20..], intervals);
    assert_eq!(&ks[..20], &m001[..20]);
    assert_eq!(
        &ks[20..27],
        ["step", "lag_keys_mean", "lag_keys_median", "lag_keys_p95", "forced_flush_share", "mean_preedit_kana", "mean_preedit_keys"]
    );
    assert_eq!(&ks[27..], intervals);
    assert_eq!(metrics::metrics_header(Step::Keystroke), METRICS_HEADER_KEYSTROKE);
    assert_eq!(metrics::metrics_header(Step::Bunsetsu), METRICS_HEADER);
}

// ---------------------------------------------------------------- hand-counted

#[test]
fn every_column_matches_a_hand_count_and_old_columns_use_judged_steps_only() {
    // 4 judged steps (1..4 ms, preedit 2/4/6/8 kana) and 16 unjudged (0 µs, preedit 1).
    let mut steps = Vec::new();
    for i in 0..4u64 {
        steps.push(kstep(i, true, 2 * (i as usize + 1), 3, (i + 1) * 1000));
    }
    for i in 4..20u64 {
        steps.push(kstep(i, false, 1, 1, 0));
    }
    // Five gold bunsetsu: lags 0, 3, 1, 7, 2; two forced; one early wrong.
    let gold = vec![
        gold(0, false, true, 2, 2),
        gold(1, false, false, 4, 7),
        gold(2, false, true, 9, 10),
        gold(3, true, true, 10, 17),
        gold(4, true, false, 18, 20),
    ];
    let log = SimLog { segments: Vec::new(), gold, steps };
    let m = metrics::compute(&log, 4);

    // M001 columns: counted over gold bunsetsu as before.
    assert_eq!((m.gold_bunsetsu, m.early_flushed, m.early_wrong, m.forced_flushed, m.correct_total), (5, 3, 1, 2, 3));
    assert_eq!(m.early_commit_rate, 3.0 / 5.0);
    assert_eq!(m.misdecision_rate, 1.0 / 3.0);
    assert_eq!(m.misdecision_rate_all, 1.0 / 5.0);
    assert_eq!(m.rule_of_three_upper, 1.0);
    assert_eq!(m.final_accuracy, 3.0 / 5.0);
    // Judged steps only: mean (2+4+6+8)/4 = 5 (all 20 steps would give 1.8); p95 rank
    // ceil(0.95 × 4) = 4 → 4 ms (all 20 steps: rank 19 of 16 zeros + 1..4 → 3 ms).
    assert_eq!(m.mean_preedit_chars, 5.0);
    assert_eq!(m.reeval_p95_ms, Some(4.0));
    assert_eq!(m.excluded_sentences, 4);

    let k = m.keystroke.as_ref().expect("keystroke columns");
    // lags 0,3,1,7,2: mean 13/5, sorted 0,1,2,3,7 → median rank 3 → 2, p95 rank 5 → 7.
    assert_eq!(k.lag_keys_mean, 13.0 / 5.0);
    assert_eq!(k.lag_keys_median, Some(2));
    assert_eq!(k.lag_keys_p95, Some(7));
    assert_eq!(k.forced_flush_share, 2.0 / 5.0);
    // Every keystroke step: kana (20 + 16) / 20, keys (12 + 16) / 20.
    assert_eq!(k.mean_preedit_kana, 36.0 / 20.0);
    assert_eq!(k.mean_preedit_keys, 28.0 / 20.0);

    let c = cfg(Step::Keystroke, 3);
    let row = metrics_csv_row("main", &c, &m);
    assert_eq!(row.split(',').count(), METRICS_HEADER_KEYSTROKE.split(',').count());
    let expect = [
        ("label", "main".to_string()),
        ("gold_bunsetsu", "5".to_string()),
        ("early_flushed", "3".to_string()),
        ("early_wrong", "1".to_string()),
        ("forced_flushed", "2".to_string()),
        ("correct_total", "3".to_string()),
        ("early_commit_rate", "0.6".to_string()),
        ("misdecision_rate", format!("{}", 1.0f64 / 3.0)),
        ("mean_preedit_chars", "5".to_string()),
        ("reeval_p95_ms", "4".to_string()),
        ("excluded_sentences", "4".to_string()),
        ("step", "keystroke".to_string()),
        ("lag_keys_mean", "2.6".to_string()),
        ("lag_keys_median", "2".to_string()),
        ("lag_keys_p95", "7".to_string()),
        ("forced_flush_share", "0.4".to_string()),
        ("mean_preedit_kana", "1.8".to_string()),
        ("mean_preedit_keys", "1.4".to_string()),
    ];
    for (name, v) in expect {
        assert_eq!(col(&row, name), v, "{name} in {row}");
    }
    // The M001 prefix of the row is the bunsetsu-mode row of the same metrics.
    let bunsetsu_row = metrics_csv_row("main", &cfg(Step::Bunsetsu, 3), &m);
    assert_eq!(bunsetsu_row.split(',').count(), 24);
    let b: Vec<&str> = bunsetsu_row.split(',').collect();
    let k: Vec<&str> = row.split(',').collect();
    assert_eq!(&k[..20], &b[..20], "{row}\n{bunsetsu_row}");
    assert_eq!(&k[27..], &b[20..], "{row}\n{bunsetsu_row}");

    let csv = metrics::metrics_csv(&c, &[("main", &m)]);
    assert_eq!(csv, format!("{METRICS_HEADER_KEYSTROKE}\n{row}\n"));
}

#[test]
fn empty_denominators_are_blank_in_the_keystroke_columns() {
    // A keystroke step but no gold bunsetsu: the lag and share columns are empty.
    let log = SimLog { segments: Vec::new(), gold: Vec::new(), steps: vec![kstep(0, false, 0, 1, 0)] };
    let m = metrics::compute(&log, 0);
    let row = metrics_csv_row("main", &cfg(Step::Keystroke, 3), &m);
    for c in ["lag_keys_mean", "lag_keys_median", "lag_keys_p95", "forced_flush_share", "mean_preedit_chars", "reeval_p95_ms"] {
        assert_eq!(col(&row, c), "", "{c} in {row}");
    }
    assert_eq!(col(&row, "step"), "keystroke");
    assert_eq!(col(&row, "mean_preedit_kana"), "0");
    assert_eq!(col(&row, "mean_preedit_keys"), "1");
    // No step at all.
    let empty = SimLog { segments: Vec::new(), gold: Vec::new(), steps: Vec::new() };
    let row = metrics_csv_row("main", &cfg(Step::Keystroke, 3), &metrics::compute(&empty, 0));
    assert_eq!(row.split(',').count(), 31);
    assert!(!row.contains("NaN"), "{row}");
}

// ---------------------------------------------------------------- E4 through the driver

#[test]
fn a_partly_flushed_bunsetsu_counts_when_its_rest_flushes() {
    // Keys k0 a1 k2 i3 | k4 u5 | k6 e7; hold 1, one engine segment per character.
    // か (decided at 1) flushes at 3 when かき completes; き only at 5 when く completes.
    let s = sent(0, 0, &[("かき", "kaki"), ("く", "ku"), ("け", "ke")]);
    let log = sim(std::slice::from_ref(&s), 1);
    let ka = log.segments.iter().find(|r| r.reading == "か").unwrap();
    let ki = log.segments.iter().find(|r| r.reading == "き").unwrap();
    assert_eq!((ka.flushed_step, ki.flushed_step), (3, 5), "{:#?}", log.segments);
    assert!(!ka.forced && !ki.forced);

    let g: Vec<(Option<u64>, Option<u64>, bool)> =
        log.gold.iter().map(|g| (g.complete_step, g.chars_flushed_step, g.forced)).collect();
    // かき: complete at 3, all of it flushed at 5 (not 3) → 2. く: 5 → 7 → 2.
    // け: complete at the last keystroke 7 and flushed there by the paragraph end → 0.
    assert_eq!(g, [(Some(3), Some(5), false), (Some(5), Some(7), false), (Some(7), Some(7), true)]);
    assert_eq!(lags(&log), [2, 2, 0]);

    let m = metrics::compute(&log, 0);
    let k = m.keystroke.as_ref().unwrap();
    assert_eq!(k.lag_keys_mean, 4.0 / 3.0);
    assert_eq!(k.lag_keys_median, Some(2));
    assert_eq!(k.lag_keys_p95, Some(2));
    assert_eq!(m.forced_flushed, 1);
    assert_eq!(k.forced_flush_share, 1.0 / 3.0);
    // Every keystroke step counts in the new preedit means.
    let n = log.steps.len() as f64;
    assert_eq!(n, 8.0);
    assert_eq!(k.mean_preedit_kana, log.steps.iter().map(|s| s.preedit_chars as f64).sum::<f64>() / n);
    assert_eq!(k.mean_preedit_keys, log.steps.iter().map(|s| s.preedit_keys.unwrap() as f64).sum::<f64>() / n);
    // The old preedit mean counts only the judged steps.
    let judged: Vec<&StepRecord> = log.steps.iter().filter(|s| s.judged == Some(true)).collect();
    assert!(judged.len() < log.steps.len());
    assert_eq!(m.mean_preedit_chars, judged.iter().map(|s| s.preedit_chars as f64).sum::<f64>() / judged.len() as f64);
}

#[test]
fn period_and_paragraph_end_flushes_are_in_the_distribution_and_the_share() {
    // Keys k0 a1 | k2 i3 .4 | k5 u6; hold 3 keeps everything until the period, which
    // decides all and flushes at the next keystroke 5; く flushes at the paragraph end 6.
    let s = sent(0, 0, &[("か", "ka"), ("き。", "ki."), ("く", "ku")]);
    let log = sim(std::slice::from_ref(&s), 3);
    let g: Vec<(Option<u64>, Option<u64>, bool)> =
        log.gold.iter().map(|g| (g.complete_step, g.chars_flushed_step, g.forced)).collect();
    assert_eq!(g, [(Some(1), Some(5), true), (Some(4), Some(5), true), (Some(6), Some(6), true)]);
    assert_eq!(lags(&log), [4, 1, 0]);
    let m = metrics::compute(&log, 0);
    let k = m.keystroke.as_ref().unwrap();
    assert_eq!(m.early_flushed, 0);
    assert_eq!(k.forced_flush_share, 1.0);
    assert_eq!(k.lag_keys_mean, 5.0 / 3.0);
    assert_eq!(k.lag_keys_median, Some(1));
    assert_eq!(k.lag_keys_p95, Some(4));
}

#[test]
fn bunsetsu_runs_have_no_keystroke_columns() {
    let s = sent(0, 0, &[("か", "ka"), ("き", "ki")]);
    let log = run(&mut Mock, std::slice::from_ref(&s), &cfg(Step::Bunsetsu, 1), &LearnedSets::default()).unwrap();
    let m = metrics::compute(&log, 0);
    assert!(m.keystroke.is_none());
    let c = cfg(Step::Bunsetsu, 1);
    assert_eq!(metrics::metrics_csv(&c, &[("main", &m)]).lines().next(), Some(METRICS_HEADER));
    assert_eq!(metrics_csv_row("main", &c, &m).split(',').count(), 24);
}

// ---------------------------------------------------------------- Wilson

#[test]
fn wilson_95_matches_known_intervals() {
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // 0 / 600: [0, z² / (n + z²)] = [0, 0.0063617…].
    let (lo, hi) = wilson_95(0, 600).unwrap();
    assert!(lo.abs() < 1e-12 && lo >= 0.0, "{lo}");
    assert!(close(hi, 0.006361701013700), "{hi}");
    // 2 / 87 (the M001 samples): 0.6327 % – 7.9993 %.
    let (lo, hi) = wilson_95(2, 87).unwrap();
    assert!(close(lo, 0.006327085105926), "{lo}");
    assert!(close(hi, 0.079993180139614), "{hi}");
    // n = n: upper bound 1; n = 0: none.
    let (lo, hi) = wilson_95(5, 5).unwrap();
    assert!(hi <= 1.0 && close(hi, 1.0) && lo > 0.5, "{lo} {hi}");
    assert_eq!(wilson_95(0, 0), None);
}

#[test]
fn the_table_shows_the_wilson_interval_or_a_dash() {
    let mut log = SimLog { segments: Vec::new(), gold: vec![gold(0, false, false, 1, 2)], steps: Vec::new() };
    for i in 1..87 {
        log.gold.push(gold(i, false, i != 1, 1, 2));
    }
    let m = metrics::compute(&log, 0);
    assert_eq!((m.early_wrong, m.early_flushed), (2, 87));
    assert!(metrics::format_table(&m).contains("誤確定率の 95% 区間（Wilson）: 0.63% – 8.00%"), "{}", metrics::format_table(&m));
    let none = metrics::compute(&SimLog { segments: Vec::new(), gold: Vec::new(), steps: Vec::new() }, 0);
    assert!(metrics::format_table(&none).contains("誤確定率の 95% 区間（Wilson）: -"));
}
