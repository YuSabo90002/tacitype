//! The keystroke driver of `sim::run`, checked with a mock judge (no assets).
//! SC1, E1, E2, E3 and the hold clock (SYNTHESIS § 打鍵単位での保留数・延長の数え方).
//!
//! Every test installs `config/romaji.tsv` first; no test installs another table.

use std::collections::BTreeMap;
use std::time::Duration;

use tacitype::assets::Model;
use tacitype::corpus::{GoldBunsetsu, Sentence};
use tacitype::engine::{Judge, Request, Response, SegmentView, SpanCandidate};
use tacitype::sim::{Rule, RightReading, 
    Candidates, Comma, Conditions, Decision, ForceReason, HoldReason, Learn, LearnedSets, SegmentRecord, SimConfig,
    SimLog, Step, StepRecord, install_romaji, run,
};

// ---------------------------------------------------------------- mock judge

/// One segment per character; the margin of a character comes from `margins`
/// (10.0 when absent), so a listed character can be kept pending.
struct Mock {
    margins: BTreeMap<char, f64>,
    readings: Vec<String>,
}

impl Mock {
    fn new(margins: &[(char, f64)]) -> Mock {
        Mock { margins: margins.iter().copied().collect(), readings: Vec::new() }
    }
}

impl Judge for Mock {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.readings.push(req.reading.to_string());
        let mut segments = Vec::new();
        for (i, ch) in req.reading.char_indices() {
            let end = i + ch.len_utf8();
            let surface = req
                .fixed
                .iter()
                .find(|f| f.end == end)
                .and_then(|f| f.surface.clone())
                .unwrap_or_else(|| ch.to_string());
            segments.push(SegmentView {
                start: i,
                end,
                reading: ch.to_string(),
                surface,
                margin: self.margins.get(&ch).copied().unwrap_or(10.0),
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

fn sim(mock: &mut Mock, sentences: &[Sentence], hold: u8) -> SimLog {
    install();
    run(mock, sentences, &cfg(hold), &LearnedSets::default()).expect("sim run")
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

fn view(r: &StepRecord) -> (&str, &str, &str, bool) {
    (
        r.key.as_deref().expect("key"),
        r.kana.as_deref().expect("kana"),
        r.pending.as_deref().expect("pending"),
        r.judged.expect("judged"),
    )
}

/// Common checks of every keystroke log: one row per keystroke with consecutive step
/// numbers, one judge call per judged row and none otherwise, and no ASCII reading.
fn check_log(mock: &Mock, log: &SimLog, sentences: &[Sentence]) {
    let total: usize = sentences.iter().flat_map(|s| &s.bunsetsu).map(|b| b.keys.chars().count()).sum();
    assert_eq!(log.steps.len(), total);
    for (i, r) in log.steps.iter().enumerate() {
        assert_eq!(r.step, i as u64);
        let (_, kana, _, judged) = view(r);
        assert_eq!(r.preedit_chars, kana.chars().count(), "{r:?}");
        assert!(r.preedit_keys.is_some(), "{r:?}");
        if !judged {
            assert_eq!(r.elapsed_us, 0, "{r:?}");
        }
    }
    let judged = log.steps.iter().filter(|r| r.judged == Some(true)).count();
    assert_eq!(mock.readings.len(), judged, "the judge is called exactly at the judged keystrokes");
    for reading in &mock.readings {
        assert!(!reading.chars().any(|c| c.is_ascii()), "unconverted romaji reached the engine: {reading:?}");
    }
    let judged_readings: Vec<&str> =
        log.steps.iter().filter(|r| r.judged == Some(true)).map(|r| r.kana.as_deref().unwrap_or("")).collect();
    assert_eq!(mock.readings.iter().map(String::as_str).collect::<Vec<_>>(), judged_readings);
}

// ---------------------------------------------------------------- E1

#[test]
fn partial_romaji_is_not_judged_and_never_reaches_the_engine() {
    // き ゃ: "ky" waits; ん before a consonant, a vowel and n; な行; final nn.
    // き stays pending so nothing flushes and `kana` is the whole sentence so far.
    let s = sent(0, 0, &[("きゃ", "kya"), ("かん", "kan"), ("か", "ka"), ("な", "na"), ("ん", "nn"), ("あ", "a"), ("ん", "nn")]);
    let mut mock = Mock::new(&[('き', 1.0)]);
    let log = sim(&mut mock, std::slice::from_ref(&s), 3);
    check_log(&mock, &log, std::slice::from_ref(&s));

    let v: Vec<(&str, &str, &str, bool)> = log.steps.iter().map(view).collect();
    // kya
    assert_eq!(v[0], ("k", "", "k", false));
    assert_eq!(v[1], ("y", "", "ky", false));
    assert_eq!(v[2], ("a", "きゃ", "", true));
    // kan: the n waits for the next keystroke.
    assert_eq!(v[3], ("k", "きゃ", "k", false));
    assert_eq!(v[4], ("a", "きゃか", "", true));
    assert_eq!(v[5], ("n", "きゃか", "n", false));
    // n + consonant: ん enters with the k, which stays pending.
    assert_eq!(v[6], ("k", "きゃかん", "k", true));
    assert_eq!(v[7], ("a", "きゃかんか", "", true));
    // n + vowel: な行.
    assert_eq!(v[8], ("n", "きゃかんか", "n", false));
    assert_eq!(v[9], ("a", "きゃかんかな", "", true));
    // nn: ん at the second n.
    assert_eq!(v[10], ("n", "きゃかんかな", "n", false));
    assert_eq!(v[11], ("n", "きゃかんかなん", "", true));
    assert_eq!(v[12], ("a", "きゃかんかなんあ", "", true));
    // final nn.
    assert_eq!(v[13].3, false);
    assert_eq!(v[13].2, "n");
    assert_eq!(v[14].3, true);
    assert_eq!(v[14].2, "");
    assert!(v[14].1.ends_with("あん"), "{:?}", v[14]);

    // The bunsetsu かん completes at the k that resolves its n.
    assert_eq!(log.gold[1].complete_step, Some(6));
    assert_eq!(log.gold.last().and_then(|g| g.complete_step), Some(14));
    let out: String = log.segments.iter().map(|r| r.reading.as_str()).collect();
    assert_eq!(out, "きゃかんかなんあん");
}

// ---------------------------------------------------------------- E2

#[test]
fn doubled_consonant_across_a_bunsetsu_boundary_belongs_to_the_previous_bunsetsu() {
    let s = sent(0, 0, &[("あっ", "ak"), ("から", "kara")]);
    let mut mock = Mock::new(&[]);
    let log = sim(&mut mock, std::slice::from_ref(&s), 3);
    check_log(&mock, &log, std::slice::from_ref(&s));

    let v: Vec<(&str, &str, &str, bool)> = log.steps.iter().map(view).collect();
    assert_eq!(v[0], ("a", "あ", "", true));
    assert_eq!(v[1], ("k", "あ", "k", false), "the first k stays unconverted");
    assert_eq!(v[2], ("k", "あっ", "k", true), "the second k gives っ and keeps k");
    assert_eq!(v[3], ("a", "あっか", "", true));
    assert_eq!(log.gold[0].complete_step, Some(2), "あっ completes at the next bunsetsu's first keystroke");
    assert_eq!(log.gold[1].complete_step, Some(5));
}

// ---------------------------------------------------------------- hold clock

#[test]
fn the_hold_clock_counts_completed_gold_bunsetsu_not_keystrokes() {
    // Three bunsetsu かか (4 keystrokes each) and a fourth.
    let s = sent(0, 0, &[("かか", "kaka"), ("かか", "kaka"), ("かか", "kaka"), ("かか", "kaka")]);
    let mut mock = Mock::new(&[]);
    let log = sim(&mut mock, std::slice::from_ref(&s), 3);
    check_log(&mock, &log, std::slice::from_ref(&s));

    // The first か is decided at keystroke 1 (clock 0: nothing complete yet). It flushes
    // at the keystroke where the third gold bunsetsu completes (keystroke 11), not after
    // three keystrokes (3) nor three judgements (5).
    let first = seg_at(&log, 0, 0);
    assert_eq!(first.decided_step, Some(1));
    assert_eq!(first.flushed_step, 11);
    assert!(!first.forced);
    assert_eq!(log.gold[2].complete_step, Some(11));
    assert_eq!(row(&log, 10).kana.as_deref(), Some("かかかかか"), "not yet flushed before keystroke 11");
    // The second か enters at keystroke 3, which completes the first bunsetsu (clock 1),
    // so it waits for clock 4 (keystroke 15).
    assert_eq!(seg_at(&log, 0, 3).flushed_step, 15);
    // The third か appears at keystroke 5 (clock 1) and flushes when the clock reaches 4
    // (keystroke 15); the fourth (keystroke 7, clock 2) only at the paragraph end.
    let third = seg_at(&log, 0, 6);
    assert_eq!((third.flushed_step, third.forced), (15, false));
    assert!(seg_at(&log, 0, 9).forced);
    // Decisions and flushes happen in the middle of a bunsetsu.
    assert!(log.segments.iter().any(|r| r.decided_step == Some(1)));
    // preedit_keys counts the keystrokes since the last flushed character entered.
    assert_eq!(row(&log, 11).preedit_keys, Some(12), "measured before this keystroke's flush");
    assert_eq!(row(&log, 12).preedit_keys, Some(11), "keystrokes 2..=12 after the first か entered at 1");
    // chars_flushed_step: the latest flush over the bunsetsu's characters.
    assert_eq!(log.gold[0].chars_flushed_step, Some(15));
    assert_eq!(log.gold[3].chars_flushed_step, Some(15));
}

#[test]
fn a_pending_segment_extends_by_the_clock() {
    // け stays pending (margin below the threshold); it is extended once the clock has
    // advanced by hold = 1 since it appeared.
    let s = sent(0, 0, &[("けか", "keka"), ("か", "ka")]);
    let mut mock = Mock::new(&[('け', 1.0)]);
    let log = sim(&mut mock, std::slice::from_ref(&s), 1);
    let ke = seg_at(&log, 0, 0);
    assert_eq!(ke.hold_reasons, [HoldReason::Threshold]);
    assert!(ke.extended, "{ke:?}");

    // Five judgements and ten keystrokes, but the clock only reaches 1 < hold = 2.
    let s = sent(0, 0, &[("けかかかか", "kekakakaka")]);
    let mut mock = Mock::new(&[('け', 1.0)]);
    let log = sim(&mut mock, std::slice::from_ref(&s), 2);
    assert_eq!(mock.readings.len(), 5);
    assert!(!seg_at(&log, 0, 0).extended);
}

// ---------------------------------------------------------------- E3

#[test]
fn a_period_keystroke_decides_everything_and_flushes_at_the_next_keystroke() {
    let s = sent(0, 0, &[("け", "ke"), ("か？", "ka?"), ("か", "ka")]);
    let mut mock = Mock::new(&[('け', 1.0)]);
    let log = sim(&mut mock, std::slice::from_ref(&s), 3);
    check_log(&mock, &log, std::slice::from_ref(&s));

    assert_eq!(view(row(&log, 4)), ("?", "けか？", "", true), "judged after the period keystroke");
    let ke = seg_at(&log, 0, 0);
    assert_eq!(ke.decided_step, Some(4), "decided by the period");
    assert_eq!(ke.flushed_step, 5, "flushed at the next keystroke");
    assert_eq!(ke.force_reason, Some(ForceReason::Period));
    let q = log.segments.iter().find(|r| r.reading == "？").expect("？");
    assert_eq!((q.decided_step, q.flushed_step), (Some(4), 5));
    assert_eq!(view(row(&log, 5)), ("k", "", "k", false));
}

#[test]
fn the_last_keystroke_of_a_sentence_followed_in_the_paragraph_is_a_period() {
    let a = sent(0, 0, &[("け", "ke")]);
    let b = sent(1, 0, &[("か", "ka")]);
    let mut mock = Mock::new(&[('け', 1.0)]);
    let log = sim(&mut mock, &[a.clone(), b.clone()], 3);
    check_log(&mock, &log, &[a, b]);
    let ke = seg_at(&log, 0, 0);
    assert_eq!(ke.decided_step, Some(1));
    assert_eq!(ke.flushed_step, 2, "flushed at the next sentence's first keystroke");
    assert_eq!(ke.force_reason, Some(ForceReason::Period));
}

// ---------------------------------------------------------------- mismatch

#[test]
fn keys_that_do_not_spell_the_reading_stop_the_run() {
    install();
    let ok = sent(0, 0, &[("か", "ka")]);
    for (bad, what) in [
        (sent(7, 1, &[("か", "ki")]), "wrong kana"),
        (sent(7, 1, &[("か", "kak")]), "unconverted romaji left"),
        (sent(7, 1, &[("かか", "ka")]), "reading incomplete"),
        (sent(7, 1, &[("か", "")]), "no keys"),
    ] {
        let mut mock = Mock::new(&[]);
        let err = run(&mut mock, &[ok.clone(), bad], &cfg(3), &LearnedSets::default())
            .expect_err(what);
        assert!(format!("{err:#}").contains("文 7"), "{what}: {err:#}");
    }
}

// ---------------------------------------------------------------- bunsetsu mode

#[test]
fn bunsetsu_mode_writes_no_keystroke_fields() {
    install();
    let s = sent(0, 0, &[("かか", "kaka"), ("か", "ka")]);
    let mut c = cfg(3);
    c.step = Step::Bunsetsu;
    let mut mock = Mock::new(&[]);
    let log = run(&mut mock, std::slice::from_ref(&s), &c, &LearnedSets::default()).expect("sim run");
    assert_eq!(log.steps.len(), 2);
    for r in &log.steps {
        let json = serde_json::to_string(r).unwrap();
        for k in ["key", "kana", "pending", "judged", "preedit_keys"] {
            assert!(!json.contains(&format!("\"{k}\"")), "{json}");
        }
    }
    for g in &log.gold {
        let json = serde_json::to_string(g).unwrap();
        assert!(!json.contains("complete_step") && !json.contains("chars_flushed_step"), "{json}");
    }
}
