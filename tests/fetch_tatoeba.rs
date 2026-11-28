//! Tests of `scripts/fetch-tatoeba.sh` on the self-written fixture
//! `tests/fixtures/tatoeba-mini.tsv` (no Tatoeba text, no network). Each case compresses
//! a TSV with the devShell's `bzip2` into a temporary directory and runs the script with
//! `--input`, so curl is never reached. Run inside the devShell:
//! `cargo test --release --test fetch_tatoeba`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture() -> String {
    std::fs::read_to_string(manifest().join("tests/fixtures/tatoeba-mini.tsv")).unwrap()
}

fn sha256(path: &Path) -> String {
    let out = Command::new("sha256sum").arg(path).output().expect("run sha256sum");
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap().split_whitespace().next().unwrap().to_owned()
}

/// Writes `tsv` bzip2-compressed to `<dir>/in.tsv.bz2` and returns its path.
fn compress(dir: &Path, tsv: &str) -> PathBuf {
    let plain = dir.join("in.tsv");
    std::fs::write(&plain, tsv).unwrap();
    let status = Command::new("bzip2").arg("-kf").arg(&plain).status().expect("run bzip2");
    assert!(status.success());
    dir.join("in.tsv.bz2")
}

/// Runs the script with `args`; `sha` is the TACITYPE_TATOEBA_SHA256 override (None
/// removes it, so the pinned value applies).
fn run(args: &[&str], sha: Option<&str>) -> Output {
    let mut cmd = Command::new(manifest().join("scripts/fetch-tatoeba.sh"));
    cmd.args(args).current_dir(manifest());
    match sha {
        Some(s) => cmd.env("TACITYPE_TATOEBA_SHA256", s),
        None => cmd.env_remove("TACITYPE_TATOEBA_SHA256"),
    };
    cmd.output().expect("run scripts/fetch-tatoeba.sh")
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn third_columns(tsv: &str) -> Vec<String> {
    tsv.lines().map(|l| l.split('\t').nth(2).unwrap().to_owned()).collect()
}

/// Checks the 4 stdout lines and returns the text path they name.
fn check_stdout(out: &Output, bz2_sha: &str, lines: usize) -> PathBuf {
    let text = stdout(out);
    let rows: Vec<&str> = text.lines().collect();
    assert_eq!(rows.len(), 4, "stdout:\n{text}");
    assert_eq!(rows[0], format!("bz2_sha256 {bz2_sha}"));
    let text_sha = rows[1].strip_prefix("text_sha256 ").expect("text_sha256 line");
    assert!(text_sha.len() == 64 && text_sha.bytes().all(|b| b.is_ascii_hexdigit()));
    assert_eq!(rows[2], format!("lines {lines}"));
    let path = PathBuf::from(rows[3].strip_prefix("text ").expect("text line"));
    assert!(path.is_absolute());
    assert_eq!(sha256(&path), text_sha, "text_sha256 is not the sha256 of the written text");
    path
}

#[test]
fn writes_third_column_in_file_order() {
    let tsv = fixture();
    let want = third_columns(&tsv);
    assert!(want.len() >= 8, "fixture too short");
    let dir = tempfile::tempdir().unwrap();
    let bz2 = compress(dir.path(), &tsv);
    let sha = sha256(&bz2);
    let out_dir = dir.path().join("out");
    let out = run(&["--out", out_dir.to_str().unwrap(), "--input", bz2.to_str().unwrap()], Some(&sha));
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).contains("TACITYPE_TATOEBA_SHA256"), "no override warning:\n{}", stderr(&out));

    let path = check_stdout(&out, &sha, want.len());
    assert_eq!(path, out_dir.join("tatoeba-jpn-5000.txt"));
    let mut expected = want.join("\n");
    expected.push('\n');
    assert_eq!(std::fs::read_to_string(&path).unwrap(), expected);
    // --input is not copied or downloaded into the output directory.
    assert!(!out_dir.join("jpn_sentences.tsv.bz2").exists());
}

#[test]
fn lines_limits_to_the_first_rows() {
    let tsv = fixture();
    let want = third_columns(&tsv);
    let dir = tempfile::tempdir().unwrap();
    let bz2 = compress(dir.path(), &tsv);
    let sha = sha256(&bz2);
    let out_dir = dir.path().join("out");
    let out = run(
        &["--out", out_dir.to_str().unwrap(), "--lines", "3", "--input", bz2.to_str().unwrap()],
        Some(&sha),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let path = check_stdout(&out, &sha, 3);
    assert_eq!(path, out_dir.join("tatoeba-jpn-3.txt"));
    let mut expected = want[..3].join("\n");
    expected.push('\n');
    assert_eq!(std::fs::read_to_string(&path).unwrap(), expected);
}

/// Runs a failing case with an earlier text in place and checks it is left byte for byte.
fn assert_fails_keeping_text(tsv: &str, sha: Option<&str>, lines: &str, needle: &str) {
    let dir = tempfile::tempdir().unwrap();
    let bz2 = compress(dir.path(), tsv);
    let real_sha = sha256(&bz2);
    let sha = sha.map(|s| if s == "real" { real_sha.as_str() } else { s });
    let out_dir = dir.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let name = format!("tatoeba-jpn-{lines}.txt");
    let earlier = b"earlier text\n";
    std::fs::write(out_dir.join(&name), earlier).unwrap();

    let out = run(&["--out", out_dir.to_str().unwrap(), "--lines", lines, "--input", bz2.to_str().unwrap()], sha);
    let err = stderr(&out);
    assert!(!out.status.success(), "expected failure:\n{err}");
    assert!(err.contains(needle), "missing {needle:?} in:\n{err}");
    assert!(!stdout(&out).contains("text_sha256"), "{}", stdout(&out));
    assert_eq!(std::fs::read(out_dir.join(&name)).unwrap(), earlier, "earlier text changed");
    let names: Vec<_> = std::fs::read_dir(&out_dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names.len(), 1, "unexpected files left: {names:?}");
}

#[test]
fn sha256_mismatch_fails() {
    // Pinned value applies (no override): the fixture never matches it.
    assert_fails_keeping_text(&fixture(), None, "5000", "has sha256");
    // A wrong override also fails.
    let wrong = "0".repeat(64);
    assert_fails_keeping_text(&fixture(), Some(&wrong), "5000", "has sha256");
}

#[test]
fn four_column_row_fails_with_its_row_number() {
    let mut rows: Vec<String> = fixture().lines().map(str::to_owned).collect();
    rows[4].push_str("\textra");
    let tsv = rows.join("\n") + "\n";
    assert_fails_keeping_text(&tsv, Some("real"), "5000", "row 5 has 4 tab-separated columns");
    // A bad row after the --lines window is still caught.
    assert_fails_keeping_text(&tsv, Some("real"), "2", "row 5 has 4 tab-separated columns");
}

#[test]
fn non_jpn_row_fails_with_its_row_number() {
    let mut rows: Vec<String> = fixture().lines().map(str::to_owned).collect();
    rows[6] = rows[6].replacen("\tjpn\t", "\teng\t", 1);
    let tsv = rows.join("\n") + "\n";
    assert_fails_keeping_text(&tsv, Some("real"), "5000", "row 7 has language \"eng\"");
}

#[test]
fn lines_zero_fails() {
    assert_fails_keeping_text(&fixture(), Some("real"), "0", "--lines must be an integer >= 1");
}

#[test]
fn out_inside_repository_fails_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let bz2 = compress(dir.path(), &fixture());
    let sha = sha256(&bz2);
    let inside = manifest().join(format!("target/fetch-tatoeba-inside-{}", std::process::id()));
    assert!(!inside.exists());
    for out_arg in [inside.to_str().unwrap().to_owned(), manifest().to_str().unwrap().to_owned()] {
        let out = run(&["--out", &out_arg, "--input", bz2.to_str().unwrap()], Some(&sha));
        let err = stderr(&out);
        assert!(!out.status.success(), "in-repository --out passed:\n{err}");
        assert!(err.contains("inside the repository working tree"), "{err}");
    }
    assert!(!inside.exists(), "the script created {}", inside.display());
    assert!(!manifest().join("tatoeba-jpn-5000.txt").exists());
}

#[test]
fn missing_out_fails() {
    let out = run(&["--lines", "3"], Some(&"0".repeat(64)));
    assert!(!out.status.success());
    assert!(stderr(&out).contains("--out <DIR> is required"), "{}", stderr(&out));
}
