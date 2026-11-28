//! Atomic output files (M002 E11; SYNTHESIS § eval の出力の原子的な書き込み).
//!
//! Every output of `sim`, `eval` and `learn` is written to a temporary name in the
//! same directory (`.<name>.tmp`), flushed and `fsync`ed, then renamed over the final
//! name. A run that stops before the rename leaves the previous file untouched (or no
//! file at all); a failed write removes its temporary file.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, bail};

/// The temporary name of `path`: `.<file name>.tmp` in the same directory.
pub fn temp_path(path: &Path) -> anyhow::Result<PathBuf> {
    let Some(name) = path.file_name() else {
        bail!("出力先 {} にファイル名がありません", path.display());
    };
    let mut tmp = std::ffi::OsString::from(".");
    tmp.push(name);
    tmp.push(".tmp");
    Ok(path.with_file_name(tmp))
}

/// Writes `path` atomically; `fill` streams the contents into the buffered writer.
pub fn write_atomic_with(
    path: &Path,
    fill: impl FnOnce(&mut BufWriter<File>) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let tmp = temp_path(path)?;
    let result = (|| -> anyhow::Result<()> {
        let file = File::create(&tmp).with_context(|| format!("{} を作れません", tmp.display()))?;
        let mut w = BufWriter::new(file);
        fill(&mut w)?;
        w.flush().with_context(|| format!("{} を書けません", tmp.display()))?;
        let file = w.into_inner().map_err(|e| anyhow::anyhow!("{} を書けません: {}", tmp.display(), e.error()))?;
        file.sync_all().with_context(|| format!("{} を同期できません", tmp.display()))?;
        drop(file);
        std::fs::rename(&tmp, path)
            .with_context(|| format!("{} を {} に改名できません", tmp.display(), path.display()))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
        return result.with_context(|| format!("{} を書けません", path.display()));
    }
    // Make the rename durable; a directory that cannot be opened or synced is not an
    // error for the contents, which are already complete under the final name.
    if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()).and_then(|d| File::open(d).ok()) {
        let _ = d.sync_all();
    }
    Ok(())
}

/// Writes `bytes` to `path` atomically.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    write_atomic_with(path, |w| {
        w.write_all(bytes)?;
        Ok(())
    })
}

/// Writes one JSON value per line to `path` atomically, streaming the rows.
pub fn write_jsonl_atomic<T: serde::Serialize>(path: &Path, rows: &[T]) -> anyhow::Result<()> {
    write_atomic_with(path, |w| {
        for r in rows {
            serde_json::to_writer(&mut *w, r)?;
            w.write_all(b"\n")?;
        }
        Ok(())
    })
}
