//! `tacitype prep` → `tacitype learn` with the real xsmall model (SC7, E7, SC11).
//! Needs the assets: run `scripts/fetch-assets.sh`, then
//! `cargo test --release --test learn_cli -- --include-ignored --test-threads=1`.

use std::path::{Path, PathBuf};
use std::process::Command;

use tacitype::eval::metrics::METRICS_HEADER_KEYSTROKE as METRICS_HEADER;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tacitype(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_tacitype"))
        .current_dir(manifest())
        .env("TACITYPE_ASSETS", manifest().join("assets"))
        .args(args)
        .output()
        .expect("run tacitype");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "tacitype {args:?} failed: {}\nstdout:\n{stdout}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn write(path: &Path, lines: &[&str]) {
    std::fs::write(path, lines.join("\n") + "\n").unwrap();
}

const LONG: &str = "私は昨日の夜に友達と一緒に駅の近くの小さな店で温かいご飯をゆっくり食べてから歩いて家に帰りました。";

#[test]
#[ignore = "needs assets"]
fn time_order_decides_the_split_and_only_the_second_half_is_measured() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input");
    let sub = input.join("dir");
    std::fs::create_dir_all(&sub).unwrap();
    // Arguments: a.txt, dir/, c.txt. The directory holds 2.txt (created first) and
    // 1.txt; it is read in ascending name order, 1.txt then 2.txt. 2.txt starts with
    // the long sentence, which holds more than half of all gold bunsetsu.
    let a = input.join("a.txt");
    let c = input.join("c.txt");
    write(&sub.join("2.txt"), &[LONG, "雨が降る。"]);
    write(&sub.join("1.txt"), &["風が吹く。"]);
    write(&a, &["空が青い。", "花が咲く。", "鳥が鳴く。"]);
    write(&c, &["山が高い。"]);

    let corpus = dir.path().join("corpus.jsonl");
    let out = dir.path().join("learn");
    let corpus_s = corpus.to_str().unwrap();
    let romaji = manifest().join("config/romaji.tsv");
    let config = manifest().join("config/default.toml");
    tacitype(&[
        "prep",
        a.to_str().unwrap(),
        sub.to_str().unwrap(),
        c.to_str().unwrap(),
        "--out",
        corpus_s,
        "--romaji",
        romaji.to_str().unwrap(),
    ]);
    let stdout = tacitype(&[
        "learn",
        "--corpus",
        corpus_s,
        "--config",
        config.to_str().unwrap(),
        "--model",
        "xsmall",
        "--out",
        out.to_str().unwrap(),
    ]);

    // E7: argument order, directory in ascending name order, file top to bottom.
    let sentences = tacitype::corpus::read_jsonl(&corpus).unwrap();
    let texts: Vec<&str> = sentences.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(
        texts,
        ["空が青い。", "花が咲く。", "鳥が鳴く。", "風が吹く。", LONG, "雨が降る。", "山が高い。"],
        "nothing may be excluded and the order must be E7's"
    );
    let counts: Vec<usize> = sentences.iter().map(|s| s.bunsetsu.len()).collect();
    let total: usize = counts.iter().sum();
    let before_long: usize = counts[..4].iter().sum();
    assert!(
        2 * before_long < total && 2 * (before_long + counts[4]) >= total,
        "the long sentence must straddle the half: {counts:?}"
    );

    // E8: the first half ends right after the long sentence (index 4). Reversing the
    // arguments, the directory order or the lines of 2.txt would move this index.
    let sets: serde_json::Value = serde_json::from_str(&read(&out.join("sets.json"))).unwrap();
    assert_eq!(sets["split_after_index"], 4, "{sets}");
    assert_eq!(sets["first_half_sentences"], 5);
    assert_eq!(sets["second_half_sentences"], 2);
    for key in ["risky", "instant"] {
        let v: Vec<&str> = sets[key].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        let mut sorted = v.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(v, sorted, "{key} must be ascending and unique");
    }

    // SC7, SC11: two rows, counted on the second half only.
    let csv = read(&out.join("compare.csv"));
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 3, "{csv}");
    assert_eq!(lines[0], METRICS_HEADER);
    let col = |name: &str| METRICS_HEADER.split(',').position(|h| h == name).unwrap();
    let second_gold: usize = counts[5..].iter().sum();
    for (line, label) in lines[1..].iter().zip(["learn_off", "learn_on"]) {
        let f: Vec<&str> = line.split(',').collect();
        assert_eq!(f.len(), METRICS_HEADER.split(',').count());
        assert_eq!(f[col("label")], label);
        assert_eq!(f[col("model")], "xsmall");
        assert_eq!(f[col("gold_bunsetsu")], second_gold.to_string(), "{line}");
        assert_eq!(f[col("excluded_sentences")], "0");
    }
    assert!(stdout.contains("境界: index 4 の文の直後"), "{stdout}");
}

#[test]
#[ignore = "needs assets"]
fn learn_on_the_sample_compares_the_second_half() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus.jsonl");
    let out = dir.path().join("learn");
    let corpus_s = corpus.to_str().unwrap();
    let romaji = manifest().join("config/romaji.tsv");
    let config = manifest().join("config/default.toml");
    tacitype(&["prep", "samples", "--out", corpus_s, "--romaji", romaji.to_str().unwrap()]);
    let stdout = tacitype(&[
        "learn",
        "--corpus",
        corpus_s,
        "--config",
        config.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    println!("{stdout}");

    let sentences = tacitype::corpus::read_jsonl(&corpus).unwrap();
    let summary = tacitype::corpus::read_summary(&tacitype::corpus::summary_path(&corpus)).unwrap();
    let first = tacitype::learn::split_point(&sentences);
    let second_gold: usize = sentences[first..].iter().map(|s| s.bunsetsu.len()).sum();
    assert!(first > 0 && first < sentences.len());

    let sets: serde_json::Value = serde_json::from_str(&read(&out.join("sets.json"))).unwrap();
    assert_eq!(sets["split_after_index"], sentences[first - 1].index);
    assert_eq!(sets["first_half_sentences"], first);
    assert_eq!(sets["second_half_sentences"], sentences.len() - first);

    let csv = read(&out.join("compare.csv"));
    let col = |name: &str| METRICS_HEADER.split(',').position(|h| h == name).unwrap();
    let rows: Vec<Vec<String>> =
        csv.lines().skip(1).map(|l| l.split(',').map(str::to_string).collect()).collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][col("label")], "learn_off");
    assert_eq!(rows[1][col("label")], "learn_on");
    for r in &rows {
        assert_eq!(r[col("gold_bunsetsu")], second_gold.to_string());
        assert_eq!(r[col("excluded_sentences")], summary.excluded_total.to_string());
    }
}
