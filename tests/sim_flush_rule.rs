//! The M003 flush-time rule of `sim::run` (the default `rule = "m003"`), checked with a
//! mock judge (no assets). M003 SC1, E1, E2, E3, E5, E6, N2; the `flushes` record of
//! `steps.jsonl`, the reading cut (`right_reading`), the bunsetsu driver, the decided
//! step and the instant set.
//!
//! Every keystroke test installs `config/romaji.tsv` first; no test installs another
//! table.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use clap::Parser as _;
use tacitype::assets::Model;
use tacitype::corpus::{GoldBunsetsu, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::eval::compare::PointSummary;
use tacitype::sim::{
    Candidates, Comma, Conditions, Decision, FlushRecord, ForceReason, HoldReason, Learn, LearnedSets, RightReading,
    Rule, SegState, SegmentRecord, SimConfig, SimLog, Step, StepRecord, install_romaji, run,
};

// ---------------------------------------------------------------- mock judge

#[derive(Clone, Debug)]
struct Call {
    left: String,
    reading: String,
    fixed: usize,
    detect: bool,
    cut: Option<usize>,
}

/// One segment per character. The margin of a character comes from `margins` (10.0
/// when absent) until call `later.1`, then `later.2`. A character in `varying` gets the
/// surface `<char><call index>`, so its surface changes at every judgment; any other
/// character's surface is itself.
struct Mock {
    margins: BTreeMap<char, f64>,
    later: Vec<(char, usize, f64)>,
    varying: BTreeSet<char>,
    calls: Vec<Call>,
}

impl Mock {
    fn new(margins: &[(char, f64)]) -> Mock {
        Mock { margins: margins.iter().copied().collect(), later: Vec::new(), varying: BTreeSet::new(), calls: Vec::new() }
    }

    fn margin_from(mut self, ch: char, call: usize, m: f64) -> Mock {
        self.later.push((ch, call, m));
        self
    }

    fn varying(mut self, chars: &str) -> Mock {
        self.varying = chars.chars().collect();
        self
    }
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        let call = self.calls.len();
        self.calls.push(Call {
            left: req.left_context.to_string(),
            reading: req.reading.to_string(),
            fixed: req.fixed.len(),
            detect: req.detect,
            cut: req.cut,
        });
        let mut segments = Vec::new();
        for (i, ch) in req.reading.char_indices() {
            let mut margin = self.margins.get(&ch).copied().unwrap_or(10.0);
            for &(c, from, m) in &self.later {
                if c == ch && call >= from {
                    margin = m;
                }
            }
            let surface = if self.varying.contains(&ch) { format!("{ch}{call}") } else { ch.to_string() };
            segments.push(SegmentView {
                start: i,
                end: i + ch.len_utf8(),
                reading: ch.to_string(),
                surface,
                margin,
                agree: true,
                homophone_gap: f64::INFINITY,
                unknown: false,
                candidates: Vec::new(),
                unconstrained_differs: req.detect.then_some(false),
            });
        }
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

fn cfg(step: Step) -> SimConfig {
    SimConfig {
        model: Model::Xsmall,
        step,
        rule: Rule::M003,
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

fn install() {
    install_romaji(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv"))
        .expect("install config/romaji.tsv");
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

/// A bunsetsu-driver sentence of one-kana bunsetsu.
fn kana(index: u64, paragraph: u64, chars: &str) -> Sentence {
    let b: Vec<String> = chars.chars().map(|c| c.to_string()).collect();
    let pairs: Vec<(&str, &str)> = b.iter().map(|s| (s.as_str(), "")).collect();
    sent(index, paragraph, &pairs)
}

fn sim(mock: &mut Mock, sentences: &[Sentence], cfg: &SimConfig, learned: &LearnedSets) -> SimLog {
    install();
    let log = run(mock, sentences, cfg, learned).expect("sim run");
    check_flushes(mock, &log);
    log
}

fn seg_at(log: &SimLog, sentence: u64, start: usize) -> &SegmentRecord {
    log.segments
        .iter()
        .find(|s| s.sentence == sentence && s.start == start)
        .unwrap_or_else(|| panic!("no segment at {start} in sentence {sentence}: {:#?}", log.segments))
}

fn row(log: &SimLog, step: u64) -> &StepRecord {
    log.steps.iter().find(|s| s.step == step).unwrap_or_else(|| panic!("no step {step}"))
}

fn flush(start: usize, end: usize, right_done: u32, margin: f64, forced: bool) -> FlushRecord {
    FlushRecord { start, end, right_done, margin: Some(margin), forced }
}

/// Invariants of every M003 run: the judge never gets a fixed span or detection
/// (M003 SC1); each engine segment is in `flushes` exactly once, on the row of its
/// `flushed_step` and of its sentence's run of rows, with the same `forced` as
/// `log.jsonl`; a row without flushes has no `flushes`; a non-forced flush has
/// `right_done >= hold` and a decided step equal to its flush step.
fn check_flushes(mock: &Mock, log: &SimLog) {
    for c in &mock.calls {
        assert_eq!((c.fixed, c.detect), (0, false), "{c:?}");
    }
    let mut seen: Vec<(u64, FlushRecord)> = Vec::new();
    for r in &log.steps {
        if let Some(f) = &r.flushes {
            assert!(!f.is_empty(), "an empty flushes at step {}", r.step);
            seen.extend(f.iter().map(|f| (r.step, f.clone())));
        }
    }
    assert_eq!(seen.len(), log.segments.len(), "{seen:#?}");
    for (s, (step, f)) in log.segments.iter().zip(&seen) {
        assert_eq!((s.start, s.end, s.flushed_step, s.forced), (f.start, f.end, *step, f.forced), "{s:?} / {f:?}");
        assert!(!s.detected_in_grace, "{s:?}");
        if !s.forced {
            assert!(f.right_done >= 3, "{f:?}");
            assert_eq!(s.decided_step, Some(s.flushed_step), "{s:?}");
        }
    }
}

// ---------------------------------------------------------------- E1

#[test]
fn e1_exactly_hold_complete_bunsetsu_flushes_and_hold_minus_one_does_not() {
    // Keystrokes: k0 a1 k2 i3 k4 u5 k6 e7 k8 o9 s10 a11. At 7 the preedit is かきくけ
    // with three engine segments right of か, but けこ is still being typed: two
    // complete gold bunsetsu (き, く) start at or after か's end, so か stays. At 9 けこ
    // completes: three, and か flushes.
    let s = sent(0, 0, &[("か", "ka"), ("き", "ki"), ("く", "ku"), ("けこ", "keko"), ("さ", "sa")]);
    let mut mock = Mock::new(&[]);
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Keystroke), &LearnedSets::default());

    assert_eq!(row(&log, 7).kana.as_deref(), Some("かきくけ"));
    assert_eq!(row(&log, 7).flushes, None, "hold - 1 = 2 complete bunsetsu to the right");
    assert_eq!(row(&log, 9).flushes, Some(vec![flush(0, 3, 3, 10.0, false)]), "exactly hold = 3");
    let ka = seg_at(&log, 0, 0);
    assert_eq!((ka.flushed_step, ka.forced, ka.decided_step), (9, false, Some(9)));
    // At 11 さ completes: き (end 6) has く, けこ and さ; く (end 9) only けこ and さ.
    let r11 = row(&log, 11).flushes.clone().expect("flushes at 11");
    assert_eq!(r11[0], flush(3, 6, 3, 10.0, false));
    assert!(r11[1..].iter().all(|f| f.forced), "the rest flushes at the paragraph end: {r11:?}");
    assert_eq!(r11.len(), 5);
    assert_eq!(seg_at(&log, 0, 6).force_reason, Some(ForceReason::ParagraphEnd));
}

#[test]
fn e1_the_bunsetsu_driver_counts_the_bunsetsu_appended_at_this_step() {
    // M003 AC13: one bunsetsu per step; done includes the bunsetsu just appended. At
    // step 3 (かきくけ) か has き, く, け to its right: it flushes there, not at 2.
    let s = kana(0, 0, "かきくけこ");
    let mut mock = Mock::new(&[]);
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Bunsetsu), &LearnedSets::default());
    assert_eq!(row(&log, 2).flushes, None);
    assert_eq!(row(&log, 3).flushes, Some(vec![flush(0, 3, 3, 10.0, false)]));
    assert_eq!(row(&log, 4).flushes.as_ref().map(|f| f[0].clone()), Some(flush(3, 6, 3, 10.0, false)));
    assert_eq!(seg_at(&log, 0, 0).flushed_step, 3);
    assert_eq!(seg_at(&log, 0, 3).flushed_step, 4);
    assert!(seg_at(&log, 0, 6).forced);
}

// ---------------------------------------------------------------- E2

#[test]
fn e2_the_rest_of_a_gold_bunsetsu_the_leftmost_segment_ends_inside_is_not_counted() {
    // Gold かき | く | け | こ | さ; the engine segment か ends inside かき. At keystroke 7
    // (かきくけ) かき, く and け are complete: counting what ends right of か would give
    // 3, but only く and け start at or after its end, so か stays. At 9 こ makes 3.
    let s = sent(0, 0, &[("かき", "kaki"), ("く", "ku"), ("け", "ke"), ("こ", "ko"), ("さ", "sa")]);
    let mut mock = Mock::new(&[]);
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Keystroke), &LearnedSets::default());
    assert_eq!(row(&log, 7).kana.as_deref(), Some("かきくけ"));
    assert_eq!(row(&log, 7).flushes, None, "the rest of かき is not a complete bunsetsu to the right");
    assert_eq!(row(&log, 9).flushes.as_ref().map(|f| f[0].clone()), Some(flush(0, 3, 3, 10.0, false)));
    // き ends where かき ends: く, け, こ start at or after it, so it flushes at 9 too.
    assert_eq!(row(&log, 9).flushes.as_ref().map(|f| f[1].clone()), Some(flush(3, 6, 3, 10.0, false)));
}

// ---------------------------------------------------------------- E3

#[test]
fn e3_a_left_segment_below_the_threshold_stops_the_flush_until_a_later_judgment() {
    // か is below the threshold until call 5, then confident. At step 4 き already has
    // three complete bunsetsu to its right, but か stops it. At step 5 か, き and く
    // flush together; け has only two.
    let s = kana(0, 0, "かきくけこさし");
    let mut mock = Mock::new(&[('か', 1.0)]).margin_from('か', 5, 10.0);
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Bunsetsu), &LearnedSets::default());
    for t in 0..5 {
        assert_eq!(row(&log, t).flushes, None, "step {t}");
    }
    assert_eq!(
        row(&log, 5).flushes,
        Some(vec![flush(0, 3, 5, 10.0, false), flush(3, 6, 4, 10.0, false), flush(6, 9, 3, 10.0, false)])
    );
    let ka = seg_at(&log, 0, 0);
    assert_eq!(ka.hold_reasons, [HoldReason::Threshold]);
    assert_eq!(ka.decided_step, Some(5));
    assert_eq!(row(&log, 6).flushes.as_ref().map(|f| f[0].clone()), Some(flush(9, 12, 3, 10.0, false)));
}

#[test]
fn e3_a_held_left_segment_also_stops_the_flush() {
    // Reselected readings are a hold condition: か never flushes early, nor does
    // anything right of it.
    let s = kana(0, 0, "かきくけこ");
    let mut mock = Mock::new(&[]);
    let learned = LearnedSets { risky: ["か".to_string()].into(), instant: BTreeSet::new() };
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Bunsetsu), &learned);
    assert!(log.segments.iter().all(|s| s.forced), "{:#?}", log.segments);
    assert_eq!(seg_at(&log, 0, 0).hold_reasons, [HoldReason::Reselected]);
}

// ---------------------------------------------------------------- E5

#[test]
fn e5_an_instant_reading_skips_the_threshold_but_not_the_count() {
    let s = kana(0, 0, "かきくけこ");
    let learned = LearnedSets { risky: BTreeSet::new(), instant: ["か".to_string()].into() };
    let mut mock = Mock::new(&[('か', 1.0)]);
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Bunsetsu), &learned);
    assert_eq!(row(&log, 2).flushes, None, "right_done 2 < hold even for an instant reading");
    assert_eq!(row(&log, 3).flushes.as_ref().map(|f| f[0].clone()), Some(flush(0, 3, 3, 1.0, false)));

    // Contrast: not instant, か (margin 1.0) only flushes at the paragraph end.
    let mut mock = Mock::new(&[('か', 1.0)]);
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Bunsetsu), &LearnedSets::default());
    assert!(log.segments.iter().all(|s| s.forced));
}

// ---------------------------------------------------------------- E6

#[test]
fn e6_surfaces_change_until_the_flush_and_flushed_text_is_only_left_context() {
    // Every surface changes at each judgment (`<char><call>`). Sentence 0 continues in
    // its paragraph, so its last step is a period: か flushes at 3 by the rule, the rest
    // at the next input (step 5, sentence 1's first row). Sentence 1 ends the paragraph.
    let a = kana(0, 0, "かきくけこ");
    let b = kana(1, 0, "さし");
    let c = kana(2, 1, "す");
    let mut mock = Mock::new(&[]).varying("かきくけこさしす");
    let log = sim(&mut mock, &[a, b, c], &cfg(Step::Bunsetsu), &LearnedSets::default());

    let ka = seg_at(&log, 0, 0);
    assert_eq!(ka.surface, "か3", "the surface of the flushing judgment");
    let surfaces: Vec<&str> = ka.history.iter().map(|h| h.surface.as_str()).collect();
    assert_eq!(surfaces, ["か0", "か1", "か2", "か3", "か3"]);
    assert_eq!(ka.history.last().map(|h| h.state), Some(SegState::Decided));
    // After the flush the judge never sees か again; it is the left context only.
    assert_eq!(mock.calls[4].reading, "きくけこ");
    assert_eq!(mock.calls[4].left, "か3");
    for c in &mock.calls[4..] {
        assert!(!c.reading.contains('か'), "{c:?}");
    }
    // The period at step 4 decided the rest with call 4's surfaces; they flush at 5.
    assert_eq!(seg_at(&log, 0, 3).surface, "き4");
    assert_eq!(seg_at(&log, 0, 3).force_reason, Some(ForceReason::Period));
    let r5 = row(&log, 5).flushes.clone().expect("carried flushes on sentence 1's first row");
    assert_eq!(r5.len(), 4);
    assert!(r5.iter().all(|f| f.forced && f.margin == Some(10.0)));
    assert_eq!(mock.calls[5].left, "か3き4く4け4こ4");
    assert_eq!(mock.calls[5].reading, "さ");
    // The paragraph end clears the left context.
    assert_eq!(mock.calls[7].left, "");
    assert_eq!(log.steps.len(), 8);
}

// ---------------------------------------------------------------- SC1, N2

#[test]
fn n2_a_long_preedit_below_the_threshold_flushes_only_by_force() {
    // Twelve bunsetsu, all below the threshold: no flush until the paragraph end.
    let s = kana(0, 0, "かきくけこさしすせそたち");
    let mut mock = Mock::new(&"かきくけこさしすせそたち".chars().map(|c| (c, 1.0)).collect::<Vec<_>>());
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Bunsetsu), &LearnedSets::default());
    for r in &log.steps[..11] {
        assert_eq!(r.flushes, None, "step {}", r.step);
    }
    assert_eq!(log.steps[11].preedit_chars, 12);
    let last = log.steps[11].flushes.clone().expect("paragraph end");
    assert_eq!(last.len(), 12);
    assert!(last.iter().all(|f| f.forced && f.margin == Some(1.0)));

    // Keystrokes with a period inside: nothing flushes until the keystroke after ？.
    let s = sent(0, 0, &[("か", "ka"), ("き", "ki"), ("く", "ku"), ("け", "ke"), ("こ？", "ko?"), ("さ", "sa")]);
    let mut mock = Mock::new(&"かきくけこ？さ".chars().map(|c| (c, 1.0)).collect::<Vec<_>>());
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Keystroke), &LearnedSets::default());
    // k0 a1 k2 i3 k4 u5 k6 e7 k8 o9 ?10 s11 a12
    for r in &log.steps[..11] {
        assert_eq!(r.flushes, None, "step {}", r.step);
    }
    let r11 = log.steps[11].flushes.clone().expect("flushed at the keystroke after the period");
    assert_eq!(r11.len(), 6);
    assert!(r11.iter().all(|f| f.forced));
    assert_eq!(seg_at(&log, 0, 0).force_reason, Some(ForceReason::Period));
    assert_eq!(seg_at(&log, 0, 0).decided_step, Some(10));
}

// ---------------------------------------------------------------- right_reading

#[test]
fn the_reading_cut_follows_right_reading_and_m002_passes_none() {
    let s = sent(0, 0, &[("か", "ka"), ("き", "ki"), ("く", "ku"), ("けこ", "keko"), ("さ", "sa")]);
    // Judged keystrokes: 1 3 5 7 9 11 → calls 0..6. Call 3 (keystroke 7) has かきくけ
    // with けこ incomplete; call 4 (keystroke 9) かきくけこ; call 5 (keystroke 11, after
    // か flushed at 9) きくけこさ, 15 bytes.
    let mut mock = Mock::new(&[]);
    sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Keystroke), &LearnedSets::default());
    let cuts: Vec<Option<usize>> = mock.calls.iter().map(|c| c.cut).collect();
    assert_eq!(cuts, [Some(3), Some(6), Some(9), Some(12), Some(15), Some(15)], "preedit: the whole preedit");

    let mut completed = cfg(Step::Keystroke);
    completed.right_reading = RightReading::Completed;
    let mut mock = Mock::new(&[]);
    sim(&mut mock, std::slice::from_ref(&s), &completed, &LearnedSets::default());
    let cuts: Vec<Option<usize>> = mock.calls.iter().map(|c| c.cut).collect();
    assert_eq!(cuts, [Some(3), Some(6), Some(9), Some(9), Some(15), Some(15)], "completed: up to the last complete bunsetsu");

    // No complete bunsetsu in the preedit: the whole preedit. か？ flushes at keystroke 3;
    // at 4 the preedit き belongs to きく, still being typed.
    let p = sent(0, 0, &[("か？", "ka?"), ("きく", "kiku")]);
    let mut mock = Mock::new(&[]);
    sim(&mut mock, std::slice::from_ref(&p), &completed, &LearnedSets::default());
    let calls: Vec<(&str, Option<usize>)> = mock.calls.iter().map(|c| (c.reading.as_str(), c.cut)).collect();
    assert_eq!(calls, [("か", Some(3)), ("か？", Some(6)), ("き", Some(3)), ("きく", Some(6))]);

    let mut m002 = cfg(Step::Keystroke);
    m002.rule = Rule::M002;
    let mut mock = Mock::new(&[]);
    install();
    let log = run(&mut mock, std::slice::from_ref(&s), &m002, &LearnedSets::default()).expect("m002 run");
    assert!(mock.calls.iter().all(|c| c.cut.is_none()));
    assert!(log.steps.iter().all(|r| r.flushes.is_none()), "no flushes record under m002");
}

#[test]
fn rule_and_right_reading_are_cli_options_of_sim_eval_and_learn() {
    use tacitype::cli::{Cli, Command};
    for sub in ["sim", "eval", "learn"] {
        let cli = Cli::try_parse_from(["tacitype", sub, "--rule", "m002", "--right-reading", "completed"])
            .unwrap_or_else(|e| panic!("{sub}: {e}"));
        let (rule, rr) = match cli.command {
            Command::Sim(a) => (a.rule, a.right_reading),
            Command::Eval(a) => (a.rule, a.right_reading),
            Command::Learn(a) => (a.rule, a.right_reading),
            _ => unreachable!(),
        };
        assert_eq!((rule, rr), (Some(Rule::M002), Some(RightReading::Completed)), "{sub}");
        let cli = Cli::try_parse_from(["tacitype", sub, "--rule", "m003", "--right-reading", "preedit"]).unwrap();
        let rule = match cli.command {
            Command::Sim(a) => a.rule,
            Command::Eval(a) => a.rule,
            Command::Learn(a) => a.rule,
            _ => unreachable!(),
        };
        assert_eq!(rule, Some(Rule::M003));
        let cli = Cli::try_parse_from(["tacitype", sub]).unwrap();
        let (rule, rr) = match cli.command {
            Command::Sim(a) => (a.rule, a.right_reading),
            Command::Eval(a) => (a.rule, a.right_reading),
            Command::Learn(a) => (a.rule, a.right_reading),
            _ => unreachable!(),
        };
        assert_eq!((rule, rr), (None, None), "{sub}: the config file decides when omitted");
        assert!(Cli::try_parse_from(["tacitype", sub, "--rule", "m001"]).is_err());
    }
}

// ---------------------------------------------------------------- decided step, learn, hold.csv

#[test]
fn the_decided_step_is_the_flush_step_and_feeds_the_instant_set() {
    // Two paragraphs of かきくけこ: か and き flush by the rule in each (decided twice),
    // the rest at the paragraph end (never decided).
    let s = [kana(0, 0, "かきくけこ"), kana(1, 1, "かきくけこ")];
    let mut mock = Mock::new(&[]);
    let log = sim(&mut mock, &s, &cfg(Step::Bunsetsu), &LearnedSets::default());
    for r in &log.segments {
        if r.forced {
            assert_eq!(r.decided_step, None, "{r:?}");
        } else {
            assert_eq!(r.decided_step, Some(r.flushed_step), "{r:?}");
        }
    }
    let sets = tacitype::learn::build_sets(&log, 2);
    assert_eq!(sets.instant, ["か".to_string(), "き".to_string()].into());
    // hold.csv: no detection within the grace period under the M003 rule.
    let p = PointSummary::from_log(&cfg(Step::Bunsetsu).decision, &log);
    assert_eq!(p.detected_in_grace, 0);
}

// ---------------------------------------------------------------- margin JSON

#[test]
fn an_infinite_margin_is_written_as_inf_and_no_value_as_null() {
    // An infinite margin (no rival candidate) is a judgment value, distinct from `null`
    // (no judgment value); serde_json alone would write both as null.
    let inf = FlushRecord { start: 0, end: 3, right_done: 3, margin: Some(f64::INFINITY), forced: false };
    let text = serde_json::to_string(&inf).unwrap();
    assert!(text.contains(r#""margin":"inf""#), "{text}");
    assert_eq!(serde_json::from_str::<FlushRecord>(&text).unwrap(), inf);
    let none = FlushRecord { margin: None, forced: true, ..inf.clone() };
    let text = serde_json::to_string(&none).unwrap();
    assert!(text.contains(r#""margin":null"#), "{text}");
    assert_eq!(serde_json::from_str::<FlushRecord>(&text).unwrap(), none);
    let finite = FlushRecord { margin: Some(4.25), ..inf.clone() };
    let text = serde_json::to_string(&finite).unwrap();
    assert!(text.contains(r#""margin":4.25"#), "{text}");
    assert_eq!(serde_json::from_str::<FlushRecord>(&text).unwrap(), finite);
    assert!(serde_json::from_str::<FlushRecord>(&text.replace("4.25", "\"x\"")).is_err());

    // Through the simulator: a mock margin of +∞ flushes by the rule and keeps it.
    let s = kana(0, 0, "かきくけこ");
    let mut mock = Mock::new(&[('か', f64::INFINITY)]);
    let log = sim(&mut mock, std::slice::from_ref(&s), &cfg(Step::Bunsetsu), &LearnedSets::default());
    let f = &row(&log, 3).flushes.as_ref().expect("flush at 3")[0];
    assert_eq!((f.margin, f.forced), (Some(f64::INFINITY), false));
    let line = serde_json::to_string(row(&log, 3)).unwrap();
    assert_eq!(serde_json::from_str::<StepRecord>(&line).unwrap(), *row(&log, 3));
}
