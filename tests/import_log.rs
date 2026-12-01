//! `tacitype import-log`: paragraphs, the proxy metric, the E5 count and torn
//! lines (sekkai M008 SC4 E13・E14・E15, SC1 E4).
//!
//! Every log is built from `sekkai_log` records in a temporary directory outside
//! the repository, with made-up neutral sentences; the author's real log
//! directory and cache are never read (the child's XDG_STATE_HOME,
//! XDG_CACHE_HOME and TACITYPE_CACHE point into the temporary directory).

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use sekkai_log::{Cause, Event, FORMAT_VERSION, Record, Trigger, Writer};
use tacitype::import_log::{BIAS_NOTE, ImportSummary};

/// 2026-11-30 12:00 UTC; every record of a test stays within the same minute.
const T0: u64 = 1_796_040_000_000;

fn rec(i: u64, ctx: u64, event: Event) -> Record {
    Record { v: FORMAT_VERSION, t: T0 + i, ctx, event }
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

fn english_len(chars: u32) -> Event {
    Event::Flush {
        surface: None,
        reading: None,
        keys: None,
        chars,
        english: true,
        forced: false,
        trigger: Trigger::EnglishSpace,
    }
}

fn boundary() -> Event {
    Event::Boundary { cause: Cause::Focus }
}

struct Run {
    code: i32,
    stdout: String,
    text: String,
    summary: ImportSummary,
}

/// Writes `events` (ctx, event) through a `sekkai_log::Writer` under `<tmp>/state/sekkai/log`.
fn write_log(tmp: &Path, events: &[(u64, Event)]) -> PathBuf {
    let dir = tmp.join("state/sekkai/log");
    let mut w = Writer::at(dir.clone());
    for (i, (ctx, ev)) in events.iter().enumerate() {
        w.append(&rec(i as u64, *ctx, ev.clone())).expect("append");
    }
    dir
}

fn run_import(tmp: &Path, log_dir: &Path) -> Run {
    let out_dir = tmp.join("out");
    let out = Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(tmp)
        .env("XDG_STATE_HOME", tmp.join("state"))
        .env("XDG_CACHE_HOME", tmp.join("cache"))
        .env("TACITYPE_CACHE", tmp.join("tc"))
        .arg("import-log")
        .arg("--log-dir")
        .arg(log_dir)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run tacitype");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "import-log failed: {}\n{stderr}", out.status);
    let text = std::fs::read_to_string(out_dir.join("log.txt")).expect("log.txt");
    let summary: ImportSummary =
        serde_json::from_str(&std::fs::read_to_string(out_dir.join("import-summary.json")).unwrap()).unwrap();
    Run { code: out.status.code().unwrap_or(-1), stdout, text, summary }
}

fn lines(text: &str) -> Vec<&str> {
    assert!(text.ends_with('\n'), "log.txt ends with a newline");
    text.lines().collect()
}

// ------------------------------------------------------------------ E13 paragraphs

/// sekkai M008 E13（criterion SC4）: 「import-log は、入力コンテキストの区切りごとに 1 行（prep の段落）の
/// テキストを書く。文字数だけの英語の語の所では行を切る（前後の日本語をつなげない）」
#[test]
fn paragraphs_per_context_boundary_and_english_length() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (1_796_000_000_000_001, 1_796_000_000_000_002);
    let dir = write_log(
        tmp.path(),
        &[
            (a, flush("今日は")),
            (b, flush("雨が")),
            (a, flush("晴れ")),
            (b, flush("降る")),
            (a, boundary()),
            (a, flush("明日も")),
            (b, english_len(5)),
            (b, flush("そして")),
            (a, Event::Backspace),
            (b, flush("朝\n夜")),
        ],
    );
    let r = run_import(tmp.path(), &dir);
    assert_eq!(r.code, 0);
    // Order of each paragraph's first event; no line mixes the two contexts; the
    // length-only English piece splits 雨が降る from そして; the backspace removes も;
    // the newline inside a surface is a paragraph break; open paragraphs are written.
    assert_eq!(lines(&r.text), ["今日は晴れ", "雨が降る", "明日", "そして朝", "夜"]);
    assert_eq!(r.summary.paragraphs, 5);
    assert_eq!(r.summary.english_length_only, 1);
    assert_eq!(r.summary.flushes, 8);
    assert_eq!(r.summary.skipped_lines, 0);
    assert_eq!(r.summary.lines, 10);
}

// ------------------------------------------------------------------ E14 proxy metric

/// sekkai M008 E14（criterion SC4）: 「流した直後（その文節を流した後、別の事象が入る前）に素通りの BackSpace で
/// 消された文節の割合。BackSpace の回数が文節の文字数以上なら『消された』、1 以上で文字数未満なら『一部消された』」
#[test]
fn proxy_metric_counts_backspaces_right_after_a_flush() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (1_796_000_000_000_011, 1_796_000_000_000_012);
    let dir = write_log(
        tmp.path(),
        &[
            // erased: chars 3, three backspaces right after it
            (a, flush("今日は")),
            (a, Event::Backspace),
            (a, Event::Backspace),
            (a, Event::Backspace),
            // partly erased: chars 3, two backspaces
            (a, flush("明日は")),
            (a, Event::Backspace),
            (a, Event::Backspace),
            // another flush in between: 晴れ is not counted
            (a, flush("晴れ")),
            (a, flush("雨")),
            // a boundary in between: the backspace is not counted for 雨
            (a, boundary()),
            (a, Event::Backspace),
            // another context's event in between still counts as right after
            (a, flush("風が")),
            (b, flush("空")),
            (a, Event::Backspace),
            (a, Event::Backspace),
        ],
    );
    let r = run_import(tmp.path(), &dir);
    assert_eq!(r.summary.flushes, 6);
    assert_eq!(r.summary.erased, 2);
    assert_eq!(r.summary.partly_erased, 1);
    assert!((r.summary.erased_rate - 2.0 / 6.0).abs() < 1e-12);
    assert!((r.summary.partly_erased_rate - 1.0 / 6.0).abs() < 1e-12);
    assert!(r.stdout.contains("流した文節: 6"), "{}", r.stdout);
    assert!(r.stdout.contains("流した直後に消された文節: 2 （0.3333）"), "{}", r.stdout);
    assert!(r.stdout.contains("流した直後に一部消された文節: 1 （0.1667）"), "{}", r.stdout);
    assert_eq!(lines(&r.text), ["明晴れ雨", "空"]);
}

// ------------------------------------------------------------------ E15 E5 count

/// sekkai M008 E15（criterion SC4）: E5 で落ちる文の件数を理由ごとに全部出す（ユーザーの裁定「理由ごとに全部出す」）。
#[test]
fn e5_count_by_every_reason() {
    let tmp = tempfile::tempdir().unwrap();
    let c = 1_796_000_000_000_021;
    let mut events = Vec::new();
    for s in ["今日はABCです。", "雨 です。", "雨\u{3000}です。", "雨，晴れ。", "１２時 です。", "晴れです。"] {
        events.push((c, flush(s)));
        events.push((c, boundary()));
    }
    let dir = write_log(tmp.path(), &events);
    let r = run_import(tmp.path(), &dir);
    assert_eq!(r.summary.e5_sentences, 6);
    assert_eq!(r.summary.e5_dropped, 5);
    let by = &r.summary.e5_by_reason;
    assert_eq!(by.get("latin_digit"), Some(&2));
    assert_eq!(by.get("ascii_space"), Some(&2));
    assert_eq!(by.get("ideographic_space"), Some(&1));
    assert_eq!(by.get("symbol"), Some(&1));
    assert_eq!(by.len(), 4);
    for (k, n) in [("latin_digit", 2), ("ascii_space", 2), ("ideographic_space", 1), ("symbol", 1)] {
        assert!(r.stdout.contains(&format!("  {k}: {n}")), "{}", r.stdout);
    }
    assert!(r.stdout.contains("E5 で落ちる文: 5 / 6"), "{}", r.stdout);
    assert!(r.stdout.contains(BIAS_NOTE), "{}", r.stdout);
    assert_eq!(r.summary.bias_note, BIAS_NOTE);
    // The written text is the flushed text as typed (not normalized).
    assert_eq!(lines(&r.text)[2], "雨\u{3000}です。");

    // Reasons with no sentence are still reported, as 0.
    let tmp2 = tempfile::tempdir().unwrap();
    let dir2 = write_log(tmp2.path(), &[(c, flush("晴れです。"))]);
    let r2 = run_import(tmp2.path(), &dir2);
    assert_eq!(r2.summary.e5_dropped, 0);
    for k in ["latin_digit", "ascii_space", "ideographic_space", "symbol"] {
        assert_eq!(r2.summary.e5_by_reason.get(k), Some(&0), "{k}");
        assert!(r2.stdout.contains(&format!("  {k}: 0")), "{}", r2.stdout);
    }
    let raw: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(tmp2.path().join("out/import-summary.json")).unwrap(),
    )
    .unwrap();
    for k in [
        "files", "lines", "skipped_lines", "paragraphs", "flushes", "erased", "partly_erased", "erased_rate",
        "partly_erased_rate", "english_length_only", "e5_sentences", "e5_dropped", "e5_by_reason", "bias_note",
    ] {
        assert!(raw.get(k).is_some(), "import-summary.json has {k}");
    }
}

/// README の import-log の節に偏りの注意と代理指標の定義がある（E14・E15）。
#[test]
fn readme_import_log_section_has_bias_note_and_proxy_definition() {
    let readme = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md")).unwrap();
    let start = readme.find("### `tacitype import-log`").expect("README import-log section");
    let rest = &readme[start + 3..];
    let end = [rest.find("\n## "), rest.find("\n### ")].into_iter().flatten().min().unwrap_or(rest.len());
    let section = &rest[..end];
    assert!(section.contains(BIAS_NOTE), "bias note in README import-log section");
    for needle in ["代理指標", "流した直後", "消された", "一部消された", "文字数以上", "latin_digit", "ascii_space", "ideographic_space", "symbol"] {
        assert!(section.contains(needle), "README import-log section has {needle}");
    }
}

// ------------------------------------------------------------------ E4 interleaving

/// sekkai M008 E4（held-out）: 「複数の入力コンテキストの事象が 1 つのファイルに混ざっても、行は途中で混ざらない
/// （1 行を 1 回の追記で書く）。fcitx5 が書きかけで落ちて最後の行が壊れていても、tacitype の import-log は
/// その行を飛ばして件数を出す」
#[test]
fn concurrent_writers_never_tear_lines_and_a_torn_tail_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("state/sekkai/log");
    const PER: usize = 600;
    let marks = ['あ', 'い', 'う', 'え'];
    std::thread::scope(|s| {
        for (k, mark) in marks.iter().enumerate() {
            let dir = dir.clone();
            s.spawn(move || {
                let mut w = Writer::at(dir);
                let ctx = 1_796_000_000_000_100 + k as u64;
                let piece: String = std::iter::repeat_n(*mark, 2).collect();
                for i in 0..PER {
                    // Every record has the same t so all go to one daily file.
                    let ev = if i % 6 == 5 { boundary() } else { flush(&piece) };
                    w.append(&Record { v: FORMAT_VERSION, t: T0, ctx, event: ev }).expect("append");
                }
            });
        }
    });
    let files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(files.len(), 1, "one daily file");
    let content = std::fs::read_to_string(&files[0]).unwrap();
    assert_eq!(content.lines().count(), PER * marks.len());
    for line in content.lines() {
        sekkai_log::parse_line(line).expect("every line reads back");
    }

    let check = |r: &Run| {
        let ls = lines(&r.text);
        assert_eq!(ls.len(), PER / 6 * marks.len());
        for l in &ls {
            let first = l.chars().next().unwrap();
            assert!(marks.contains(&first));
            assert!(l.chars().all(|c| c == first), "one context per paragraph");
            assert_eq!(l.chars().count(), 10);
        }
        for m in marks {
            assert_eq!(ls.iter().filter(|l| l.starts_with(m)).count(), PER / 6);
        }
    };
    let r = run_import(tmp.path(), &dir);
    assert_eq!(r.summary.skipped_lines, 0);
    check(&r);

    // A crash mid-write leaves a torn last line: skipped and counted, exit 0.
    let mut f = std::fs::OpenOptions::new().append(true).open(&files[0]).unwrap();
    f.write_all(br#"{"v":1,"t":1796040000000,"ctx":17960000000001"#).unwrap();
    drop(f);
    let r = run_import(tmp.path(), &dir);
    assert_eq!(r.code, 0);
    assert_eq!(r.summary.skipped_lines, 1);
    assert_eq!(r.summary.lines as usize, PER * marks.len() + 1);
    assert!(r.stdout.contains("飛ばした行 1"), "{}", r.stdout);
    check(&r);
}
