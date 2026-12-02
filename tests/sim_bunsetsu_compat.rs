//! SC3, E6; M003 SC2, E7: `tacitype eval` with the M001 bunsetsu driver and the M002
//! rule (`--step bunsetsu --rule m002`, and the config file with `step = "bunsetsu"`
//! and `rule = "m002"`) reproduces M001's `metrics.csv` on `samples/` byte for byte,
//! except the time column. The rule is given explicitly so that the default (the M003
//! rule) is never measured here. The fixture
//! `tests/fixtures/m001-samples-metrics.csv` was made at base `28f6ad0` with
//! `tacitype prep samples` → `tacitype eval` and `reeval_p95_ms` blanked (numbers and
//! settings only). Needs the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test sim_bunsetsu_compat -- --include-ignored --test-threads=1`.

use std::path::{Path, PathBuf};
use std::process::Command;

use tacitype::eval::metrics::METRICS_HEADER;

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

/// `metrics.csv` reduced to the columns of `fixture_header` (looked up by name in the
/// output's header, in the fixture's order; the Wilson interval columns added by sekkai
/// M009 E2 are not in the fixture) with the `reeval_p95_ms` values blanked, line ends kept.
fn metrics_without_time(path: &Path, fixture_header: &str) -> String {
    let text = read(path);
    let header: Vec<&str> = text.lines().next().expect("metrics.csv header").split(',').collect();
    let pick: Vec<usize> = fixture_header
        .split(',')
        .map(|c| header.iter().position(|h| h == &c).unwrap_or_else(|| panic!("no column {c} in {header:?}")))
        .collect();
    let i = header.iter().position(|h| *h == "reeval_p95_ms").unwrap();
    let mut out = String::new();
    for l in text.split_inclusive('\n') {
        let (body, end) = match l.strip_suffix('\n') {
            Some(b) => (b, "\n"),
            None => (l, ""),
        };
        let mut f: Vec<&str> = body.split(',').collect();
        assert_eq!(f.len(), header.len(), "{body}");
        if f[0] != "label" {
            f[i] = "";
        }
        let kept: Vec<&str> = pick.iter().map(|&i| f[i]).collect();
        out.push_str(&kept.join(","));
        out.push_str(end);
    }
    out
}

const NEW_STEP_FIELDS: &[&str] = &["key", "kana", "pending", "judged", "preedit_keys", "flushes"];
const NEW_GOLD_FIELDS: &[&str] = &["complete_step", "chars_flushed_step"];

fn assert_no_fields(path: &Path, fields: &[&str]) {
    for line in read(path).lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        let obj = v.as_object().expect("object rows");
        for f in fields {
            assert!(!obj.contains_key(*f), "{}: new field {f} in {line}", path.display());
        }
    }
}

#[test]
#[ignore = "needs assets"]
fn bunsetsu_eval_matches_m001_except_the_time_column() {
    let fixture = read(&manifest().join("tests/fixtures/m001-samples-metrics.csv"));
    // The fixture's header is the first columns of today's header.
    let fixture_header = fixture.lines().next().unwrap();
    assert!(METRICS_HEADER.starts_with(&format!("{fixture_header},")), "{fixture}");

    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let corpus_s = corpus.to_str().unwrap();
    let romaji = manifest().join("config/romaji.tsv");
    let config = manifest().join("config/default.toml");
    tacitype(&["prep", "samples", "--out", corpus_s, "--romaji", romaji.to_str().unwrap()]);

    // The config file with `step = "bunsetsu"` and `rule = "m002"`.
    let text = read(&config);
    assert!(text.contains("step = \"keystroke\""));
    assert!(text.contains("rule = \"m003\""));
    let bunsetsu_config = dir.path().join("bunsetsu.toml");
    std::fs::write(
        &bunsetsu_config,
        text.replace("step = \"keystroke\"", "step = \"bunsetsu\"").replace("rule = \"m003\"", "rule = \"m002\""),
    )
    .unwrap();

    let cli_out = dir.path().join("cli");
    let cfg_out = dir.path().join("cfg");
    tacitype(&[
        "eval", "--corpus", corpus_s, "--config", config.to_str().unwrap(), "--step", "bunsetsu", "--rule", "m002", "--out",
        cli_out.to_str().unwrap(),
    ]);
    tacitype(&[
        "eval", "--corpus", corpus_s, "--config", bunsetsu_config.to_str().unwrap(), "--out", cfg_out.to_str().unwrap(),
    ]);

    for out in [&cli_out, &cfg_out] {
        assert_eq!(metrics_without_time(&out.join("metrics.csv"), fixture_header), fixture, "{}", out.display());
        assert_no_fields(&out.join("steps.jsonl"), NEW_STEP_FIELDS);
        assert_no_fields(&out.join("gold.jsonl"), NEW_GOLD_FIELDS);
    }
    for f in ["log.jsonl", "gold.jsonl", "misdecisions.csv", "exclusions.csv"] {
        assert_eq!(
            read(&cli_out.join(f)),
            read(&cfg_out.join(f)),
            "{f}: --step bunsetsu --rule m002 and step = \"bunsetsu\", rule = \"m002\" differ"
        );
    }
    for out in [&cli_out, &cfg_out] {
        let run: serde_json::Value = serde_json::from_str(&read(&out.join("run.json"))).unwrap();
        assert_eq!(run["config"]["rule"], "m002", "{}", out.display());
        assert_eq!(run["config"]["step"], "bunsetsu", "{}", out.display());
    }
}
