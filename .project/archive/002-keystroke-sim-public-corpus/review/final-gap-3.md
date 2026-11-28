# Gap Review — 3: README の公開例文の手順（取得 T003 → prep → eval T004、文書 T006）が実際のスクリプト・CLI と一致し、docs/public-corpus.md（T005）の記録と再現できる形で揃う

Reviewed HEAD: 089c32eb1183221faf4c056127d40a749b69c2d7
Gap verdict: pass
Risk: README の公開例文の手順（取得 T003 → prep → eval T004、文書 T006）が実際のスクリプト・CLI と一致し、docs/public-corpus.md（T005）の記録と再現できる形で揃う
Waves checked: 1, 2

## Checked evidence

- **Check**: `nix develop -c cargo build --locked --release && target/release/tacitype prep --help && target/release/tacitype eval --help`、tests/fixtures/tatoeba-mini.tsv を bzip2 で圧縮したものを `--input` に渡して `scripts/fetch-tatoeba.sh` の引数検査（`--out out/x`、`--lines 0`、固定 sha256 との不一致、`TACITYPE_TATOEBA_SHA256` 上書きで `--lines 2`）、`git status --porcelain`、`sha256sum ~/.cache/tacitype/corpus/tatoeba/jpn_sentences.tsv.bz2 ~/.cache/tacitype/corpus/tatoeba/tatoeba-jpn-5000.txt`（通信なし・本文は見ていない）
- **Observed**: `prep` は位置引数 `<INPUTS>...` と `--out`（既定 out/prep/corpus.jsonl）を持つ。`eval` は `--corpus`・`--out`（既定 out/eval）・`--step <keystroke|bunsetsu>`・`--sweep-limit`（既定 500、1 以上）を持ち、README と docs の再現手順にあるフラグはすべて同じ意味で存在する。スクリプトは `--out`（必須、リポジトリ内なら rc=1 で拒否）・`--lines`（既定 5000、0 は rc=1）・`--input`（同じ sha256 で照合、不一致は rc=1）を持ち、出力名 `<DIR>/tatoeba-jpn-<N>.txt` と標準出力 4 行（bz2_sha256・text_sha256・lines・text）は README の記述と一致し、README・docs の prep 入力 `tatoeba-jpn-5000.txt` とも一致する。スクリプトの固定 URL `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2` と sha256 `2aa65d2d…af373` は docs/public-corpus.md・README の値と同一。キャッシュの bz2 の sha256 は固定値と、5000 行テキストの sha256 は docs の text_sha256 `9dc1d2ae…5affb` と一致した。文書上の出力先はすべて `~/.cache/tacitype/corpus/tatoeba` 配下（リポジトリ外）で、`.gitignore` は `/target`・`/assets`・`/out` を無視し、検査後の `git status --porcelain` は空だった。
- **Reference**: scripts/fetch-tatoeba.sh:1-29,35-38,57-80,120-125; src/cli.rs:43-92; README.md:249-278; docs/public-corpus.md（出典とライセンス・再現の手順・要約の表）; .gitignore:1-3

## Finding

- **Found**: README（T006）の取得 → prep → eval の手順、docs/public-corpus.md（T005）の再現手順、scripts/fetch-tatoeba.sh（T003）、`tacitype prep/eval`（T004）のフラグ・既定値・出力名・固定 URL・sha256 は互いに一致し、記録された bz2/text の sha256 はキャッシュ上の実ファイルで再現できた。README は Wayback の取得日（2026-11-05）、スクリプトと docs は元の書き出し日（2026-10-31）を書いているが、同じ固定 URL（タイムスタンプ 20261105）を指しており矛盾しない。README の eval 例は `--sweep-limit` を省くが既定値 500 は docs の測定値と同じなので再現性は損なわれない。
- **Fix direction**: none
