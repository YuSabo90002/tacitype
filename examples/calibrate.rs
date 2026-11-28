//! Wave-1 calibration spike (T004): distribution of `margin_i` for correct and wrong
//! segments, the effect of the decided-surface filter, the small-model re-evaluation
//! time with a full 40-character left context, and the boundary agreement with gold.
//!
//! `cargo run --release --example calibrate -- <INPUT>... --out <DIR>`
//!
//! Outputs (numbers only, no corpus text):
//! - `margins.csv`   one row per (step, right context, engine segment) of the unconstrained run
//! - `filtering.csv` one row per judgment of the run that fixes decided spans
//! - `timing.csv`    one row per timed judgment (xsmall and small, ≥ 40-char left context)
//! - `summary.json`  aggregates (quantiles, sweeps, rates, CPU info)
//!
//! Everything runs serially on one `Zenz` per model, memo off, in input order.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::PathBuf;

use anyhow::Context as _;
use clap::Parser;
use serde_json::{Value, json};

use tacitype::align::{Span, align};
use tacitype::assets::{Assets, Model};
use tacitype::bench::CpuInfo;
use tacitype::corpus::{self, Sentence};
use tacitype::engine::{Engine, EngineOptions, FixedSpan, Judge, Request, Response};

/// Provisional values under test (SYNTHESIS § User rulings).
const PROVISIONAL_THRESHOLD: f64 = 3.0;
const PROVISIONAL_STRONG: f64 = 1.39;
/// Right context and hold used by the filtering run and the timing run (design-memo defaults).
const RIGHT_CONTEXT: usize = 3;
const HOLD: usize = 3;
const P95_TARGET_MS: f64 = 50.0;

#[derive(Parser, Debug)]
struct Args {
    /// Corpus files or directories (same order rules as `tacitype prep`).
    #[arg(required = true)]
    inputs: Vec<PathBuf>,
    #[arg(long, default_value = "out/calibration")]
    out: PathBuf,
    #[arg(long, default_value = "config/romaji.tsv")]
    romaji: PathBuf,
    /// Local inspection only: print to stderr (never to a file) the wrong segments of the
    /// calibration set (r = 3, first eligible) whose margin is at least this value.
    #[arg(long)]
    show_wrong: Option<f64>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let assets = Assets::locate()?;
    let prepared = corpus::prepare(&args.inputs, &assets, &args.romaji)?;
    let sentences = prepared.sentences;
    std::fs::create_dir_all(&args.out).with_context(|| format!("{} を作れません", args.out.display()))?;
    let cpu = CpuInfo::detect();
    let n_bunsetsu: usize = sentences.iter().map(|s| s.bunsetsu.len()).sum();
    eprintln!("calibrate: {} sentences, {} gold bunsetsu", sentences.len(), n_bunsetsu);

    let lefts = paragraph_left_contexts(&sentences);
    let mut xs = Engine::load(&assets, Model::Xsmall, EngineOptions::default())?;
    xs.set_memo(false);

    eprintln!("calibrate: margins (xsmall, r = 0..=3, no fixed spans)");
    let margins = run_margins(&mut xs, &sentences, &lefts, &args.out, args.show_wrong)?;
    eprintln!("calibrate: filtering (xsmall, r = {RIGHT_CONTEXT}, decided spans fixed)");
    let filtering = run_filtering(&mut xs, &sentences, &lefts, &args.out)?;
    drop(xs);
    eprintln!("calibrate: timing (xsmall and small, left context >= 40 chars)");
    let timing = run_timing(&assets, &sentences, &args.out)?;

    let summary = json!({
        "date_utc_unix": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs(),
        "cpu": cpu,
        "files": prepared.summary.files.len(),
        "sentences": sentences.len(),
        "excluded_sentences": prepared.summary.excluded_total,
        "gold_bunsetsu": n_bunsetsu,
        "engine_options": { "nbest": EngineOptions::default().nbest, "segment_k": EngineOptions::default().segment_k },
        "margins": margins,
        "filtering": filtering,
        "timing": timing,
    });
    let path = args.out.join("summary.json");
    std::fs::write(&path, serde_json::to_string_pretty(&summary)? + "\n")?;
    eprintln!("calibrate: wrote {}", path.display());
    Ok(())
}

/// Left context of each sentence: the surfaces of the earlier sentences of the same
/// paragraph, reset at a paragraph change or a `context_break`.
fn paragraph_left_contexts(sentences: &[Sentence]) -> Vec<String> {
    let mut out = Vec::with_capacity(sentences.len());
    let mut cur = String::new();
    let mut para = None;
    for s in sentences {
        if para != Some(s.paragraph) || s.context_break {
            cur.clear();
        }
        para = Some(s.paragraph);
        out.push(cur.clone());
        cur.push_str(&s.text);
    }
    out
}

/// Gold spans of the first `n` bunsetsu, in reading bytes.
fn gold_spans(s: &Sentence, from: usize, n: usize) -> Vec<Span> {
    let mut pos = 0;
    s.bunsetsu[from..from + n]
        .iter()
        .map(|b| {
            let sp = Span { start: pos, end: pos + b.reading.len(), surface: b.surface.clone() };
            pos += b.reading.len();
            sp
        })
        .collect()
}

fn reading_of(s: &Sentence, from: usize, to: usize) -> String {
    s.bunsetsu[from..to].iter().map(|b| b.reading.as_str()).collect()
}

/// For each output segment: whether its alignment group is correct, and whether it is
/// one-to-one with a gold bunsetsu (both boundaries agree).
fn correctness(gold: &[Span], resp: &Response) -> (Vec<bool>, Vec<bool>) {
    let out: Vec<Span> = resp
        .segments
        .iter()
        .map(|s| Span { start: s.start, end: s.end, surface: s.surface.clone() })
        .collect();
    let mut correct = vec![false; out.len()];
    let mut exact = vec![false; out.len()];
    for g in align(gold, &out) {
        let one = g.gold.len() == 1 && g.output.len() == 1;
        for i in g.output.clone() {
            correct[i] = g.correct;
            exact[i] = one;
        }
    }
    (correct, exact)
}

fn fmt_f(x: f64) -> String {
    if x.is_infinite() { if x > 0.0 { "inf".into() } else { "-inf".into() } } else { format!("{x}") }
}

#[derive(Clone, Copy)]
struct Row {
    r: usize,
    right_avail: usize,
    margin: f64,
    agree: bool,
    homophone_gap: f64,
    unknown: bool,
    correct: bool,
}

fn run_margins(
    e: &mut Engine,
    sentences: &[Sentence],
    lefts: &[String],
    out: &std::path::Path,
    show_wrong: Option<f64>,
) -> anyhow::Result<Value> {
    let mut w = std::io::BufWriter::new(std::fs::File::create(out.join("margins.csv"))?);
    writeln!(
        w,
        "sentence,step,right_context,segment,segments,right_avail,reading_chars,margin,agree,homophone_gap,unknown,correct,exact_boundary,candidates"
    )?;
    let mut rows: Vec<Row> = Vec::new();
    // Per r: truncated judged / missing, fallbacks.
    let mut trunc = [[0usize; 3]; 4];
    // Sentence-end alignment (r = 3 run; boundaries do not depend on r).
    let (mut gold_total, mut gold_exact, mut gold_correct) = (0usize, 0usize, 0usize);
    let (mut gold_internal, mut gold_internal_hit) = (0usize, 0usize);
    for (si, s) in sentences.iter().enumerate() {
        let n = s.bunsetsu.len();
        for k in 0..n {
            let reading = reading_of(s, 0, k + 1);
            let gold = gold_spans(s, 0, k + 1);
            for r in 0..=3 {
                let before = e.stats();
                let resp = e.judge(&Request {
                    left_context: &lefts[si],
                    reading: &reading,
                    fixed: &[],
                    right_context: r,
                    detect: false,
                    cut: None,
                })?;
                let after = e.stats();
                trunc[r][0] += after.truncated_judged - before.truncated_judged;
                trunc[r][1] += after.truncated_missing - before.truncated_missing;
                trunc[r][2] += after.fallbacks - before.fallbacks;
                let (correct, exact) = correctness(&gold, &resp);
                let m = resp.segments.len();
                for (i, seg) in resp.segments.iter().enumerate() {
                    writeln!(
                        w,
                        "{si},{k},{r},{i},{m},{},{},{},{},{},{},{},{},{}",
                        m - 1 - i,
                        seg.reading.chars().count(),
                        fmt_f(seg.margin),
                        seg.agree,
                        fmt_f(seg.homophone_gap),
                        seg.unknown,
                        correct[i],
                        exact[i],
                        seg.candidates.len()
                    )?;
                    if let Some(t) = show_wrong
                        && r == RIGHT_CONTEXT
                        && m - 1 - i == r
                        && !correct[i]
                        && seg.agree
                        && seg.margin >= t
                    {
                        let gold_here: Vec<&str> = gold
                            .iter()
                            .filter(|g| g.start < seg.end && g.end > seg.start)
                            .map(|g| g.surface.as_str())
                            .collect();
                        eprintln!(
                            "  wrong s{si} k{k} margin={:.2} out={} gold={} exact={}",
                            seg.margin,
                            seg.surface,
                            gold_here.join("|"),
                            exact[i]
                        );
                    }
                    rows.push(Row {
                        r,
                        right_avail: m - 1 - i,
                        margin: seg.margin,
                        agree: seg.agree,
                        homophone_gap: seg.homophone_gap,
                        unknown: seg.unknown,
                        correct: correct[i],
                    });
                }
                if k + 1 == n && r == 3 {
                    let out_ends: Vec<usize> = resp.segments.iter().map(|x| x.end).collect();
                    let groups = align(
                        &gold,
                        &resp
                            .segments
                            .iter()
                            .map(|x| Span { start: x.start, end: x.end, surface: x.surface.clone() })
                            .collect::<Vec<_>>(),
                    );
                    for g in &groups {
                        gold_total += g.gold.len();
                        if g.gold.len() == 1 && g.output.len() == 1 {
                            gold_exact += 1;
                        }
                        if g.correct {
                            gold_correct += g.gold.len();
                        }
                    }
                    for gs in &gold[..gold.len() - 1] {
                        gold_internal += 1;
                        if out_ends.contains(&gs.end) {
                            gold_internal_hit += 1;
                        }
                    }
                }
            }
        }
        if si % 10 == 0 {
            eprintln!("  margins: sentence {si}/{}", sentences.len());
        }
    }
    w.flush()?;

    let mut per_r = Vec::new();
    for r in 0..=3 {
        // Calibration set: segments at the first moment they have r segments to their right.
        let first: Vec<Row> = rows.iter().copied().filter(|x| x.r == r && x.right_avail == r).collect();
        // Later moments: same r, judged on a truncated reading.
        let later: Vec<Row> = rows.iter().copied().filter(|x| x.r == r && x.right_avail > r).collect();
        per_r.push(json!({
            "right_context": r,
            "first_eligible": describe(&first),
            "truncated_later": describe(&later),
            "sweep_first_eligible_agree": sweep(&first),
            "truncated_judged": trunc[r][0],
            "truncated_missing": trunc[r][1],
            "truncated_missing_rate": ratio(trunc[r][1], trunc[r][0]),
            "fallbacks": trunc[r][2],
        }));
    }
    let cal: Vec<Row> = rows.iter().copied().filter(|x| x.r == RIGHT_CONTEXT && x.right_avail == RIGHT_CONTEXT).collect();
    Ok(json!({
        "rows": rows.len(),
        "per_right_context": per_r,
        "homophone": homophone_sweep(&cal),
        "unknown": unknown_stats(&cal, &rows),
        "alignment": {
            "gold_bunsetsu": gold_total,
            "one_to_one": gold_exact,
            "one_to_one_rate": ratio(gold_exact, gold_total),
            "gold_internal_boundaries": gold_internal,
            "gold_internal_boundaries_found": gold_internal_hit,
            "boundary_recall": ratio(gold_internal_hit, gold_internal),
            "correct": gold_correct,
            "correct_rate": ratio(gold_correct, gold_total),
        },
    }))
}

fn ratio(a: usize, b: usize) -> Value {
    if b == 0 { Value::Null } else { json!(a as f64 / b as f64) }
}

/// Nearest-rank quantile over values sorted ascending (infinity sorts last).
fn quantile(sorted: &[f64], q: f64) -> Value {
    if sorted.is_empty() {
        return Value::Null;
    }
    let rank = ((q * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    let v = sorted[rank - 1];
    if v.is_infinite() { json!("inf") } else { json!(v) }
}

fn quantiles(mut v: Vec<f64>) -> Value {
    v.sort_by(f64::total_cmp);
    let inf = v.iter().filter(|x| x.is_infinite()).count();
    json!({
        "n": v.len(),
        "infinite": inf,
        "min": quantile(&v, 0.0),
        "p05": quantile(&v, 0.05),
        "p10": quantile(&v, 0.10),
        "p25": quantile(&v, 0.25),
        "p50": quantile(&v, 0.50),
        "p75": quantile(&v, 0.75),
        "p90": quantile(&v, 0.90),
        "max": quantile(&v, 1.0),
    })
}

fn describe(rows: &[Row]) -> Value {
    let ok: Vec<f64> = rows.iter().filter(|x| x.correct).map(|x| x.margin).collect();
    let bad: Vec<f64> = rows.iter().filter(|x| !x.correct).map(|x| x.margin).collect();
    let ok_agree: Vec<f64> = rows.iter().filter(|x| x.correct && x.agree).map(|x| x.margin).collect();
    let bad_agree: Vec<f64> = rows.iter().filter(|x| !x.correct && x.agree).map(|x| x.margin).collect();
    let n_ok = ok.len();
    json!({
        "segments": rows.len(),
        "correct": n_ok,
        "accuracy": ratio(n_ok, rows.len()),
        "agree": rows.iter().filter(|x| x.agree).count(),
        "margin_correct": quantiles(ok),
        "margin_wrong": quantiles(bad),
        "margin_correct_agree": quantiles(ok_agree),
        "margin_wrong_agree": quantiles(bad_agree),
    })
}

/// Threshold grid 0..=8 by 0.5: segments with `agree` and `margin >= t` would be decided.
fn sweep(rows: &[Row]) -> Value {
    let mut out = Vec::new();
    for i in 0..=16 {
        let t = i as f64 * 0.5;
        let decided: Vec<&Row> = rows.iter().filter(|x| x.agree && x.margin >= t).collect();
        let wrong = decided.iter().filter(|x| !x.correct).count();
        out.push(json!({
            "threshold": t,
            "decided": decided.len(),
            "decided_rate": ratio(decided.len(), rows.len()),
            "wrong": wrong,
            "wrong_rate_of_decided": ratio(wrong, decided.len()),
            "rule_of_three_upper": if decided.is_empty() { Value::Null } else { json!(3.0 / decided.len() as f64) },
        }));
    }
    Value::Array(out)
}

/// "Strong" grid 0.5..=3.0 by 0.25 plus 1.39: share of correct / wrong segments whose
/// reading counts as having several strong homophones (`homophone_gap < s`).
fn homophone_sweep(rows: &[Row]) -> Value {
    let mut grid: Vec<f64> = (0..=10).map(|i| 0.5 + i as f64 * 0.25).collect();
    grid.push(PROVISIONAL_STRONG);
    grid.sort_by(f64::total_cmp);
    let ok = rows.iter().filter(|x| x.correct).count();
    let bad = rows.len() - ok;
    let finite = rows.iter().filter(|x| x.homophone_gap.is_finite()).count();
    let gaps_ok: Vec<f64> = rows.iter().filter(|x| x.correct).map(|x| x.homophone_gap).collect();
    let gaps_bad: Vec<f64> = rows.iter().filter(|x| !x.correct).map(|x| x.homophone_gap).collect();
    let sweep: Vec<Value> = grid
        .iter()
        .map(|&s| {
            let h_ok = rows.iter().filter(|x| x.correct && x.homophone_gap < s).count();
            let h_bad = rows.iter().filter(|x| !x.correct && x.homophone_gap < s).count();
            // Wrong segments that pass threshold+agree at the provisional threshold but are held by this rule.
            let caught = rows
                .iter()
                .filter(|x| !x.correct && x.agree && x.margin >= PROVISIONAL_THRESHOLD && x.homophone_gap < s)
                .count();
            json!({
                "strong": s,
                "flagged_correct": h_ok,
                "flagged_correct_rate": ratio(h_ok, ok),
                "flagged_wrong": h_bad,
                "flagged_wrong_rate": ratio(h_bad, bad),
                "wrong_passing_provisional_threshold_flagged": caught,
            })
        })
        .collect();
    json!({
        "segments": rows.len(),
        "with_alternative": finite,
        "gap_correct": quantiles(gaps_ok),
        "gap_wrong": quantiles(gaps_bad),
        "sweep": sweep,
    })
}

fn unknown_stats(cal: &[Row], all: &[Row]) -> Value {
    let f = |rows: &[Row]| {
        let u: Vec<&Row> = rows.iter().filter(|x| x.unknown).collect();
        let k: Vec<&Row> = rows.iter().filter(|x| !x.unknown).collect();
        json!({
            "segments": rows.len(),
            "unknown": u.len(),
            "unknown_rate": ratio(u.len(), rows.len()),
            "accuracy_unknown": ratio(u.iter().filter(|x| x.correct).count(), u.len()),
            "accuracy_known": ratio(k.iter().filter(|x| x.correct).count(), k.len()),
        })
    };
    json!({ "calibration_set": f(cal), "all_rows": f(all) })
}

/// Decided spans fixed as in the simulator (every boundary up to the rightmost decided
/// end; decided segments carry their surface). Decisions use the provisional rule:
/// `margin >= 3.0`, `agree`, not unknown, `RIGHT_CONTEXT` segments to the right.
fn run_filtering(
    e: &mut Engine,
    sentences: &[Sentence],
    lefts: &[String],
    out: &std::path::Path,
) -> anyhow::Result<Value> {
    let mut w = std::io::BufWriter::new(std::fs::File::create(out.join("filtering.csv"))?);
    writeln!(
        w,
        "sentence,step,fixed,decided,surviving,fallback_used,fallbacks_incl_truncated,decided_kept,undecided,undecided_correct"
    )?;
    let mut judgments = 0usize;
    let mut with_decided = 0usize;
    let mut fallback = 0usize;
    let mut fallback_any = 0usize;
    let mut kept_violations = 0usize;
    let mut surviving: Vec<f64> = Vec::new();
    let (mut und_fb, mut und_fb_ok, mut und_nofb, mut und_nofb_ok) = (0usize, 0usize, 0usize, 0usize);
    let (mut dec_total, mut dec_wrong) = (0usize, 0usize);
    for (si, s) in sentences.iter().enumerate() {
        let n = s.bunsetsu.len();
        // Decided spans: (start, end, surface).
        let mut decided: Vec<(usize, usize, String)> = Vec::new();
        // Segment ends of the previous response (for the boundaries left of a decided span).
        let mut prev_ends: Vec<usize> = Vec::new();
        for k in 0..n {
            let reading = reading_of(s, 0, k + 1);
            let gold = gold_spans(s, 0, k + 1);
            let fixed = build_fixed(&prev_ends, &decided);
            let before = e.stats();
            let resp = e.judge(&Request {
                left_context: &lefts[si],
                reading: &reading,
                fixed: &fixed,
                right_context: RIGHT_CONTEXT,
                detect: false,
                cut: None,
            })?;
            let fb_any = e.stats().fallbacks - before.fallbacks;
            let (correct, _) = correctness(&gold, &resp);
            let kept = decided.iter().all(|(a, b, t)| {
                resp.segments.iter().any(|x| x.start == *a && x.end == *b && &x.surface == t)
            });
            if !kept {
                kept_violations += 1;
            }
            let mut und = 0usize;
            let mut und_ok = 0usize;
            for (i, seg) in resp.segments.iter().enumerate() {
                let is_dec = decided.iter().any(|(a, b, _)| *a == seg.start && *b == seg.end);
                if !is_dec {
                    und += 1;
                    if correct[i] {
                        und_ok += 1;
                    }
                }
            }
            judgments += 1;
            if !decided.is_empty() {
                with_decided += 1;
                surviving.push(resp.surviving_candidates as f64);
                if resp.fallback_used {
                    fallback += 1;
                    und_fb += und;
                    und_fb_ok += und_ok;
                } else {
                    und_nofb += und;
                    und_nofb_ok += und_ok;
                }
                if fb_any > 0 {
                    fallback_any += 1;
                }
            }
            writeln!(
                w,
                "{si},{k},{},{},{},{},{fb_any},{kept},{und},{und_ok}",
                fixed.len(),
                decided.len(),
                resp.surviving_candidates,
                resp.fallback_used
            )?;
            // New decisions.
            let m = resp.segments.len();
            for (i, seg) in resp.segments.iter().enumerate() {
                let is_dec = decided.iter().any(|(a, b, _)| *a == seg.start && *b == seg.end);
                if is_dec || m - 1 - i < RIGHT_CONTEXT {
                    continue;
                }
                if seg.margin >= PROVISIONAL_THRESHOLD && seg.agree && !seg.unknown {
                    decided.push((seg.start, seg.end, seg.surface.clone()));
                    dec_total += 1;
                    if !correct[i] {
                        dec_wrong += 1;
                    }
                }
            }
            decided.sort_by_key(|d| d.0);
            prev_ends = resp.segments.iter().map(|x| x.end).collect();
        }
        if si % 10 == 0 {
            eprintln!("  filtering: sentence {si}/{}", sentences.len());
        }
    }
    w.flush()?;
    let mut sv = surviving.clone();
    sv.sort_by(f64::total_cmp);
    let mut hist: BTreeMap<String, usize> = BTreeMap::new();
    for v in &surviving {
        *hist.entry(format!("{v:02}")).or_default() += 1;
    }
    Ok(json!({
        "right_context": RIGHT_CONTEXT,
        "threshold": PROVISIONAL_THRESHOLD,
        "judgments": judgments,
        "judgments_with_decided": with_decided,
        "fallback_full_reading": fallback,
        "fallback_full_reading_rate": ratio(fallback, with_decided),
        "fallback_any_reading": fallback_any,
        "fallback_any_reading_rate": ratio(fallback_any, with_decided),
        "decided_surface_violations": kept_violations,
        "surviving_candidates": quantiles(surviving),
        "surviving_histogram": hist,
        "undecided_accuracy_with_fallback": ratio(und_fb_ok, und_fb),
        "undecided_with_fallback": und_fb,
        "undecided_accuracy_without_fallback": ratio(und_nofb_ok, und_nofb),
        "undecided_without_fallback": und_nofb,
        "decisions": dec_total,
        "decisions_wrong": dec_wrong,
    }))
}

/// Every previous boundary up to the rightmost decided end, with the decided surfaces.
fn build_fixed(prev_ends: &[usize], decided: &[(usize, usize, String)]) -> Vec<FixedSpan> {
    let Some(limit) = decided.iter().map(|d| d.1).max() else {
        return Vec::new();
    };
    let mut ends: Vec<usize> = prev_ends.iter().copied().filter(|&x| x <= limit).collect();
    for d in decided {
        ends.push(d.0);
        ends.push(d.1);
    }
    ends.retain(|&x| x > 0);
    ends.sort_unstable();
    ends.dedup();
    let mut start = 0;
    ends.into_iter()
        .map(|end| {
            let surface = decided.iter().find(|d| d.0 == start && d.1 == end).map(|d| d.2.clone());
            start = end;
            FixedSpan { end, surface }
        })
        .collect()
}

/// Hold-3 sliding preedit: at step k the preedit is gold bunsetsu `k-2..=k` and the
/// left context is all earlier corpus text plus the bunsetsu that already flowed, so
/// the 40-character window moves at every step (KV cache miss). Only steps whose left
/// context has at least 40 characters are timed.
fn run_timing(assets: &Assets, sentences: &[Sentence], out: &std::path::Path) -> anyhow::Result<Value> {
    let mut w = std::io::BufWriter::new(std::fs::File::create(out.join("timing.csv"))?);
    writeln!(w, "model,sentence,step,preedit_segments,left_chars,elapsed_ms")?;
    let mut res = serde_json::Map::new();
    for model in [Model::Xsmall, Model::Small] {
        let mut e = Engine::load(assets, model, EngineOptions::default())?;
        e.set_memo(false);
        let mut ms: Vec<f64> = Vec::new();
        let mut prior = String::new();
        for (si, s) in sentences.iter().enumerate() {
            let n = s.bunsetsu.len();
            for k in 0..n {
                let from = (k + 1).saturating_sub(HOLD);
                let mut left = prior.clone();
                for b in &s.bunsetsu[..from] {
                    left.push_str(&b.surface);
                }
                let left_chars = left.chars().count();
                if left_chars < 40 {
                    continue;
                }
                let reading = reading_of(s, from, k + 1);
                let resp = e.judge(&Request {
                    left_context: &left,
                    reading: &reading,
                    fixed: &[],
                    right_context: RIGHT_CONTEXT,
                    detect: false,
                    cut: None,
                })?;
                let t = resp.elapsed.as_secs_f64() * 1000.0;
                writeln!(w, "{},{si},{k},{},{left_chars},{t}", model.name(), resp.segments.len())?;
                ms.push(t);
            }
            prior.push_str(&s.text);
        }
        let mean = if ms.is_empty() { f64::NAN } else { ms.iter().sum::<f64>() / ms.len() as f64 };
        let mut sorted = ms.clone();
        sorted.sort_by(f64::total_cmp);
        let p95 = quantile(&sorted, 0.95);
        let p95v = p95.as_f64().unwrap_or(f64::NAN);
        eprintln!("  timing {}: n={} mean={mean:.2}ms p95={p95v:.2}ms", model.name(), ms.len());
        res.insert(
            model.name().to_string(),
            json!({
                "judgments": ms.len(),
                "mean_ms": mean,
                "p50_ms": quantile(&sorted, 0.5),
                "p95_ms": p95,
                "max_ms": quantile(&sorted, 1.0),
                "p95_below_target": p95v < P95_TARGET_MS,
            }),
        );
    }
    res.insert("target_p95_ms".into(), json!(P95_TARGET_MS));
    w.flush()?;
    Ok(Value::Object(res))
}
