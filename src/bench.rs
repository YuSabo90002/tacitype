//! `tacitype bench` — times one `Zenz::score` call and compares it with the README value.
//!
//! Shape of the measurement (SYNTHESIS § SC2 速度計測の設計): fixed self-written readings
//! (`data/bench-readings.txt`), empty left context, candidates are the surfaces of
//! `Converter::convert(reading, &[], 5)`, one `score` per reading with the reading changing
//! every call, repeated for `--laps` laps. Ratio = measured mean / README mean.
//!
//! The README figures time the whole reranked conversion (`convert_best` with the zenz
//! reranker), which does more work than one bare `score`, so this comparison leans towards
//! *not* warning: a ratio of 2.0 or more means the machine is clearly slow.

use std::fmt;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use sweet_engine::{Converter, Dictionary};
use sweet_zenz::Zenz;

use crate::assets::{Assets, Model};
use crate::cli::BenchArgs;

/// A model whose ratio is at or above this value is reported as slow (edge E2).
pub const SLOW_RATIO: f64 = 2.0;
/// Exit code of `tacitype bench --fail-on-slow` when a model is slow.
pub const EXIT_SLOW: i32 = 3;
/// Number of candidates taken from `convert` for each reading.
pub const CANDIDATES: usize = 5;

const READINGS: &str = include_str!("../data/bench-readings.txt");

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CpuInfo {
    pub cpu: String,
    pub avx2: bool,
    pub fma: bool,
    pub threads: usize,
}

impl CpuInfo {
    /// Reads the CPU name from `/proc/cpuinfo` (no external command), detects AVX2/FMA at
    /// runtime, and records `available_parallelism`. sweet-zenz sizes its own rayon pool
    /// (`RAYON_NUM_THREADS` has no effect), so the thread count is recorded only.
    pub fn detect() -> CpuInfo {
        let cpu = fs::read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|s| {
                s.lines()
                    .filter_map(|l| l.split_once(':'))
                    .find(|(k, _)| matches!(k.trim(), "model name" | "Hardware" | "Processor"))
                    .map(|(_, v)| v.trim().to_string())
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "unknown".to_string());
        let (avx2, fma) = simd();
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        CpuInfo { cpu, avx2, fma, threads }
    }
}

#[cfg(target_arch = "x86_64")]
fn simd() -> (bool, bool) {
    (is_x86_feature_detected!("avx2"), is_x86_feature_detected!("fma"))
}

#[cfg(not(target_arch = "x86_64"))]
fn simd() -> (bool, bool) {
    (false, false)
}

/// Ratio of the measured mean to the README mean.
pub fn speed_ratio(measured_mean_ms: f64, readme_mean_ms: f64) -> f64 {
    measured_mean_ms / readme_mean_ms
}

/// True when the ratio calls for the warning: 2.0 or more warns, below 2.0 does not.
pub fn is_slow(ratio: f64) -> bool {
    ratio >= SLOW_RATIO
}

/// Nearest-rank percentile: the value at rank `ceil(pct/100 * n)` (1-based) of the sorted
/// samples. `None` for an empty slice or `pct` outside 1..=100.
pub fn nearest_rank(samples: &[f64], pct: u32) -> Option<f64> {
    if samples.is_empty() || pct == 0 || pct > 100 {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    let rank = (pct as usize * n).div_ceil(100);
    Some(sorted[rank.max(1) - 1])
}

/// 95th percentile by nearest rank.
pub fn p95(samples: &[f64]) -> Option<f64> {
    nearest_rank(samples, 95)
}

pub fn mean(samples: &[f64]) -> Option<f64> {
    if samples.is_empty() {
        None
    } else {
        Some(samples.iter().sum::<f64>() / samples.len() as f64)
    }
}

pub fn max(samples: &[f64]) -> Option<f64> {
    samples.iter().copied().max_by(f64::total_cmp)
}

/// The fixed bench readings: non-empty lines of `data/bench-readings.txt` that are not
/// `#` comments. Checked to be hiragana, distinct, and at least 20.
pub fn readings() -> anyhow::Result<Vec<&'static str>> {
    let list: Vec<&str> = READINGS
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    for r in &list {
        if !r.chars().all(|c| matches!(c, 'ぁ'..='ゖ' | 'ー')) {
            bail!("計測用の読みにひらがな以外が含まれています: {r}");
        }
    }
    let mut uniq = list.clone();
    uniq.sort_unstable();
    uniq.dedup();
    if uniq.len() != list.len() {
        bail!("計測用の読みに重複があります");
    }
    if list.len() < 20 {
        bail!("計測用の読みが {} 件しかありません（20 件以上が必要）", list.len());
    }
    Ok(list)
}

/// Result for one model.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct ModelResult {
    pub model: Model,
    pub laps: usize,
    pub samples: usize,
    pub score_mean_ms: f64,
    pub score_p95_ms: f64,
    pub score_max_ms: f64,
    pub convert_score_mean_ms: f64,
    pub load_ms: f64,
    pub readme_mean_ms: f64,
    pub ratio: f64,
    pub slow: bool,
}

/// Returned (as the error) by `run_cli` with `--fail-on-slow` when a model is slow;
/// `main` maps it to [`EXIT_SLOW`].
#[derive(Debug)]
pub struct TooSlow {
    pub models: Vec<Model>,
}

impl fmt::Display for TooSlow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.models.iter().map(|m| m.name()).collect();
        write!(
            f,
            "速度が README 値の {SLOW_RATIO} 倍以上のモデルがあります: {}",
            names.join(", ")
        )
    }
}

impl std::error::Error for TooSlow {}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn measure(converter: &Converter, model: Model, assets: &Assets, laps: usize) -> anyhow::Result<ModelResult> {
    let readings = readings()?;
    let dir = assets.zenz_dir(model);
    let t = Instant::now();
    let zenz = Zenz::load(&dir).with_context(|| format!("zenz モデルを読めません: {}", dir.display()))?;
    let load_ms = ms(t.elapsed());

    let mut score_ms = Vec::with_capacity(laps * readings.len());
    let mut total_ms = Vec::with_capacity(laps * readings.len());
    for _ in 0..laps {
        for reading in &readings {
            let t0 = Instant::now();
            let conversions = converter.convert(reading, &[], CANDIDATES);
            let mut candidates: Vec<String> = conversions.iter().map(|c| c.surface()).collect();
            if candidates.is_empty() {
                candidates.push((*reading).to_string());
            }
            let prompt = Zenz::prompt(reading, "");
            let t1 = Instant::now();
            let scores = zenz.score(&prompt, &candidates);
            let t2 = Instant::now();
            std::hint::black_box(&scores);
            if scores.len() != candidates.len() {
                bail!("score が候補数と異なる数の値を返しました: {reading}");
            }
            score_ms.push(ms(t2 - t1));
            total_ms.push(ms(t2 - t0));
        }
    }
    let score_mean_ms = mean(&score_ms).context("計測値がありません（--laps が 0）")?;
    let readme_mean_ms = model.readme_mean_ms();
    let ratio = speed_ratio(score_mean_ms, readme_mean_ms);
    Ok(ModelResult {
        model,
        laps,
        samples: score_ms.len(),
        score_mean_ms,
        score_p95_ms: p95(&score_ms).unwrap_or(f64::NAN),
        score_max_ms: max(&score_ms).unwrap_or(f64::NAN),
        convert_score_mean_ms: mean(&total_ms).unwrap_or(f64::NAN),
        load_ms,
        readme_mean_ms,
        ratio,
        slow: is_slow(ratio),
    })
}

/// The prominent warning line for a slow model, if any.
pub fn slow_warning(r: &ModelResult) -> Option<String> {
    r.slow.then(|| {
        format!(
            "警告: {} の Zenz::score の平均 {:.3} ms は README 値 {} ms の {:.3} 倍で、{SLOW_RATIO} 倍以上です。次の作業の前に止めて報告してください（E2）",
            r.model.name(),
            r.score_mean_ms,
            r.readme_mean_ms,
            r.ratio
        )
    })
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub const CSV_HEADER: &str = "model,laps,samples,candidates,score_mean_ms,score_p95_ms,score_max_ms,convert_score_mean_ms,load_ms,readme_mean_ms,ratio,slow,avx2,fma,threads,cpu";

pub fn csv_row(r: &ModelResult, cpu: &CpuInfo) -> String {
    format!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        r.model.name(),
        r.laps,
        r.samples,
        CANDIDATES,
        r.score_mean_ms,
        r.score_p95_ms,
        r.score_max_ms,
        r.convert_score_mean_ms,
        r.load_ms,
        r.readme_mean_ms,
        r.ratio,
        r.slow,
        cpu.avx2,
        cpu.fma,
        cpu.threads,
        csv_field(&cpu.cpu)
    )
}

fn write_csv(path: &Path, results: &[ModelResult], cpu: &CpuInfo) -> anyhow::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).with_context(|| format!("{} を作れません", dir.display()))?;
    }
    let mut f = fs::File::create(path).with_context(|| format!("{} に書けません", path.display()))?;
    writeln!(f, "{CSV_HEADER}")?;
    for r in results {
        writeln!(f, "{}", csv_row(r, cpu))?;
    }
    Ok(())
}

pub fn run_cli(args: &BenchArgs) -> anyhow::Result<()> {
    if args.laps < 3 {
        bail!("--laps は 3 以上にしてください（指定: {}）", args.laps);
    }
    let models: Vec<Model> = if args.models.is_empty() {
        vec![Model::Xsmall, Model::Small]
    } else {
        let mut m = Vec::new();
        for x in &args.models {
            if !m.contains(x) {
                m.push(*x);
            }
        }
        m
    };
    let readings = readings()?;
    let assets = Assets::locate()?;
    let cpu = CpuInfo::detect();

    let dict_path = assets.system_dict();
    let dict = Dictionary::open(&dict_path)
        .with_context(|| format!("system.dict を開けません: {}", dict_path.display()))?;
    let converter = Converter::new(dict);
    converter.configure(false, false);
    converter.set_english_words(false, false);

    println!("CPU: {}", cpu.cpu);
    println!(
        "AVX2: {}  FMA: {}  スレッド数 (available_parallelism): {}  ※ sweet-zenz の推論プールに RAYON_NUM_THREADS は効かない",
        if cpu.avx2 { "あり" } else { "なし" },
        if cpu.fma { "あり" } else { "なし" },
        cpu.threads
    );
    println!(
        "計測: 読み {} 件 × {} 周、候補 convert(読み, &[], {CANDIDATES})、左文脈は空",
        readings.len(),
        args.laps
    );

    let mut results = Vec::new();
    for model in models {
        let r = measure(&converter, model, &assets, args.laps)?;
        println!();
        println!("[{}]", r.model.name());
        println!("  読み込み時間（計測外）: {:.1} ms", r.load_ms);
        println!(
            "  Zenz::score 1回: 平均 {:.3} ms / p95 {:.3} ms / 最大 {:.3} ms（{} 回）",
            r.score_mean_ms, r.score_p95_ms, r.score_max_ms, r.samples
        );
        println!("  convert＋score 1回: 平均 {:.3} ms", r.convert_score_mean_ms);
        println!("  README 値: {} ms  比（計測平均 / README 値）: {:.3}", r.readme_mean_ms, r.ratio);
        if let Some(w) = slow_warning(&r) {
            println!("{w}");
            eprintln!("{w}");
        }
        results.push(r);
    }

    write_csv(&args.out, &results, &cpu)?;
    println!();
    println!("記録: {}", args.out.display());

    let slow: Vec<Model> = results.iter().filter(|r| r.slow).map(|r| r.model).collect();
    if args.fail_on_slow && !slow.is_empty() {
        return Err(TooSlow { models: slow }.into());
    }
    Ok(())
}
