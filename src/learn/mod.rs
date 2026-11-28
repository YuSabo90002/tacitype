//! `tacitype learn` — history learning (SC7, SC11; SYNTHESIS § 履歴学習).
//!
//! The corpus is taken in its JSONL order, which is the E7 time order (argument
//! order, directories in ascending file-name order, files top to bottom). It is cut
//! after the first sentence at which the cumulative gold-bunsetsu count reaches half
//! of the total (`2 × cumulative ≥ total`, E8); a sentence is never split.
//!
//! The first half runs through [`sim::run`] with empty [`LearnedSets`], and its
//! engine segments give the two sets (readings are the engine segments' `reading`):
//!
//! - risky: every reading of a segment that came out wrong in the first half;
//! - instant: every reading decided (`decided_step` is set) at least
//!   `learn.instant_min_count` times in the first half and never wrong there.
//!
//! The second half then runs twice on the same judge, serially: `learn_off` with
//! empty sets and `learn_on` with the learned ones. Both sides add the readings of
//! wrong segments at each sentence end in the same way (inside [`sim::run`]). Only the
//! second-half sentences are passed to those runs, so the metrics count the second
//! half only (SC11). sweet-engine's own `learn` is not used.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context as _, bail};

use crate::assets::Assets;
use crate::corpus::Sentence;
use crate::engine::{Engine, Judge};
use crate::eval::metrics::{self, Metrics};
use crate::output;
use crate::sim::{self, LearnedSets, SimConfig, SimLog};

/// Number of first-half sentences (E8): the sentences up to and including the first
/// one at which `2 × cumulative gold bunsetsu ≥ total`. `0` only for an empty corpus.
pub fn split_point(sentences: &[Sentence]) -> usize {
    let total: u64 = sentences.iter().map(|s| s.bunsetsu.len() as u64).sum();
    let mut cumulative: u64 = 0;
    for (i, s) in sentences.iter().enumerate() {
        cumulative += s.bunsetsu.len() as u64;
        if 2 * cumulative >= total {
            return i + 1;
        }
    }
    sentences.len()
}

/// Builds the risky and instant sets from the first half's run.
pub fn build_sets(first_half: &SimLog, instant_min_count: u32) -> LearnedSets {
    let mut risky = BTreeSet::new();
    let mut decided: BTreeMap<&str, u32> = BTreeMap::new();
    for r in &first_half.segments {
        if !r.correct {
            risky.insert(r.reading.clone());
        } else if r.decided_step.is_some() {
            *decided.entry(r.reading.as_str()).or_insert(0) += 1;
        }
    }
    let instant = decided
        .into_iter()
        .filter(|(reading, n)| *n >= instant_min_count && !risky.contains(*reading))
        .map(|(reading, _)| reading.to_string())
        .collect();
    LearnedSets { risky, instant }
}

/// The result of one history-learning comparison.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// Number of first-half sentences ([`split_point`]).
    pub first_len: usize,
    /// `index` of the last first-half sentence (`None` when the first half is empty).
    pub split_after_index: Option<u64>,
    pub first_half_sentences: usize,
    pub second_half_sentences: usize,
    pub sets: LearnedSets,
    /// The first half's run (empty sets).
    pub first: SimLog,
    /// The second half with empty sets.
    pub off: SimLog,
    /// The second half with the learned sets.
    pub on: SimLog,
}

/// Splits `sentences`, learns from the first half and runs the second half without
/// and with the learned sets, all on `judge`, serially.
pub fn run_learning<J: Judge>(judge: &mut J, sentences: &[Sentence], cfg: &SimConfig) -> anyhow::Result<Outcome> {
    let first_len = split_point(sentences);
    let (first_half, second_half) = sentences.split_at(first_len);
    let first = sim::run(judge, first_half, cfg, &LearnedSets::default()).context("前半の実行に失敗しました")?;
    let sets = build_sets(&first, cfg.learn.instant_min_count);
    let off = sim::run(judge, second_half, cfg, &LearnedSets::default()).context("後半（学習なし）の実行に失敗しました")?;
    let on = sim::run(judge, second_half, cfg, &sets).context("後半（学習あり）の実行に失敗しました")?;
    Ok(Outcome {
        first_len,
        split_after_index: first_half.last().map(|s| s.index),
        first_half_sentences: first_half.len(),
        second_half_sentences: second_half.len(),
        sets,
        first,
        off,
        on,
    })
}

/// `compare.csv`: the header and the `learn_off` and `learn_on` rows.
/// The header follows `cfg.step` ([`metrics::metrics_header`]).
pub fn compare_csv(cfg: &SimConfig, off: &Metrics, on: &Metrics) -> String {
    metrics::metrics_csv(cfg, &[("learn_off", off), ("learn_on", on)])
}

/// `sets.json`.
pub fn sets_json(o: &Outcome) -> serde_json::Value {
    serde_json::json!({
        "split_after_index": o.split_after_index,
        "first_half_sentences": o.first_half_sentences,
        "second_half_sentences": o.second_half_sentences,
        "risky": o.sets.risky,
        "instant": o.sets.instant,
    })
}

/// Writes `compare.csv` and `sets.json` under `out` (each atomically) and returns the
/// two metrics.
pub fn write_outputs(out: &Path, cfg: &SimConfig, o: &Outcome, excluded: u64) -> anyhow::Result<(Metrics, Metrics)> {
    let off = metrics::compute(&o.off, excluded);
    let on = metrics::compute(&o.on, excluded);
    std::fs::create_dir_all(out).with_context(|| format!("出力先 {} を作れません", out.display()))?;
    output::write_atomic(&out.join("compare.csv"), compare_csv(cfg, &off, &on).as_bytes())?;
    let mut json = serde_json::to_vec_pretty(&sets_json(o))?;
    json.push(b'\n');
    output::write_atomic(&out.join("sets.json"), &json)?;
    Ok((off, on))
}

fn rate(x: f64) -> String {
    if x.is_nan() { "-".to_string() } else { format!("{:.2}%", x * 100.0) }
}

pub fn run_cli(args: &crate::cli::LearnArgs) -> anyhow::Result<()> {
    sim::install_romaji(&args.romaji)?;
    let summary_file = crate::corpus::summary_path(&args.corpus);
    if !summary_file.is_file() {
        bail!(
            "前処理の要約 {} がありません。除外件数を載せられないので比較しません（tacitype prep をやり直してください）",
            summary_file.display()
        );
    }
    let summary = crate::corpus::read_summary(&summary_file)?;
    let sentences = crate::corpus::read_jsonl(&args.corpus)
        .with_context(|| format!("コーパス {} を読めません", args.corpus.display()))?;
    let mut cfg = SimConfig::load(&args.config)?;
    if let Some(m) = args.model {
        cfg.model = m;
    }
    if let Some(step) = args.step {
        cfg.step = step;
    }
    if let Some(rule) = args.rule {
        cfg.rule = rule;
    }
    if let Some(rr) = args.right_reading {
        cfg.right_reading = rr;
    }
    let assets = Assets::locate()?;
    let mut engine = Engine::load(&assets, cfg.model, cfg.engine_options())?;
    engine.set_memo(false);
    let o = run_learning(&mut engine, &sentences, &cfg)?;
    let (off, on) = write_outputs(&args.out, &cfg, &o, summary.excluded_total)?;

    let gold = |ss: &[Sentence]| -> usize { ss.iter().map(|s| s.bunsetsu.len()).sum() };
    let (first_half, second_half) = sentences.split_at(o.first_len);
    println!("learn: model {} / 文 {} → {}", cfg.model.name(), sentences.len(), args.out.display());
    match o.split_after_index {
        Some(i) => println!("  境界: index {i} の文の直後"),
        None => println!("  境界: なし"),
    }
    println!("  前半: 文 {} / 正解文節 {}", o.first_half_sentences, gold(first_half));
    println!("  後半: 文 {} / 正解文節 {}", o.second_half_sentences, gold(second_half));
    if o.first_half_sentences == 0 {
        println!("  前半が空です（集合は空）");
    }
    if o.second_half_sentences == 0 {
        println!("  後半が空です（指標は数えられません）");
    }
    println!("  危険語 {} / 即決定語 {}", o.sets.risky.len(), o.sets.instant.len());
    for (label, m) in [("learn_off", &off), ("learn_on", &on)] {
        println!(
            "  {label}: 早期確定率 {} / 誤確定率 {} （{}/{}） / 最終正解率 {}",
            rate(m.early_commit_rate),
            rate(m.misdecision_rate),
            m.early_wrong,
            m.early_flushed,
            rate(m.final_accuracy)
        );
    }
    println!("  除外した文: {}", summary.excluded_total);
    Ok(())
}
