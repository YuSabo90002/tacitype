//! `tacitype prep` — corpus preprocessing into one-sentence-per-line JSONL (SC3).
//!
//! Text files → sentences (split after 。？！ and at every line end; every newline is a
//! paragraph break, blank lines make no sentence) → E5 screening → Sudachi Mode A →
//! gold bunsetsu (surface, hiragana reading, romaji keystrokes). Excluded sentences are
//! counted by reason, never dropped silently.

pub mod analyzer;
pub mod bunsetsu;
pub mod romaji;
pub mod text;

use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use anyhow::Context;
use unicode_normalization::UnicodeNormalization;

use bunsetsu::Morph;
use romaji::RomajiTable;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GoldBunsetsu {
    pub surface: String,
    pub reading: String,
    pub keys: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sentence {
    pub file: String,
    pub index: u64,
    pub paragraph: u64,
    pub context_break: bool,
    pub text: String,
    pub bunsetsu: Vec<GoldBunsetsu>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PrepSummary {
    pub files: Vec<String>,
    pub sentences: u64,
    pub excluded_total: u64,
    pub excluded_by_reason: BTreeMap<String, u64>,
}

pub struct Prepared {
    pub sentences: Vec<Sentence>,
    pub summary: PrepSummary,
}

/// E5: a character outside the allowed set.
pub const REASON_DISALLOWED_CHAR: &str = "disallowed_char";
/// A morpheme whose reading is not hiragana (e.g. an unknown kanji word).
pub const REASON_NO_READING: &str = "no_reading";
/// A kana the romaji table cannot spell.
pub const REASON_UNMAPPED_KANA: &str = "unmapped_kana";
/// The keystrokes do not convert back to the reading with the same table.
pub const REASON_ROMAJI_MISMATCH: &str = "romaji_mismatch";
/// The morpheme surfaces do not concatenate to the sentence text.
pub const REASON_SURFACE_MISMATCH: &str = "surface_mismatch";

/// Every reason name; each appears in `excluded_by_reason`, zero or not.
pub const REASONS: &[&str] = &[
    REASON_DISALLOWED_CHAR,
    REASON_NO_READING,
    REASON_UNMAPPED_KANA,
    REASON_ROMAJI_MISMATCH,
    REASON_SURFACE_MISMATCH,
];

/// Morphological analysis of one sentence.
pub trait Analyzer {
    fn analyze(&mut self, sentence: &str) -> anyhow::Result<Vec<Morph>>;
}

pub fn run_cli(args: &crate::cli::PrepArgs) -> anyhow::Result<()> {
    let assets = crate::assets::Assets::locate()?;
    let prepared = prepare(&args.inputs, &assets, &args.romaji)?;
    write_jsonl(&args.out, &prepared.sentences)?;
    let summary_file = summary_path(&args.out);
    write_summary(&summary_file, &prepared.summary)?;
    let s = &prepared.summary;
    let bunsetsu: usize = prepared.sentences.iter().map(|x| x.bunsetsu.len()).sum();
    println!("入力ファイル: {}", s.files.len());
    println!("採用した文: {} （正解文節 {}）", s.sentences, bunsetsu);
    println!("除外した文: {}", s.excluded_total);
    for (reason, n) in &s.excluded_by_reason {
        println!("  {reason}: {n}");
    }
    println!("出力: {}", args.out.display());
    println!("要約: {}", summary_file.display());
    Ok(())
}

pub fn prepare(
    inputs: &[PathBuf],
    assets: &crate::assets::Assets,
    romaji_table: &Path,
) -> anyhow::Result<Prepared> {
    let table = RomajiTable::load(romaji_table)?;
    let files = list_input_files(inputs)?;
    let mut analyzer = analyzer::SudachiAnalyzer::open(&assets.sudachi_dict())?;
    prepare_files(&files, &mut analyzer, &table)
}

/// Input files in E7 order: argument order; directories recursively, each level in
/// ascending byte order of the file name; names starting with `.` are skipped.
pub fn list_input_files(inputs: &[PathBuf]) -> anyhow::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for input in inputs {
        let meta = std::fs::metadata(input)
            .with_context(|| format!("入力 {} を開けません", input.display()))?;
        if meta.is_dir() {
            walk_dir(input, &mut out)?;
        } else {
            out.push(input.clone());
        }
    }
    Ok(out)
}

fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) -> anyhow::Result<()> {
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("ディレクトリ {} を読めません", dir.display()))?
    {
        let entry = entry.with_context(|| format!("ディレクトリ {} を読めません", dir.display()))?;
        let name = entry.file_name();
        if name.as_bytes().starts_with(b".") {
            continue;
        }
        entries.push(name);
    }
    entries.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    for name in entries {
        let path = dir.join(&name);
        let meta = std::fs::metadata(&path)
            .with_context(|| format!("入力 {} を開けません", path.display()))?;
        if meta.is_dir() {
            walk_dir(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// Preprocesses `files` (already in input order) with any analyzer.
pub fn prepare_files(
    files: &[PathBuf],
    analyzer: &mut dyn Analyzer,
    table: &RomajiTable,
) -> anyhow::Result<Prepared> {
    let mut summary = PrepSummary::default();
    for reason in REASONS {
        summary.excluded_by_reason.insert(reason.to_string(), 0);
    }
    let mut sentences = Vec::new();
    let mut paragraph: u64 = 0;
    for file in files {
        let name = file.display().to_string();
        let bytes =
            std::fs::read(file).with_context(|| format!("入力ファイル {name} を読めません"))?;
        let content = String::from_utf8(bytes)
            .map_err(|_| anyhow::anyhow!("入力ファイル {name} は UTF-8 ではありません"))?;
        let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
        summary.files.push(name.clone());
        for raw_line in content.lines() {
            let line: String = raw_line.nfc().collect();
            if line.trim().is_empty() {
                continue;
            }
            let mut previous_excluded = false;
            for text in text::split_sentences(&line) {
                match gold_bunsetsu(text, analyzer, table)? {
                    Ok(bunsetsu) => {
                        sentences.push(Sentence {
                            file: name.clone(),
                            index: sentences.len() as u64,
                            paragraph,
                            context_break: previous_excluded,
                            text: text.to_string(),
                            bunsetsu,
                        });
                        previous_excluded = false;
                    }
                    Err(reason) => {
                        *summary.excluded_by_reason.entry(reason.to_string()).or_insert(0) += 1;
                        summary.excluded_total += 1;
                        previous_excluded = true;
                    }
                }
            }
            paragraph += 1;
        }
    }
    summary.sentences = sentences.len() as u64;
    Ok(Prepared { sentences, summary })
}

/// Gold bunsetsu of one NFC sentence, or the reason it is excluded.
pub fn gold_bunsetsu(
    sentence: &str,
    analyzer: &mut dyn Analyzer,
    table: &RomajiTable,
) -> anyhow::Result<Result<Vec<GoldBunsetsu>, &'static str>> {
    if !text::is_allowed_sentence(sentence) {
        return Ok(Err(REASON_DISALLOWED_CHAR));
    }
    let morphs = analyzer.analyze(sentence)?;
    let joined: String = morphs.iter().map(|m| m.surface.as_str()).collect();
    if joined != sentence {
        return Ok(Err(REASON_SURFACE_MISMATCH));
    }
    if !morphs.iter().all(|m| text::is_valid_reading(&m.reading)) {
        return Ok(Err(REASON_NO_READING));
    }
    let mut out = Vec::new();
    for (surface, reading) in bunsetsu::bunsetsu_strings(&morphs) {
        let Ok(keys) = table.to_keys(&reading) else {
            return Ok(Err(REASON_UNMAPPED_KANA));
        };
        if table.to_hiragana(&keys) != reading {
            return Ok(Err(REASON_ROMAJI_MISMATCH));
        }
        out.push(GoldBunsetsu { surface, reading, keys });
    }
    Ok(Ok(out))
}

pub fn write_jsonl(path: &Path, sentences: &[Sentence]) -> anyhow::Result<()> {
    let mut buf = Vec::new();
    for s in sentences {
        serde_json::to_writer(&mut buf, s)?;
        buf.push(b'\n');
    }
    write_file(path, &buf)
}

pub fn write_summary(path: &Path, summary: &PrepSummary) -> anyhow::Result<()> {
    let mut buf = serde_json::to_vec_pretty(summary)?;
    buf.push(b'\n');
    write_file(path, &buf)
}

fn write_file(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("出力先 {} を作れません", dir.display()))?;
    }
    let mut f = std::fs::File::create(path)
        .with_context(|| format!("{} に書けません", path.display()))?;
    f.write_all(bytes).with_context(|| format!("{} に書けません", path.display()))?;
    Ok(())
}

pub fn read_jsonl(path: &Path) -> anyhow::Result<Vec<Sentence>> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("コーパス {} を読めません", path.display()))?;
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            serde_json::from_str(l)
                .with_context(|| format!("{} の {} 行目を読めません", path.display(), i + 1))
        })
        .collect()
}

/// `X.jsonl` → `X.summary.json`.
pub fn summary_path(jsonl: &Path) -> PathBuf {
    jsonl.with_extension("summary.json")
}

pub fn read_summary(path: &Path) -> anyhow::Result<PrepSummary> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("要約 {} を読めません", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("要約 {} を読めません", path.display()))
}
