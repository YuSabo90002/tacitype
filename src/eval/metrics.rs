//! The metric table of `tacitype eval` (SC6, SC11; SYNTHESIS § 指標の定義の細部).
//!
//! Counts are taken over the gold (reference) bunsetsu of [`SimLog::gold`]. A gold
//! bunsetsu is early-flushed when none of the engine segments covering it was flushed
//! by force (period, comma as period, paragraph end, context break); forced flushes
//! never count as early (SC11, E19). Rates use the gold bunsetsu count as the
//! denominator (E13), except `misdecision_rate`, the headline, whose denominator is
//! the early-flushed count. A rate whose denominator is 0 is `f64::NAN`.
//!
//! CSV values are written unrounded (`{}`); only [`format_table`] rounds.

use serde::Serialize;

use crate::sim::{Comma, SimConfig, SimLog};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Metrics {
    pub gold_bunsetsu: u64,
    pub early_flushed: u64,
    pub early_wrong: u64,
    pub forced_flushed: u64,
    pub correct_total: u64,
    pub early_commit_rate: f64,
    pub misdecision_rate: f64,
    pub misdecision_rate_all: f64,
    pub rule_of_three_upper: f64,
    pub final_accuracy: f64,
    pub mean_preedit_chars: f64,
    pub reeval_p95_ms: Option<f64>,
    pub excluded_sentences: u64,
}

pub const METRICS_HEADER: &str = "label,model,threshold_nats,strong_nats,hold,right_context,comma,gold_bunsetsu,early_flushed,early_wrong,forced_flushed,correct_total,early_commit_rate,misdecision_rate,misdecision_rate_all,rule_of_three_upper,final_accuracy,mean_preedit_chars,reeval_p95_ms,excluded_sentences";

fn ratio(num: u64, den: u64) -> f64 {
    if den == 0 { f64::NAN } else { num as f64 / den as f64 }
}

/// Nearest-rank percentile `p` (0 < p <= 100) of `values`; `None` when empty.
pub fn nearest_rank(values: &[u64], p: f64) -> Option<u64> {
    if values.is_empty() {
        return None;
    }
    let mut v = values.to_vec();
    v.sort_unstable();
    let rank = ((p / 100.0) * v.len() as f64).ceil() as usize;
    Some(v[rank.clamp(1, v.len()) - 1])
}

pub fn compute(log: &SimLog, excluded_sentences: u64) -> Metrics {
    let gold_bunsetsu = log.gold.len() as u64;
    let mut early_flushed = 0;
    let mut early_wrong = 0;
    let mut forced_flushed = 0;
    let mut correct_total = 0;
    for g in &log.gold {
        if g.forced {
            forced_flushed += 1;
        } else {
            early_flushed += 1;
            if !g.correct {
                early_wrong += 1;
            }
        }
        if g.correct {
            correct_total += 1;
        }
    }
    let preedit_sum: u64 = log.steps.iter().map(|s| s.preedit_chars as u64).sum();
    let mean_preedit_chars = ratio(preedit_sum, log.steps.len() as u64);
    let reeval_p95_ms = if log.steps.iter().any(|s| s.memo) {
        None
    } else {
        let us: Vec<u64> = log.steps.iter().map(|s| s.elapsed_us).collect();
        nearest_rank(&us, 95.0).map(|v| v as f64 / 1000.0)
    };
    Metrics {
        gold_bunsetsu,
        early_flushed,
        early_wrong,
        forced_flushed,
        correct_total,
        early_commit_rate: ratio(early_flushed, gold_bunsetsu),
        misdecision_rate: ratio(early_wrong, early_flushed),
        misdecision_rate_all: ratio(early_wrong, gold_bunsetsu),
        rule_of_three_upper: ratio(3, early_flushed),
        final_accuracy: ratio(correct_total, gold_bunsetsu),
        mean_preedit_chars,
        reeval_p95_ms,
        excluded_sentences,
    }
}

/// Unrounded `{}` form; NaN is an empty field.
fn f(v: f64) -> String {
    if v.is_nan() { String::new() } else { format!("{v}") }
}

fn comma_name(c: Comma) -> &'static str {
    match c {
        Comma::Plain => "plain",
        Comma::Period => "period",
    }
}

/// One CSV row in [`METRICS_HEADER`] order (no trailing newline).
pub fn metrics_csv_row(label: &str, cfg: &SimConfig, m: &Metrics) -> String {
    let d = &cfg.decision;
    [
        csv_field(label),
        cfg.model.name().to_string(),
        f(d.threshold_nats),
        f(d.strong_nats),
        d.hold.to_string(),
        d.right_context.to_string(),
        comma_name(d.comma).to_string(),
        m.gold_bunsetsu.to_string(),
        m.early_flushed.to_string(),
        m.early_wrong.to_string(),
        m.forced_flushed.to_string(),
        m.correct_total.to_string(),
        f(m.early_commit_rate),
        f(m.misdecision_rate),
        f(m.misdecision_rate_all),
        f(m.rule_of_three_upper),
        f(m.final_accuracy),
        f(m.mean_preedit_chars),
        m.reeval_p95_ms.map(f).unwrap_or_default(),
        m.excluded_sentences.to_string(),
    ]
    .join(",")
}

/// Quotes a CSV field when it contains a comma, a quote or a line break.
pub fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn pct(v: f64) -> String {
    if v.is_nan() { "-".to_string() } else { format!("{:.2}%", v * 100.0) }
}

fn num(v: f64) -> String {
    if v.is_nan() { "-".to_string() } else { format!("{v:.2}") }
}

/// The rounded table for standard output (display only; CSV keeps full precision).
pub fn format_table(m: &Metrics) -> String {
    let rows: Vec<(&str, String)> = vec![
        ("正解文節数", m.gold_bunsetsu.to_string()),
        ("早期確定数（強制で流れたものを除く）", m.early_flushed.to_string()),
        ("強制で流れた文節数", m.forced_flushed.to_string()),
        ("早期確定率", pct(m.early_commit_rate)),
        ("誤確定率（÷ 早期確定数）", format!("{} （{} / {}）", pct(m.misdecision_rate), m.early_wrong, m.early_flushed)),
        ("誤確定率（÷ 全正解文節数）", pct(m.misdecision_rate_all)),
        ("rule-of-three の上限（3 / 早期確定数）", pct(m.rule_of_three_upper)),
        ("文末の正解率", format!("{} （{} / {}）", pct(m.final_accuracy), m.correct_total, m.gold_bunsetsu)),
        ("平均 preedit 長（文字）", num(m.mean_preedit_chars)),
        (
            "再評価時間 p95",
            m.reeval_p95_ms.map(|v| format!("{v:.2} ms")).unwrap_or_else(|| "-（メモありの実行）".to_string()),
        ),
        ("除外した文", m.excluded_sentences.to_string()),
    ];
    let mut s = String::new();
    for (k, v) in rows {
        s.push_str(&format!("  {k}: {v}\n"));
    }
    s
}
