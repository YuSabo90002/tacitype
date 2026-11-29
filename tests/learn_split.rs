//! History learning without assets: the E8 split, the two sets, and that the
//! learning effect is measured on the second half only (SC7, SC11), with a mock judge.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use tacitype::assets::Model;
use tacitype::corpus::{GoldBunsetsu, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::eval::metrics::{METRICS_HEADER, compute};
use tacitype::learn::{build_sets, compare_csv, run_learning, sets_json, split_point};
use tacitype::sim::{Rule, RightReading, Step, Candidates, Comma, Conditions, Decision, HoldReason, Learn, LearnedSets, SimConfig};

// ---------------------------------------------------------------- mock judge

/// Longest-match tokens of a fixed lexicon: reading → (surface, margin). Other
/// characters become one-character tokens written as themselves with a high margin.
struct Mock {
    lex: BTreeMap<String, (String, f64)>,
    calls: usize,
}

impl Mock {
    fn new(entries: &[(&str, &str, f64)]) -> Mock {
        let lex = entries.iter().map(|(r, s, m)| (r.to_string(), (s.to_string(), *m))).collect();
        Mock { lex, calls: 0 }
    }

    fn tokens(&self, chunk: &str, base: usize, out: &mut Vec<(usize, usize, String, f64)>) {
        let mut pos = 0;
        while pos < chunk.len() {
            let rest = &chunk[pos..];
            let best = self.lex.keys().filter(|k| rest.starts_with(k.as_str())).max_by_key(|k| k.len());
            let (len, surface, margin) = match best {
                Some(k) => (k.len(), self.lex[k].0.clone(), self.lex[k].1),
                None => {
                    let c = rest.chars().next().unwrap();
                    (c.len_utf8(), c.to_string(), 10.0)
                }
            };
            out.push((base + pos, base + pos + len, surface, margin));
            pos += len;
        }
    }
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.calls += 1;
        let mut toks = Vec::new();
        let mut start = 0;
        for f in req.fixed {
            self.tokens(&req.reading[start..f.end], start, &mut toks);
            start = f.end;
        }
        self.tokens(&req.reading[start..], start, &mut toks);
        let segments = toks
            .into_iter()
            .map(|(s, e, surface, margin)| {
                let surface = req
                    .fixed
                    .iter()
                    .find(|f| f.end == e)
                    .and_then(|f| f.surface.clone())
                    .unwrap_or(surface);
                SegmentView {
                    start: s,
                    end: e,
                    reading: req.reading[s..e].to_string(),
                    surface,
                    margin,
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

/// A sentence, each in its own paragraph; each bunsetsu is (reading, gold surface).
fn sent(index: u64, bunsetsu: &[(&str, &str)]) -> Sentence {
    Sentence {
        file: "mock.txt".to_string(),
        index,
        paragraph: index,
        context_break: false,
        text: bunsetsu.iter().map(|b| b.1).collect(),
        bunsetsu: bunsetsu
            .iter()
            .map(|(r, s)| GoldBunsetsu { surface: s.to_string(), reading: r.to_string(), keys: String::new() })
            .collect(),
    }
}

/// Sentences with these gold-bunsetsu counts (each bunsetsu is 「か」).
fn sized(counts: &[usize]) -> Vec<Sentence> {
    counts
        .iter()
        .enumerate()
        .map(|(i, &n)| sent(i as u64, &vec![("か", "か"); n]))
        .collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

// ---------------------------------------------------------------- E8

#[test]
fn split_is_after_the_sentence_where_the_cumulative_count_reaches_half() {
    // Even total 10: cumulative 3, 6 → 2 × 6 ≥ 10 at the second sentence.
    assert_eq!(split_point(&sized(&[3, 3, 4])), 2);
    // Even total 8, exactly half at a sentence end: 4 → 2 × 4 = 8.
    assert_eq!(split_point(&sized(&[2, 2, 2, 2])), 2);
    assert_eq!(split_point(&sized(&[4, 1, 3])), 1);
    // Odd total 9: cumulative 2, 4 (8 < 9), 6 (12 ≥ 9).
    assert_eq!(split_point(&sized(&[2, 2, 2, 3])), 3);
    // Odd total 7: half falls inside the sentence of 5; it is not split.
    assert_eq!(split_point(&sized(&[1, 5, 1])), 2);
    // A first sentence holding more than half closes the first half by itself.
    assert_eq!(split_point(&sized(&[9, 1, 1])), 1);
}

#[test]
fn split_handles_empty_and_single_sentence_corpora() {
    assert_eq!(split_point(&[]), 0);
    assert_eq!(split_point(&sized(&[5])), 1);
    assert_eq!(split_point(&sized(&[1, 1])), 1);
}

#[test]
fn empty_halves_are_shown_in_sets_json() {
    let mut mock = Mock::new(&[]);
    let o = run_learning(&mut mock, &[], &cfg()).unwrap();
    let j = sets_json(&o);
    assert_eq!(j["split_after_index"], serde_json::Value::Null);
    assert_eq!(j["first_half_sentences"], 0);
    assert_eq!(j["second_half_sentences"], 0);

    let ss = sized(&[3]);
    let o = run_learning(&mut mock, &ss, &cfg()).unwrap();
    let j = sets_json(&o);
    assert_eq!(j["split_after_index"], 0);
    assert_eq!(j["first_half_sentences"], 1);
    assert_eq!(j["second_half_sentences"], 0);
    assert!(o.off.gold.is_empty() && o.on.gold.is_empty());
    assert_eq!(compute(&o.on, 0).gold_bunsetsu, 0);
}

// ---------------------------------------------------------------- sets

/// The mock writes 記者 for きしゃ (gold 汽車: wrong), 橋 for はし with a low margin,
/// and 雨 for あめ with a high margin.
fn mock() -> Mock {
    Mock::new(&[("きしゃ", "記者", 10.0), ("はし", "橋", 1.0), ("あめ", "雨", 10.0), ("ゆき", "雪", 10.0)])
}

fn corpus() -> Vec<Sentence> {
    vec![
        // First half: 10 gold bunsetsu.
        sent(0, &[("きしゃ", "汽車"), ("はし", "橋"), ("あめ", "雨"), ("。", "。")]),
        sent(1, &[("あめ", "雨"), ("ゆき", "雪"), ("か", "か")]),
        sent(2, &[("はし", "橋"), ("あめ", "雨"), ("。", "。")]),
        // Second half: 10 gold bunsetsu.
        sent(3, &[("きしゃ", "汽車"), ("か", "か"), ("か", "か"), ("か", "か"), ("。", "。")]),
        sent(4, &[("はし", "橋"), ("ゆき", "雪"), ("か", "か"), ("か", "か"), ("。", "。")]),
    ]
}

#[test]
fn sets_come_from_the_first_half_run() {
    let ss = corpus();
    let c = cfg();
    let o = run_learning(&mut mock(), &ss, &c).unwrap();
    assert_eq!(o.first_len, 3);
    assert_eq!(o.split_after_index, Some(2));
    assert!(o.first.segments.iter().all(|r| r.sentence <= 2), "{:#?}", o.first.segments);
    // きしゃ was decided wrong in the first half.
    assert_eq!(o.sets.risky, set(&["きしゃ"]));
    // Decided at least twice and never wrong: あめ (3), はし (2, by the periods), 。 (2);
    // ゆき and か only once each.
    assert_eq!(o.sets.instant, set(&["。", "あめ", "はし"]));
    assert!(o.sets.risky.is_disjoint(&o.sets.instant));

    let mut higher = c.clone();
    higher.learn.instant_min_count = 3;
    assert_eq!(build_sets(&o.first, 3).instant, set(&["あめ"]));
    let o3 = run_learning(&mut mock(), &ss, &higher).unwrap();
    assert_eq!(o3.sets.instant, set(&["あめ"]));
}

#[test]
fn learn_off_starts_empty_and_learn_on_starts_from_the_sets() {
    let o = run_learning(&mut mock(), &corpus(), &cfg()).unwrap();
    let first_of = |log: &tacitype::sim::SimLog, sentence: u64, reading: &str| {
        log.segments.iter().find(|r| r.sentence == sentence && r.reading == reading).unwrap().clone()
    };
    // Risky: learn_on holds きしゃ at its first second-half occurrence; learn_off does not.
    let off = first_of(&o.off, 3, "きしゃ");
    let on = first_of(&o.on, 3, "きしゃ");
    assert!(!off.hold_reasons.contains(&HoldReason::Reselected), "{off:?}");
    assert_eq!(off.decided_step, Some(0));
    assert!(on.hold_reasons.contains(&HoldReason::Reselected), "{on:?}");
    assert!(on.forced);
    // Instant: はし skips the threshold in learn_on only.
    let off = first_of(&o.off, 4, "はし");
    let on = first_of(&o.on, 4, "はし");
    assert!(off.hold_reasons.contains(&HoldReason::Threshold), "{off:?}");
    assert!(on.hold_reasons.is_empty(), "{on:?}");
    assert!(!on.forced, "{on:?}");
    // Both sides add wrong readings at sentence ends the same way: きしゃ is wrong in
    // sentence 3 of learn_off, so learn_off holds it if it appears again.
    let again = vec![
        sent(0, &[("きしゃ", "汽車"), ("か", "か")]),
        sent(1, &[("きしゃ", "汽車"), ("か", "か")]),
    ];
    let log = tacitype::sim::run(&mut mock(), &again, &cfg(), &LearnedSets::default()).unwrap();
    assert!(first_of(&log, 1, "きしゃ").hold_reasons.contains(&HoldReason::Reselected));
}

// ---------------------------------------------------------------- SC11

#[test]
fn the_effect_is_measured_on_the_second_half_only() {
    let ss = corpus();
    let c = cfg();
    let o = run_learning(&mut mock(), &ss, &c).unwrap();
    let second: Vec<u64> = ss[o.first_len..].iter().map(|s| s.index).collect();
    let second_gold: usize = ss[o.first_len..].iter().map(|s| s.bunsetsu.len()).sum();
    assert_eq!(second, [3, 4]);
    assert_eq!(second_gold, 10);
    for log in [&o.off, &o.on] {
        assert_eq!(log.gold.len(), second_gold);
        assert!(log.gold.iter().all(|g| second.contains(&g.sentence)), "{:#?}", log.gold);
        assert!(log.segments.iter().all(|r| second.contains(&r.sentence)));
        assert!(log.steps.iter().all(|s| second.contains(&s.sentence)));
        assert_eq!(log.steps.len(), second_gold);
    }

    let off = compute(&o.off, 7);
    let on = compute(&o.on, 7);
    let csv = compare_csv(&c, &off, &on);
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], METRICS_HEADER);
    let col = |name: &str| METRICS_HEADER.split(',').position(|h| h == name).unwrap();
    for (line, label) in lines[1..].iter().zip(["learn_off", "learn_on"]) {
        let f: Vec<&str> = line.split(',').collect();
        assert_eq!(f[col("label")], label);
        assert_eq!(f[col("gold_bunsetsu")], second_gold.to_string());
        assert_eq!(f[col("excluded_sentences")], "7");
    }
    // The learning changes the second half's numbers: はし commits early only with it,
    // and きしゃ is no longer committed early (wrong) with it.
    assert!(on.early_flushed != off.early_flushed || on.early_wrong != off.early_wrong);
    assert!(on.early_wrong < off.early_wrong, "off {off:?} on {on:?}");
}
