//! `tacitype prep samples` → `tacitype eval` twice with the real xsmall model
//! (SC6, E14, E15, SC11; M002 SC2, SC5). Needs the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test eval_cli -- --include-ignored --test-threads=1`.

use std::path::{Path, PathBuf};
use std::process::Command;

use tacitype::eval::metrics::METRICS_HEADER_KEYSTROKE as METRICS_HEADER;
use tacitype::sim::{GoldRecord, SegmentRecord, StepRecord};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tacitype(args: &[&str]) -> String {
    tacitype2(args).0
}

/// Runs tacitype, requires success and returns (stdout, stderr).
fn tacitype2(args: &[&str]) -> (String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(manifest())
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .args(args)
        .output()
        .expect("run tacitype");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "tacitype {args:?} failed: {}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status);
    (stdout, stderr)
}

/// `run.json` without its time keys.
fn run_json_without_time(path: &Path) -> serde_json::Value {
    let mut v: serde_json::Value = serde_json::from_str(&read(path)).unwrap();
    let obj = v.as_object_mut().unwrap();
    for k in ["elapsed_s", "main_elapsed_s"] {
        assert!(obj.remove(k).is_some_and(|t| t.as_f64().is_some_and(|t| t >= 0.0)), "{k} in {}", path.display());
    }
    v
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
    let mut stderr = Vec::new();
    for out in &outs {
        let (o, e) = tacitype2(&[
            "eval", "--corpus", corpus_s, "--config", config.to_str().unwrap(), "--model", "xsmall", "--out",
            out.to_str().unwrap(),
        ]);
        stdout.push(o);
        stderr.push(e);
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
    for f in ["exclusions.csv", "misdecisions.csv", "log.jsonl", "gold.jsonl"] {
        assert_eq!(read(&out.join(f)), read(&b.join(f)), "{f} differs between runs");
    }
    assert_eq!(run_json_without_time(&out.join("run.json")), run_json_without_time(&b.join("run.json")));

    // SC5: run.json carries the times and the sweep size; progress on stderr.
    let run: serde_json::Value = serde_json::from_str(&read(&out.join("run.json"))).unwrap();
    for k in ["config", "model", "cpu", "sentences", "steps"] {
        assert!(run.get(k).is_some(), "{k} in {run}");
    }
    assert!(run["elapsed_s"].as_f64().unwrap() >= run["main_elapsed_s"].as_f64().unwrap());
    assert!(run["main_elapsed_s"].as_f64().unwrap() > 0.0);
    assert_eq!(run["sentences"], sentences.len());
    assert_eq!(sentences.len(), 90, "the samples have 90 adopted sentences");
    assert_eq!(run["sweep"]["limit"], 500);
    assert_eq!(run["sweep"]["sentences"], 90);
    assert!(stderr[0].contains("eval: main 90/90 文"), "{}", stderr[0]);
    assert!(stdout[0].contains("掃引: 先頭 90 文（上限 500）"), "{}", stdout[0]);
    assert!(stdout[0].contains("誤確定率の 95% 区間（Wilson）: "), "{}", stdout[0]);
    assert_eq!(col("step"), "keystroke");
    for c in ["lag_keys_mean", "lag_keys_median", "lag_keys_p95", "forced_flush_share", "mean_preedit_kana", "mean_preedit_keys"] {
        assert!(col(c).parse::<f64>().is_ok(), "{c} = {:?}", col(c));
    }
    assert_eq!(steps_without_time(&out.join("steps.jsonl")), steps_without_time(&b.join("steps.jsonl")));

    // Standard output shows the rounded table with the exclusion counts.
    assert!(stdout[0].contains("早期確定率"), "{}", stdout[0]);
    assert!(stdout[0].contains("除外した文"), "{}", stdout[0]);
}

#[test]
#[ignore = "needs assets"]
fn sweep_limit_cuts_the_comparisons_to_the_first_sentences() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let corpus_s = corpus.to_str().unwrap();
    let romaji = manifest().join("config/romaji.tsv");
    let config = manifest().join("config/default.toml");
    tacitype(&["prep", "samples", "--out", corpus_s, "--romaji", romaji.to_str().unwrap()]);
    let out = dir.path().join("eval");
    let (stdout, stderr) = tacitype2(&[
        "eval", "--corpus", corpus_s, "--config", config.to_str().unwrap(), "--sweep-limit", "10", "--out",
        out.to_str().unwrap(),
    ]);
    let run: serde_json::Value = serde_json::from_str(&read(&out.join("run.json"))).unwrap();
    assert_eq!(run["sweep"]["limit"], 10);
    assert_eq!(run["sweep"]["sentences"], 10);
    // The main run still uses every sentence.
    assert_eq!(run["sentences"], 90);
    assert!(stderr.contains("eval: main 90/90 文"), "{stderr}");
    assert!(stdout.contains("掃引: 先頭 10 文（上限 10）"), "{stdout}");

    // The comparisons count the first 10 sentences only.
    let sentences = tacitype::corpus::read_jsonl(&corpus).unwrap();
    let gold10: usize = sentences[..10].iter().map(|s| s.bunsetsu.len()).sum();
    let hold = read(&out.join("hold.csv"));
    for line in hold.lines().skip(1) {
        assert_eq!(line.split(',').nth(1).unwrap(), gold10.to_string(), "{hold}");
    }
    let metrics = read(&out.join("metrics.csv"));
    let header: Vec<&str> = METRICS_HEADER.split(',').collect();
    let row: Vec<&str> = metrics.lines().nth(1).unwrap().split(',').collect();
    let gold_all: usize = sentences.iter().map(|s| s.bunsetsu.len()).sum();
    assert_eq!(row[header.iter().position(|h| *h == "gold_bunsetsu").unwrap()], gold_all.to_string());
}

#[test]
fn sweep_limit_zero_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("eval");
    let o = Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(manifest())
        .args(["eval", "--sweep-limit", "0", "--out", out.to_str().unwrap()])
        .output()
        .expect("run tacitype");
    assert!(!o.status.success());
    assert!(!out.exists());
}
