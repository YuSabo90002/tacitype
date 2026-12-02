//! M003 SC2, E7: the keystroke `tacitype eval --rule m002` on `samples/` reproduces M002's
//! `metrics.csv` byte for byte, except the time column. The fixture
//! `tests/fixtures/m002-samples-keystroke-metrics.csv` was made at base `7641b91`
//! (the code of M002 `476a1f6`; only `.project/` differs) with
//! `tacitype prep samples` → `tacitype eval` (keystroke steps, `--sweep-limit` 500) and
//! the `reeval_p95_ms` values blanked (numbers and settings only). `reeval_p95_ms` is the
//! only time column of `METRICS_HEADER_KEYSTROKE`; the `lag_keys_*` columns count keys.
//! The columns added after M002 (the Wilson intervals of sekkai M009 E2) are not in the
//! fixture: the output is compared on the fixture's columns, looked up by name.
//! Needs the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test sim_keystroke_compat -- --include-ignored --test-threads=1`.

use std::path::{Path, PathBuf};
use std::process::Command;

use tacitype::eval::metrics::METRICS_HEADER_KEYSTROKE;

const FIXTURE: &str = "tests/fixtures/m002-samples-keystroke-metrics.csv";
/// Time columns blanked before the comparison.
const TIME_COLUMNS: &[&str] = &["reeval_p95_ms"];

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
/// output's header, in the fixture's order) with the [`TIME_COLUMNS`] values blanked,
/// line ends kept.
fn metrics_without_time(path: &Path, fixture_header: &str) -> String {
    let text = read(path);
    let header: Vec<&str> = text.lines().next().expect("metrics.csv header").split(',').collect();
    let pick: Vec<usize> = fixture_header
        .split(',')
        .map(|c| header.iter().position(|h| h == &c).unwrap_or_else(|| panic!("no column {c} in {header:?}")))
        .collect();
    let time: Vec<usize> = TIME_COLUMNS.iter().map(|c| header.iter().position(|h| h == c).unwrap()).collect();
    let mut out = String::new();
    for l in text.split_inclusive('\n') {
        let (body, end) = match l.strip_suffix('\n') {
            Some(b) => (b, "\n"),
            None => (l, ""),
        };
        let mut f: Vec<&str> = body.split(',').collect();
        assert_eq!(f.len(), header.len(), "{body}");
        if f[0] != "label" {
            for &i in &time {
                f[i] = "";
            }
        }
        let kept: Vec<&str> = pick.iter().map(|&i| f[i]).collect();
        out.push_str(&kept.join(","));
        out.push_str(end);
    }
    out
}

/// The keystroke `eval` of the compat check (one place for its arguments; `extra` is
/// appended, e.g. the rule selection). Returns the output directory.
fn keystroke_eval(dir: &Path, corpus: &Path, extra: &[&str]) -> PathBuf {
    let config = manifest().join("config/default.toml");
    let out = dir.join("eval");
    let mut args = vec![
        "eval",
        "--corpus",
        corpus.to_str().unwrap(),
        "--config",
        config.to_str().unwrap(),
        "--step",
        "keystroke",
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    tacitype(&args);
    out
}

#[test]
#[ignore = "needs assets"]
fn keystroke_eval_matches_m002_except_the_time_column() {
    let fixture = read(&manifest().join(FIXTURE));
    // The fixture's header is the first columns of today's header.
    let fixture_header = fixture.lines().next().unwrap();
    assert!(METRICS_HEADER_KEYSTROKE.starts_with(&format!("{fixture_header},")), "{fixture}");

    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let romaji = manifest().join("config/romaji.tsv");
    tacitype(&["prep", "samples", "--out", corpus.to_str().unwrap(), "--romaji", romaji.to_str().unwrap()]);

    // The M002 rule explicitly: the default (the M003 rule) is never measured here.
    let out = keystroke_eval(dir.path(), &corpus, &["--rule", "m002"]);
    assert_eq!(metrics_without_time(&out.join("metrics.csv"), fixture_header), fixture, "{}", out.display());
    let run: serde_json::Value = serde_json::from_str(&read(&out.join("run.json"))).unwrap();
    assert_eq!(run["config"]["rule"], "m002");
    // No M003 flush record on any M002 row.
    let steps = read(&out.join("steps.jsonl"));
    assert!(!steps.is_empty());
    for line in steps.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        assert!(v.get("flushes").is_none(), "flushes in an m002 row: {line}");
    }
}
