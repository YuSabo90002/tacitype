//! sekkai M005 SC2, E2 (held-out), E3: `tacitype sim` and `tacitype eval` take the
//! counting `--counting gold|eng|stable:K` (and `counting` in the configuration file)
//! and the punctuation handling `--punct attach|count` (and `punct`), and write both in
//! `run.json`'s `config`; `metrics.csv` keeps its columns. `decision.hold` is 1..=4.
//!
//! E2 (the user's ruling): 「`stable:K` の K は 1 以上の整数。0・負・整数でない値は、設定で
//! も CLI でもエラー（CLI は終了コード 2）。`stable:1` は、区切りが 1 回の判定を生き延びた文節を
//! 数えるので、`eng` と同じ数になる」.
//!
//! The refusals run without assets (they stop before the judge is built). The runs on
//! `samples/` need the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test sim_counting -- --include-ignored --test-threads=1`.

use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tacitype::sim::{Counting, Punct, SimConfig};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(manifest())
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .args(args)
        .output()
        .expect("run tacitype")
}

fn ok(args: &[&str]) {
    let out = run(args);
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

fn default_config() -> PathBuf {
    manifest().join("config/default.toml")
}

/// `config/default.toml` with `edit` applied, written under `dir`.
fn config_with(dir: &Path, name: &str, edit: impl Fn(&str) -> String) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, edit(&read(&default_config()))).unwrap();
    path
}

/// Runs `cmd` (`sim` or `eval`) with `extra`; returns the exit code and whether `out`
/// was created.
fn refused(cmd: &str, config: &Path, extra: &[&str]) -> (Option<i32>, bool, String) {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let corpus = dir.path().join("corpus.jsonl");
    let mut args = vec![
        cmd,
        "--corpus",
        corpus.to_str().unwrap(),
        "--config",
        config.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    let o = run(&args);
    (o.status.code(), out.exists(), String::from_utf8_lossy(&o.stderr).into_owned())
}

// ---------------------------------------------------------------- E2 refusals (no assets)

#[test]
fn e2_a_k_that_is_not_an_integer_of_at_least_1_exits_2_and_writes_nothing() {
    for cmd in ["sim", "eval"] {
        for bad in ["stable:0", "stable:-1", "stable:1.5", "stable:", "stable:x", "stable:+3", "stable", "Gold", ""] {
            let arg = format!("--counting={bad}");
            let (code, made, err) = refused(cmd, &default_config(), &[&arg]);
            assert_eq!(code, Some(2), "{cmd} {arg}: {err}");
            assert!(!made, "{cmd} {arg}: nothing may be written");
        }
        let (code, made, err) = refused(cmd, &default_config(), &["--punct", "none"]);
        assert_eq!((code, made), (Some(2), false), "{cmd} --punct none: {err}");
    }
}

#[test]
fn e2_a_counting_other_than_gold_with_bunsetsu_or_m002_exits_2_on_the_command_line() {
    let dir = tempfile::tempdir().unwrap();
    let eng = config_with(dir.path(), "eng.toml", |t| t.replace("counting = \"gold\"", "counting = \"eng\""));
    let bunsetsu = config_with(dir.path(), "bunsetsu.toml", |t| t.replace("step = \"keystroke\"", "step = \"bunsetsu\""));
    let m002 = config_with(dir.path(), "m002.toml", |t| t.replace("rule = \"m003\"", "rule = \"m002\""));
    let d = default_config();
    for cmd in ["sim", "eval"] {
        for (config, extra) in [
            (&d, &["--counting", "eng", "--step", "bunsetsu"][..]),
            (&d, &["--counting", "stable:3", "--rule", "m002"][..]),
            (&d, &["--counting", "stable:1", "--step", "bunsetsu", "--rule", "m002"][..]),
            (&eng, &["--step", "bunsetsu"][..]),
            (&eng, &["--rule", "m002"][..]),
            (&bunsetsu, &["--counting", "eng"][..]),
            (&m002, &["--counting", "stable:2"][..]),
        ] {
            let (code, made, err) = refused(cmd, config, extra);
            assert_eq!(code, Some(2), "{cmd} {} {extra:?}: {err}", config.display());
            assert!(!made, "{cmd} {extra:?}");
            assert!(err.contains("m003") && err.contains("keystroke"), "{err}");
        }
    }
}

#[test]
fn e2_an_invalid_counting_or_punct_in_the_config_file_is_an_error_with_no_output() {
    let dir = tempfile::tempdir().unwrap();
    let g = "counting = \"gold\"";
    for (name, edits) in [
        ("k0.toml", vec![(g, "counting = \"stable:0\"")]),
        ("kneg.toml", vec![(g, "counting = \"stable:-1\"")]),
        ("kfrac.toml", vec![(g, "counting = \"stable:1.5\"")]),
        ("kempty.toml", vec![(g, "counting = \"stable:\"")]),
        ("other.toml", vec![(g, "counting = \"engall\"")]),
        ("punct.toml", vec![("punct = \"attach\"", "punct = \"none\"")]),
        // eng with the bunsetsu step or the m002 rule, both from the file.
        ("eng-bunsetsu.toml", vec![(g, "counting = \"eng\""), ("step = \"keystroke\"", "step = \"bunsetsu\"")]),
        ("eng-m002.toml", vec![(g, "counting = \"eng\""), ("rule = \"m003\"", "rule = \"m002\"")]),
        ("hold0.toml", vec![("hold = 3 ", "hold = 0 ")]),
        ("hold5.toml", vec![("hold = 3 ", "hold = 5 ")]),
    ] {
        let config = config_with(dir.path(), name, |t| edits.iter().fold(t.to_string(), |t, (f, to)| t.replace(f, to)));
        assert_ne!(read(&config), read(&default_config()), "{name}");
        assert!(SimConfig::load(&config).is_err(), "{name} must be rejected");
        for cmd in ["sim", "eval"] {
            let (code, made, err) = refused(cmd, &config, &[]);
            assert!(code.is_some_and(|c| c != 0), "{cmd} {name}: {code:?} {err}");
            assert!(!made, "{cmd} {name}");
        }
    }
}

// ---------------------------------------------------------------- values (no assets)

#[test]
fn counting_and_punct_round_trip_as_the_cli_strings() {
    let k = |n| Counting::Stable(NonZeroU32::new(n).unwrap());
    for (s, c) in [("gold", Counting::Gold), ("eng", Counting::Eng), ("stable:1", k(1)), ("stable:3", k(3))] {
        assert_eq!(Counting::parse(s), Ok(c));
        assert_eq!(c.to_string(), s);
        assert_eq!(serde_json::to_value(c).unwrap(), s);
    }
    assert_eq!(Counting::default(), Counting::Gold, "E3: gold when not given");
    assert_eq!(Punct::default(), Punct::Attach);
    assert_eq!(serde_json::to_value(Punct::Count).unwrap(), "count");

    // The file keys and run.json's config.
    let dir = tempfile::tempdir().unwrap();
    let path = config_with(dir.path(), "st3.toml", |t| {
        t.replace("counting = \"gold\"", "counting = \"stable:3\"").replace("punct = \"attach\"", "punct = \"count\"")
    });
    let cfg = SimConfig::load(&path).unwrap();
    assert_eq!((cfg.counting, cfg.punct), (k(3), Punct::Count));
    let v = serde_json::to_value(&cfg).unwrap();
    assert_eq!((v["counting"].as_str(), v["punct"].as_str()), (Some("stable:3"), Some("count")));
    let path = config_with(dir.path(), "hold4.toml", |t| t.replace("hold = 3 ", "hold = 4 "));
    assert_eq!(SimConfig::load(&path).unwrap().decision.hold, 4, "hold 4 is accepted (check_hold 1..=4)");
}

#[test]
fn help_lists_the_values() {
    for cmd in ["sim", "eval"] {
        let o = run(&[cmd, "--help"]);
        let help = String::from_utf8_lossy(&o.stdout);
        assert!(help.contains("--counting <gold|eng|stable:K>"), "{help}");
        assert!(help.contains("--punct <attach|count>"), "{help}");
    }
}

// ---------------------------------------------------------------- runs on samples (assets)

fn prep(dir: &Path) -> PathBuf {
    let corpus = dir.join("corpus.jsonl");
    let romaji = manifest().join("config/romaji.tsv");
    ok(&["prep", "samples", "--out", corpus.to_str().unwrap(), "--romaji", romaji.to_str().unwrap()]);
    corpus
}

fn sim(corpus: &Path, config: &Path, out: &Path, extra: &[&str]) -> serde_json::Value {
    let mut args =
        vec!["sim", "--corpus", corpus.to_str().unwrap(), "--config", config.to_str().unwrap(), "--out", out.to_str().unwrap()];
    args.extend_from_slice(extra);
    ok(&args);
    serde_json::from_str(&read(&out.join("run.json"))).unwrap()
}

fn eval(corpus: &Path, config: &Path, out: &Path, extra: &[&str]) -> serde_json::Value {
    let mut args = vec![
        "eval",
        "--corpus",
        corpus.to_str().unwrap(),
        "--config",
        config.to_str().unwrap(),
        "--sweep-limit",
        "1",
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    ok(&args);
    serde_json::from_str(&read(&out.join("run.json"))).unwrap()
}

fn header(out: &Path) -> String {
    read(&out.join("metrics.csv")).lines().next().unwrap().to_string()
}

#[test]
#[ignore = "needs assets"]
fn e3_sim_shows_the_counting_and_stable_1_equals_eng() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = prep(dir.path());
    let config = default_config();
    let o = |n: &str| dir.path().join(n);

    // E3: not given → gold (and the default punctuation handling attach).
    let run = sim(&corpus, &config, &o("gold"), &[]);
    assert_eq!((run["config"]["counting"].as_str(), run["config"]["punct"].as_str()), (Some("gold"), Some("attach")));
    let run = sim(&corpus, &config, &o("eng"), &["--counting", "eng"]);
    assert_eq!(run["config"]["counting"], "eng");
    let run = sim(&corpus, &config, &o("st3"), &["--counting", "stable:3", "--punct", "count"]);
    assert_eq!((run["config"]["counting"].as_str(), run["config"]["punct"].as_str()), (Some("stable:3"), Some("count")));
    let run = sim(&corpus, &config, &o("st1"), &["--counting", "stable:1"]);
    assert_eq!(run["config"]["counting"], "stable:1");

    // E2: stable:1 counts what eng counts — the flushes and gold.jsonl are the same.
    for f in ["gold.jsonl", "log.jsonl"] {
        assert_eq!(read(&o("eng").join(f)), read(&o("st1").join(f)), "{f}");
    }
    let flushes = |d: &str| -> Vec<serde_json::Value> {
        read(&o(d).join("steps.jsonl"))
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
            .map(|v| v["flushes"].clone())
            .collect()
    };
    assert_eq!(flushes("eng"), flushes("st1"));
}

#[test]
#[ignore = "needs assets"]
fn e3_eval_shows_the_counting_keeps_the_metrics_columns_and_runs_hold_4() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = prep(dir.path());
    let config = default_config();
    let o = |n: &str| dir.path().join(n);

    let run = eval(&corpus, &config, &o("gold"), &[]);
    assert_eq!((run["config"]["counting"].as_str(), run["config"]["punct"].as_str()), (Some("gold"), Some("attach")));
    let expected = tacitype::eval::metrics::METRICS_HEADER_KEYSTROKE;
    assert_eq!(header(&o("gold")), expected, "metrics.csv keeps its columns");

    let run = eval(&corpus, &config, &o("st3"), &["--counting", "stable:3"]);
    assert_eq!(run["config"]["counting"], "stable:3");
    assert_eq!(header(&o("st3")), expected);
    let run = eval(&corpus, &config, &o("eng"), &["--counting", "eng", "--punct", "count"]);
    assert_eq!((run["config"]["counting"].as_str(), run["config"]["punct"].as_str()), (Some("eng"), Some("count")));
    assert_eq!(header(&o("eng")), expected);

    // The counting from the configuration file.
    let st2 = config_with(dir.path(), "st2.toml", |t| t.replace("counting = \"gold\"", "counting = \"stable:2\""));
    let run = eval(&corpus, &st2, &o("st2"), &[]);
    assert_eq!(run["config"]["counting"], "stable:2");

    // hold 4 (sekkai M005 E5 (3)) runs in sim and eval; the sweep's hold column stays 1, 2, 3.
    let hold4 = config_with(dir.path(), "hold4.toml", |t| t.replace("hold = 3 ", "hold = 4 "));
    let run = sim(&corpus, &hold4, &o("sim-h4"), &["--counting", "eng"]);
    assert_eq!(run["config"]["decision"]["hold"], 4);
    let run = eval(&corpus, &hold4, &o("eval-h4"), &["--counting", "eng"]);
    assert_eq!(run["config"]["decision"]["hold"], 4);
    let holds: Vec<String> = read(&o("eval-h4").join("hold.csv"))
        .lines()
        .skip(1)
        .map(|l| l.split(',').next().unwrap().to_string())
        .collect();
    assert_eq!(holds, ["1", "2", "3"]);
}
