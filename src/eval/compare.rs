//! The additional comparisons of `tacitype eval` (SC6; SYNTHESIS § 指標の定義の細部,
//! § 閾値と「有力」線引きの暫定既定値と振る範囲, § 評価の実行モデル).
//!
//! Setting points vary exactly one knob of the loaded (default) configuration: hold
//! 1・2・3, comma `plain`・`period`, right context 0〜3, and the confidence threshold
//! 0〜8 nats in 0.5 steps (17 points). They run serially, in that fixed order, on the
//! one engine after the main run; the caller turns the scoring memo on for them, so
//! their times never feed the re-evaluation p95 (that comes from the main run only).
//! Points with an identical decision configuration are run once and reused.
//!
//! All rates use the gold bunsetsu count as the denominator (E13) except the
//! misdecision rate (÷ early-flushed, the headline) and the rule-of-three upper bound.
//! Rates about early-flushed bunsetsu (`misdecision_rate`, `misdecision_rate_all`,
//! `rule_of_three_upper`) are written empty when a point has no early flush, so a
//! point that never commits early never shows a 0 % misdecision rate (N3). Values are
//! written unrounded (`{}`); rounding happens only in the graph labels.

use std::collections::BTreeMap;

use crate::corpus::Sentence;
use crate::engine::Judge;
use crate::sim::{self, Comma, Decision, LearnedSets, SimConfig, SimLog};

use super::metrics::{self, Metrics, csv_field, nearest_rank};

/// Thresholds of the trade-off curve: 0, 0.5, …, 8.0 nats.
pub fn thresholds() -> Vec<f64> {
    (0..=16).map(|i| f64::from(i) * 0.5).collect()
}

pub const HOLDS: [u8; 3] = [1, 2, 3];
pub const COMMAS: [Comma; 2] = [Comma::Plain, Comma::Period];
pub const RIGHT_CONTEXTS: [u8; 4] = [0, 1, 2, 3];

/// What one setting point contributes to the comparison CSVs.
#[derive(Clone, Debug, PartialEq)]
pub struct PointSummary {
    pub decision: Decision,
    pub metrics: Metrics,
    /// Early-flushed wrong gold bunsetsu whose error was signalled in the grace period.
    pub detected_in_grace: u64,
    /// Early-flushed wrong gold bunsetsu without that signal (flushed after the grace).
    pub undetected_after_grace: u64,
    /// Preedit length (chars) per judged step: nearest-rank median, nearest-rank p95,
    /// maximum.
    pub preedit_median: Option<u64>,
    pub preedit_p95: Option<u64>,
    pub preedit_max: Option<u64>,
}

impl PointSummary {
    pub fn from_log(decision: &Decision, log: &SimLog) -> PointSummary {
        let metrics = metrics::compute(log, 0);
        let early_wrong = log.gold.iter().filter(|g| !g.forced && !g.correct);
        let detected = early_wrong.clone().filter(|g| g.detected_in_grace).count() as u64;
        let undetected = early_wrong.filter(|g| !g.detected_in_grace).count() as u64;
        // The judged steps, as `mean_preedit_chars` (every bunsetsu step is judged).
        let preedit: Vec<u64> =
            log.steps.iter().filter(|s| s.judged != Some(false)).map(|s| s.preedit_chars as u64).collect();
        PointSummary {
            decision: decision.clone(),
            metrics,
            detected_in_grace: detected,
            undetected_after_grace: undetected,
            preedit_median: nearest_rank(&preedit, 50.0),
            preedit_p95: nearest_rank(&preedit, 95.0),
            preedit_max: preedit.iter().copied().max(),
        }
    }
}

/// The summaries of every setting point, each list in its CSV row order.
#[derive(Clone, Debug, PartialEq)]
pub struct Comparisons {
    pub hold: Vec<PointSummary>,
    pub comma: Vec<PointSummary>,
    pub right_context: Vec<PointSummary>,
    pub tradeoff: Vec<PointSummary>,
}

/// Runs every setting point serially in the fixed order hold → comma → right context →
/// threshold. `progress(kind, i, n)` is called before each point (1-based `i`).
pub fn run_points<J: Judge>(
    judge: &mut J,
    sentences: &[Sentence],
    base: &SimConfig,
    progress: &mut dyn FnMut(&str, usize, usize),
) -> anyhow::Result<Comparisons> {
    let mut done: Vec<PointSummary> = Vec::new();
    let mut point = |judge: &mut J, cfg: SimConfig| -> anyhow::Result<PointSummary> {
        if let Some(p) = done.iter().find(|p| p.decision == cfg.decision) {
            return Ok(p.clone());
        }
        let log = sim::run(judge, sentences, &cfg, &LearnedSets::default())?;
        let p = PointSummary::from_log(&cfg.decision, &log);
        done.push(p.clone());
        Ok(p)
    };
    let with = |f: &dyn Fn(&mut Decision)| {
        let mut cfg = base.clone();
        f(&mut cfg.decision);
        cfg
    };

    let mut hold = Vec::new();
    for (i, h) in HOLDS.iter().enumerate() {
        progress("hold", i + 1, HOLDS.len());
        hold.push(point(judge, with(&|d| d.hold = *h))?);
    }
    let mut comma = Vec::new();
    for (i, c) in COMMAS.iter().enumerate() {
        progress("comma", i + 1, COMMAS.len());
        comma.push(point(judge, with(&|d| d.comma = *c))?);
    }
    let mut right_context = Vec::new();
    for (i, r) in RIGHT_CONTEXTS.iter().enumerate() {
        progress("right-context", i + 1, RIGHT_CONTEXTS.len());
        right_context.push(point(judge, with(&|d| d.right_context = *r))?);
    }
    let ts = thresholds();
    let mut tradeoff = Vec::new();
    for (i, t) in ts.iter().enumerate() {
        progress("tradeoff", i + 1, ts.len());
        tradeoff.push(point(judge, with(&|d| d.threshold_nats = *t))?);
    }
    Ok(Comparisons { hold, comma, right_context, tradeoff })
}

/// Unrounded `{}` form; NaN is an empty field.
fn f(v: f64) -> String {
    if v.is_nan() { String::new() } else { format!("{v}") }
}

/// A rate about early-flushed bunsetsu: empty when there was no early flush.
fn early_rate(m: &Metrics, v: f64) -> String {
    if m.early_flushed == 0 { String::new() } else { f(v) }
}

fn opt(v: Option<u64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

fn ratio(num: u64, den: u64) -> f64 {
    if den == 0 { f64::NAN } else { num as f64 / den as f64 }
}

pub fn comma_name(c: Comma) -> &'static str {
    match c {
        Comma::Plain => "plain",
        Comma::Period => "period",
    }
}

pub const HOLD_HEADER: &str = "hold,gold_bunsetsu,early_flushed,early_wrong,misdecision_rate,misdecision_rate_all,mean_preedit_chars,detected_in_grace,undetected_after_grace";

pub fn hold_csv(points: &[PointSummary]) -> String {
    let mut s = format!("{HOLD_HEADER}\n");
    for p in points {
        let m = &p.metrics;
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            p.decision.hold,
            m.gold_bunsetsu,
            m.early_flushed,
            m.early_wrong,
            early_rate(m, m.misdecision_rate),
            early_rate(m, m.misdecision_rate_all),
            f(m.mean_preedit_chars),
            p.detected_in_grace,
            p.undetected_after_grace
        ));
    }
    s
}

pub const COMMA_HEADER: &str = "comma,gold_bunsetsu,early_flushed,early_wrong,misdecision_rate,misdecision_rate_all,preedit_mean,preedit_median,preedit_p95,preedit_max";

pub fn comma_csv(points: &[PointSummary]) -> String {
    let mut s = format!("{COMMA_HEADER}\n");
    for p in points {
        let m = &p.metrics;
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            comma_name(p.decision.comma),
            m.gold_bunsetsu,
            m.early_flushed,
            m.early_wrong,
            early_rate(m, m.misdecision_rate),
            early_rate(m, m.misdecision_rate_all),
            f(m.mean_preedit_chars),
            opt(p.preedit_median),
            opt(p.preedit_p95),
            opt(p.preedit_max)
        ));
    }
    s
}

pub const RIGHT_CONTEXT_HEADER: &str =
    "right_context,gold_bunsetsu,correct_total,final_accuracy,early_flushed,early_wrong,early_commit_rate,misdecision_rate";

pub fn right_context_csv(points: &[PointSummary]) -> String {
    let mut s = format!("{RIGHT_CONTEXT_HEADER}\n");
    for p in points {
        let m = &p.metrics;
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            p.decision.right_context,
            m.gold_bunsetsu,
            m.correct_total,
            f(m.final_accuracy),
            m.early_flushed,
            m.early_wrong,
            f(m.early_commit_rate),
            early_rate(m, m.misdecision_rate)
        ));
    }
    s
}

pub const TRADEOFF_HEADER: &str = "threshold_nats,gold_bunsetsu,early_flushed,early_wrong,early_commit_rate,misdecision_rate,misdecision_rate_all,rule_of_three_upper";

pub fn tradeoff_csv(points: &[PointSummary]) -> String {
    let mut s = format!("{TRADEOFF_HEADER}\n");
    for p in points {
        let m = &p.metrics;
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            f(p.decision.threshold_nats),
            m.gold_bunsetsu,
            m.early_flushed,
            m.early_wrong,
            f(m.early_commit_rate),
            early_rate(m, m.misdecision_rate),
            early_rate(m, m.misdecision_rate_all),
            early_rate(m, m.rule_of_three_upper)
        ));
    }
    s
}

pub const BOUNDARY_HEADER: &str = "source,gold_bunsetsu,boundary_ok,boundary_accuracy";

/// Gold bunsetsu whose both ends are boundaries of the draft-only segmentation
/// ([`Judge::draft`] over each sentence's whole reading): `(gold, ok)`.
pub fn draft_boundaries<J: Judge>(judge: &mut J, sentences: &[Sentence]) -> anyhow::Result<(u64, u64)> {
    let (mut gold, mut ok) = (0u64, 0u64);
    for sent in sentences.iter().filter(|s| !s.bunsetsu.is_empty()) {
        let reading: String = sent.bunsetsu.iter().map(|b| b.reading.as_str()).collect();
        let draft = judge.draft(&reading)?;
        let starts: std::collections::BTreeSet<usize> = draft.iter().map(|c| c.start).collect();
        let ends: std::collections::BTreeSet<usize> = draft.iter().map(|c| c.end).collect();
        let mut pos = 0;
        for b in &sent.bunsetsu {
            let end = pos + b.reading.len();
            gold += 1;
            if starts.contains(&pos) && ends.contains(&end) {
                ok += 1;
            }
            pos = end;
        }
    }
    Ok((gold, ok))
}

/// `boundary.csv`: the `draft` row from [`draft_boundaries`], the `zenz` row from the
/// main run's `GoldRecord::boundary_ok`.
pub fn boundary_csv(draft: (u64, u64), main: &SimLog) -> String {
    let zenz_gold = main.gold.len() as u64;
    let zenz_ok = main.gold.iter().filter(|g| g.boundary_ok).count() as u64;
    format!(
        "{BOUNDARY_HEADER}\ndraft,{},{},{}\nzenz,{zenz_gold},{zenz_ok},{}\n",
        draft.0,
        draft.1,
        f(ratio(draft.1, draft.0)),
        f(ratio(zenz_ok, zenz_gold))
    )
}

pub const CANDIDATES_HEADER: &str = "gold_bunsetsu,candidate_hit,candidate_hit_rate";

pub fn candidates_csv(main: &SimLog) -> String {
    let gold = main.gold.len() as u64;
    let hit = main.gold.iter().filter(|g| g.candidate_hit).count() as u64;
    format!("{CANDIDATES_HEADER}\n{gold},{hit},{}\n", f(ratio(hit, gold)))
}

pub const EXTENDED_HEADER: &str = "gold_bunsetsu,extended,extended_rate";

pub fn extended_csv(main: &SimLog) -> String {
    let gold = main.gold.len() as u64;
    let ext = main.gold.iter().filter(|g| g.extended).count() as u64;
    format!("{EXTENDED_HEADER}\n{gold},{ext},{}\n", f(ratio(ext, gold)))
}

pub const EXTENDED_WORDS_HEADER: &str = "reading,surface,count";

/// Extended gold bunsetsu grouped by (reading, gold surface); most frequent first,
/// ties by reading then surface.
pub fn extended_words_csv(main: &SimLog) -> String {
    let mut counts: BTreeMap<(&str, &str), u64> = BTreeMap::new();
    for g in main.gold.iter().filter(|g| g.extended) {
        *counts.entry((g.reading.as_str(), g.surface.as_str())).or_default() += 1;
    }
    let mut rows: Vec<((&str, &str), u64)> = counts.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut s = format!("{EXTENDED_WORDS_HEADER}\n");
    for ((reading, surface), count) in rows {
        s.push_str(&format!("{},{},{count}\n", csv_field(reading), csv_field(surface)));
    }
    s
}
