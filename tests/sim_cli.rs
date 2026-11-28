//! `tacitype prep samples` → `tacitype sim` with the real xsmall model (M001 AC7; M002
//! SC1: the default config advances one keystroke per step).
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

    let key_total: usize = sentences.iter().flat_map(|s| &s.bunsetsu).map(|b| b.keys.chars().count()).sum();

    assert!(!segments.is_empty());
    assert_eq!(gold.len(), gold_total);
    // SC1: the default config advances one keystroke per step.
    assert_eq!(run["config"]["step"], "keystroke");
    assert!(steps.len() > gold_total, "{} steps for {gold_total} gold bunsetsu", steps.len());
    assert_eq!(steps.len(), key_total);
    let raw = std::fs::read_to_string(out.join("steps.jsonl")).unwrap();
    for (i, (line, r)) in raw.lines().zip(&steps).enumerate() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        for k in ["step", "key", "kana", "pending", "judged"] {
            assert!(v.get(k).is_some(), "steps.jsonl line {i} lacks {k}: {line}");
        }
        assert_eq!(r.step, i as u64);
        assert_eq!(r.key.as_deref().map(|k| k.chars().count()), Some(1), "{line}");
        assert!(!r.kana.as_deref().unwrap_or("").chars().any(|c| c.is_ascii()), "{line}");
    }
    let keys: String = sentences.iter().flat_map(|s| &s.bunsetsu).map(|b| b.keys.as_str()).collect();
    let typed: String = steps.iter().filter_map(|r| r.key.as_deref()).collect();
    assert_eq!(typed, keys, "the keystrokes are the corpus keys in order");
    assert!(steps.iter().any(|r| r.judged == Some(false)));
    assert!(gold.iter().all(|g| g.complete_step.is_some() && g.chars_flushed_step.is_some()));
    assert_eq!(run["model"], "xsmall");
    assert_eq!(run["sentences"], sentences.len());
    assert_eq!(run["steps"], key_total);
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
