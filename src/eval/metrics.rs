//! The metric table of `tacitype eval` (SC6, SC11; SYNTHESIS § 指標の定義の細部).
//!
//! Counts are taken over the gold (reference) bunsetsu of [`SimLog::gold`]. A gold
//! bunsetsu is early-flushed when none of the engine segments covering it was flushed
//! by force (period, comma as period, paragraph end, context break); forced flushes
//! never count as early (SC11, E19). Rates use the gold bunsetsu count as the
//! denominator (E13), except `misdecision_rate`, the headline, whose denominator is
//! the early-flushed count. A rate whose denominator is 0 is `f64::NAN`.
//!
//! CSV values are written unrounded (`{}`); only [`format_table`] rounds. Every row
//! ends with the Wilson 95% intervals of `misdecision_rate` and `early_commit_rate`
//! (`*_lo95`, `*_hi95`; empty when the denominator is 0; sekkai M009 E2).
//!
//! Keystroke runs (M002 SC2; SYNTHESIS § 打鍵ベースの指標の列と既存の列の数え方) add the
//! columns of [`METRICS_HEADER_KEYSTROKE`] after the M001 ones ([`Keystroke`]). There,
//! `mean_preedit_chars` and `reeval_p95_ms` count only the judged keystroke steps
//! (`judged != Some(false)`); in bunsetsu runs every step is judged, so the values are
//! M001's. Early and wrong flushes stay counted over the gold bunsetsu.

use serde::Serialize;

use crate::sim::{Comma, SimConfig, SimLog, Step, StepRecord};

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
    /// The keystroke columns; `None` for a log without keystroke steps.
    pub keystroke: Option<Keystroke>,
}

/// The keystroke-based metrics (M002 SC2, E4).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Keystroke {
    /// Mean of `chars_flushed_step - complete_step` over every gold bunsetsu (forced
    /// flushes included); NaN when there is none.
    pub lag_keys_mean: f64,
    /// Nearest-rank median and p95 of the same values.
    pub lag_keys_median: Option<u64>,
    pub lag_keys_p95: Option<u64>,
    /// `forced_flushed / gold_bunsetsu`.
    pub forced_flush_share: f64,
    /// Mean `preedit_chars` and `preedit_keys` over every keystroke step.
    pub mean_preedit_kana: f64,
    pub mean_preedit_keys: f64,
}

pub const METRICS_HEADER: &str = "label,model,threshold_nats,strong_nats,hold,right_context,comma,gold_bunsetsu,early_flushed,early_wrong,forced_flushed,correct_total,early_commit_rate,misdecision_rate,misdecision_rate_all,rule_of_three_upper,final_accuracy,mean_preedit_chars,reeval_p95_ms,excluded_sentences,misdecision_rate_lo95,misdecision_rate_hi95,early_commit_rate_lo95,early_commit_rate_hi95";

/// The header of a keystroke run: [`METRICS_HEADER`] and the keystroke columns.
pub const METRICS_HEADER_KEYSTROKE: &str = "label,model,threshold_nats,strong_nats,hold,right_context,comma,gold_bunsetsu,early_flushed,early_wrong,forced_flushed,correct_total,early_commit_rate,misdecision_rate,misdecision_rate_all,rule_of_three_upper,final_accuracy,mean_preedit_chars,reeval_p95_ms,excluded_sentences,step,lag_keys_mean,lag_keys_median,lag_keys_p95,forced_flush_share,mean_preedit_kana,mean_preedit_keys,misdecision_rate_lo95,misdecision_rate_hi95,early_commit_rate_lo95,early_commit_rate_hi95";

/// The metrics header for `step`.
pub fn metrics_header(step: Step) -> &'static str {
    match step {
        Step::Keystroke => METRICS_HEADER_KEYSTROKE,
        Step::Bunsetsu => METRICS_HEADER,
    }
}

const WILSON_Z: f64 = 1.959963984540054;

/// Wilson score 95% interval of `k` successes in `n` trials, clamped to `0..=1`;
/// `None` when `n == 0`.
pub fn wilson_95(k: u64, n: u64) -> Option<(f64, f64)> {
    if n == 0 {
        return None;
    }
    let (k, n) = (k as f64, n as f64);
    let z2 = WILSON_Z * WILSON_Z;
    let p = k / n;
    let den = 1.0 + z2 / n;
    let center = (p + z2 / (2.0 * n)) / den;
    let half = WILSON_Z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / den;
    Some(((center - half).clamp(0.0, 1.0), (center + half).clamp(0.0, 1.0)))
}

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
    // Judged steps only (every bunsetsu step is judged).
    let judged: Vec<&StepRecord> = log.steps.iter().filter(|s| s.judged != Some(false)).collect();
    let preedit_sum: u64 = judged.iter().map(|s| s.preedit_chars as u64).sum();
    let mean_preedit_chars = ratio(preedit_sum, judged.len() as u64);
    let reeval_p95_ms = if log.steps.iter().any(|s| s.memo) {
        None
    } else {
        let us: Vec<u64> = judged.iter().map(|s| s.elapsed_us).collect();
        nearest_rank(&us, 95.0).map(|v| v as f64 / 1000.0)
    };
    let keystroke = keystroke_metrics(log, forced_flushed, gold_bunsetsu);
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
        keystroke,
    }
}

/// The keystroke columns; `None` when the log has no keystroke step.
fn keystroke_metrics(log: &SimLog, forced_flushed: u64, gold_bunsetsu: u64) -> Option<Keystroke> {
    let steps: Vec<&StepRecord> = log.steps.iter().filter(|s| s.judged.is_some()).collect();
    if steps.is_empty() {
        return None;
    }
    let lags: Vec<u64> = log
        .gold
        .iter()
        .filter_map(|g| Some(g.chars_flushed_step?.saturating_sub(g.complete_step?)))
        .collect();
    let kana: u64 = steps.iter().map(|s| s.preedit_chars as u64).sum();
    let keys: u64 = steps.iter().map(|s| s.preedit_keys.unwrap_or(0) as u64).sum();
    Some(Keystroke {
        lag_keys_mean: ratio(lags.iter().sum(), lags.len() as u64),
        lag_keys_median: nearest_rank(&lags, 50.0),
        lag_keys_p95: nearest_rank(&lags, 95.0),
        forced_flush_share: ratio(forced_flushed, gold_bunsetsu),
        mean_preedit_kana: ratio(kana, steps.len() as u64),
        mean_preedit_keys: ratio(keys, steps.len() as u64),
    })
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

/// One CSV row in [`metrics_header`]`(cfg.step)` order (no trailing newline): the
/// M001 columns, then, for a keystroke run, the keystroke columns (empty when the
/// log had no keystroke step).
pub fn metrics_csv_row(label: &str, cfg: &SimConfig, m: &Metrics) -> String {
    let d = &cfg.decision;
    let mut row = [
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
    .join(",");
    if cfg.step == Step::Keystroke {
        let opt = |v: Option<u64>| v.map(|v| v.to_string()).unwrap_or_default();
        let k = m.keystroke.as_ref();
        let cols = [
            "keystroke".to_string(),
            k.map(|k| f(k.lag_keys_mean)).unwrap_or_default(),
            opt(k.and_then(|k| k.lag_keys_median)),
            opt(k.and_then(|k| k.lag_keys_p95)),
            k.map(|k| f(k.forced_flush_share)).unwrap_or_default(),
            k.map(|k| f(k.mean_preedit_kana)).unwrap_or_default(),
            k.map(|k| f(k.mean_preedit_keys)).unwrap_or_default(),
        ];
        for c in cols {
            row.push(',');
            row.push_str(&c);
        }
    }
    let (mis, early) = intervals(m);
    for v in [mis.map(|i| i.0), mis.map(|i| i.1), early.map(|i| i.0), early.map(|i| i.1)] {
        row.push(',');
        row.push_str(&v.map(f).unwrap_or_default());
    }
    row
}

/// The Wilson 95% intervals of `misdecision_rate` (`early_wrong / early_flushed`) and
/// `early_commit_rate` (`early_flushed / gold_bunsetsu`); `None` when the denominator is 0.
pub fn intervals(m: &Metrics) -> (Option<(f64, f64)>, Option<(f64, f64)>) {
    (wilson_95(m.early_wrong, m.early_flushed), wilson_95(m.early_flushed, m.gold_bunsetsu))
}

/// The `metrics` object of eval's `run.json`: counts, rates, the two Wilson 95%
/// intervals as `[lo, hi]` and the lag statistics, unrounded; NaN and missing values
/// are null.
pub fn metrics_json(m: &Metrics) -> serde_json::Value {
    let num = |v: f64| if v.is_nan() { serde_json::Value::Null } else { serde_json::json!(v) };
    let pair = |i: Option<(f64, f64)>| i.map(|(lo, hi)| serde_json::json!([lo, hi])).unwrap_or(serde_json::Value::Null);
    let (mis, early) = intervals(m);
    let k = m.keystroke.as_ref();
    serde_json::json!({
        "gold_bunsetsu": m.gold_bunsetsu,
        "early_flushed": m.early_flushed,
        "early_wrong": m.early_wrong,
        "forced_flushed": m.forced_flushed,
        "early_commit_rate": num(m.early_commit_rate),
        "misdecision_rate": num(m.misdecision_rate),
        "misdecision_rate_wilson95": pair(mis),
        "early_commit_rate_wilson95": pair(early),
        "lag_keys_mean": k.map(|k| num(k.lag_keys_mean)).unwrap_or(serde_json::Value::Null),
        "lag_keys_median": k.and_then(|k| k.lag_keys_median),
        "lag_keys_p95": k.and_then(|k| k.lag_keys_p95),
        "forced_flush_share": k.map(|k| num(k.forced_flush_share)).unwrap_or(serde_json::Value::Null),
    })
}

/// `metrics.csv` (or `compare.csv`) text: the header for `cfg.step` and one row per
/// `(label, metrics)`.
pub fn metrics_csv(cfg: &SimConfig, rows: &[(&str, &Metrics)]) -> String {
    let mut s = format!("{}\n", metrics_header(cfg.step));
    for (label, m) in rows {
        s.push_str(&metrics_csv_row(label, cfg, m));
        s.push('\n');
    }
    s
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
    let mut rows = rows;
    if let Some(k) = &m.keystroke {
        let opt = |v: Option<u64>| v.map(|v| v.to_string()).unwrap_or_else(|| "-".to_string());
        rows.extend([
            ("確定遅れ打鍵数 平均", num(k.lag_keys_mean)),
            ("確定遅れ打鍵数 中央値", opt(k.lag_keys_median)),
            ("確定遅れ打鍵数 p95", opt(k.lag_keys_p95)),
            ("強制で流れた文節の割合", pct(k.forced_flush_share)),
            ("平均 preedit 長（かな文字、全打鍵）", num(k.mean_preedit_kana)),
            ("平均 preedit 長（打鍵、全打鍵）", num(k.mean_preedit_keys)),
        ]);
    }
    rows.push(("誤確定率の 95% 区間（Wilson）", wilson_line(m)));
    rows.push(("早期確定率の 95% 区間（Wilson）", early_wilson_line(m)));
    let mut s = String::new();
    for (k, v) in rows {
        s.push_str(&format!("  {k}: {v}\n"));
    }
    s
}

/// The Wilson 95% interval of `misdecision_rate` (÷ early-flushed) for display:
/// `lo% – hi%` with two decimals, `-` when nothing was flushed early.
pub fn wilson_line(m: &Metrics) -> String {
    match wilson_95(m.early_wrong, m.early_flushed) {
        Some((lo, hi)) => format!("{:.2}% – {:.2}%", lo * 100.0, hi * 100.0),
        None => "-".to_string(),
    }
}

/// The Wilson 95% interval of `early_commit_rate` (÷ gold bunsetsu) for display, in
/// the form of [`wilson_line`]; `-` when there is no gold bunsetsu.
pub fn early_wilson_line(m: &Metrics) -> String {
    match wilson_95(m.early_flushed, m.gold_bunsetsu) {
        Some((lo, hi)) => format!("{:.2}% – {:.2}%", lo * 100.0, hi * 100.0),
        None => "-".to_string(),
    }
}
