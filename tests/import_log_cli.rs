//! `tacitype import-log` from the command line: empty logs (sekkai M008 E16), the
//! default read and write locations and the refusal of an `--out` inside a git
//! repository (E17), help, the README's log example and procedure, and the
//! import-log → prep → eval run (SC4; needs the assets, ignored by default — run
//! `cargo test --release --test import_log_cli -- --include-ignored` after
//! `scripts/fetch-assets.sh`).
//!
//! Logs are built from `sekkai_log` records in temporary directories outside the
//! repository with made-up neutral sentences. The child's XDG_STATE_HOME,
//! XDG_CACHE_HOME, TACITYPE_CACHE and HOME point into the temporary directory, so
//! the author's real log directory and cache are never read or written.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use sekkai_log::{Cause, Event, FORMAT_VERSION, Record, Trigger, Writer};

const T0: u64 = 1_796_040_000_000;
const CTX: u64 = 1_796_000_000_000_001;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn flush(s: &str) -> Event {
    Event::Flush {
        surface: Some(s.to_string()),
        reading: Some(s.to_string()),
        keys: Some("x".repeat(s.chars().count())),
        chars: s.chars().count() as u32,
        english: false,
        forced: false,
        trigger: Trigger::Judgment,
    }
}

fn write_events(dir: &Path, events: &[Event]) {
    let mut w = Writer::at(dir.to_path_buf());
    for (i, ev) in events.iter().enumerate() {
        w.append(&Record { v: FORMAT_VERSION, t: T0 + i as u64, ctx: CTX, event: ev.clone() }).expect("append");
    }
}

/// A child process whose state, cache and home all live under `tmp`.
fn tacitype(tmp: &Path, cwd: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_tacitype"));
    c.current_dir(cwd)
        .env("XDG_STATE_HOME", tmp.join("state"))
        .env("XDG_CACHE_HOME", tmp.join("cache"))
        .env("TACITYPE_CACHE", tmp.join("tc"))
        .env("HOME", tmp.join("home"));
    c
}

fn run(mut c: Command) -> Output {
    c.output().expect("run tacitype")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn neutral_log(dir: &Path) {
    write_events(
        dir,
        &[
            flush("今日は"),
            flush("晴れです。"),
            Event::Boundary { cause: Cause::Enter },
            flush("明日も"),
            flush("晴れるでしょう。"),
        ],
    );
}

// ------------------------------------------------------------------ E16

/// sekkai M008 E16（criterion SC4）: ログ置き場にファイルがない、または全部の行が記録しない種類のときは、
/// import-log はテキストを書かずに理由を言って 0 以外で終わる。
#[test]
fn empty_logs_write_nothing_and_fail_with_a_reason() {
    let tmp = tempfile::tempdir().unwrap();
    let t = tmp.path();

    // (1) no log directory, (2) a directory without *.jsonl, (3) only records
    // that make no text (boundary, backspace, length-only English).
    let missing = t.join("missing");
    let no_jsonl = t.join("no-jsonl");
    std::fs::create_dir(&no_jsonl).unwrap();
    std::fs::write(no_jsonl.join("notes.txt"), "x").unwrap();
    let no_text = t.join("no-text");
    write_events(
        &no_text,
        &[
            Event::Boundary { cause: Cause::Focus },
            Event::Backspace,
            Event::Flush {
                surface: None,
                reading: None,
                keys: None,
                chars: 5,
                english: true,
                forced: false,
                trigger: Trigger::EnglishSpace,
            },
            Event::Edit { action: sekkai_log::EditAction::Enter },
        ],
    );

    for (i, dir) in [missing, no_jsonl, no_text].iter().enumerate() {
        let out = t.join(format!("out{i}"));
        let mut c = tacitype(t, t);
        c.arg("import-log").arg("--log-dir").arg(dir).arg("--out").arg(&out);
        let o = run(c);
        assert!(!o.status.success(), "case {i} must fail");
        assert_ne!(o.status.code(), Some(0));
        let err = stderr(&o);
        assert_eq!(err.trim_end().lines().count(), 1, "one reason line: {err}");
        assert!(err.contains("エラー:"), "{err}");
        assert!(!out.exists(), "case {i}: nothing created at --out");
        assert!(o.stdout.is_empty(), "case {i}: nothing on stdout");
    }
}

// ------------------------------------------------------------------ E17 defaults

/// sekkai M008 E17（held-out）: 「import-log の既定の書き出し先は `~/.cache/tacitype/log/` の下。git のリポジトリの
/// 中を指す `--out` は拒む（ユーザーの裁定『既定を外にし、中は拒む』）。文書の手順は prep・eval にもリポジトリの外の
/// `--out` を渡す」— default locations.
#[test]
fn default_log_dir_and_default_out_follow_the_cache_rule() {
    let tmp = tempfile::tempdir().unwrap();
    let t = tmp.path();
    // Default --log-dir: $XDG_STATE_HOME/sekkai/log.
    neutral_log(&t.join("state/sekkai/log"));

    // TACITYPE_CACHE set → $TACITYPE_CACHE/log.
    let mut c = tacitype(t, t);
    c.arg("import-log");
    let o = run(c);
    assert!(o.status.success(), "{}", stderr(&o));
    let text = std::fs::read_to_string(t.join("tc/log/log.txt")).unwrap();
    assert_eq!(text, "今日は晴れです。\n明日も晴れるでしょう。\n");
    assert!(t.join("tc/log/import-summary.json").is_file());

    // TACITYPE_CACHE empty → $XDG_CACHE_HOME/tacitype/log.
    let mut c = tacitype(t, t);
    c.env("TACITYPE_CACHE", "").arg("import-log");
    let o = run(c);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(t.join("cache/tacitype/log/log.txt").is_file());

    // Both empty → $HOME/.cache/tacitype/log.
    let mut c = tacitype(t, t);
    c.env("TACITYPE_CACHE", "").env("XDG_CACHE_HOME", "").arg("import-log");
    let o = run(c);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(t.join("home/.cache/tacitype/log/log.txt").is_file());

    // XDG_STATE_HOME relative → $HOME/.local/state/sekkai/log (absent here: fails).
    let mut c = tacitype(t, t);
    c.env("XDG_STATE_HOME", "relative").arg("import-log").arg("--out").arg(t.join("o2"));
    let o = run(c);
    assert!(!o.status.success());
    assert!(stderr(&o).contains("home/.local/state/sekkai/log"), "{}", stderr(&o));
    assert!(!t.join("o2").exists());
}

/// sekkai M008 E17（held-out）: an `--out` inside a git repository is refused with exit 2 and nothing is created.
#[test]
fn out_inside_a_git_repository_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let t = tmp.path();
    let log = t.join("log");
    neutral_log(&log);

    let repo_out = manifest().join("out/log");
    let before = std::fs::metadata(repo_out.join("log.txt")).ok().and_then(|m| m.modified().ok());
    let existed = repo_out.exists();

    // Relative to the repository (cwd = the repository), absolute, and a temporary
    // directory that has a .git entry.
    let fake = t.join("fake-repo");
    std::fs::create_dir_all(fake.join(".git")).unwrap();
    let cases: Vec<(PathBuf, PathBuf)> = vec![
        (manifest(), PathBuf::from("out/log")),
        (t.to_path_buf(), repo_out.clone()),
        (t.to_path_buf(), fake.join("sub/log")),
    ];
    for (cwd, out) in &cases {
        let mut c = tacitype(t, cwd);
        c.arg("import-log").arg("--log-dir").arg(&log).arg("--out").arg(out);
        let o = run(c);
        assert_eq!(o.status.code(), Some(2), "--out {} must be refused: {}", out.display(), stderr(&o));
        assert!(stderr(&o).contains("git のリポジトリの中"), "{}", stderr(&o));
    }
    assert!(!fake.join("sub").exists());
    assert_eq!(repo_out.exists(), existed, "out/log not created");
    let after = std::fs::metadata(repo_out.join("log.txt")).ok().and_then(|m| m.modified().ok());
    assert_eq!(before, after, "out/log/log.txt untouched");
}

#[test]
fn help_is_in_japanese_and_names_both_options() {
    let tmp = tempfile::tempdir().unwrap();
    let mut c = tacitype(tmp.path(), tmp.path());
    c.args(["import-log", "--help"]);
    let o = run(c);
    assert!(o.status.success());
    let help = String::from_utf8_lossy(&o.stdout);
    for needle in ["--log-dir", "--out", "入力ログ", "リポジトリの中は拒む"] {
        assert!(help.contains(needle), "help has {needle}: {help}");
    }
}

// ------------------------------------------------------------------ README

fn readme_section() -> String {
    let readme = std::fs::read_to_string(manifest().join("README.md")).unwrap();
    let start = readme.find("### `tacitype import-log`").expect("README import-log section");
    let rest = &readme[start + 3..];
    let end = [rest.find("\n## "), rest.find("\n### ")].into_iter().flatten().min().unwrap_or(rest.len());
    rest[..end].to_string()
}

/// sekkai M008 E17: the README procedure passes an `--out` outside the repository to prep and eval too.
#[test]
fn readme_procedure_passes_outside_out_to_prep_and_eval() {
    let section = readme_section();
    let mut seen = [false, false];
    for line in section.lines().map(str::trim) {
        for (i, cmd) in ["target/release/tacitype prep ", "target/release/tacitype eval "].iter().enumerate() {
            if !line.starts_with(cmd) || line.contains('[') {
                continue;
            }
            seen[i] = true;
            let out = line.split("--out ").nth(1).unwrap_or_else(|| panic!("{line}: needs --out"));
            let out = out.trim_start_matches('"');
            assert!(out.starts_with("$L/") || out.starts_with('/'), "{line}: --out outside the repository");
        }
    }
    assert_eq!(seen, [true, true], "prep and eval commands in the procedure");
    assert!(section.contains("L=\"${XDG_CACHE_HOME:-$HOME/.cache}/tacitype/log\""), "the procedure's $L");
}

/// The README's log example reads back with `sekkai_log::parse_line` (Surface contract walkthrough).
#[test]
fn readme_log_example_reads_back() {
    let section = readme_section();
    let at = section.find("ログの例").expect("ログの例 in the section");
    let rest = &section[at..];
    let open = rest.find("```").expect("fenced block");
    let body_start = open + rest[open..].find('\n').unwrap() + 1;
    let body_end = body_start + rest[body_start..].find("```").unwrap();
    let lines: Vec<&str> = rest[body_start..body_end].lines().filter(|l| !l.trim().is_empty()).collect();
    assert!((5..=8).contains(&lines.len()), "5〜8 lines: {}", lines.len());
    let mut kinds = std::collections::BTreeSet::new();
    for l in &lines {
        let r = sekkai_log::parse_line(l).unwrap_or_else(|e| panic!("{l}: {e}"));
        kinds.insert(match r.event {
            Event::Boundary { .. } => "boundary",
            Event::Flush { surface: None, .. } => "flush-length",
            Event::Flush { .. } => "flush",
            Event::Backspace => "backspace",
            _ => "other",
        });
    }
    for k in ["boundary", "flush", "flush-length", "backspace"] {
        assert!(kinds.contains(k), "example has {k}");
    }
}

// ------------------------------------------------------------------ SC4 end to end

/// sekkai M008 SC4: a made-up log → import-log → prep → eval gives metrics (needs the assets).
#[test]
#[ignore = "needs assets"]
fn import_log_then_prep_then_eval() {
    let tmp = tempfile::tempdir().unwrap();
    let t = tmp.path();
    let log = t.join("log");
    write_events(
        &log,
        &[
            flush("今日は"),
            flush("いい天気です。"),
            Event::Boundary { cause: Cause::Enter },
            flush("明日は"),
            flush("雨が"),
            flush("降るでしょう。"),
            Event::Boundary { cause: Cause::Focus },
            flush("駅まで"),
            flush("歩きます。"),
        ],
    );
    let work = t.join("work");
    let assets = manifest().join("assets");
    let go = |args: &[&std::ffi::OsStr]| {
        let mut c = tacitype(t, &manifest());
        c.env("TACITYPE_ASSETS", &assets).args(args);
        let o = run(c);
        assert!(o.status.success(), "{args:?}: {}", stderr(&o));
    };
    go(&["import-log".as_ref(), "--log-dir".as_ref(), log.as_os_str(), "--out".as_ref(), work.as_os_str()]);
    let corpus = work.join("prep/corpus.jsonl");
    go(&["prep".as_ref(), work.join("log.txt").as_os_str(), "--out".as_ref(), corpus.as_os_str()]);
    let eval_out = work.join("eval");
    go(&[
        "eval".as_ref(),
        "--corpus".as_ref(),
        corpus.as_os_str(),
        "--sweep-limit".as_ref(),
        "3".as_ref(),
        "--out".as_ref(),
        eval_out.as_os_str(),
    ]);
    let metrics = std::fs::read_to_string(eval_out.join("metrics.csv")).unwrap();
    assert!(metrics.lines().any(|l| l.starts_with("main,")), "metrics.csv has the main row");
}
