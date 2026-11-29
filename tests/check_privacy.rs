//! Self-test of `scripts/check-privacy.sh` checks 2, 3 and 5 (M002 SC7, sekkai M005
//! SC6): a deliberately added `Session` reference, a broken allowlist, and a tracked
//! `*.tsv` not named in `scripts/privacy-tsv-allowlist.tsv` or a tracked `*.log` must
//! fail; the unchanged tree passes. Check 2 runs on a copied Git tree in a temporary
//! directory passed through CHECK_PRIVACY_ROOT.
//! Check 5 reads the dependency sources through `cargo metadata --offline`, so the
//! dependencies must be fetched; run inside the devShell with
//! `cargo test --release --test check_privacy -- --include-ignored --test-threads=1`.
//! Nothing is written to the working tree: the broken inputs live in temporary
//! directories passed through CHECK_PRIVACY_ROOT and CHECK_PRIVACY_ALLOWLIST.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn check_privacy(env: &[(&str, &Path)], only: &str) -> Output {
    let mut cmd = Command::new(manifest().join("scripts/check-privacy.sh"));
    cmd.current_dir(manifest()).env("CHECK_PRIVACY_ONLY", only);
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().expect("run scripts/check-privacy.sh")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &dest);
        } else {
            std::fs::copy(entry.path(), &dest).unwrap();
        }
    }
}

fn allowlist() -> String {
    std::fs::read_to_string(manifest().join("scripts/privacy-allowlist.tsv")).unwrap()
}

#[test]
#[ignore = "needs assets"]
fn unchanged_tree_passes_code_and_deps() {
    let out = check_privacy(&[], "code,deps");
    let err = stderr(&out);
    assert!(out.status.success(), "check-privacy failed on the unchanged tree:\n{err}");
    assert!(err.contains("check-privacy: ok src/・examples/ に Session・simeji の参照はない"), "{err}");
    assert!(err.contains("check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致"), "{err}");
    assert!(err.trim_end().ends_with("check-privacy: すべて ok"), "{err}");
}

#[test]
#[ignore = "needs assets"]
fn added_session_reference_fails_the_code_check() {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&manifest().join("src"), &dir.path().join("src"));
    copy_dir(&manifest().join("examples"), &dir.path().join("examples"));
    let lib = dir.path().join("src/lib.rs");
    let mut text = std::fs::read_to_string(&lib).unwrap();
    text.push_str("\nuse sweet_engine::Session;\n");
    std::fs::write(&lib, text).unwrap();

    // The untouched copy passes, so the failure below comes from the added line.
    let clean = tempfile::tempdir().unwrap();
    copy_dir(&manifest().join("src"), &clean.path().join("src"));
    copy_dir(&manifest().join("examples"), &clean.path().join("examples"));
    let out = check_privacy(&[("CHECK_PRIVACY_ROOT", clean.path())], "code");
    assert!(out.status.success(), "clean copy failed:\n{}", stderr(&out));

    let out = check_privacy(&[("CHECK_PRIVACY_ROOT", dir.path())], "code");
    let err = stderr(&out);
    assert!(!out.status.success(), "a Session reference passed:\n{err}");
    assert!(err.contains("check-privacy: NG src/・examples/ に Session・simeji"), "{err}");
    assert!(err.contains("src/lib.rs:") && err.contains("use sweet_engine::Session;"), "{err}");
    assert!(err.contains("check-privacy: 失敗"), "{err}");
}

#[test]
#[ignore = "needs assets"]
fn commented_session_reference_is_not_counted() {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&manifest().join("src"), &dir.path().join("src"));
    let lib = dir.path().join("src/lib.rs");
    let mut text = std::fs::read_to_string(&lib).unwrap();
    text.push_str("\n// sweet_engine::Session and simeji are not used\n");
    std::fs::write(&lib, text).unwrap();
    let out = check_privacy(&[("CHECK_PRIVACY_ROOT", dir.path())], "code");
    assert!(out.status.success(), "a comment line was counted:\n{}", stderr(&out));
}

/// The allowlist row used by the deps-check self-tests: sudachi's plugin loader.
const SUDACHI_ROW: &str = "sudachi\t0.7.0\tsrc/plugin/loader.rs\tdlopen\t";

#[test]
#[ignore = "needs assets"]
fn allowlist_without_sudachi_loader_fails_the_deps_check() {
    let original = allowlist();
    assert!(original.contains(SUDACHI_ROW), "allowlist has no sudachi loader row");
    let edited: String = original.lines().filter(|l| !l.contains(SUDACHI_ROW)).map(|l| format!("{l}\n")).collect();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("allowlist.tsv");
    std::fs::write(&path, edited).unwrap();

    let out = check_privacy(&[("CHECK_PRIVACY_ALLOWLIST", &path)], "deps");
    let err = stderr(&out);
    assert!(!out.status.success(), "missing sudachi loader row passed:\n{err}");
    assert!(err.contains("check-privacy: NG 依存のソース"), "{err}");
    assert!(
        err.lines().any(|l| l.starts_with('+') && l.contains("sudachi") && l.contains("src/plugin/loader.rs")),
        "diff does not show sudachi's loader.rs:\n{err}"
    );
}

#[test]
#[ignore = "needs assets"]
fn changed_count_fails_the_deps_check() {
    let original = allowlist();
    let edited: String = original
        .lines()
        .map(|l| {
            if l.contains(SUDACHI_ROW) {
                let mut cols: Vec<String> = l.split('\t').map(str::to_owned).collect();
                let n: u32 = cols[5].parse().unwrap();
                cols[5] = (n + 1).to_string();
                format!("{}\n", cols.join("\t"))
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("allowlist.tsv");
    std::fs::write(&path, edited).unwrap();

    let out = check_privacy(&[("CHECK_PRIVACY_ALLOWLIST", &path)], "deps");
    let err = stderr(&out);
    assert!(!out.status.success(), "a changed count passed:\n{err}");
    assert!(err.lines().any(|l| l.starts_with('-') && l.contains("src/plugin/loader.rs")), "{err}");
    assert!(err.lines().any(|l| l.starts_with('+') && l.contains("src/plugin/loader.rs")), "{err}");
}

#[test]
#[ignore = "needs assets"]
fn malformed_allowlist_rows_fail_with_line_numbers() {
    let original = allowlist();
    let rows: Vec<&str> = original.lines().collect();
    let first_data = rows.iter().position(|l| !l.starts_with('#')).unwrap();
    fn empty_reason(l: &str) -> String {
        let mut cols: Vec<&str> = l.split('\t').collect();
        cols[6] = "";
        cols.join("\t")
    }
    fn wildcard_path(l: &str) -> String {
        let mut cols: Vec<&str> = l.split('\t').collect();
        cols[3] = "src/*.rs";
        cols.join("\t")
    }
    fn missing_column(l: &str) -> String {
        let cols: Vec<&str> = l.split('\t').collect();
        cols[..6].join("\t")
    }
    let cases: [(&str, fn(&str) -> String, &str); 3] = [
        ("empty reason", empty_reason, "reason が空です"),
        ("wildcard path", wildcard_path, "path が 1 つの .rs ファイル"),
        ("missing column", missing_column, "列の数が 7 ではありません"),
    ];
    for (name, edit, message) in cases {
        let edited: String = rows
            .iter()
            .enumerate()
            .map(|(i, l)| if i == first_data { format!("{}\n", edit(l)) } else { format!("{l}\n") })
            .collect();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("allowlist.tsv");
        std::fs::write(&path, edited).unwrap();
        let out = check_privacy(&[("CHECK_PRIVACY_ALLOWLIST", &path)], "deps");
        let err = stderr(&out);
        assert!(!out.status.success(), "{name} passed:\n{err}");
        let at = format!("allowlist.tsv:{}: {message}", first_data + 1);
        assert!(err.contains(&at), "{name}: no `{at}`:\n{err}");
    }
}

/// Copies the repository's files (tracked or untracked, not ignored, still present) into
/// a fresh Git work tree with every file added to its index.
fn copied_git_tree() -> tempfile::TempDir {
    let out = Command::new("git")
        .current_dir(manifest())
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .output()
        .expect("git ls-files");
    assert!(out.status.success(), "git ls-files failed");
    let dir = tempfile::tempdir().unwrap();
    for rel in out.stdout.split(|&b| b == 0).filter(|r| !r.is_empty()) {
        let rel = std::str::from_utf8(rel).unwrap();
        let from = manifest().join(rel);
        if !from.is_file() {
            continue;
        }
        let to = dir.path().join(rel);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(&from, &to).unwrap();
    }
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["add", "-A"]);
    dir
}

fn git(dir: &Path, args: &[&str]) {
    let st = Command::new("git").current_dir(dir).args(args).status().expect("git");
    assert!(st.success(), "git {args:?} failed");
}

#[test]
fn unchanged_copied_tree_passes_the_index_check() {
    let dir = copied_git_tree();
    let out = check_privacy(&[("CHECK_PRIVACY_ROOT", dir.path())], "index");
    let err = stderr(&out);
    assert!(out.status.success(), "the unchanged copy failed the index check:\n{err}");
    assert!(err.contains("check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ"), "{err}");
}

#[test]
fn unnamed_tracked_tsv_fails_the_index_check() {
    let dir = copied_git_tree();
    std::fs::write(dir.path().join("notes.tsv"), "a\tb\n").unwrap();
    git(dir.path(), &["add", "notes.tsv"]);
    let out = check_privacy(&[("CHECK_PRIVACY_ROOT", dir.path())], "index");
    let err = stderr(&out);
    assert!(!out.status.success(), "an unnamed *.tsv passed:\n{err}");
    assert!(err.contains("check-privacy: NG 追跡している *.tsv"), "{err}");
    assert!(err.contains("名指しにない: notes.tsv"), "{err}");
    assert!(err.contains("check-privacy: 失敗"), "{err}");
}

#[test]
fn tracked_log_fails_the_index_check() {
    let dir = copied_git_tree();
    std::fs::create_dir_all(dir.path().join("logs")).unwrap();
    std::fs::write(dir.path().join("logs/run.log"), "x\n").unwrap();
    git(dir.path(), &["add", "logs/run.log"]);
    let out = check_privacy(&[("CHECK_PRIVACY_ROOT", dir.path())], "index");
    let err = stderr(&out);
    assert!(!out.status.success(), "a tracked *.log passed:\n{err}");
    assert!(err.contains("check-privacy: NG git ls-files に"), "{err}");
    assert!(err.contains("  logs/run.log"), "{err}");
}
