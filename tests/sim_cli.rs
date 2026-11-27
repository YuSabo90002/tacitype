//! `tacitype prep samples` → `tacitype sim` with the real xsmall model (AC7).
//! Needs the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test sim_cli -- --include-ignored --test-threads=1`.

use std::path::{Path, PathBuf};
use std::process::Command;

use tacitype::sim::{GoldRecord, SegState, SegmentRecord, StepRecord};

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

fn read_rows<T: serde::de::DeserializeOwned>(path: &Path) -> Vec<T> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines().map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{}: {e}: {l}", path.display()))).collect()
}

#[test]
#[ignore = "needs assets"]
fn prep_then_sim_writes_the_four_outputs_with_stable_decided_surfaces() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let out = dir.path().join("sim");
    let corpus_s = corpus.to_str().unwrap();
    let out_s = out.to_str().unwrap();
    let romaji = manifest().join("config/romaji.tsv");
    let config = manifest().join("config/default.toml");
    tacitype(&["prep", "samples", "--out", corpus_s, "--romaji", romaji.to_str().unwrap()]);
    tacitype(&["sim", "--corpus", corpus_s, "--config", config.to_str().unwrap(), "--model", "xsmall", "--out", out_s]);

    for f in ["log.jsonl", "gold.jsonl", "steps.jsonl", "run.json"] {
        assert!(out.join(f).is_file(), "{f} is missing");
    }
    let segments: Vec<SegmentRecord> = read_rows(&out.join("log.jsonl"));
    let gold: Vec<GoldRecord> = read_rows(&out.join("gold.jsonl"));
    let steps: Vec<StepRecord> = read_rows(&out.join("steps.jsonl"));
    let run: serde_json::Value = serde_json::from_slice(&std::fs::read(out.join("run.json")).unwrap()).unwrap();
    let sentences = tacitype::corpus::read_jsonl(&corpus).unwrap();
    let gold_total: usize = sentences.iter().map(|s| s.bunsetsu.len()).sum();

    assert!(!segments.is_empty());
    assert_eq!(gold.len(), gold_total);
    assert_eq!(steps.len(), gold_total);
    assert_eq!(run["model"], "xsmall");
    assert_eq!(run["sentences"], sentences.len());
    assert_eq!(run["steps"], gold_total);
    assert!(run["cpu"]["threads"].as_u64().unwrap() >= 1);
    assert_eq!(run["config"]["decision"]["hold"], 3);

    // Decided surfaces never change after the decision.
    let mut decided = 0;
    for r in &segments {
        if let Some(d) = r.decided_step {
            decided += 1;
            let at = r
                .history
                .iter()
                .position(|h| h.state == SegState::Decided)
                .unwrap_or_else(|| panic!("decided without a history entry: {r:?}"));
            assert_eq!(r.history[at].step, d, "{r:?}");
            let surface = &r.history[at].surface;
            assert!(r.history[at..].iter().all(|h| &h.surface == surface), "{r:?}");
            assert_eq!(&r.surface, surface, "{r:?}");
        }
        assert!(r.forced == r.force_reason.is_some(), "{r:?}");
    }
    assert!(decided > 0);
    // Every sentence is covered left to right by its engine segments.
    for s in &sentences {
        let segs: Vec<&SegmentRecord> = segments.iter().filter(|r| r.sentence == s.index).collect();
        let len: usize = s.bunsetsu.iter().map(|b| b.reading.len()).sum();
        let mut pos = 0;
        for r in segs {
            assert_eq!(r.start, pos, "sentence {}", s.index);
            pos = r.end;
        }
        assert_eq!(pos, len, "sentence {}", s.index);
    }
}
