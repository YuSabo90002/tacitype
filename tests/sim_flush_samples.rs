//! M003 SC1 on `samples/` with the real xsmall model: the default `tacitype sim` runs the
//! flush-time rule, and every non-forced flush in `steps.jsonl` had at least `hold`
//! complete gold bunsetsu to its right and a margin at or above the threshold; the
//! default `tacitype learn` builds its instant set from the M003 decided steps.
//! Needs the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test sim_flush_samples -- --include-ignored --test-threads=1`.

use std::path::{Path, PathBuf};
use std::process::Command;

use tacitype::sim::{SegmentRecord, StepRecord};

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

#[test]
#[ignore = "needs assets"]
fn default_sim_on_the_samples_flushes_only_by_the_m003_rule_or_by_force() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let corpus_s = corpus.to_str().unwrap();
    let romaji = manifest().join("config/romaji.tsv");
    let config = manifest().join("config/default.toml");
    tacitype(&["prep", "samples", "--out", corpus_s, "--romaji", romaji.to_str().unwrap()]);

    let out = dir.path().join("sim");
    tacitype(&["sim", "--corpus", corpus_s, "--config", config.to_str().unwrap(), "--out", out.to_str().unwrap()]);
    let run: serde_json::Value = serde_json::from_str(&read(&out.join("run.json"))).unwrap();
    assert_eq!(run["config"]["rule"], "m003");
    let hold = run["config"]["decision"]["hold"].as_u64().unwrap();
    let threshold = run["config"]["decision"]["threshold_nats"].as_f64().unwrap();
    assert_eq!((hold, threshold), (3, 3.0));

    let segments: Vec<SegmentRecord> = read_rows(&out.join("log.jsonl"));
    let steps: Vec<StepRecord> = read_rows(&out.join("steps.jsonl"));
    let flushes: Vec<(u64, tacitype::sim::FlushRecord)> = steps
        .iter()
        .flat_map(|r| r.flushes.iter().flatten().map(move |f| (r.step, f.clone())))
        .collect();
    assert_eq!(flushes.len(), segments.len(), "one flush record per engine segment");
    let mut early = 0;
    let mut infinite = 0;
    for (s, (step, f)) in segments.iter().zip(&flushes) {
        assert_eq!((s.start, s.end, s.flushed_step, s.forced), (f.start, f.end, *step, f.forced), "{s:?} / {f:?}");
        assert!(!s.detected_in_grace);
        if !f.forced {
            early += 1;
            assert!(u64::from(f.right_done) >= hold, "{f:?}");
            // +∞ (no rival candidate) is written "inf" and read back as +∞, never null.
            let m = f.margin.unwrap_or_else(|| panic!("a non-forced flush without a margin: {f:?}"));
            if m.is_infinite() {
                infinite += 1;
            }
            assert!(m >= threshold, "{f:?}");
            assert_eq!(s.decided_step, Some(s.flushed_step), "{s:?}");
        }
    }
    let raw = read(&out.join("steps.jsonl"));
    assert!(raw.matches(r#""margin":"inf""#).count() >= infinite, "+∞ margins are written \"inf\"");
    println!(
        "M003 samples sim: engine segments {} / non-forced flushes {early} (margin +∞ {infinite})",
        segments.len()
    );
    assert!(early > 0, "no flush by the rule on the samples");

    // The default learn builds its instant set from the M003 decided steps.
    let learn_out = dir.path().join("learn");
    let stdout = tacitype(&[
        "learn",
        "--corpus",
        corpus_s,
        "--config",
        config.to_str().unwrap(),
        "--out",
        learn_out.to_str().unwrap(),
    ]);
    println!("{stdout}");
    let sets: serde_json::Value = serde_json::from_str(&read(&learn_out.join("sets.json"))).unwrap();
    let instant = sets["instant"].as_array().expect("instant array").len();
    let risky = sets["risky"].as_array().expect("risky array").len();
    println!("M003 samples learn: instant {instant} / risky {risky}");
}
