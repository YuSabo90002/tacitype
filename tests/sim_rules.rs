//! Decision and flush rules of `sim::run`, checked with a mock judge (no assets).
//! SC5, E10, E12, the log fields, and `LearnedSets`.

use std::collections::BTreeMap;
use std::time::Duration;

use tacitype::assets::Model;
use tacitype::corpus::{GoldBunsetsu, Sentence};
use tacitype::engine::{FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::sim::{Rule, RightReading, Step, 
    Candidates, Comma, Conditions, Decision, ForceReason, HoldReason, Learn, LearnedSets, SegState,
    SegmentRecord, SimConfig, SimLog, run,
};

// ---------------------------------------------------------------- mock judge

/// What the mock says about one lexicon token. Vectors are indexed by the number of
/// segments to the right of the token in the preedit (clamped to the last element).
#[derive(Clone, Debug)]
struct Entry {
    surfaces: Vec<String>,
    margins: Vec<f64>,
    agree: bool,
    gap: f64,
    unknown: bool,
    differs: bool,
    cands: Vec<String>,
}

impl Entry {
    fn ok(surface: &str) -> Entry {
        Entry {
            surfaces: vec![surface.to_string()],
            margins: vec![10.0],
            agree: true,
            gap: f64::INFINITY,
            unknown: false,
            differs: false,
            cands: Vec::new(),
        }
    }
    fn margin(mut self, m: f64) -> Entry {
        self.margins = vec![m];
        self
    }
    fn margins(mut self, m: &[f64]) -> Entry {
        self.margins = m.to_vec();
        self
    }
    fn surfaces(mut self, s: &[&str]) -> Entry {
        self.surfaces = s.iter().map(|s| s.to_string()).collect();
        self
    }
    fn gap(mut self, g: f64) -> Entry {
        self.gap = g;
        self
    }
    fn disagree(mut self) -> Entry {
        self.agree = false;
        self
    }
    fn unknown(mut self) -> Entry {
        self.unknown = true;
        self
    }
    fn differs(mut self) -> Entry {
        self.differs = true;
        self
    }
    fn cands(mut self, c: &[&str]) -> Entry {
        self.cands = c.iter().map(|s| s.to_string()).collect();
        self
    }
}

#[derive(Clone, Debug)]
struct Call {
    left: String,
    reading: String,
    fixed: Vec<FixedSpan>,
    right_context: usize,
    detect: bool,
}

struct Mock {
    lex: BTreeMap<String, Entry>,
    calls: Vec<Call>,
    /// At this call index, rewrite the first decided span's surface.
    tamper_at: Option<usize>,
}

fn pick<T: Clone>(v: &[T], i: usize) -> T {
    v[i.min(v.len() - 1)].clone()
}

impl Mock {
    fn new(entries: &[(&str, Entry)]) -> Mock {
        let mut lex = BTreeMap::new();
        lex.insert("か".to_string(), Entry::ok("か"));
        for p in ["。", "．", "？", "！", "?", "!", "、"] {
            lex.insert(format!("か{p}"), Entry::ok(&format!("カ{p}")));
        }
        for (k, e) in entries {
            lex.insert(k.to_string(), e.clone());
        }
        Mock { lex, calls: Vec::new(), tamper_at: None }
    }

    /// Longest-match tokens of `chunk`, as (start, end, entry) with byte positions.
    fn tokens(&self, chunk: &str, base: usize, out: &mut Vec<(usize, usize, Entry)>) {
        let mut pos = 0;
        while pos < chunk.len() {
            let rest = &chunk[pos..];
            let best = self.lex.keys().filter(|k| rest.starts_with(k.as_str())).max_by_key(|k| k.len());
            let (len, e) = match best {
                Some(k) => (k.len(), self.lex[k].clone()),
                None => {
                    let c = rest.chars().next().unwrap();
                    (c.len_utf8(), Entry::ok(&c.to_string()))
                }
            };
            out.push((base + pos, base + pos + len, e));
            pos += len;
        }
    }
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        let call = self.calls.len();
        self.calls.push(Call {
            left: req.left_context.to_string(),
            reading: req.reading.to_string(),
            fixed: req.fixed.to_vec(),
            right_context: req.right_context,
            detect: req.detect,
        });
        let mut toks = Vec::new();
        let mut start = 0;
        for f in req.fixed {
            self.tokens(&req.reading[start..f.end], start, &mut toks);
            start = f.end;
        }
        self.tokens(&req.reading[start..], start, &mut toks);
        let n = toks.len();
        let mut segments = Vec::new();
        for (i, (s, e, entry)) in toks.into_iter().enumerate() {
            let after = n - 1 - i;
            let mut surface = pick(&entry.surfaces, after);
            if let Some(f) = req.fixed.iter().find(|f| f.end == e)
                && let Some(fs) = &f.surface
            {
                surface = fs.clone();
            }
            segments.push(SegmentView {
                start: s,
                end: e,
                reading: req.reading[s..e].to_string(),
                surface,
                margin: pick(&entry.margins, after),
                agree: entry.agree,
                homophone_gap: entry.gap,
                unknown: entry.unknown,
                candidates: entry
                    .cands
                    .iter()
                    .map(|c| SpanCandidate { start: s, end: e, surface: c.clone() })
                    .collect(),
                unconstrained_differs: req.detect.then_some(entry.differs),
            });
        }
        if self.tamper_at == Some(call)
            && let Some(f) = req.fixed.iter().find(|f| f.surface.is_some())
        {
            let seg = segments.iter_mut().find(|s| s.end == f.end).unwrap();
            seg.surface = "改変".to_string();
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

fn with_hold(h: u8) -> SimConfig {
    let mut c = cfg();
    c.decision.hold = h;
    c
}

/// A sentence; each bunsetsu is (reading, gold surface). The gold surface defaults to
/// what the mock outputs for the plain tokens.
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

fn seg<'a>(log: &'a SimLog, sentence: u64, reading: &str) -> &'a SegmentRecord {
    log.segments
        .iter()
        .find(|s| s.sentence == sentence && s.reading == reading)
        .unwrap_or_else(|| panic!("no segment {reading} in sentence {sentence}: {:#?}", log.segments))
}

fn ka(n: usize) -> Vec<(&'static str, &'static str)> {
    vec![("か", "か"); n]
}

// ---------------------------------------------------------------- decided surfaces

#[test]
fn decided_surfaces_and_boundaries_are_pinned_in_requests() {
    let mut mock = Mock::new(&[
        ("あ", Entry::ok("A")),
        ("い", Entry::ok("I").margin(1.0)),
        ("う", Entry::ok("U")),
        ("え", Entry::ok("E")),
    ]);
    let s = sent(0, 0, false, &[("あ", "A"), ("い", "I"), ("う", "U"), ("え", "E")]);
    sim(&mut mock, &[s], &cfg());
    assert!(mock.calls[0].fixed.is_empty());
    assert_eq!(mock.calls[1].fixed, [FixedSpan { end: 3, surface: Some("A".into()) }]);
    assert_eq!(mock.calls[2].fixed, [FixedSpan { end: 3, surface: Some("A".into()) }]);
    // う was decided at step 2; い (pending, left of it) has its boundary pinned only.
    assert_eq!(
        mock.calls[3].fixed,
        [
            FixedSpan { end: 3, surface: Some("A".into()) },
            FixedSpan { end: 6, surface: None },
            FixedSpan { end: 9, surface: Some("U".into()) },
        ]
    );
    assert!(!mock.calls[0].detect);
    assert!(mock.calls[1].detect);
}

#[test]
fn a_changed_decided_surface_is_an_error() {
    let mut mock = Mock::new(&[("あ", Entry::ok("A"))]);
    mock.tamper_at = Some(2);
    let s = sent(0, 0, false, &[("あ", "A"), ("か", "か"), ("か", "か"), ("か。", "カ。")]);
    let err = run(&mut mock, &[s], &cfg(), &LearnedSets::default()).unwrap_err();
    assert!(format!("{err:#}").contains("決定済み"), "{err:#}");
}

#[test]
fn decided_surfaces_never_change_in_history() {
    let mut mock = Mock::new(&[("きしゃ", Entry::ok("記者").surfaces(&["記者", "汽車"]))]);
    let mut b = vec![("きしゃ", "汽車")];
    b.extend(ka(4));
    let log = sim(&mut mock, &[sent(0, 0, false, &b)], &cfg());
    let r = seg(&log, 0, "きしゃ");
    // Decided at once as 記者; the mock would later prefer 汽車, but the surface stays.
    assert_eq!(r.decided_step, Some(0));
    assert_eq!(r.surface, "記者");
    assert!(r.history.iter().all(|h| h.surface == "記者"));
}

// ---------------------------------------------------------------- waiting

#[test]
fn a_pending_segment_never_flushes_by_length() {
    let mut mock = Mock::new(&[("ぬ", Entry::ok("ヌ").margin(1.0))]);
    let mut b = vec![("ぬ", "ヌ")];
    b.extend(ka(29));
    let log = sim(&mut mock, &[sent(0, 0, false, &b)], &with_hold(1));
    assert_eq!(log.segments.len(), 30);
    for r in &log.segments {
        assert_eq!(r.flushed_step, 29, "{r:#?}");
        assert!(r.forced);
        assert_eq!(r.force_reason, Some(ForceReason::ParagraphEnd));
    }
    // The segments right of the pending one were decided early and waited.
    let right = &log.segments[1];
    assert_eq!(right.decided_step, Some(1));
    assert!(log.segments[0].decided_step.is_none());
    // Every request kept the whole preedit (nothing flushed).
    assert_eq!(mock.calls[29].reading.chars().count(), 30);
    assert!(mock.calls.iter().all(|c| c.left.is_empty()));

    // Contrast: with no pending segment the first one flushes after one input.
    let mut mock = Mock::new(&[]);
    let log = sim(&mut mock, &[sent(0, 0, false, &ka(30))], &with_hold(1));
    assert_eq!(log.segments[0].flushed_step, 1);
    assert!(!log.segments[0].forced);
}

#[test]
fn paragraph_change_flushes_everything_and_clears_the_left_context() {
    let mut mock = Mock::new(&[
        ("あ", Entry::ok("A")),
        ("い。", Entry::ok("I。").margin(1.0)),
        ("う", Entry::ok("U").margin(1.0)),
        ("え", Entry::ok("E")),
    ]);
    let ss = [
        sent(0, 0, false, &[("あ", "A"), ("い。", "I。")]),
        sent(1, 0, false, &[("う", "U")]),
        sent(2, 1, false, &[("え", "E"), ("か", "か")]),
    ];
    let log = sim(&mut mock, &ss, &cfg());
    // Same paragraph: the left context carries the flushed surfaces.
    assert_eq!(mock.calls[2].left, "AI。");
    // s1 ends its paragraph: flushed at its own (last) step, forced.
    let u = seg(&log, 1, "う");
    assert_eq!((u.flushed_step, u.forced, u.force_reason), (2, true, Some(ForceReason::ParagraphEnd)));
    // New paragraph: the left context is empty.
    assert_eq!(mock.calls[3].left, "");
    assert_eq!(mock.calls[4].left, "");
}

#[test]
fn context_break_flushes_everything_and_clears_the_left_context() {
    let mut mock = Mock::new(&[("あ", Entry::ok("A")), ("い", Entry::ok("I").margin(1.0))]);
    let ss = [sent(0, 0, false, &[("あ", "A"), ("い", "I")]), sent(1, 0, true, &[("か", "か"), ("か", "か")])];
    let log = sim(&mut mock, &ss, &cfg());
    for r in log.segments.iter().filter(|r| r.sentence == 0) {
        assert_eq!((r.flushed_step, r.forced, r.force_reason), (1, true, Some(ForceReason::ContextBreak)));
    }
    assert_eq!(mock.calls[2].left, "");
}

// ---------------------------------------------------------------- conditions

fn decided_step(entry: Entry, cfg: &SimConfig, learned: &LearnedSets) -> (Option<u64>, Vec<HoldReason>) {
    let mut mock = Mock::new(&[("ぬ", entry)]);
    let s = sent(0, 0, false, &[("ぬ", "ヌ"), ("か", "か"), ("か", "か"), ("か。", "カ。")]);
    let log = run(&mut mock, &[s], cfg, learned).expect("run");
    let r = seg(&log, 0, "ぬ");
    (r.decided_step, r.hold_reasons.clone())
}

#[test]
fn threshold_holds_and_can_be_lowered() {
    let e = Entry::ok("ヌ").margin(1.0);
    assert_eq!(decided_step(e.clone(), &cfg(), &LearnedSets::default()), (Some(3), vec![HoldReason::Threshold]));
    let mut c = cfg();
    c.decision.threshold_nats = 0.5;
    assert_eq!(decided_step(e, &c, &LearnedSets::default()), (Some(0), vec![]));
}

#[test]
fn homophones_wait_for_right_context_and_can_be_turned_off() {
    let e = Entry::ok("ヌ").gap(0.5);
    // On: held until one segment of right context, then decided.
    assert_eq!(decided_step(e.clone(), &cfg(), &LearnedSets::default()), (Some(1), vec![HoldReason::Homophones]));
    // A gap above the「有力」line does not hold.
    let mut c = cfg();
    c.decision.strong_nats = 0.25;
    assert_eq!(decided_step(e.clone(), &c, &LearnedSets::default()), (Some(0), vec![]));
    // Off: no hold.
    let mut c = cfg();
    c.conditions.homophones = false;
    assert_eq!(decided_step(e.clone(), &c, &LearnedSets::default()), (Some(0), vec![]));
    // Right context 0: the right context never contains a segment, so only the period decides.
    let mut c = cfg();
    c.decision.right_context = 0;
    assert_eq!(decided_step(e, &c, &LearnedSets::default()), (Some(3), vec![HoldReason::Homophones]));
}

#[test]
fn right_context_is_passed_to_the_judge() {
    for r in 0..=3u8 {
        let mut c = cfg();
        c.decision.right_context = r;
        let mut mock = Mock::new(&[]);
        sim(&mut mock, &[sent(0, 0, false, &ka(3))], &c);
        assert!(mock.calls.iter().all(|call| call.right_context == usize::from(r)), "r = {r}");
    }
}

#[test]
fn disagreement_holds_and_can_be_turned_off() {
    let e = Entry::ok("ヌ").disagree();
    assert_eq!(decided_step(e.clone(), &cfg(), &LearnedSets::default()), (Some(3), vec![HoldReason::Disagreement]));
    let mut c = cfg();
    c.conditions.disagreement = false;
    assert_eq!(decided_step(e, &c, &LearnedSets::default()), (Some(0), vec![]));
}

#[test]
fn unknown_word_holds_and_can_be_turned_off() {
    let e = Entry::ok("ヌ").unknown();
    assert_eq!(decided_step(e.clone(), &cfg(), &LearnedSets::default()), (Some(3), vec![HoldReason::UnknownWord]));
    let mut c = cfg();
    c.conditions.unknown_word = false;
    assert_eq!(decided_step(e, &c, &LearnedSets::default()), (Some(0), vec![]));
}

fn reselected_run(cfg: &SimConfig) -> SimLog {
    // The mock writes 記者 but the gold is 汽車: wrong in s0, so s1 holds きしゃ.
    let mut mock = Mock::new(&[("きしゃ", Entry::ok("記者"))]);
    let ss = [
        sent(0, 0, false, &[("きしゃ", "汽車"), ("か。", "カ。")]),
        sent(1, 0, false, &[("きしゃ", "汽車"), ("か", "か"), ("か。", "カ。")]),
    ];
    sim(&mut mock, &ss, cfg)
}

#[test]
fn reselected_readings_hold_from_the_next_sentence_and_can_be_turned_off() {
    let log = reselected_run(&cfg());
    let first = seg(&log, 0, "きしゃ");
    assert_eq!(first.decided_step, Some(0));
    assert!(!first.correct);
    let second = seg(&log, 1, "きしゃ");
    assert_eq!(second.decided_step, Some(4));
    assert_eq!(second.hold_reasons, [HoldReason::Reselected]);

    let mut c = cfg();
    c.conditions.reselected = false;
    let log = reselected_run(&c);
    let second = seg(&log, 1, "きしゃ");
    assert_eq!(second.decided_step, Some(2));
    assert!(second.hold_reasons.is_empty());
}

// ---------------------------------------------------------------- E10

#[test]
fn hold_n_flushes_on_the_nth_input_after_the_current_surface() {
    for n in 1..=3u8 {
        let c = with_hold(n);
        let mut mock = Mock::new(&[("あ", Entry::ok("A"))]);
        let mut b = vec![("あ", "A")];
        b.extend(ka(7));
        b.push(("か。", "カ。"));
        let log = sim(&mut mock, &[sent(0, 0, false, &b)], &c);
        let a = seg(&log, 0, "あ");
        assert_eq!(a.decided_step, Some(0));
        assert_eq!(a.flushed_step, u64::from(n), "hold {n}");
        assert!(!a.forced);
        // Not flushed at the (N-1)th input: the request of step N still has no left context.
        assert_eq!(mock.calls[usize::from(n)].left, "", "hold {n}");
        assert_eq!(mock.calls[usize::from(n) + 1].left, "A", "hold {n}");

        // Re-evaluation: 記者 at step 0, 汽車 at step 1 (still pending), decided at step 2.
        // The count starts at step 1, when the current surface began.
        let mut mock = Mock::new(&[(
            "きしゃ",
            Entry::ok("記者").surfaces(&["記者", "汽車"]).margins(&[1.0, 1.0, 10.0]),
        )]);
        let mut b = vec![("きしゃ", "汽車")];
        b.extend(ka(7));
        b.push(("か。", "カ。"));
        let log = sim(&mut mock, &[sent(0, 0, false, &b)], &c);
        let k = seg(&log, 0, "きしゃ");
        assert_eq!(k.decided_step, Some(2), "hold {n}");
        assert_eq!(k.flushed_step, 1 + u64::from(n).max(1), "hold {n}");
        let states: Vec<(u64, &str, SegState)> =
            k.history.iter().map(|h| (h.step, h.surface.as_str(), h.state)).collect();
        assert_eq!(
            states,
            [(0, "記者", SegState::Pending), (1, "汽車", SegState::Pending), (2, "汽車", SegState::Decided)]
        );
    }
}

// ---------------------------------------------------------------- E12

#[test]
fn every_period_decides_everything_and_flushes_at_the_next_input() {
    for p in ["。", "．", "？", "！", "?", "!"] {
        let mut mock = Mock::new(&[("ぬ", Entry::ok("ヌ").margin(1.0))]);
        let last = format!("か{p}");
        let gold_last = format!("カ{p}");
        let ss = [
            sent(0, 0, false, &[("ぬ", "ヌ"), ("か", "か"), (&last, &gold_last)]),
            sent(1, 0, false, &[("か", "か")]),
        ];
        let log = sim(&mut mock, &ss, &cfg());
        for r in log.segments.iter().filter(|r| r.sentence == 0) {
            assert_eq!(r.decided_step.map(|d| d <= 2), Some(true), "{p}: {r:#?}");
            assert_eq!((r.flushed_step, r.forced, r.force_reason), (3, true, Some(ForceReason::Period)), "{p}");
        }
        assert_eq!(seg(&log, 0, "ぬ").decided_step, Some(2), "{p}");
        // Still in the preedit at the period step's request; flushed before step 3's request.
        assert_eq!(mock.calls[2].left, "", "{p}");
        assert_eq!(mock.calls[3].left, format!("ヌかカ{p}"), "{p}");
        // Paragraph end with no next input: flushed at that point.
        let k = &log.segments.last().unwrap();
        assert_eq!((k.flushed_step, k.forced, k.force_reason), (3, true, Some(ForceReason::ParagraphEnd)), "{p}");
    }
}

#[test]
fn a_period_at_the_paragraph_end_flushes_at_once() {
    let mut mock = Mock::new(&[]);
    let log = sim(&mut mock, &[sent(0, 0, false, &[("か", "か"), ("か。", "カ。")])], &cfg());
    for r in &log.segments {
        assert_eq!((r.flushed_step, r.forced, r.force_reason), (1, true, Some(ForceReason::Period)));
    }
}

fn comma_run(comma: Comma) -> SimLog {
    let mut c = cfg();
    c.decision.comma = comma;
    let mut mock = Mock::new(&[("ぬ", Entry::ok("ヌ").margin(1.0))]);
    let ss = [
        sent(0, 0, false, &[("ぬ", "ヌ"), ("か、", "カ、"), ("か", "か"), ("か。", "カ。")]),
        sent(1, 0, false, &[("か", "か")]),
    ];
    sim(&mut mock, &ss, &c)
}

#[test]
fn comma_is_plain_or_a_period() {
    let log = comma_run(Comma::Plain);
    let n = seg(&log, 0, "ぬ");
    assert_eq!((n.decided_step, n.flushed_step, n.force_reason), (Some(3), 4, Some(ForceReason::Period)));

    let log = comma_run(Comma::Period);
    let n = seg(&log, 0, "ぬ");
    assert_eq!((n.decided_step, n.flushed_step, n.force_reason), (Some(1), 2, Some(ForceReason::Comma)));
    assert!(n.forced);
    let c = seg(&log, 0, "か、");
    assert_eq!((c.flushed_step, c.force_reason), (2, Some(ForceReason::Comma)));
}

// ---------------------------------------------------------------- logs

#[test]
fn segment_and_gold_records_carry_the_log_fields() {
    let mut mock = Mock::new(&[
        ("きょう", Entry::ok("京").margin(1.0)),
        ("きょうは", Entry::ok("今日は")),
        ("ねこが", Entry::ok("根子が").differs().cands(&["根子が", "猫が"])),
        ("いる。", Entry::ok("居る。")),
    ]);
    let s = sent(0, 0, false, &[("きょう", "今日"), ("は", "は"), ("ねこが", "猫が"), ("いる。", "居る。")]);
    let log = sim(&mut mock, &[s], &cfg());

    assert_eq!(log.segments.len(), 3);
    let k = &log.segments[0];
    assert_eq!((k.seg, k.start, k.end, k.reading.as_str()), (0, 0, 12, "きょうは"));
    assert_eq!(k.history.len(), 2);
    assert_eq!((k.decided_step, k.flushed_step), (Some(1), 3));
    assert_eq!((k.forced, k.force_reason), (true, Some(ForceReason::Period)));
    assert!(k.correct);
    let n = &log.segments[1];
    assert_eq!(n.surface, "根子が");
    assert!(!n.correct);
    assert!(n.detected_in_grace);
    assert_eq!(n.candidates.len(), 2);
    assert_eq!((n.candidates[1].start, n.candidates[1].end), (12, 21));

    assert_eq!(log.gold.len(), 4);
    let g: Vec<_> = log.gold.iter().map(|g| (g.index, g.output.as_str(), g.correct, g.boundary_ok)).collect();
    assert_eq!(
        g,
        [(0, "今日は", true, false), (1, "今日は", true, false), (2, "根子が", false, true), (3, "居る。", true, true)]
    );
    assert!(log.gold.iter().all(|g| g.forced && g.flushed_step == 3));
    assert!(log.gold[2].candidate_hit);
    assert!(!log.gold[0].candidate_hit);
    assert!(log.gold[2].detected_in_grace);
    assert!(!log.gold[3].detected_in_grace);
    assert_eq!(log.gold[0].file, "mock.txt");

    assert_eq!(log.steps.len(), 4);
    assert_eq!(log.steps.iter().map(|s| s.preedit_chars).collect::<Vec<_>>(), [3, 4, 7, 10]);
    assert!(log.steps.iter().all(|s| s.elapsed_us >= 5000 && !s.memo));
}

#[test]
fn extended_marks_segments_still_pending_after_hold_inputs() {
    let mut mock = Mock::new(&[("ぬ", Entry::ok("ヌ").margin(1.0))]);
    let log = sim(&mut mock, &[sent(0, 0, false, &[("ぬ", "ヌ"), ("か", "か"), ("か。", "カ。")])], &with_hold(1));
    assert!(seg(&log, 0, "ぬ").extended);
    assert!(log.gold[0].extended);
    assert!(!log.segments[1].extended);
    assert!(!log.gold[1].extended);
}

// ---------------------------------------------------------------- learned sets

#[test]
fn risky_readings_start_the_reselected_set() {
    let learned = LearnedSets { risky: ["ぬ".to_string()].into(), instant: Default::default() };
    assert_eq!(decided_step(Entry::ok("ヌ"), &cfg(), &learned), (Some(3), vec![HoldReason::Reselected]));
    assert_eq!(decided_step(Entry::ok("ヌ"), &cfg(), &LearnedSets::default()), (Some(0), vec![]));
}

#[test]
fn instant_readings_skip_threshold_and_homophones_only() {
    let learned = LearnedSets { risky: Default::default(), instant: ["ぬ".to_string()].into() };
    let none = LearnedSets::default();
    let weak = Entry::ok("ヌ").margin(1.0).gap(0.5);
    assert_eq!(decided_step(weak.clone(), &cfg(), &learned), (Some(0), vec![]));
    assert_ne!(decided_step(weak.clone(), &cfg(), &none).0, Some(0));
    assert_eq!(
        decided_step(weak.clone().disagree(), &cfg(), &learned),
        (Some(3), vec![HoldReason::Disagreement])
    );
    assert_eq!(decided_step(weak.clone().unknown(), &cfg(), &learned), (Some(3), vec![HoldReason::UnknownWord]));
    let both = LearnedSets { risky: ["ぬ".to_string()].into(), instant: ["ぬ".to_string()].into() };
    assert_eq!(decided_step(weak, &cfg(), &both), (Some(3), vec![HoldReason::Reselected]));
}

// ---------------------------------------------------------------- configuration

fn write_config(dir: &tempfile::TempDir, text: &str) -> std::path::PathBuf {
    let p = dir.path().join("c.toml");
    std::fs::write(&p, text).unwrap();
    p
}

const BASE: &str = r#"
model = "small"
[decision]
threshold_nats = 2.5
strong_nats = 1.0
hold = 2
right_context = 1
comma = "period"
[conditions]
homophones = false
reselected = true
disagreement = false
unknown_word = true
[candidates]
nbest = 7
segment_k = 3
[learn]
instant_min_count = 4
"#;

#[test]
fn config_loads_the_default_file_and_every_knob() {
    let d = SimConfig::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/config/default.toml")))
        .expect("default config");
    assert_eq!(d.model, Model::Xsmall);
    assert_eq!(d.decision, Decision { threshold_nats: 3.0, strong_nats: 1.39, hold: 3, right_context: 3, comma: Comma::Plain });
    assert!(d.provenance.contains_key("threshold_nats"));

    let dir = tempfile::tempdir().unwrap();
    let c = SimConfig::load(&write_config(&dir, BASE)).expect("custom config");
    assert_eq!(c.model, Model::Small);
    assert_eq!(c.decision, Decision { threshold_nats: 2.5, strong_nats: 1.0, hold: 2, right_context: 1, comma: Comma::Period });
    assert_eq!(c.conditions, Conditions { homophones: false, reselected: true, disagreement: false, unknown_word: true });
    assert_eq!((c.candidates.nbest, c.candidates.segment_k, c.learn.instant_min_count), (7, 3, 4));
    let o = c.engine_options();
    assert_eq!((o.nbest, o.segment_k), (7, 3));
}

#[test]
fn config_rejects_out_of_range_values() {
    let dir = tempfile::tempdir().unwrap();
    for (from, to) in [
        ("hold = 2", "hold = 0"),
        ("hold = 2", "hold = 5"),
        ("right_context = 1", "right_context = 4"),
        ("right_context = 1", "right_context = -1"),
        ("comma = \"period\"", "comma = \"semicolon\""),
        ("model = \"small\"", "model = \"large\""),
        ("threshold_nats = 2.5", "threshold_nats = -1.0"),
        ("nbest = 7", "nbest = 0"),
    ] {
        let text = BASE.replace(from, to);
        assert_ne!(text, BASE);
        assert!(SimConfig::load(&write_config(&dir, &text)).is_err(), "{to} should be rejected");
    }
    for r in 0..=3 {
        let text = BASE.replace("right_context = 1", &format!("right_context = {r}"));
        assert!(SimConfig::load(&write_config(&dir, &text)).is_ok(), "right_context {r}");
    }
    // sekkai-rule `check_hold`: 1..=4 (sekkai M005 E5).
    for h in 1..=4 {
        let text = BASE.replace("hold = 2", &format!("hold = {h}"));
        assert!(SimConfig::load(&write_config(&dir, &text)).is_ok(), "hold {h}");
    }
}
