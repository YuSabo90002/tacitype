//! `tacitype import-log` — sekkai's input log → plain text for `prep` and proxy
//! metrics (sekkai M008 SC4, E4・E13〜E17).
//!
//! - Reads every `*.jsonl` directly under the log directory (default
//!   `sekkai_log::log_dir()`) in byte order of the file name, one record per line
//!   through `sekkai_log::parse_line`. Lines that cannot be read (cut short by a
//!   crash, not JSON, another format version) are skipped and counted (E4).
//! - Paragraphs (E13): per input context (`ctx`), the surfaces of `flush` records
//!   are joined in order. A `boundary`, a length-only English `flush` (surface
//!   null) and a newline inside a surface close the paragraph. A pass-through
//!   `backspace` removes the last character of the open paragraph (never before
//!   its start). Paragraphs are written in the order of their first event, one
//!   per line, without normalization (`prep` applies NFC).
//! - Proxy metric (E14): a `flush` followed in the same `ctx` (with no other event
//!   of that `ctx` in between) by n `backspace` records is "erased" when n ≥ its
//!   `chars`, "partly erased" when 1 ≤ n < `chars`. The denominator is every flush.
//! - E5 count (E15): each output line is NFC'd and split with prep's sentence
//!   splitter; a sentence with a character E5 rejects is counted once per reason
//!   (`latin_digit`, `ascii_space`, `ideographic_space`, `symbol`). This predicts
//!   prep's E5 exclusion only; prep's other exclusions are in its own summary.
//! - Output goes outside every git repository: the default `--out` is
//!   `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log` and an
//!   `--out` inside a repository is a usage error (exit 2, E17). With no log file
//!   or no text-producing flush, nothing is written and the exit code is 1 (E16).
//!
//! Log contents are never printed; only counts are.

use std::collections::{BTreeMap, HashMap};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, bail};
use sekkai_log::{Event, Record};
use unicode_normalization::UnicodeNormalization;

use crate::corpus::text::{is_allowed_char, split_sentences};
use crate::sim::UsageError;

/// The bias of taking the final text as the truth (E15), printed and stored.
pub const BIAS_NOTE: &str = "最終文字列を正解にすると、気づかれずに流れた誤確定が正解に混ざり、誤確定率は楽観側に偏る。英字・数字・空白・記号を含む文は E5 で落ちる";

/// The E5 reasons, always all reported (ユーザーの裁定「理由ごとに全部出す」).
pub const E5_REASONS: [&str; 4] = ["latin_digit", "ascii_space", "ideographic_space", "symbol"];

/// `import-summary.json`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ImportSummary {
    pub files: u64,
    pub lines: u64,
    pub skipped_lines: u64,
    pub paragraphs: u64,
    pub flushes: u64,
    pub erased: u64,
    pub partly_erased: u64,
    pub erased_rate: f64,
    pub partly_erased_rate: f64,
    pub english_length_only: u64,
    pub e5_sentences: u64,
    pub e5_dropped: u64,
    pub e5_by_reason: BTreeMap<String, u64>,
    pub bias_note: String,
}

/// The result of reading one log directory.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    /// One entry per paragraph (no newline inside, never blank).
    pub paragraphs: Vec<String>,
    pub summary: ImportSummary,
}

/// The default output directory: `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log`
/// (empty values count as unset, as in scripts/fetch-assets.sh).
pub fn default_out() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let cache = if let Some(c) = var("TACITYPE_CACHE") {
        PathBuf::from(c)
    } else if let Some(x) = var("XDG_CACHE_HOME") {
        PathBuf::from(x).join("tacitype")
    } else {
        PathBuf::from(var("HOME")?).join(".cache").join("tacitype")
    };
    Some(cache.join("log"))
}

/// The `*.jsonl` files directly under `dir`, in byte order of the file name.
fn log_files(dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let meta = std::fs::metadata(dir)
        .with_context(|| format!("ログ置き場 {} がありません", dir.display()))?;
    if !meta.is_dir() {
        bail!("ログ置き場 {} はディレクトリではありません", dir.display());
    }
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("ログ置き場 {} を読めません", dir.display()))? {
        let entry = entry.with_context(|| format!("ログ置き場 {} を読めません", dir.display()))?;
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "jsonl") && path.is_file() {
            files.push(path);
        }
    }
    files.sort_by(|a, b| {
        a.file_name().map(|n| n.as_bytes()).cmp(&b.file_name().map(|n| n.as_bytes()))
    });
    Ok(files)
}

/// Builds paragraphs and counts from records in reading order.
#[derive(Default)]
struct Builder {
    paragraphs: Vec<String>,
    /// ctx → index of its open paragraph in `paragraphs`.
    open: HashMap<u64, usize>,
    /// ctx → (chars of the last flush, backspaces right after it).
    pending: HashMap<u64, (u32, u64)>,
    flushes: u64,
    text_flushes: u64,
    erased: u64,
    partly_erased: u64,
    english_length_only: u64,
}

impl Builder {
    fn settle(&mut self, ctx: u64) {
        if let Some((chars, n)) = self.pending.remove(&ctx) {
            if n >= 1 && n >= u64::from(chars) {
                self.erased += 1;
            } else if n >= 1 {
                self.partly_erased += 1;
            }
        }
    }

    fn push_char(&mut self, ctx: u64, c: char) {
        let idx = match self.open.get(&ctx) {
            Some(&i) => i,
            None => {
                self.paragraphs.push(String::new());
                let i = self.paragraphs.len() - 1;
                self.open.insert(ctx, i);
                i
            }
        };
        self.paragraphs[idx].push(c);
    }

    fn record(&mut self, rec: &Record) {
        let ctx = rec.ctx;
        if matches!(rec.event, Event::Backspace) {
            if let Some(p) = self.pending.get_mut(&ctx) {
                p.1 += 1;
            }
            if let Some(&i) = self.open.get(&ctx) {
                self.paragraphs[i].pop();
            }
            return;
        }
        self.settle(ctx);
        match &rec.event {
            Event::Boundary { .. } => {
                self.open.remove(&ctx);
            }
            Event::Flush { surface, chars, .. } => {
                self.flushes += 1;
                self.pending.insert(ctx, (*chars, 0));
                match surface {
                    None => {
                        self.english_length_only += 1;
                        self.open.remove(&ctx);
                    }
                    Some(s) => {
                        self.text_flushes += 1;
                        for c in s.chars() {
                            if c == '\n' || c == '\r' {
                                self.open.remove(&ctx);
                            } else {
                                self.push_char(ctx, c);
                            }
                        }
                    }
                }
            }
            Event::Reselect { .. } | Event::Edit { .. } | Event::Backspace => {}
        }
    }

    fn finish(mut self) -> Self {
        let ctxs: Vec<u64> = self.pending.keys().copied().collect();
        for ctx in ctxs {
            self.settle(ctx);
        }
        self
    }
}

fn is_latin_digit(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '\u{FF10}'..='\u{FF19}' | '\u{FF21}'..='\u{FF3A}' | '\u{FF41}'..='\u{FF5A}')
}

/// The E5 reason of a character E5 rejects.
fn e5_reason(c: char) -> &'static str {
    if is_latin_digit(c) {
        "latin_digit"
    } else if c == ' ' {
        "ascii_space"
    } else if c == '\u{3000}' {
        "ideographic_space"
    } else {
        "symbol"
    }
}

/// Counts sentences and their E5 reasons the way `prep` splits the lines.
fn e5_counts(paragraphs: &[String]) -> (u64, u64, BTreeMap<String, u64>) {
    let mut by_reason: BTreeMap<String, u64> = E5_REASONS.iter().map(|r| (r.to_string(), 0)).collect();
    let (mut sentences, mut dropped) = (0, 0);
    for p in paragraphs {
        let line: String = p.nfc().collect();
        for s in split_sentences(&line) {
            sentences += 1;
            let reasons: std::collections::BTreeSet<&str> =
                s.chars().filter(|&c| !is_allowed_char(c)).map(e5_reason).collect();
            if !reasons.is_empty() {
                dropped += 1;
                for r in reasons {
                    *by_reason.entry(r.to_string()).or_insert(0) += 1;
                }
            }
        }
    }
    (sentences, dropped, by_reason)
}

fn rate(n: u64, d: u64) -> f64 {
    if d == 0 { 0.0 } else { n as f64 / d as f64 }
}

/// Reads the log directory. Errors (exit 1) when it has no log file or no
/// text-producing flush; nothing is written here.
pub fn import(dir: &Path) -> anyhow::Result<Imported> {
    let files = log_files(dir)?;
    if files.is_empty() {
        bail!("ログ置き場 {} に *.jsonl がありません（テキストを書きません）", dir.display());
    }
    let mut b = Builder::default();
    let (mut lines, mut skipped) = (0u64, 0u64);
    for file in &files {
        let bytes = std::fs::read(file).with_context(|| format!("{} を読めません", file.display()))?;
        for raw in bytes.split(|&x| x == b'\n') {
            if raw.is_empty() || raw == b"\r" {
                continue;
            }
            lines += 1;
            match std::str::from_utf8(raw).ok().map(sekkai_log::parse_line) {
                Some(Ok(rec)) => b.record(&rec),
                _ => skipped += 1,
            }
        }
    }
    let b = b.finish();
    if b.text_flushes == 0 {
        bail!(
            "ログ置き場 {} に文字を作る flush がありません（区切り・BackSpace・文字数だけの英語だけ。テキストを書きません）",
            dir.display()
        );
    }
    let paragraphs: Vec<String> = b.paragraphs.into_iter().filter(|p| !p.trim().is_empty()).collect();
    if paragraphs.is_empty() {
        bail!("ログ置き場 {} から空でない段落ができません（テキストを書きません）", dir.display());
    }
    let (e5_sentences, e5_dropped, e5_by_reason) = e5_counts(&paragraphs);
    let summary = ImportSummary {
        files: files.len() as u64,
        lines,
        skipped_lines: skipped,
        paragraphs: paragraphs.len() as u64,
        flushes: b.flushes,
        erased: b.erased,
        partly_erased: b.partly_erased,
        erased_rate: rate(b.erased, b.flushes),
        partly_erased_rate: rate(b.partly_erased, b.flushes),
        english_length_only: b.english_length_only,
        e5_sentences,
        e5_dropped,
        e5_by_reason,
        bias_note: BIAS_NOTE.to_string(),
    };
    Ok(Imported { paragraphs, summary })
}

pub fn run_cli(args: &crate::cli::ImportLogArgs) -> anyhow::Result<()> {
    let out = match &args.out {
        Some(o) => o.clone(),
        None => default_out().ok_or_else(|| {
            anyhow::anyhow!("書き出し先が決まりません（TACITYPE_CACHE・XDG_CACHE_HOME・HOME がない）。--out を渡してください")
        })?,
    };
    if sekkai_log::inside_git_repo(&out) {
        return Err(UsageError(format!(
            "--out {} は git のリポジトリの中です。リポジトリの外のディレクトリを渡してください",
            out.display()
        ))
        .into());
    }
    let log_dir = match &args.log_dir {
        Some(d) => d.clone(),
        None => sekkai_log::log_dir().ok_or_else(|| {
            anyhow::anyhow!("ログ置き場が決まりません（XDG_STATE_HOME も HOME もない）。--log-dir を渡してください")
        })?,
    };
    let imported = import(&log_dir)?;

    std::fs::create_dir_all(&out).with_context(|| format!("{} を作れません", out.display()))?;
    let text_path = out.join("log.txt");
    let mut text = String::new();
    for p in &imported.paragraphs {
        text.push_str(p);
        text.push('\n');
    }
    crate::output::write_atomic(&text_path, text.as_bytes())?;
    let summary_path = out.join("import-summary.json");
    let mut json = serde_json::to_vec_pretty(&imported.summary)?;
    json.push(b'\n');
    crate::output::write_atomic(&summary_path, &json)?;

    let s = &imported.summary;
    println!("読んだファイル: {}", s.files);
    println!("読んだ行: {} （飛ばした行 {}）", s.lines, s.skipped_lines);
    println!("段落: {}", s.paragraphs);
    println!("流した文節: {} （うち文字数だけの英語 {}）", s.flushes, s.english_length_only);
    println!("流した直後に消された文節: {} （{:.4}）", s.erased, s.erased_rate);
    println!("流した直後に一部消された文節: {} （{:.4}）", s.partly_erased, s.partly_erased_rate);
    println!("E5 で落ちる文: {} / {}", s.e5_dropped, s.e5_sentences);
    for (reason, n) in &s.e5_by_reason {
        println!("  {reason}: {n}");
    }
    println!("E5 の件数は prep と同じ規則での予測。prep の実際の除外（no_reading など）は prep の要約（*.summary.json）を見る");
    println!("偏りの注意: {BIAS_NOTE}");
    println!("出力: {}", text_path.display());
    println!("要約: {}", summary_path.display());
    Ok(())
}
