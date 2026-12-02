//! Tests of `scripts/log-table.sh` and `scripts/measure-log.sh` (sekkai M009 SC1・SC2・SC4,
//! E1・E3〜E7・E10, N3・N4・N5).
//!
//! - log-table: 7 made-up `run.json` files in a temporary directory fix the gates
//!   (1999/2000, 1499/1500), touching intervals, 0 early flushes, the choice order, the
//!   estimate line and a missing file.
//! - measure-log: a stub `TACITYPE_BIN` records its arguments and writes made-up outputs,
//!   so no model, asset or log is read.
//! - One run with the real tacitype on a made-up neutral log (needs the assets, ignored by
//!   default — run `cargo test --release --test measure_log -- --include-ignored` after
//!   `scripts/fetch-assets.sh`).
//!
//! Every run passes a temporary `--out` (and `--log-dir` where a log is read), and the
//! child's XDG_STATE_HOME points into the temporary directory, so the author's log and
//! cache are never read or written.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

const SETTINGS: [&str; 7] = ["base", "threshold-4.0", "threshold-5.0", "threshold-6.0", "hold-4", "stable-2", "stable-3"];

const HEADER: &str = "| 設定 | counting | punct | threshold_nats | hold | sentences | early_flushed | early_wrong | 誤確定率 | 誤確定率 95% 区間 | 早期確定率 | 早期確定率 95% 区間 | lag_keys_mean | lag_keys_median | lag_keys_p95 | forced_flush_share | 判定 |";
const SEPARATOR: &str = "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|";

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

// ------------------------------------------------------------------ run.json builders

/// One setting's eval result, in the shape of eval's `run.json` (Interface contract).
#[derive(Clone)]
struct Run {
    counting: &'static str,
    threshold: f64,
    hold: u8,
    sentences: u64,
    early_flushed: u64,
    early_wrong: u64,
    /// The misdecision-rate interval; None gives null.
    mis: Option<(f64, f64)>,
    mean: Option<f64>,
    median: Option<u64>,
    p95: Option<u64>,
}

impl Run {
    fn new(early_flushed: u64, mis: Option<(f64, f64)>) -> Run {
        Run {
            counting: "eng",
            threshold: 3.0,
            hold: 3,
            sentences: 300,
            early_flushed,
            early_wrong: early_flushed / 20,
            mis,
            mean: Some(2.0),
            median: Some(2),
            p95: Some(6),
        }
    }

    fn lag(mut self, mean: Option<f64>, median: Option<u64>, p95: Option<u64>) -> Run {
        self.mean = mean;
        self.median = median;
        self.p95 = p95;
        self
    }

    fn json(&self) -> Value {
        let gold = 5000u64;
        let rate = |n: u64, d: u64| if d == 0 { Value::Null } else { json!(n as f64 / d as f64) };
        json!({
            "config": {
                "counting": self.counting,
                "punct": "attach",
                "decision": { "threshold_nats": self.threshold, "hold": self.hold }
            },
            "model": "xsmall",
            "sentences": self.sentences,
            "steps": 1,
            "metrics": {
                "gold_bunsetsu": gold,
                "early_flushed": self.early_flushed,
                "early_wrong": self.early_wrong,
                "forced_flushed": 0,
                "early_commit_rate": rate(self.early_flushed, gold),
                "misdecision_rate": rate(self.early_wrong, self.early_flushed),
                "misdecision_rate_wilson95": self.mis.map(|(lo, hi)| json!([lo, hi])).unwrap_or(Value::Null),
                "early_commit_rate_wilson95": if self.early_flushed == 0 { json!([0.0, 0.0007]) } else { json!([0.3, 0.5]) },
                "lag_keys_mean": self.mean,
                "lag_keys_median": self.median,
                "lag_keys_p95": self.p95,
                "forced_flush_share": 0.0
            }
        })
    }
}

/// Writes `<dir>/<setting>/run.json` for the 7 settings.
fn write_runs(dir: &Path, runs: &[Run; 7]) {
    for (name, run) in SETTINGS.iter().zip(runs) {
        let d = dir.join(name);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("run.json"), serde_json::to_vec_pretty(&run.json()).unwrap()).unwrap();
    }
}

fn log_table(dir: &Path) -> Output {
    Command::new(manifest().join("scripts/log-table.sh"))
        .arg(dir)
        .current_dir(manifest())
        .output()
        .expect("run scripts/log-table.sh")
}

/// Runs log-table on `runs` and returns its stdout (exit 0 checked).
fn table_of(runs: &[Run; 7]) -> String {
    let tmp = tempfile::tempdir().unwrap();
    write_runs(tmp.path(), runs);
    let o = log_table(tmp.path());
    assert!(o.status.success(), "log-table failed: {}", stderr(&o));
    stdout(&o)
}

/// The cells of the row of `name` in a table.
fn row<'a>(table: &'a str, name: &str) -> Vec<&'a str> {
    let line = table
        .lines()
        .find(|l| l.starts_with(&format!("| {name} |")))
        .unwrap_or_else(|| panic!("no row {name} in\n{table}"));
    line.trim_matches('|').split(" | ").map(str::trim).collect()
}

fn verdict<'a>(table: &'a str, name: &str) -> &'a str {
    row(table, name).last().copied().unwrap()
}

fn judgement(table: &str) -> &str {
    table.lines().find(|l| l.starts_with("判断: ")).unwrap_or_else(|| panic!("no 判断 line in\n{table}"))
}

fn estimate(table: &str) -> &str {
    table
        .lines()
        .find_map(|l| l.strip_prefix("基準 2000 件までのおよその文数: "))
        .unwrap_or_else(|| panic!("no estimate line in\n{table}"))
}

/// The base interval used by the gate cases.
const BASE_IV: (f64, f64) = (0.05, 0.07);
/// An interval overlapping BASE_IV.
const OVERLAP: (f64, f64) = (0.04, 0.08);
/// An interval below BASE_IV.
const BELOW: (f64, f64) = (0.01, 0.02);

fn all_settings(base: Run, other: Run) -> [Run; 7] {
    [base, other.clone(), other.clone(), other.clone(), other.clone(), other.clone(), other]
}

// ------------------------------------------------------------------ log-table

/// The header, the separator, 7 rows in table order, an empty line, 判断 and the estimate.
#[test]
fn table_shape_and_row_format() {
    let mut base = Run::new(2000, Some((0.0147, 0.0271)));
    base.early_wrong = 40;
    base.sentences = 120;
    base.mean = Some(1.234);
    base.median = Some(1);
    base.p95 = Some(4);
    let t = table_of(&all_settings(base, Run::new(1500, Some(OVERLAP))));
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines.len(), 12, "{t}");
    assert_eq!(lines[0], HEADER);
    assert_eq!(lines[1], SEPARATOR);
    for (i, name) in SETTINGS.iter().enumerate() {
        assert!(lines[2 + i].starts_with(&format!("| {name} | ")), "row {i}: {}", lines[2 + i]);
    }
    assert_eq!(lines[9], "");
    assert!(lines[10].starts_with("判断: "));
    assert!(lines[11].starts_with("基準 2000 件までのおよその文数: "));
    assert_eq!(
        lines[2],
        "| base | eng | attach | 3.0 | 3 | 120 | 2000 | 40 | 2.00% | 1.47% – 2.71% | 40.00% | 30.00% – 50.00% | 1.23 | 1 | 4 | 0.00% | 基準 |"
    );
    for l in &lines[2..9] {
        assert_eq!(l.matches(" | ").count(), 16, "17 cells: {l}");
    }
}

/// (a) E1・SC2: base 1999 → every setting 量が足りない, 判断できない.
#[test]
fn base_below_the_gate_cannot_decide() {
    let t = table_of(&all_settings(Run::new(1999, Some(BASE_IV)), Run::new(3000, Some(BELOW))));
    assert_eq!(verdict(&t, "base"), "基準");
    for name in &SETTINGS[1..] {
        assert_eq!(verdict(&t, name), "量が足りない", "{name}");
    }
    assert_eq!(judgement(&t), "判断: 判断できない（量が足りない）");
}

/// (b) base 2000 passes; a setting with 1499 is 量が足りない even when its interval is apart.
#[test]
fn setting_below_1500_is_not_enough() {
    let mut runs = all_settings(Run::new(2000, Some(BASE_IV)), Run::new(1500, Some(OVERLAP)));
    runs[1] = Run::new(1499, Some(BELOW));
    let t = table_of(&runs);
    assert_eq!(verdict(&t, "threshold-4.0"), "量が足りない");
    for name in &SETTINGS[2..] {
        assert_eq!(verdict(&t, name), "差は言えない", "{name}");
    }
    assert_eq!(judgement(&t), "判断: 変えない（差は言えない）");
}

/// (c) N4: an upper end equal to the base's lower end is not a candidate.
#[test]
fn touching_intervals_are_no_difference() {
    let mut runs = all_settings(Run::new(2000, Some(BASE_IV)), Run::new(1500, Some(OVERLAP)));
    runs[4] = Run::new(1500, Some((0.03, BASE_IV.0)));
    let t = table_of(&runs);
    assert_eq!(verdict(&t, "hold-4"), "差は言えない");
    assert_eq!(judgement(&t), "判断: 変えない（差は言えない）");
    // Just below the lower end is a candidate.
    runs[4] = Run::new(1500, Some((0.03, BASE_IV.0 - 1e-12)));
    let t = table_of(&runs);
    assert_eq!(verdict(&t, "hold-4"), "候補（選択）");
    assert_eq!(judgement(&t), "判断: 変える（hold-4）");
}

/// (d) E5: the candidate with the smallest lag_keys_mean, then median, p95, table order.
#[test]
fn choice_order_mean_median_p95_table() {
    let base = Run::new(2000, Some(BASE_IV));
    let other = Run::new(1500, Some(OVERLAP));
    let cand = Run::new(1500, Some(BELOW));

    // mean decides.
    let mut runs = all_settings(base.clone(), other.clone());
    runs[2] = cand.clone().lag(Some(2.0), Some(1), Some(1));
    runs[5] = cand.clone().lag(Some(1.5), Some(9), Some(9));
    let t = table_of(&runs);
    assert_eq!(verdict(&t, "threshold-5.0"), "候補");
    assert_eq!(verdict(&t, "stable-2"), "候補（選択）");
    assert_eq!(judgement(&t), "判断: 変える（stable-2）");

    // same mean → median decides.
    runs[2] = cand.clone().lag(Some(1.5), Some(1), Some(9));
    runs[5] = cand.clone().lag(Some(1.5), Some(2), Some(1));
    let t = table_of(&runs);
    assert_eq!(verdict(&t, "threshold-5.0"), "候補（選択）");
    assert_eq!(verdict(&t, "stable-2"), "候補");
    assert_eq!(judgement(&t), "判断: 変える（threshold-5.0）");

    // same mean and median → p95 decides.
    runs[2] = cand.clone().lag(Some(1.5), Some(2), Some(7));
    runs[5] = cand.clone().lag(Some(1.5), Some(2), Some(6));
    let t = table_of(&runs);
    assert_eq!(verdict(&t, "stable-2"), "候補（選択）");
    assert_eq!(judgement(&t), "判断: 変える（stable-2）");

    // all equal → table order.
    runs[2] = cand.clone().lag(Some(1.5), Some(2), Some(6));
    runs[5] = cand.clone().lag(Some(1.5), Some(2), Some(6));
    let t = table_of(&runs);
    assert_eq!(verdict(&t, "threshold-5.0"), "候補（選択）");
    assert_eq!(verdict(&t, "stable-2"), "候補");
    assert_eq!(judgement(&t), "判断: 変える（threshold-5.0）");

    // null counts as the largest.
    runs[2] = cand.clone().lag(None, None, None);
    runs[5] = cand.clone().lag(Some(9.0), Some(9), Some(9));
    let t = table_of(&runs);
    assert_eq!(verdict(&t, "stable-2"), "候補（選択）");
    assert_eq!(verdict(&t, "threshold-5.0"), "候補");
}

/// (e) E1: a row with 0 early flushes shows `-` and is 量が足りない.
#[test]
fn zero_early_flushes_show_dashes() {
    let mut runs = all_settings(Run::new(2000, Some(BASE_IV)), Run::new(1500, Some(OVERLAP)));
    runs[3] = Run::new(0, None).lag(None, None, None);
    let t = table_of(&runs);
    let r = row(&t, "threshold-6.0");
    assert_eq!(r[6], "0");
    assert_eq!(r[7], "0");
    assert_eq!(r[8], "-", "misdecision rate");
    assert_eq!(r[9], "-", "misdecision interval");
    assert_eq!(r[12], "-", "lag_keys_mean");
    assert_eq!(r[13], "-", "lag_keys_median");
    assert_eq!(r[14], "-", "lag_keys_p95");
    assert_eq!(r[16], "量が足りない");
    assert_eq!(judgement(&t), "判断: 変えない（差は言えない）");
}

/// (f) E1: the estimate is ceil(2000 × sentences ÷ early_flushed) of the base, `-` at 0.
#[test]
fn estimate_line() {
    let other = Run::new(10, Some(OVERLAP));
    let t = table_of(&all_settings(Run::new(1999, Some(BASE_IV)), other.clone()));
    assert_eq!(estimate(&t), "301"); // 2000 × 300 / 1999 = 300.15…
    let t = table_of(&all_settings(Run::new(2000, Some(BASE_IV)), other.clone()));
    assert_eq!(estimate(&t), "300");
    let mut base = Run::new(7, Some(BASE_IV));
    base.sentences = 3;
    let t = table_of(&all_settings(base, other.clone()));
    assert_eq!(estimate(&t), "858"); // 6000 / 7 = 857.14…
    let t = table_of(&all_settings(Run::new(0, None).lag(None, None, None), other));
    assert_eq!(estimate(&t), "-");
    assert_eq!(judgement(&t), "判断: 判断できない（量が足りない）");
    let r = row(&t, "base");
    assert_eq!(r[8], "-");
    assert_eq!(r[9], "-");
}

/// (g) a missing or unreadable run.json exits 1 with one line naming it.
#[test]
fn missing_run_json_exits_1() {
    let tmp = tempfile::tempdir().unwrap();
    write_runs(tmp.path(), &all_settings(Run::new(2000, Some(BASE_IV)), Run::new(1500, Some(OVERLAP))));
    std::fs::remove_file(tmp.path().join("stable-2/run.json")).unwrap();
    let o = log_table(tmp.path());
    assert_eq!(o.status.code(), Some(1), "{}", stderr(&o));
    assert!(stdout(&o).is_empty());
    assert!(stderr(&o).contains("stable-2/run.json"), "{}", stderr(&o));
    assert_eq!(stderr(&o).lines().count(), 1, "{}", stderr(&o));

    std::fs::write(tmp.path().join("stable-2/run.json"), "{not json").unwrap();
    let o = log_table(tmp.path());
    assert_eq!(o.status.code(), Some(1), "{}", stderr(&o));
    assert!(stderr(&o).contains("stable-2/run.json"), "{}", stderr(&o));
}

// ------------------------------------------------------------------ measure-log (stub)

const STUB: &str = r#"#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "$STUB_ARGS"
cmd="$1"; shift
out=""; prev=""
for a in "$@"; do
  if [ "$prev" = "--out" ]; then out="$a"; fi
  prev="$a"
done
echo "STUB-MARKER-$cmd"
echo "STUB-MARKER-stderr-$cmd" >&2
case "$cmd" in
  import-log)
    mkdir -p "$out"
    printf 'stub\n' > "$out/log.txt"
    cp "$STUB_DIR/import-summary.json" "$out/import-summary.json" ;;
  prep)
    mkdir -p "$(dirname "$out")"
    printf '{}\n' > "$out" ;;
  eval)
    name="$(basename "$out")"
    if [ "${STUB_FAIL:-}" = "$name" ]; then exit 3; fi
    mkdir -p "$out"
    cp "$STUB_DIR/runs/$name/run.json" "$out/run.json" ;;
  *) exit 9 ;;
esac
"#;

struct Stub {
    _tmp: tempfile::TempDir,
    root: PathBuf,
}

impl Stub {
    fn new() -> Stub {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let dir = root.join("stub");
        std::fs::create_dir_all(dir.join("runs")).unwrap();
        let bin = dir.join("tacitype");
        std::fs::write(&bin, STUB).unwrap();
        Command::new("chmod").arg("+x").arg(&bin).status().unwrap();
        std::fs::write(
            dir.join("import-summary.json"),
            serde_json::to_vec_pretty(&json!({
                "files": 2, "lines": 10, "skipped_lines": 0, "paragraphs": 3, "flushes": 5,
                "erased": 1, "partly_erased": 0, "erased_rate": 0.2, "partly_erased_rate": 0.0
            }))
            .unwrap(),
        )
        .unwrap();
        let mut base = Run::new(42, Some((0.001, 0.2)));
        base.sentences = 12;
        write_runs(&dir.join("runs"), &all_settings(base, Run::new(30, Some((0.002, 0.3)))));
        std::fs::create_dir_all(root.join("log")).unwrap();
        Stub { _tmp: tmp, root }
    }

    fn args_file(&self) -> PathBuf {
        self.root.join("args.txt")
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(manifest().join("scripts/measure-log.sh"));
        c.args(args)
            .current_dir(manifest())
            .env("TACITYPE_BIN", self.root.join("stub/tacitype"))
            .env("STUB_DIR", self.root.join("stub"))
            .env("STUB_ARGS", self.args_file())
            .env("XDG_STATE_HOME", self.root.join("state"))
            .env_remove("STUB_FAIL");
        c
    }

    fn run(&self, out: &Path, log_dir: bool) -> Output {
        let log = self.root.join("log");
        let mut args = vec!["--out", out.to_str().unwrap()];
        if log_dir {
            args.extend(["--log-dir", log.to_str().unwrap()]);
        }
        self.cmd(&args).output().expect("run scripts/measure-log.sh")
    }
}

/// (h) E3: import-log, prep and the 7 evals get the Interface contract's arguments.
#[test]
fn measure_log_passes_the_contract_arguments() {
    let s = Stub::new();
    let out = s.root.join("out");
    let o = s.run(&out, true);
    assert!(o.status.success(), "{}", stderr(&o));
    let args = std::fs::read_to_string(s.args_file()).unwrap();
    let lines: Vec<&str> = args.lines().collect();
    let o_ = out.display();
    let repo = manifest().canonicalize().unwrap();
    let r = repo.display();
    let mut want = vec![
        format!("import-log --out {o_}/import --log-dir {}", s.root.join("log").display()),
        format!("prep {o_}/import/log.txt --out {o_}/prep/corpus.jsonl --romaji {r}/config/romaji.tsv"),
    ];
    let flags = [
        "--counting eng --punct attach --threshold-nats 3.0 --hold 3",
        "--counting eng --punct attach --threshold-nats 4.0 --hold 3",
        "--counting eng --punct attach --threshold-nats 5.0 --hold 3",
        "--counting eng --punct attach --threshold-nats 6.0 --hold 3",
        "--counting eng --punct attach --threshold-nats 3.0 --hold 4",
        "--counting stable:2 --punct attach --threshold-nats 3.0 --hold 3",
        "--counting stable:3 --punct attach --threshold-nats 3.0 --hold 3",
    ];
    for (name, f) in SETTINGS.iter().zip(flags) {
        want.push(format!(
            "eval --corpus {o_}/prep/corpus.jsonl --config {r}/config/default.toml --step keystroke --rule m003 --sweep-limit 1 {f} --out {o_}/eval/{name}"
        ));
    }
    assert_eq!(lines, want);

    // Without --log-dir, import-log gets none (it resolves sekkai's default itself).
    let s = Stub::new();
    let out = s.root.join("out");
    let o = s.run(&out, false);
    assert!(o.status.success(), "{}", stderr(&o));
    let args = std::fs::read_to_string(s.args_file()).unwrap();
    assert_eq!(args.lines().next().unwrap(), format!("import-log --out {}/import", out.display()));
}

/// (i) SC1・E4: stdout is the contract's lines only, and the same bytes as table.md.
#[test]
fn measure_log_stdout_is_the_table() {
    let s = Stub::new();
    let out = s.root.join("out");
    let o = s.run(&out, true);
    assert!(o.status.success(), "{}", stderr(&o));
    let text = stdout(&o);
    assert_eq!(std::fs::read_to_string(out.join("table.md")).unwrap(), text);
    let lines: Vec<&str> = text.lines().collect();
    let rev = lines[0].strip_prefix("tacitype: ").expect("tacitype line");
    let rev = rev.strip_suffix(" (dirty)").unwrap_or(rev);
    assert!(rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()), "{}", lines[0]);
    assert_eq!(lines[1], "sekkai: e7243092453fb2824968caac47c256c3d3b61d1e");
    assert_eq!(lines[2], "ログ: ファイル 2 / 行 10 / 段落 3 / 流した文節 5");
    assert_eq!(lines[3], "代理指標: erased_rate 20.00% / partly_erased_rate 0.00%");
    assert_eq!(lines[4], "文: 12");
    assert_eq!(lines[5], "");
    let table = log_table(&out.join("eval"));
    assert!(table.status.success());
    assert_eq!(lines[6..].join("\n") + "\n", stdout(&table));
    assert_eq!(lines[6], HEADER);
    assert_eq!(lines.len(), 6 + 12);
    assert_eq!(judgement(&text), "判断: 判断できない（量が足りない）");
    assert_eq!(estimate(&text), "572"); // 2000 × 12 / 42 = 571.4…
    // Run logs hold each step's output.
    for step in ["import-log", "prep", "eval-base", "eval-stable-3"] {
        assert!(out.join(format!("run-logs/{step}.txt")).is_file(), "{step}");
    }
}

/// (j) E7: the same input twice gives the same table.md.
#[test]
fn measure_log_is_repeatable() {
    let s = Stub::new();
    let out = s.root.join("out");
    let o = s.run(&out, true);
    assert!(o.status.success(), "{}", stderr(&o));
    let first = std::fs::read(out.join("table.md")).unwrap();
    let o = s.run(&out, true);
    assert!(o.status.success(), "{}", stderr(&o));
    assert_eq!(std::fs::read(out.join("table.md")).unwrap(), first);
}

/// (k) SC4・E10: an --out inside a git repository exits 2 and creates nothing.
#[test]
fn measure_log_refuses_out_inside_a_repository() {
    let s = Stub::new();
    let inside = manifest().join(format!("target/measure-log-refusal-{}", std::process::id()));
    let o = s.run(&inside.join("out"), true);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    assert!(!inside.exists(), "created {}", inside.display());
    assert!(!s.args_file().exists(), "tacitype was run");
    assert!(stdout(&o).is_empty());

    // Any repository, by the import-log rule (an ancestor has .git).
    let other = s.root.join("other-repo");
    std::fs::create_dir_all(other.join(".git")).unwrap();
    let o = s.run(&other.join("a/b"), true);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    assert!(!other.join("a").exists());
    assert!(!s.args_file().exists(), "tacitype was run");

    // A relative --out resolved from the working directory (the repository).
    let o = s.cmd(&["--out", "target/measure-log-relative"]).output().unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    assert!(!manifest().join("target/measure-log-relative").exists());
}

/// (l) a failing eval ends non-zero and names its run-logs file.
#[test]
fn measure_log_stops_when_eval_fails() {
    let s = Stub::new();
    let out = s.root.join("out");
    let o = s.cmd(&["--out", out.to_str().unwrap()]).env("STUB_FAIL", "stable-2").output().unwrap();
    assert!(!o.status.success());
    let log = out.join("run-logs/eval-stable-2.txt");
    assert!(stderr(&o).contains(&log.display().to_string()), "{}", stderr(&o));
    assert!(log.is_file());
    assert!(!out.join("table.md").exists());
    assert!(stdout(&o).is_empty(), "{}", stdout(&o));
}

/// (m) N3: the subcommands' output stays in run-logs and never reaches stdout.
#[test]
fn measure_log_keeps_subcommand_output_off_the_terminal() {
    let s = Stub::new();
    let out = s.root.join("out");
    let o = s.run(&out, true);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(!stdout(&o).contains("STUB-MARKER"), "{}", stdout(&o));
    assert!(!stderr(&o).contains("STUB-MARKER"), "{}", stderr(&o));
    let base = std::fs::read_to_string(out.join("run-logs/eval-base.txt")).unwrap();
    assert!(base.contains("STUB-MARKER-eval") && base.contains("STUB-MARKER-stderr-eval"), "{base}");
    let prep = std::fs::read_to_string(out.join("run-logs/prep.txt")).unwrap();
    assert!(prep.contains("STUB-MARKER-prep"));
    for l in stderr(&o).lines() {
        assert!(l.starts_with("measure-log: "), "progress line: {l}");
    }
}

// ------------------------------------------------------------------ real tacitype

/// AC6 (LESSONS 006・008): the author's procedure once, with the real tacitype on a made-up
/// neutral log (the README's log example's shape) — 7 rows and 判断できない.
#[test]
#[ignore = "needs assets"]
fn measure_log_with_the_real_tacitype() {
    use sekkai_log::{Cause, Event, FORMAT_VERSION, Record, Trigger, Writer};
    const T0: u64 = 1_796_040_000_000;
    const CTX: u64 = 1_796_000_000_000_001;
    let flush = |s: &str, reading: &str, keys: &str, trigger: Trigger| Event::Flush {
        surface: Some(s.to_string()),
        reading: Some(reading.to_string()),
        keys: Some(keys.to_string()),
        chars: s.chars().count() as u32,
        english: false,
        forced: false,
        trigger,
    };
    let events = [
        flush("今日は", "きょうは", "kyouha", Trigger::Judgment),
        flush("晴れです。", "はれです。", "haredesu.", Trigger::Period),
        Event::Boundary { cause: Cause::Enter },
        flush("明日は", "あしたは", "asitaha", Trigger::Judgment),
        flush("雨が", "あめが", "amega", Trigger::Judgment),
        flush("降るでしょう。", "ふるでしょう。", "furudeshou.", Trigger::Period),
        Event::Boundary { cause: Cause::Enter },
        flush("駅まで", "えきまで", "ekimade", Trigger::Judgment),
        flush("歩きます。", "あるきます。", "arukimasu.", Trigger::Period),
    ];
    let tmp = tempfile::tempdir().unwrap();
    let t = tmp.path().canonicalize().unwrap();
    let log = t.join("log");
    let mut w = Writer::at(log.clone());
    for (i, ev) in events.iter().enumerate() {
        w.append(&Record { v: FORMAT_VERSION, t: T0 + i as u64 * 500, ctx: CTX, event: ev.clone() }).unwrap();
    }
    let out = t.join("out");
    let o = Command::new(manifest().join("scripts/measure-log.sh"))
        .args(["--log-dir", log.to_str().unwrap(), "--out", out.to_str().unwrap()])
        .current_dir(manifest())
        .env_remove("TACITYPE_BIN")
        .env("XDG_STATE_HOME", t.join("state"))
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .output()
        .expect("run scripts/measure-log.sh");
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let text = stdout(&o);
    assert_eq!(std::fs::read_to_string(out.join("table.md")).unwrap(), text);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("tacitype: "));
    assert_eq!(lines[1], "sekkai: e7243092453fb2824968caac47c256c3d3b61d1e");
    assert!(lines[2].starts_with("ログ: ファイル 1 / 行 9 / 段落 3 / 流した文節 7"), "{}", lines[2]);
    assert!(lines[3].starts_with("代理指標: erased_rate "));
    assert!(lines[4].starts_with("文: "));
    assert_eq!(lines[6], HEADER);
    for (i, name) in SETTINGS.iter().enumerate() {
        assert!(lines[8 + i].starts_with(&format!("| {name} | ")), "{}", lines[8 + i]);
    }
    let base = row(&text, "base");
    assert_eq!(&base[1..5], ["eng", "attach", "3.0", "3"]);
    let s2 = row(&text, "stable-2");
    assert_eq!(&s2[1..5], ["stable:2", "attach", "3.0", "3"]);
    let h4 = row(&text, "hold-4");
    assert_eq!(&h4[1..5], ["eng", "attach", "3.0", "4"]);
    let t6 = row(&text, "threshold-6.0");
    assert_eq!(&t6[1..5], ["eng", "attach", "6.0", "3"]);
    assert_eq!(judgement(&text), "判断: 判断できない（量が足りない）");
    // N3: none of the log's sentences reaches stdout.
    for s in ["今日は", "晴れ", "明日", "雨", "駅", "歩き"] {
        assert!(!text.contains(s), "{s} on stdout");
    }
}
