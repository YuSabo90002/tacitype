//! `tacitype prep samples` → `tacitype eval` twice with the real xsmall model
//! (SC6, E14, E15, SC11). Needs the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test eval_cli -- --include-ignored --test-threads=1`.

use std::path::{Path, PathBuf};
use std::process::Command;

use tacitype::eval::metrics::METRICS_HEADER;
use tacitype::sim::{GoldRecord, SegmentRecord, StepRecord};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tacitype(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(manifest())
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .args(args)
        .output()
        .expect("run tacitype");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "tacitype {args:?} failed: {}\nstdout:\n{stdout}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn read_rows<T: serde::de::DeserializeOwned>(path: &Path) -> Vec<T> {
    read(path).lines().map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{}: {e}: {l}", path.display()))).collect()
}

/// `metrics.csv` with the `reeval_p95_ms` column blanked.
fn metrics_without_time(path: &Path) -> String {
    let i = METRICS_HEADER.split(',').position(|h| h == "reeval_p95_ms").unwrap();
    read(path)
        .lines()
        .map(|l| {
            let mut f: Vec<&str> = l.split(',').collect();
            if f[0] != "label" {
                f[i] = "";
            }
            f.join(",")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn steps_without_time(path: &Path) -> Vec<StepRecord> {
    read_rows::<StepRecord>(path).into_iter().map(|mut s| {
        s.elapsed_us = 0;
        s
    }).collect()
}

#[test]
#[ignore = "needs assets"]
fn eval_writes_the_core_outputs_in_input_order_and_repeats_identically() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let corpus_s = corpus.to_str().unwrap();
    let romaji = manifest().join("config/romaji.tsv");
    let config = manifest().join("config/default.toml");
    tacitype(&["prep", "samples", "--out", corpus_s, "--romaji", romaji.to_str().unwrap()]);

    let outs = [dir.path().join("eval1"), dir.path().join("eval2")];
    let mut stdout = Vec::new();
    for out in &outs {
        stdout.push(tacitype(&[
            "eval", "--corpus", corpus_s, "--config", config.to_str().unwrap(), "--model", "xsmall", "--out",
            out.to_str().unwrap(),
        ]));
    }
    println!("{}", stdout[0]);
    let out = &outs[0];
    for f in ["metrics.csv", "exclusions.csv", "misdecisions.csv", "log.jsonl", "gold.jsonl", "steps.jsonl"] {
        assert!(out.join(f).is_file(), "{f} is missing");
    }

    let sentences = tacitype::corpus::read_jsonl(&corpus).unwrap();
    let summary = tacitype::corpus::read_summary(&tacitype::corpus::summary_path(&corpus)).unwrap();
    let gold: Vec<GoldRecord> = read_rows(&out.join("gold.jsonl"));
    let segments: Vec<SegmentRecord> = read_rows(&out.join("log.jsonl"));
    let steps: Vec<StepRecord> = read_rows(&out.join("steps.jsonl"));
    let gold_total: usize = sentences.iter().map(|s| s.bunsetsu.len()).sum();
    let key_total: usize = sentences.iter().flat_map(|s| &s.bunsetsu).map(|b| b.keys.chars().count()).sum();
    assert_eq!(gold.len(), gold_total);
    // The default config advances one keystroke per step (SC1).
    assert_eq!(steps.len(), key_total);
    assert!(steps.iter().all(|s| s.key.is_some() && s.judged.is_some()));

    // metrics.csv: header and one `main` row consistent with gold.jsonl.
    let metrics = read(&out.join("metrics.csv"));
    let lines: Vec<&str> = metrics.lines().collect();
    assert_eq!(lines.len(), 2, "{metrics}");
    assert_eq!(lines[0], METRICS_HEADER);
    let header: Vec<&str> = METRICS_HEADER.split(',').collect();
    let row: Vec<&str> = lines[1].split(',').collect();
    assert_eq!(row.len(), header.len());
    let col = |n: &str| row[header.iter().position(|h| *h == n).unwrap()];
    assert_eq!(col("label"), "main");
    assert_eq!(col("model"), "xsmall");
    let early = gold.iter().filter(|g| !g.forced).count();
    let early_wrong = gold.iter().filter(|g| !g.forced && !g.correct).count();
    assert_eq!(col("gold_bunsetsu"), gold_total.to_string());
    assert_eq!(col("early_flushed"), early.to_string());
    assert_eq!(col("early_wrong"), early_wrong.to_string());
    assert_eq!(col("forced_flushed"), (gold_total - early).to_string());
    assert_eq!(col("correct_total"), gold.iter().filter(|g| g.correct).count().to_string());
    assert!(col("reeval_p95_ms").parse::<f64>().unwrap() > 0.0);
    assert_eq!(col("excluded_sentences"), summary.excluded_total.to_string());

    // exclusions.csv mirrors the summary (SC11).
    let mut expected = String::from("reason,count\n");
    for (r, c) in &summary.excluded_by_reason {
        expected.push_str(&format!("{r},{c}\n"));
    }
    expected.push_str(&format!("total,{}\n", summary.excluded_total));
    assert_eq!(read(&out.join("exclusions.csv")), expected);
    assert!(summary.excluded_total > 0, "the samples include excluded sentences");

    // misdecisions.csv: every wrong gold bunsetsu, in input order (E14).
    let mis = read(&out.join("misdecisions.csv"));
    let mis_lines: Vec<&str> = mis.lines().collect();
    assert_eq!(mis_lines[0], "file,sentence,index,reading,gold,output,forced,flushed_step");
    let wrong: Vec<&GoldRecord> = gold.iter().filter(|g| !g.correct).collect();
    assert_eq!(mis_lines.len() - 1, wrong.len());
    let file_order: Vec<String> = {
        let mut v: Vec<String> = Vec::new();
        for s in &sentences {
            if v.last() != Some(&s.file) {
                v.push(s.file.clone());
            }
        }
        v
    };
    let key = |file: &str, sentence: u64, index: u64| {
        (file_order.iter().position(|f| f == file).expect("known file"), sentence, index)
    };
    let mut prev = None;
    for (line, g) in mis_lines[1..].iter().zip(&wrong) {
        assert!(line.starts_with(&format!("{},{},{},", g.file, g.sentence, g.index)), "{line}");
        let k = key(&g.file, g.sentence, u64::from(g.index));
        assert!(prev.is_none_or(|p| p < k), "misdecisions out of order at {line}");
        prev = Some(k);
    }
    // gold.jsonl and log.jsonl in input order.
    let mut prev = None;
    for g in &gold {
        let k = key(&g.file, g.sentence, u64::from(g.index));
        assert!(prev.is_none_or(|p| p < k), "gold out of order at {g:?}");
        prev = Some(k);
    }
    let mut prev = None;
    for s in &segments {
        let k = (s.sentence, s.seg);
        assert!(prev.is_none_or(|p| p < k), "log out of order at {s:?}");
        prev = Some(k);
    }

    // E15: identical except the time columns.
    let b = &outs[1];
    assert_eq!(metrics_without_time(&out.join("metrics.csv")), metrics_without_time(&b.join("metrics.csv")));
    for f in ["exclusions.csv", "misdecisions.csv", "log.jsonl", "gold.jsonl", "run.json"] {
        assert_eq!(read(&out.join(f)), read(&b.join(f)), "{f} differs between runs");
    }
    assert_eq!(steps_without_time(&out.join("steps.jsonl")), steps_without_time(&b.join("steps.jsonl")));

    // Standard output shows the rounded table with the exclusion counts.
    assert!(stdout[0].contains("早期確定率"), "{}", stdout[0]);
    assert!(stdout[0].contains("除外した文"), "{}", stdout[0]);
}
