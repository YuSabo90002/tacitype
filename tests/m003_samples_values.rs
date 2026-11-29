//! sekkai M005 SC1: after the switch to sekkai's shared rule core, the default (M003 rule)
//! `tacitype eval` on `samples/` gives the same `main` row values as before the switch
//! (reproduced at tacitype `d27ddb1`, evidence-codebase): keystroke steps 77 early
//! flushes, 1 wrong, misdecision rate 1/77, final accuracy 0.927083…; bunsetsu steps 72,
//! 1, 1/72, 0.927083…. The comparison uses the M003 punctuation handling
//! `--punct count` (sekkai M005 E1); the bunsetsu values do not depend on `punct`
//! (attach acts on the M003 keystroke path only), which is fixed here too.
//! Needs the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test m003_samples_values -- --include-ignored --test-threads=1`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Settings added to every `eval` of this test: the M003 punctuation handling (sekkai
/// M005 E1; the default is `attach`).
const EXTRA_ARGS: &[&str] = &["--punct", "count"];

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tacitype(args: &[&str]) {
    let out = Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(manifest())
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .args(args)
        .output()
        .expect("run tacitype");
    assert!(
        out.status.success(),
        "tacitype {args:?} failed: {}\nstdout:\n{}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The `main` row of `metrics.csv`, by column name.
fn main_row(path: &Path) -> BTreeMap<String, String> {
    let text = read(path);
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().expect("metrics.csv header").split(',').collect();
    let row = lines
        .map(|l| l.split(',').collect::<Vec<_>>())
        .find(|f| f.first() == Some(&"main"))
        .unwrap_or_else(|| panic!("no main row in {}:\n{text}", path.display()));
    assert_eq!(row.len(), header.len(), "{text}");
    header.iter().zip(row).map(|(h, v)| (h.to_string(), v.to_string())).collect()
}

/// Prepares the samples corpus and runs the default `eval` with `--step step` and
/// [`EXTRA_ARGS`].
fn samples_eval(step: &str) -> BTreeMap<String, String> {
    samples_eval_with(step, EXTRA_ARGS, "count")
}

/// Same, with `extra` instead of [`EXTRA_ARGS`]; `punct` is the expected
/// `run.json` `config.punct`.
fn samples_eval_with(step: &str, extra: &[&str], punct: &str) -> BTreeMap<String, String> {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let romaji = manifest().join("config/romaji.tsv");
    tacitype(&["prep", "samples", "--out", corpus.to_str().unwrap(), "--romaji", romaji.to_str().unwrap()]);
    let config = manifest().join("config/default.toml");
    let out = dir.path().join("eval");
    let mut args = vec![
        "eval",
        "--corpus",
        corpus.to_str().unwrap(),
        "--config",
        config.to_str().unwrap(),
        "--step",
        step,
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    tacitype(&args);
    let run: serde_json::Value = serde_json::from_str(&read(&out.join("run.json"))).unwrap();
    assert_eq!(run["config"]["rule"], "m003", "the default rule is M003");
    assert_eq!(run["config"]["counting"], "gold", "the default counting is gold");
    assert_eq!(run["config"]["punct"], punct);
    main_row(&out.join("metrics.csv"))
}

fn num(row: &BTreeMap<String, String>, col: &str) -> f64 {
    let v = row.get(col).unwrap_or_else(|| panic!("no column {col}: {row:?}"));
    v.parse().unwrap_or_else(|e| panic!("{col} = {v}: {e}"))
}

fn assert_values(row: &BTreeMap<String, String>, early_flushed: u64, early_wrong: u64) {
    assert_eq!(row["early_flushed"], early_flushed.to_string(), "{row:?}");
    assert_eq!(row["early_wrong"], early_wrong.to_string(), "{row:?}");
    let rate = early_wrong as f64 / early_flushed as f64;
    assert!((num(row, "misdecision_rate") - rate).abs() < 1e-6, "misdecision_rate {row:?}");
    assert!((num(row, "final_accuracy") - 0.927083).abs() < 1e-6, "final_accuracy {row:?}");
}

#[test]
#[ignore = "needs assets"]
fn keystroke_main_row_keeps_the_m003_values() {
    let row = samples_eval("keystroke");
    assert_values(&row, 77, 1);
}

#[test]
#[ignore = "needs assets"]
fn bunsetsu_main_row_keeps_the_m003_values() {
    let row = samples_eval("bunsetsu");
    assert_values(&row, 72, 1);
}

#[test]
#[ignore = "needs assets"]
fn bunsetsu_main_row_is_the_same_with_punct_attach() {
    let row = samples_eval_with("bunsetsu", &[], "attach");
    assert_values(&row, 72, 1);
}
