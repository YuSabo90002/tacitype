//! `tacitype eval` — the core of the evaluation (SC6, SC11).
//!
//! Reads the corpus and its prep summary (a missing summary stops the command before
//! anything is written, so no output lacks the exclusion counts), runs the simulator
//! once with the main configuration and no scoring memo, and writes under `--out`:
//! `metrics.csv`, `exclusions.csv`, `misdecisions.csv`, and the main run's
//! `log.jsonl`, `gold.jsonl`, `steps.jsonl` (plus `run.json`, as `tacitype sim`).
//! Then it adds the comparisons of [`compare`] and the graphs of [`plot`]: the
//! draft-only boundary count, then — with the scoring memo on, so these runs never
//! feed the re-evaluation p95 — the hold, comma, right-context and threshold points.
//! Rows follow input order (file → sentence → bunsetsu); only the time columns
//! (`reeval_p95_ms`, `elapsed_us`) vary between identical runs (E14, E15).

pub mod compare;
pub mod metrics;
pub mod plot;

use std::path::Path;

use anyhow::{Context as _, bail};

use crate::assets::Assets;
use crate::bench::CpuInfo;
use crate::corpus::PrepSummary;
use crate::engine::Engine;
use crate::sim::{self, LearnedSets, SimConfig, SimLog};

use metrics::{METRICS_HEADER, Metrics, csv_field, metrics_csv_row};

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
    std::fs::write(path, text).with_context(|| format!("{} を書けません", path.display()))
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
    write(&out.join("metrics.csv"), &format!("{METRICS_HEADER}\n{}\n", metrics_csv_row("main", cfg, &m)))?;
    write(&out.join("exclusions.csv"), &exclusions)?;
    write(&out.join("misdecisions.csv"), &misdecisions_csv(log))?;
    Ok(m)
}

pub fn run_cli(args: &crate::cli::EvalArgs) -> anyhow::Result<()> {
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
    let mut cfg = SimConfig::load(&args.config)?;
    if let Some(m) = args.model {
        cfg.model = m;
    }
    if let Some(step) = args.step {
        cfg.step = step;
    }
    let assets = Assets::locate()?;
    let mut engine = Engine::load(&assets, cfg.model, cfg.engine_options())?;
    engine.set_memo(false);
    let log = sim::run(&mut engine, &sentences, &cfg, &LearnedSets::default())?;

    let cpu = CpuInfo::detect();
    sim::write_outputs(&args.out, &log, &cfg, &cpu, sentences.len())?;
    let m = write_tables(&args.out, &cfg, &log, &summary)?;

    eprintln!("eval: 下書きのみの区切り");
    let draft = compare::draft_boundaries(&mut engine, &sentences)?;
    engine.set_memo(true);
    let comparisons = compare::run_points(&mut engine, &sentences, &cfg, &mut |kind, i, n| {
        eprintln!("eval: {kind} {i}/{n}");
    })?;
    engine.set_memo(false);
    write_comparisons(&args.out, &log, draft, &comparisons)?;

    println!(
        "eval: model {} / 閾値 {} nats / 保留数 {} / 右の文脈 {} / 文 {} → {}",
        cfg.model.name(),
        cfg.decision.threshold_nats,
        cfg.decision.hold,
        cfg.decision.right_context,
        sentences.len(),
        args.out.display()
    );
    print!("{}", metrics::format_table(&m));
    println!("  除外した文の内訳:");
    for (reason, count) in &summary.excluded_by_reason {
        println!("    {reason}: {count}");
    }
    println!("    合計: {}", summary.excluded_total);
    Ok(())
}
