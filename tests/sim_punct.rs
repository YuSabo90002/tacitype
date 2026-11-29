//! sekkai M005 SC7, E9, E10: punctuation under `punct = "attach"` on the M003 keystroke
//! path, with a mock judge (no assets), for each counting `gold`, `eng` and `stable:3`.
//!
//! - (a) A segment that is only 「、」 is not counted as an input segment to the right
//!   (side by side with `count`, where it is).
//! - (b) When the preceding segment flushes, 「、」 flushes with it and never stays alone
//!   at the head of the preedit.
//! - Consecutive 「、、」「、。」 all join the preceding segment; punctuation with no
//!   preceding segment flushes at once with `force_reason = "punct"`; with 「！？」 the
//!   period's flush (up to 「！」) goes first and 「？」 flushes at once; the output text
//!   is the same as with `count`; 「・」「…」 stay segments.
//!
//! The gold bunsetsu carry their punctuation at their end, as prep makes them
//! (src/corpus/bunsetsu.rs). Under `gold` the right count is the complete gold
//! bunsetsu, so a punctuation-only engine segment is never a counted unit; what (a)
//! fixes there is that it is no flush unit either.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::time::Duration;

use tacitype::assets::Model;
use tacitype::corpus::{GoldBunsetsu, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate, attach_punct, is_punct};
use tacitype::sim::{
    Candidates, Comma, Conditions, Counting, Decision, ForceReason, Learn, LearnedSets, Punct, RightReading, Rule,
    SimConfig, SimLog, Step, install_romaji, run,
};

// ---------------------------------------------------------------- mock judge

/// Where the mock engine puts punctuation.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// Every punctuation character is a segment of its own.
    Alone,
    /// A run of punctuation goes to the head of the next segment; a run at the end of
    /// the reading is a segment of its own (what the engine does with 「、」).
    Head,
}

/// One segment per character (except where `Place` merges punctuation), the surface
/// is the reading, every margin 10.0.
struct Mock {
    place: Place,
    calls: Vec<String>,
}

fn view(start: usize, reading: &str) -> SegmentView {
    SegmentView {
        start,
        end: start + reading.len(),
        reading: reading.to_string(),
        surface: reading.to_string(),
        margin: 10.0,
        agree: true,
        homophone_gap: f64::INFINITY,
        unknown: false,
        candidates: Vec::new(),
        unconstrained_differs: None,
    }
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.calls.push(req.reading.to_string());
        let mut segments = Vec::new();
        let mut head: Option<usize> = None;
        for (i, ch) in req.reading.char_indices() {
            let end = i + ch.len_utf8();
            if is_punct(ch) && self.place == Place::Head {
                head.get_or_insert(i);
                continue;
            }
            let start = head.take().unwrap_or(i);
            segments.push(view(start, &req.reading[start..end]));
        }
        if let Some(h) = head {
            for (i, ch) in req.reading[h..].char_indices() {
                segments.push(view(h + i, &ch.to_string()));
            }
        }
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

fn stable3() -> Counting {
    Counting::Stable(NonZeroU32::new(3).unwrap())
}

const COUNTINGS: [fn() -> Counting; 3] = [|| Counting::Gold, || Counting::Eng, stable3];

fn cfg(counting: Counting, punct: Punct) -> SimConfig {
    SimConfig {
        model: Model::Xsmall,
        step: Step::Keystroke,
        rule: Rule::M003,
        right_reading: RightReading::Preedit,
        counting,
        punct,
        decision: Decision { threshold_nats: 3.0, strong_nats: 1.39, hold: 3, right_context: 3, comma: Comma::Plain },
        conditions: Conditions { homophones: true, reselected: true, disagreement: true, unknown_word: true },
        candidates: Candidates { nbest: 10, segment_k: 5 },
        learn: Learn { instant_min_count: 2 },
        provenance: BTreeMap::new(),
    }
}

/// A sentence; each bunsetsu is (reading, keys). The gold surface is the reading.
fn sent(bunsetsu: &[(&str, &str)]) -> Sentence {
    Sentence {
        file: "mock.txt".to_string(),
        index: 0,
        paragraph: 0,
        context_break: false,
        text: bunsetsu.iter().map(|b| b.0).collect(),
        bunsetsu: bunsetsu
            .iter()
            .map(|(r, k)| GoldBunsetsu { surface: r.to_string(), reading: r.to_string(), keys: k.to_string() })
            .collect(),
    }
}

fn sim(place: Place, s: &Sentence, counting: Counting, punct: Punct) -> SimLog {
    install_romaji(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv"))
        .expect("install config/romaji.tsv");
    let mut mock = Mock { place, calls: Vec::new() };
    let log = run(&mut mock, std::slice::from_ref(s), &cfg(counting, punct), &LearnedSets::default()).expect("sim");
    // The reading the judge gets is the preedit, punctuation included, in both modes.
    for (c, row) in mock.calls.iter().zip(log.steps.iter().filter(|r| r.judged == Some(true))) {
        assert_eq!(Some(c.as_str()), row.kana.as_deref(), "{punct:?}");
    }
    log
}

/// The log without its time column (`elapsed_us` varies between identical runs).
fn untimed(mut log: SimLog) -> SimLog {
    for r in &mut log.steps {
        r.elapsed_us = 0;
    }
    log
}

fn readings(log: &SimLog) -> Vec<&str> {
    log.segments.iter().map(|s| s.reading.as_str()).collect()
}

fn output(log: &SimLog) -> String {
    log.segments.iter().map(|s| s.surface.as_str()).collect()
}

/// Step at which the segment with this reading flushed, and whether it was forced.
fn flushed(log: &SimLog, reading: &str) -> (u64, bool, Option<ForceReason>) {
    let s = log
        .segments
        .iter()
        .find(|s| s.reading == reading)
        .unwrap_or_else(|| panic!("no segment {reading}: {:?}", readings(log)));
    (s.flushed_step, s.forced, s.force_reason)
}

/// か | き、 | く | け | こ | さ, keys k a k i , k u k e k o s a (kana at steps 1, 3, 4,
/// 6, 8, 10, 12).
fn comma_sentence() -> Sentence {
    sent(&[("か", "ka"), ("き、", "ki,"), ("く", "ku"), ("け", "ke"), ("こ", "ko"), ("さ", "sa")])
}

// ---------------------------------------------------------------- (a)

#[test]
fn a_a_comma_only_segment_is_not_counted_to_the_right() {
    let s = comma_sentence();
    // (counting, step か flushes with count, with attach). With count the engine's
    // 「、」 segment is one of the segments right of か; with attach it is part of き、.
    //
    // eng at step 8 (かき、くけ): count [か][き][、][く][け] gives か 3 → flush;
    //   attach [か][き、][く][け] gives 2, and か waits for こ at step 10.
    // stable:3 at step 10: count き(4) 、(3) く(2) survive, け(1) not → 3 → flush;
    //   attach き、(4) く(2) survive, け(1) not → 2; at step 12 3 → flush.
    // gold counts complete gold bunsetsu (き、 is one), so か flushes at step 8 either
    //   way; the 「、」 segment itself is a flush unit only with count.
    for (counting, with_count, with_attach) in [(Counting::Gold, 8, 8), (Counting::Eng, 8, 10), (stable3(), 10, 12)] {
        let c = sim(Place::Alone, &s, counting, Punct::Count);
        let a = sim(Place::Alone, &s, counting, Punct::Attach);
        assert_eq!(flushed(&c, "か"), (with_count, false, None), "{counting} count {:?}", c.segments);
        assert_eq!(flushed(&a, "か"), (with_attach, false, None), "{counting} attach {:?}", a.segments);
        assert!(readings(&c).contains(&"、"), "{counting}: count keeps the comma segment {:?}", readings(&c));
        assert!(!readings(&a).contains(&"、"), "{counting}: attach leaves no comma segment {:?}", readings(&a));
        assert!(readings(&a).contains(&"き、"), "{counting} {:?}", readings(&a));
        // The recorded right_done stays the gold count (き、 is one complete bunsetsu).
        let fr = |log: &SimLog| {
            log.steps.iter().flat_map(|r| r.flushes.iter().flatten()).find(|f| f.start == 0).cloned().unwrap()
        };
        if counting == Counting::Gold {
            assert_eq!((fr(&c).right_done, fr(&a).right_done), (3, 3), "{counting}");
        }
        assert_eq!(output(&c), output(&a), "{counting}: the output text does not change");
    }
}

#[test]
fn a_stable_1_counts_the_same_as_eng() {
    let s = comma_sentence();
    for place in [Place::Alone, Place::Head] {
        for punct in [Punct::Attach, Punct::Count] {
            let e = sim(place, &s, Counting::Eng, punct);
            let one = sim(place, &s, Counting::Stable(NonZeroU32::MIN), punct);
            assert_eq!(untimed(e), untimed(one), "{place:?} {punct:?}");
        }
    }
}

// ---------------------------------------------------------------- (b)

#[test]
fn b_the_comma_flushes_with_the_preceding_segment_and_never_stays_alone() {
    // か | き、 | く | け | こ | さ | し | す | せ: long enough for き to flush by the rule
    // under every counting.
    let s = sent(&[
        ("か", "ka"),
        ("き、", "ki,"),
        ("く", "ku"),
        ("け", "ke"),
        ("こ", "ko"),
        ("さ", "sa"),
        ("し", "si"),
        ("す", "su"),
        ("せ", "se"),
    ]);
    for counting in COUNTINGS.map(|f| f()) {
        // count, with the engine putting 「、」 at the head of the next segment: き flushes
        // by the rule and 「、」 stays in the preedit, at its head (the reported bug).
        let c = sim(Place::Head, &s, counting, Punct::Count);
        let (ki_step, ki_forced, _) = flushed(&c, "き");
        assert!(!ki_forced, "{counting}: {:?}", c.segments);
        let (comma_step, _, _) = flushed(&c, "、く");
        assert!(ki_step < comma_step, "{counting}: count leaves 「、」 behind ({ki_step} < {comma_step})");

        for place in [Place::Head, Place::Alone] {
            let a = sim(place, &s, counting, Punct::Attach);
            assert!(
                a.steps.iter().all(|r| !r.kana.as_deref().is_some_and(|k| k.starts_with('、'))),
                "{counting} {place:?}: 「、」 never stays alone in the preedit {:?}",
                a.steps.iter().map(|r| r.kana.clone()).collect::<Vec<_>>()
            );
            let ki = a.segments.iter().find(|r| r.start == 3).expect("segment at き");
            assert_eq!((ki.reading.as_str(), ki.surface.as_str(), ki.end), ("き、", "き、", 9), "{counting} {place:?}");
            assert!(!ki.forced, "{counting} {place:?}: き、 flushes by the rule {ki:?}");
            assert!(a.segments.iter().all(|r| r.force_reason != Some(ForceReason::Punct)), "{counting} {place:?}");
            assert_eq!(output(&a), output(&c), "{counting} {place:?}");
        }
    }
}

// ---------------------------------------------------------------- E9

#[test]
fn e9_consecutive_punctuation_all_joins_the_preceding_segment() {
    // か | き、、 | く | け | こ | さ, and か | き、。 | く | け | こ | さ (「。」 forces the
    // flush at the next input).
    for (gold, keys) in [("き、、", "ki,,"), ("き、。", "ki,.")] {
        let s = sent(&[("か", "ka"), (gold, keys), ("く", "ku"), ("け", "ke"), ("こ", "ko"), ("さ", "sa")]);
        for counting in COUNTINGS.map(|f| f()) {
            for place in [Place::Alone, Place::Head] {
                let a = sim(place, &s, counting, Punct::Attach);
                let c = sim(place, &s, counting, Punct::Count);
                assert!(readings(&a).contains(&gold), "{gold} {counting} {place:?}: {:?}", readings(&a));
                assert!(
                    a.segments.iter().all(|r| !r.reading.chars().all(is_punct)),
                    "{gold} {counting} {place:?}: {:?}",
                    readings(&a)
                );
                if place == Place::Alone {
                    assert!(readings(&c).iter().any(|r| r.chars().all(is_punct)), "{gold} {counting} {place:?}");
                }
                assert_eq!(output(&a), output(&c), "{gold} {counting} {place:?}");
            }
        }
    }
}

#[test]
fn e9_punctuation_with_no_preceding_segment_flushes_at_once() {
    // か | き！？ | く: 「！」 is a period, so everything up to it flushes at the next
    // keystroke (「?」); then 「？」 is the whole preedit with nothing to join, and it
    // flushes at once, forced with force_reason "punct".
    // Keys k a k i ! ? k u: kana at 1, 3, 4 (！), 5 (？), 7.
    let s = sent(&[("か", "ka"), ("き！？", "ki!?"), ("く", "ku")]);
    for counting in COUNTINGS.map(|f| f()) {
        for place in [Place::Alone, Place::Head] {
            let a = sim(place, &s, counting, Punct::Attach);
            assert_eq!(readings(&a), ["か", "き！", "？", "く"], "{counting} {place:?}");
            assert_eq!(flushed(&a, "き！"), (5, true, Some(ForceReason::Period)), "{counting} {place:?}");
            assert_eq!(flushed(&a, "？"), (5, true, Some(ForceReason::Punct)), "{counting} {place:?}");
            let q = a.segments.iter().find(|r| r.reading == "？").unwrap();
            assert_eq!(q.decided_step, Some(5));
            // The period's flush comes first, then the punctuation's, on the same row.
            let row = a.steps.iter().find(|r| r.step == 5).unwrap();
            let starts: Vec<usize> = row.flushes.iter().flatten().map(|f| f.start).collect();
            assert_eq!(starts, [0, 3, 9], "{counting} {place:?}");
            assert!(row.flushes.iter().flatten().all(|f| f.forced));
            assert_eq!(a.steps.iter().find(|r| r.step == 6).unwrap().kana.as_deref(), Some(""));

            let c = sim(place, &s, counting, Punct::Count);
            assert!(c.segments.iter().all(|r| r.force_reason != Some(ForceReason::Punct)));
            assert_eq!(output(&a), output(&c), "{counting} {place:?}");
            assert_eq!(output(&a), "かき！？く");
        }
    }
}

// ---------------------------------------------------------------- E10

#[test]
fn e10_nakaguro_and_ellipsis_stay_segments() {
    // か | き・ | く… | け | こ | さ: 「・」「…」 are not punctuation (E10).
    let s = sent(&[("か", "ka"), ("き・", "ki/"), ("く…", "kuz."), ("け", "ke"), ("こ", "ko"), ("さ", "sa")]);
    for counting in COUNTINGS.map(|f| f()) {
        let a = sim(Place::Alone, &s, counting, Punct::Attach);
        let c = sim(Place::Alone, &s, counting, Punct::Count);
        assert!(readings(&a).contains(&"・"), "{counting} {:?}", readings(&a));
        assert!(readings(&a).contains(&"…"), "{counting} {:?}", readings(&a));
        assert_eq!(untimed(a), untimed(c), "{counting}: attach changes nothing without the six characters");
    }
    // The shared function on its own: 「・」「…」 and half-width ?, ! are not moved.
    for p in ["・", "…", "?", "!", ",", "."] {
        let segs = vec![view(0, "か"), view(3, p), view(3 + p.len(), "き")];
        assert_eq!(attach_punct(&segs).segments, segs, "{p}");
    }
}

// ---------------------------------------------------------------- scope

#[test]
fn attach_takes_effect_on_the_m003_keystroke_path_only() {
    let s = comma_sentence();
    install_romaji(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config/romaji.tsv")).unwrap();
    for (step, rule) in [(Step::Keystroke, Rule::M002), (Step::Bunsetsu, Rule::M003), (Step::Bunsetsu, Rule::M002)] {
        let mut logs = Vec::new();
        for punct in [Punct::Attach, Punct::Count] {
            let mut c = cfg(Counting::Gold, punct);
            c.step = step;
            c.rule = rule;
            let mut mock = Mock { place: Place::Alone, calls: Vec::new() };
            logs.push(run(&mut mock, std::slice::from_ref(&s), &c, &LearnedSets::default()).unwrap());
        }
        assert!(readings(&logs[0]).contains(&"、"), "{step:?} {rule:?}");
        let [a, c] = <[SimLog; 2]>::try_from(logs).unwrap();
        assert_eq!(untimed(a), untimed(c), "{step:?} {rule:?}");
    }
}
