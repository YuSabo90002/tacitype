//! Conversion call layer on the real xsmall model. Needs the fetched assets
//! (`scripts/fetch-assets.sh`); run with `--include-ignored --test-threads=1`.

use tacitype::assets::{Assets, Model};
use tacitype::engine::{Engine, EngineOptions, FixedSpan, Judge, Request, Response, SegmentView};

fn engine() -> Engine {
    let assets = Assets::locate().expect("assets");
    Engine::load(&assets, Model::Xsmall, EngineOptions::default()).expect("engine")
}

fn req<'a>(left: &'a str, reading: &'a str, fixed: &'a [FixedSpan], r: usize) -> Request<'a> {
    Request { left_context: left, reading, fixed, right_context: r, detect: false, cut: None }
}

fn assert_covers(reading: &str, segs: &[SegmentView]) {
    let mut pos = 0;
    for s in segs {
        assert_eq!(s.start, pos, "gap or overlap at {pos} in {reading}: {segs:?}");
        assert!(s.end > s.start);
        assert_eq!(s.reading, reading[s.start..s.end]);
        pos = s.end;
    }
    assert_eq!(pos, reading.len(), "segments do not reach the end of {reading}");
}

fn assert_confidence(segs: &[SegmentView]) {
    for s in segs {
        assert!(!s.margin.is_nan(), "margin is NaN: {s:?}");
        assert!(s.margin >= 0.0, "margin is negative: {s:?}");
        assert!(!s.homophone_gap.is_nan());
        assert!(!s.surface.is_empty());
    }
}

fn without_time(mut r: Response) -> Response {
    r.elapsed = std::time::Duration::ZERO;
    r
}

#[test]
#[ignore = "needs assets"]
fn converter_switches_are_off() {
    let e = engine();
    assert!(!e.converter().english_words_enabled());
}

#[test]
#[ignore = "needs assets"]
fn decided_surface_is_kept_even_when_nbest_0_differs() {
    let mut e = engine();
    let reading = "きしゃがきしゃできしゃした";
    let first = "きしゃが".len();
    // A surface no candidate produces: forces the replacement path.
    let fixed = [FixedSpan { end: first, surface: Some("喜車が".into()) }];
    for r in 0..=3 {
        let resp = e.judge(&req("", reading, &fixed, r)).unwrap();
        assert_ne!(resp.draft[0].surface, "喜車が");
        assert_eq!((resp.segments[0].start, resp.segments[0].end), (0, first));
        assert_eq!(resp.segments[0].surface, "喜車が");
        assert!(resp.fallback_used);
        assert_eq!(resp.surviving_candidates, 0);
        assert_covers(reading, &resp.segments);
        assert_confidence(&resp.segments);
    }

    // A surface that some n-best candidate (not candidate 0) produces: the filter keeps it.
    let free = e.judge(&req("", reading, &[FixedSpan { end: first, surface: None }], 0)).unwrap();
    let draft0 = free.draft[0].surface.clone();
    let alt = free.segments[0]
        .candidates
        .iter()
        .find(|c| c.start == 0 && c.end == first && c.surface != draft0)
        .map(|c| c.surface.clone())
        .expect("an alternative surface for the first span");
    let fixed = [FixedSpan { end: first, surface: Some(alt.clone()) }];
    let resp = e.judge(&req("", reading, &fixed, 1)).unwrap();
    assert_eq!(resp.segments[0].surface, alt);
    assert_ne!(resp.draft[0].surface, alt);
    assert_covers(reading, &resp.segments);
    println!(
        "kept {alt:?} (draft 0 {draft0:?}): fallback_used={} surviving={}",
        resp.fallback_used, resp.surviving_candidates
    );
    if !resp.fallback_used {
        assert!(resp.surviving_candidates >= 1);
    }

    // The decided surface equal to draft 0: survivors, no fallback.
    let fixed = [FixedSpan { end: first, surface: Some(draft0.clone()) }];
    let resp = e.judge(&req("", reading, &fixed, 0)).unwrap();
    assert!(!resp.fallback_used);
    assert!(resp.surviving_candidates >= 1);
    assert_eq!(resp.segments[0].surface, draft0);
}

#[test]
#[ignore = "needs assets"]
fn decided_span_to_the_right_of_undecided() {
    let mut e = engine();
    let reading = "わたしはがくせいです";
    let a = "わたしは".len();
    let fixed = [FixedSpan { end: a, surface: None }, FixedSpan { end: reading.len(), surface: Some("学生です".into()) }];
    for r in 0..=3 {
        let resp = e.judge(&req("", reading, &fixed, r)).unwrap();
        assert_covers(reading, &resp.segments);
        assert_eq!(resp.segments.len(), 2);
        assert_eq!(resp.segments[0].end, a);
        assert_eq!(resp.segments[1].surface, "学生です");
        assert_confidence(&resp.segments);
    }
}

#[test]
#[ignore = "needs assets"]
fn fixed_boundaries_hold() {
    let mut e = engine();
    let reading = "わたしはがくせいです";
    // わたし|はがくせいです is not what the automatic rules choose.
    let cut = "わたし".len();
    let auto = e.judge(&req("", reading, &[], 0)).unwrap();
    assert!(!auto.segments.iter().any(|s| s.end == cut), "automatic split already ends at {cut}: {auto:?}");
    let fixed = [FixedSpan { end: cut, surface: None }];
    for r in 0..=3 {
        let resp = e.judge(&req("", reading, &fixed, r)).unwrap();
        assert_covers(reading, &resp.segments);
        assert_eq!(resp.segments[0].end, cut);
        assert!(resp.draft.iter().any(|s| s.end == cut));
        assert!(!resp.fallback_used);
        assert!(resp.surviving_candidates >= 1);
    }
}

#[test]
#[ignore = "needs assets"]
fn paragraph_start_and_single_segment() {
    // E9: empty left context and a one-segment preedit still give a surface and confidence.
    let mut e = engine();
    for reading in ["たべた", "きしゃ", "ありがとう"] {
        let resp = e.judge(&req("", reading, &[], 0)).unwrap();
        assert_eq!(resp.segments.len(), 1, "{reading}: {resp:?}");
        assert_covers(reading, &resp.segments);
        assert_confidence(&resp.segments);
        let s = &resp.segments[0];
        assert!(s.margin.is_finite() || s.margin == f64::INFINITY);
        let _: bool = s.agree;
    }
    let resp = e.judge(&req("", "きしゃがきしゃできしゃした", &[], 0)).unwrap();
    assert!(resp.segments.len() >= 2);
    assert_confidence(&resp.segments);
    // With a left context too.
    let resp = e.judge(&req("昨日の会議で", "きしゃが", &[], 2)).unwrap();
    assert_covers("きしゃが", &resp.segments);
    assert_confidence(&resp.segments);
}

#[test]
#[ignore = "needs assets"]
fn punctuation_and_long_vowels_are_covered() {
    let mut e = engine();
    for reading in [
        "たべた。",
        "「らーめん」をたべた、",
        "かれは、「はい！」といった？",
        "『こーひー』（あつい）…・",
        "わたしはがくせいです。そうです",
        "えーと",
    ] {
        for r in [0, 1, 3] {
            let resp = e.judge(&req("", reading, &[], r)).unwrap();
            assert_covers(reading, &resp.segments);
            assert_confidence(&resp.segments);
            let mut pos = 0;
            for d in &resp.draft {
                assert_eq!(d.start, pos);
                pos = d.end;
            }
            assert_eq!(pos, reading.len());
        }
    }
}

#[test]
#[ignore = "needs assets"]
fn detect_fills_unconstrained_differs_outside_elapsed() {
    let mut e = engine();
    let reading = "きしゃがきしゃできしゃした";
    let first = "きしゃが".len();
    let fixed = [FixedSpan { end: first, surface: Some("喜車が".into()) }];
    let plain = e.judge(&req("", reading, &fixed, 1)).unwrap();
    assert!(plain.segments.iter().all(|s| s.unconstrained_differs.is_none()));
    let calls = e.stats().score_calls;
    let mut q = req("", reading, &fixed, 1);
    q.detect = true;
    let resp = e.judge(&q).unwrap();
    assert!(resp.segments.iter().all(|s| s.unconstrained_differs.is_some()));
    // The decided surface no candidate produces differs from the unconstrained top.
    assert_eq!(resp.segments[0].unconstrained_differs, Some(true));
    assert!(e.stats().last_detect > std::time::Duration::ZERO);
    assert!(e.stats().score_calls > calls);
    // Same segments and surfaces otherwise (scores may move by the KV-cache state).
    let spans = |r: &Response| r.segments.iter().map(|s| (s.start, s.end, s.surface.clone())).collect::<Vec<_>>();
    assert_eq!(spans(&resp), spans(&plain));
}

#[test]
#[ignore = "needs assets"]
fn memo_answers_repeated_requests() {
    let mut e = engine();
    let reading = "きしゃがきしゃできしゃした";
    let q = req("きのうの", reading, &[], 1);
    let off = e.judge(&q).unwrap();
    assert!(!off.memo);
    e.set_memo(true);
    let a = e.judge(&q).unwrap();
    let calls = e.stats().score_calls;
    let hits = e.stats().memo_hits;
    let b = e.judge(&q).unwrap();
    assert!(a.memo && b.memo);
    assert_eq!(e.stats().score_calls, calls, "second request called score");
    assert!(e.stats().memo_hits > hits);
    assert_eq!(without_time(a), without_time(b));
    e.set_memo(false);
    let c = e.judge(&q).unwrap();
    assert!(!c.memo);
    assert!(e.stats().score_calls > calls);
}

#[test]
#[ignore = "needs assets"]
fn same_sequence_same_responses() {
    let fixed1 = [FixedSpan { end: "きしゃが".len(), surface: Some("記者が".into()) }];
    let run = || {
        let mut e = engine();
        let mut out = Vec::new();
        out.push(e.judge(&req("", "きしゃが", &[], 1)).unwrap());
        out.push(e.judge(&req("", "きしゃがきしゃで", &[], 1)).unwrap());
        out.push(e.judge(&req("", "きしゃがきしゃできしゃした", &fixed1, 1)).unwrap());
        out.push(e.judge(&req("記者が記者で帰社した。", "あしたは", &[], 0)).unwrap());
        let d = e.draft("きしゃがきしゃできしゃした").unwrap();
        let extra = Response { draft: d, ..out[0].clone() };
        out.push(extra);
        out.into_iter().map(without_time).collect::<Vec<_>>()
    };
    let a = run();
    let b = run();
    assert_eq!(a, b);
}

#[test]
#[ignore = "needs assets"]
fn draft_is_unfixed_convert_0() {
    let mut e = engine();
    let reading = "かれは、「はい！」といった？";
    let d = e.draft(reading).unwrap();
    let mut pos = 0;
    for s in &d {
        assert_eq!(s.start, pos);
        pos = s.end;
    }
    assert_eq!(pos, reading.len());
    let resp = e.judge(&req("", reading, &[], 0)).unwrap();
    assert_eq!(resp.draft, d);
    assert!(e.draft("").unwrap().is_empty());
}

#[test]
#[ignore = "needs assets"]
fn truncated_span_frequency() {
    // Records how often a segment's span is absent from the truncated zenz top
    // (judged as no confidence). Printed for the task log; T004 measures the distribution.
    let mut e = engine();
    let readings = [
        "きしゃがきしゃできしゃした",
        "わたしはがくせいです。そうです",
        "きょうはいいてんきですね",
        "あしたはあめがふるらしい",
        "かれは、「はい！」といった？",
        "このほんをよんでからねます",
        "くるまでいくとさんじゅっぷんかかる",
        "にわにはにわにわとりがいる",
    ];
    for r in 0..=3 {
        let before = e.stats();
        for reading in readings {
            let resp = e.judge(&req("", reading, &[], r)).unwrap();
            assert_covers(reading, &resp.segments);
            assert_confidence(&resp.segments);
        }
        let s = e.stats();
        println!(
            "r={r}: truncated judged {} missing {} fallbacks {} uncovered dropped {}",
            s.truncated_judged - before.truncated_judged,
            s.truncated_missing - before.truncated_missing,
            s.fallbacks - before.fallbacks,
            s.uncovered_dropped - before.uncovered_dropped
        );
    }
}

fn cut_req<'a>(left: &'a str, reading: &'a str, fixed: &'a [FixedSpan], cut: usize) -> Request<'a> {
    Request { left_context: left, reading, fixed, right_context: 0, detect: false, cut: Some(cut) }
}

/// The first judgment of a fresh engine and its `score` call count (fresh engines keep
/// the KV-cache state out of the comparison).
fn fresh_judge(q: &Request<'_>) -> (Response, usize) {
    let mut e = engine();
    let r = e.judge(q).unwrap();
    (without_time(r), e.stats().score_calls)
}

#[test]
#[ignore = "needs assets"]
fn cut_at_the_end_is_the_full_judgment() {
    // M003 T001: `cut: Some(reading.len())` judges every segment on the full reading,
    // whatever `right_context` says, with no extra judgment.
    for (left, reading) in [("", "きしゃがきしゃできしゃした"), ("きのうの", "わたしはがくせいです。そうです")] {
        let (full, full_calls) = fresh_judge(&req(left, reading, &[], 100));
        let mut q = cut_req(left, reading, &[], reading.len());
        let (cut, cut_calls) = fresh_judge(&q);
        assert_eq!(cut, full, "{reading}");
        assert_eq!(cut_calls, full_calls, "{reading}");
        q.right_context = 3;
        assert_eq!(fresh_judge(&q).0, full, "{reading}: right_context changed a Some(len) judgment");
        assert_covers(reading, &cut.segments);
    }
}

#[test]
#[ignore = "needs assets"]
fn cut_segments_take_the_truncated_judgment() {
    // M003 T001: segments ending at or before c come from the judgment of reading[..c];
    // the others from the full judgment.
    let reading = "きしゃがきしゃできしゃした";
    let (full, _) = fresh_judge(&req("", reading, &[], 100));
    assert!(full.segments.len() >= 3, "{full:?}");
    let on_boundary = full.segments[1].end;
    let inside = full.segments[1].start + "き".len();
    for c in [full.segments[0].end, on_boundary, inside] {
        let (cut, _) = fresh_judge(&cut_req("", reading, &[], c));
        let (trunc, _) = fresh_judge(&req("", &reading[..c], &[], 100));
        assert_covers(reading, &cut.segments);
        assert_confidence(&cut.segments);
        // The full judgment's top fixes the segments.
        let spans = |r: &Response| r.segments.iter().map(|s| (s.start, s.end)).collect::<Vec<_>>();
        assert_eq!(spans(&cut), spans(&full));
        for (s, f) in cut.segments.iter().zip(&full.segments) {
            if s.end <= c {
                match trunc.segments.iter().find(|t| t.start == s.start && t.end == s.end) {
                    Some(t) => {
                        assert_eq!((&s.surface, s.margin, s.agree), (&t.surface, t.margin, t.agree), "c={c}: {s:?}");
                    }
                    None => assert_eq!((s.margin, s.agree), (0.0, false), "c={c}: {s:?}"),
                }
            } else {
                assert_eq!(s, f, "c={c}: segment right of the cut differs from the full judgment");
            }
        }
    }
}

#[test]
#[ignore = "needs assets"]
fn bad_cut_is_an_error() {
    let mut e = engine();
    let reading = "きしゃがきしゃできしゃした";
    for c in [0, reading.len() + 1, 1, "き".len() + 1] {
        assert!(e.judge(&cut_req("", reading, &[], c)).is_err(), "cut {c} accepted");
    }
    assert!(e.judge(&cut_req("", "", &[], 0)).is_err());
    assert!(e.judge(&cut_req("", reading, &[], reading.len())).is_ok());
}
