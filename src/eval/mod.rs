//! `tacitype eval` — the core of the evaluation (SC6, SC11; M002 SC2, SC5, E11, E12).
//!
//! Reads the corpus and its prep summary (a missing summary stops the command before
//! anything is written, so no output lacks the exclusion counts), runs the simulator
//! once with the main configuration over every sentence and no scoring memo
//! (progress `eval: main i/n 文` on standard error every 100 sentences and at the
//! end), and writes under `--out` the main run's `log.jsonl`, `gold.jsonl`,
//! `steps.jsonl`, `exclusions.csv` and `misdecisions.csv`. Then it adds the
//! comparisons of [`compare`] and the graphs of [`plot`] over the first
//! `--sweep-limit` sentences (all of them when the limit is not below their count):
//! the draft-only boundary count, then — with the scoring memo on, so these runs never
//! feed the re-evaluation p95 — the hold, comma, right-context and threshold points.
//! `run.json` adds the main run's counts, rates and Wilson intervals under `metrics`
//! ([`metrics::metrics_json`]). The main run's `metrics.csv` and `run.json` are written last, so a run that stops
//! early (an error, Ctrl-C) leaves neither new file and the previous ones untouched
//! (every file goes through [`crate::output`]). A rerun starts over.
//! Rows follow input order (file → sentence → bunsetsu); only the time columns
//! (`reeval_p95_ms`, `elapsed_us`, and `run.json`'s `elapsed_s`, `main_elapsed_s`)
//! vary between identical runs (E14, E15).

pub mod compare;
pub mod metrics;
pub mod plot;

use std::path::Path;
use std::time::Instant;

use anyhow::{Context as _, bail};

use crate::assets::Assets;
use crate::bench::CpuInfo;
use crate::corpus::{PrepSummary, Sentence};
use crate::engine::{Engine, Judge};
use crate::output;
use crate::sim::{self, LearnedSets, SimConfig, SimLog};

use metrics::{Metrics, csv_field};

/// `exclusions.csv`: `reason,count` in ascending reason order, then `total,<n>`.
pub fn exclusions_csv(summary: &PrepSummary) -> anyhow::Result<String> {
    let sum: u64 = summary.excluded_by_reason.values().sum();
    if sum != summary.excluded_total {
        bail!(
            "要約の除外件数が合いません（理由別の合計 {sum}、excluded_total {}）",
            summary.excluded_total
        );
    }
    let mut s = String::from("reason,count\n");
    for (reason, count) in &summary.excluded_by_reason {
        s.push_str(&format!("{},{count}\n", csv_field(reason)));
    }
    s.push_str(&format!("total,{}\n", summary.excluded_total));
    Ok(s)
}

pub const MISDECISIONS_HEADER: &str = "file,sentence,index,reading,gold,output,forced,flushed_step";

/// `misdecisions.csv`: every wrong gold bunsetsu, in input order.
pub fn misdecisions_csv(log: &SimLog) -> String {
    let mut s = format!("{MISDECISIONS_HEADER}\n");
    for g in log.gold.iter().filter(|g| !g.correct) {
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            csv_field(&g.file),
            g.sentence,
            g.index,
            csv_field(&g.reading),
            csv_field(&g.surface),
            csv_field(&g.output),
            g.forced,
            g.flushed_step
        ));
    }
    s
}

fn write(path: &Path, text: &str) -> anyhow::Result<()> {
    output::write_atomic(path, text.as_bytes())
}

/// Writes the comparison CSVs and the two SVG graphs under `out`.
pub fn write_comparisons(out: &Path, main: &SimLog, draft: (u64, u64), c: &compare::Comparisons) -> anyhow::Result<()> {
    std::fs::create_dir_all(out).with_context(|| format!("出力先 {} を作れません", out.display()))?;
    write(&out.join("hold.csv"), &compare::hold_csv(&c.hold))?;
    write(&out.join("comma.csv"), &compare::comma_csv(&c.comma))?;
    write(&out.join("boundary.csv"), &compare::boundary_csv(draft, main))?;
    write(&out.join("candidates.csv"), &compare::candidates_csv(main))?;
    write(&out.join("extended.csv"), &compare::extended_csv(main))?;
    write(&out.join("extended-words.csv"), &compare::extended_words_csv(main))?;
    write(&out.join("tradeoff.csv"), &compare::tradeoff_csv(&c.tradeoff))?;
    write(&out.join("tradeoff.svg"), &plot::tradeoff_svg(&c.tradeoff)?)?;
    write(&out.join("right-context.csv"), &compare::right_context_csv(&c.right_context))?;
    write(&out.join("right-context.svg"), &plot::right_context_svg(&c.right_context)?)?;
    Ok(())
}

/// Computes the metrics of the main run and writes `metrics.csv`, `exclusions.csv`
/// and `misdecisions.csv` under `out`.
pub fn write_tables(out: &Path, cfg: &SimConfig, log: &SimLog, summary: &PrepSummary) -> anyhow::Result<Metrics> {
    let exclusions = exclusions_csv(summary)?;
    let m = metrics::compute(log, summary.excluded_total);
    std::fs::create_dir_all(out).with_context(|| format!("出力先 {} を作れません", out.display()))?;
    write(&out.join("metrics.csv"), &metrics::metrics_csv(cfg, &[("main", &m)]))?;
    write(&out.join("exclusions.csv"), &exclusions)?;
    write(&out.join("misdecisions.csv"), &misdecisions_csv(log))?;
    Ok(m)
}

/// A judge eval can drive: [`Judge`] plus the scoring memo switch (on for the
/// comparison points, off for the main run).
pub trait EvalJudge: Judge {
    fn set_scoring_memo(&mut self, on: bool);
}

impl EvalJudge for Engine {
    fn set_scoring_memo(&mut self, on: bool) {
        self.set_memo(on);
    }
}

/// The first `limit` sentences of the corpus (after prep's exclusions); all of them
/// when `limit` is not below their count (E12).
pub fn sweep_sentences(sentences: &[Sentence], limit: u64) -> &[Sentence] {
    let n = usize::try_from(limit).unwrap_or(usize::MAX).min(sentences.len());
    &sentences[..n]
}

/// What one eval run needs besides the judge.
pub struct EvalRun<'a> {
    pub sentences: &'a [Sentence],
    pub summary: &'a PrepSummary,
    pub cfg: &'a SimConfig,
    pub cpu: &'a CpuInfo,
    /// `--sweep-limit`.
    pub sweep_limit: u64,
    pub out: &'a Path,
    /// Start of the whole eval (for `elapsed_s`).
    pub started: Instant,
}

/// What [`run_eval`] produced.
#[derive(Clone, Debug)]
pub struct EvalReport {
    pub metrics: Metrics,
    /// Sentences used by the comparisons and the draft-only boundary count.
    pub sweep_sentences: usize,
    pub elapsed_s: f64,
    pub main_elapsed_s: f64,
}

/// Runs the whole evaluation on `judge` and writes every output under `e.out`; the
/// main run's `metrics.csv` and `run.json` are the last two files written.
pub fn run_eval<J: EvalJudge>(judge: &mut J, e: &EvalRun<'_>) -> anyhow::Result<EvalReport> {
    let (out, cfg) = (e.out, e.cfg);
    let exclusions = exclusions_csv(e.summary)?;

    judge.set_scoring_memo(false);
    let main_t0 = Instant::now();
    let log = sim::run_with_progress(judge, e.sentences, cfg, &LearnedSets::default(), &mut |i, n| {
        if (i > 0 && i % 100 == 0) || i == n {
            eprintln!("eval: main {i}/{n} 文");
        }
    })?;
    let main_elapsed_s = main_t0.elapsed().as_secs_f64();
    let m = metrics::compute(&log, e.summary.excluded_total);

    sim::write_logs(out, &log)?;
    write(&out.join("exclusions.csv"), &exclusions)?;
    write(&out.join("misdecisions.csv"), &misdecisions_csv(&log))?;

    let sweep = sweep_sentences(e.sentences, e.sweep_limit);
    eprintln!("eval: 下書きのみの区切り");
    let draft = compare::draft_boundaries(judge, sweep)?;
    judge.set_scoring_memo(true);
    let comparisons = compare::run_points(judge, sweep, cfg, &mut |kind, i, n| {
        eprintln!("eval: {kind} {i}/{n}");
    });
    judge.set_scoring_memo(false);
    write_comparisons(out, &log, draft, &comparisons?)?;

    // The last two files.
    write(&out.join("metrics.csv"), &metrics::metrics_csv(cfg, &[("main", &m)]))?;
    let elapsed_s = e.started.elapsed().as_secs_f64();
    let mut run = sim::run_json(&log, cfg, e.cpu, e.sentences.len());
    if let Some(obj) = run.as_object_mut() {
        obj.insert("elapsed_s".to_string(), serde_json::json!(elapsed_s));
        obj.insert("main_elapsed_s".to_string(), serde_json::json!(main_elapsed_s));
        obj.insert("sweep".to_string(), serde_json::json!({ "limit": e.sweep_limit, "sentences": sweep.len() }));
        obj.insert("metrics".to_string(), metrics::metrics_json(&m));
    }
    output::write_atomic(&out.join("run.json"), &serde_json::to_vec_pretty(&run)?)?;
    Ok(EvalReport { metrics: m, sweep_sentences: sweep.len(), elapsed_s, main_elapsed_s })
}

pub fn run_cli(args: &crate::cli::EvalArgs) -> anyhow::Result<()> {
    let started = Instant::now();
    // The settings first: a command-line combination that cannot run exits with code 2
    // before anything else (sekkai M005 E2).
    let cfg = sim::load_with_overrides(
        &args.config,
        &sim::Overrides {
            model: args.model,
            step: args.step,
            rule: args.rule,
            right_reading: args.right_reading,
            counting: args.counting,
            punct: args.punct,
            threshold_nats: args.threshold_nats,
            hold: args.hold,
        },
    )?;
    sim::install_romaji(&args.romaji)?;
    let summary_file = crate::corpus::summary_path(&args.corpus);
    if !summary_file.is_file() {
        bail!(
            "前処理の要約 {} がありません。除外件数を載せられないので評価しません（tacitype prep をやり直してください）",
            summary_file.display()
        );
    }
    let summary = crate::corpus::read_summary(&summary_file)?;
    exclusions_csv(&summary)?;
    let sentences = crate::corpus::read_jsonl(&args.corpus)
        .with_context(|| format!("コーパス {} を読めません", args.corpus.display()))?;
    let assets = Assets::locate()?;
    let mut engine = assets.load_engine(cfg.model, cfg.engine_options())?;
    let cpu = CpuInfo::detect();
    let report = run_eval(
        &mut engine,
        &EvalRun {
            sentences: &sentences,
            summary: &summary,
            cfg: &cfg,
            cpu: &cpu,
            sweep_limit: args.sweep_limit,
            out: &args.out,
            started,
        },
    )?;

    println!(
        "eval: model {} / 閾値 {} nats / 保留数 {} / 右の文脈 {} / 文 {} → {}",
        cfg.model.name(),
        cfg.decision.threshold_nats,
        cfg.decision.hold,
        cfg.decision.right_context,
        sentences.len(),
        args.out.display()
    );
    println!("  主設定の指標（全 {} 文）:", sentences.len());
    print!("{}", metrics::format_table(&report.metrics));
    println!("  除外した文の内訳:");
    for (reason, count) in &summary.excluded_by_reason {
        println!("    {reason}: {count}");
    }
    println!("    合計: {}", summary.excluded_total);
    println!("  所要時間: 全体 {:.1} 秒 / 主設定 {:.1} 秒", report.elapsed_s, report.main_elapsed_s);
    println!("掃引: 先頭 {} 文（上限 {}）", report.sweep_sentences, args.sweep_limit);
    println!(
        "  hold.csv・comma.csv・right-context.csv・tradeoff.csv（とグラフ）と boundary.csv の draft 行はこの {} 文で数えた値で、主設定の指標とは別です",
        report.sweep_sentences
    );
    Ok(())
}
