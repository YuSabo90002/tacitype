---
id: T003
title: Tatoeba 日本語文の固定スナップショットを取得・検証し 1 行 1 文に変換するスクリプトを作る
wave: 1
deps: [T002]
status: done
agent: build_T003
base: 1d736142c5313dfb20da862c9e0e64f0e6339df5
worktree: null
task_branch: null
files:
  - scripts/fetch-tatoeba.sh
  - tests/fetch_tatoeba.rs
  - tests/fixtures/tatoeba-mini.tsv
---

# T003 — Tatoeba 日本語文の固定スナップショットを取得・検証し 1 行 1 文に変換するスクリプトを作る

## Context

SC4 の公開例文は Tatoeba の日本語文（CC BY 2.0 FR）。公式の書き出しは毎週土曜に同じ URL で上書きされるため、取得元は Wayback Machine の元バイト列 URL `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`（2026-10-31 版、3,418,173 バイト、元サーバーの Last-Modified `Sat, 31 Oct 2026 06:41:22 GMT`）に固定し、sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373` をスクリプトに書いて検証する（SYNTHESIS § Tatoeba の取得元と固定）。新しい `scripts/fetch-tatoeba.sh`（bash、tacitype バイナリの外）が、取得（curl）→ sha256 検証 → `bzcat` 展開 → 3 列であること・2 列目が `jpn` であることの確認 → 3 列目だけをファイル順のまま先頭 `--lines` 行（既定 5000）書き出す、までを行う。出力先はリポジトリの作業ツリーの外でなければならない（SYNTHESIS § 取得・変換スクリプトの形）。prep・eval はこのスクリプトから呼ばない（README のコマンド、T006）。

## Approach

- 通信するのはこのスクリプトの curl だけ（INTENT N4・§ Constraints）。`--input` でローカルの `.tsv.bz2` を渡した場合は通信しない。どちらも同じ sha256 で検証し、不一致なら非 0 で止まりテキストを書かない。取得は一時名に書いてから改名し、途中のファイルを残さない（`scripts/fetch-assets.sh` の書き方に倣う）。
- 期待する sha256 は環境変数 `TACITYPE_TATOEBA_SHA256` で置き換えられる（テスト専用。置き換えたときは標準エラーに警告の行を出す）。固定値そのものはスクリプトの中に書く。
- 出力先 `--out` は必須。`realpath`（`-m`）で解決し、リポジトリの作業ツリー（スクリプトの場所から求めたルート）の内側を指したら非 0 で拒否する（SC8：例文が `git status` に出ない）。
- 変換：`bzcat` の出力の各行がタブ区切りでちょうど 3 列、2 列目が `jpn` であることを確かめ、違う行があれば行番号を示して非 0（テキストを書かない）。3 列目だけを LF 区切りで書く。並べ替え・重複除去・NFC・除外はしない（除外は prep の M001 規則、E7。行の順はファイル順＝ID 順、E10）。`--lines N`（N ≥ 1）は展開後のファイル順の先頭 N 行。ファイルの行数が N より少なければ全行を書き、実際の行数を出力に出す。
- 標準出力に機械で読める 4 行を出す（Interface contract）。docs/public-corpus.md（T005）はこの値を写す。
- `tests/fixtures/tatoeba-mini.tsv` は自作の短い日本語文（10 行前後、`<id>\tjpn\t<本文>`、Tatoeba の文を写さない）。テスト `tests/fetch_tatoeba.rs`（普通の `#[test]`、資産なし、devShell の `bzip2` を使う）は一時ディレクトリでこれを `bzip2` で圧縮し、`TACITYPE_TATOEBA_SHA256` にその sha256 を入れて `--input` で走らせる。ネットワークに出るテストは書かない。
- coder は一度だけ実際に Wayback から取得し（リポジトリ外の出力先）、sha256 が固定値と一致することと、既定 5000 行で書けることを確かめて Log に記録する（wave-1 spike。取得物はコミットしない）。取れなかった場合は Log に記録し NEEDS-ORCHESTRATOR で報告する（ローカルのファイルを `--input` で渡す道は残す）。
- devShell の `bzcat`・`bzip2` は T002 が `flake.nix` に足す（このタスクは flake.nix を変えない）。

## Interface contract

- 【公開例文の取得・変換スクリプト（T003 が定義）】
- コマンド: `scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input <FILE.tsv.bz2>]`（devShell の中で実行。`--lines` の既定は 5000、N ≥ 1）
- 取得元（固定）: `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`、期待する sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373`（環境変数 `TACITYPE_TATOEBA_SHA256` はテスト専用の置き換え）
- 出力: `<DIR>/jpn_sentences.tsv.bz2`（`--input` のないとき取得したもの）と `<DIR>/tatoeba-jpn-<N>.txt`（3 列目をファイル順に先頭 N 行、1 行 1 文、UTF-8、LF）。`<DIR>` がリポジトリの作業ツリーの内側なら非 0 で何も書かない
- 標準出力（この順の 4 行）: `bz2_sha256 <64 桁の16進>`、`text_sha256 <64 桁の16進>`、`lines <書いた行数>`、`text <テキストの絶対パス>`
- 失敗: sha256 不一致、3 列でない行・2 列目が `jpn` でない行（行番号を示す）、`--out` がない・リポジトリ内、`--lines` が 1 未満は非 0 で、テキストを書かない（前回のテキストは消さない）

## Intent coverage

- None

## Acceptance criteria

1. `scripts/fetch-tatoeba.sh` が Interface contract どおりに動き、固定 URL と固定 sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373` をスクリプトの中に持つ。tacitype のバイナリを呼ばない。
2. `tests/fetch_tatoeba.rs` が自作の `tests/fixtures/tatoeba-mini.tsv` で、`--input` と置き換えた sha256 のとき 3 列目だけがファイル順に書かれること、`--lines 3` で先頭 3 行だけになり `lines 3` が出ること、標準出力の 4 行の形（`text_sha256` が書いたファイルの sha256 と一致）を確かめる。
3. `tests/fetch_tatoeba.rs` が、sha256 の不一致・4 列の行・2 列目が `eng` の行・リポジトリ内の `--out`・`--lines 0` でそれぞれ非 0 になり、テキストのファイルが作られない（前回のテキストがあればバイト列のまま残る）ことを確かめる。
4. coder が実際に Wayback から取得した結果（bz2 の sha256 が固定値と一致したこと、既定 5000 行の `text_sha256`）を Log に記録する。取得物はリポジトリ外に置き、コミットしない。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -x scripts/fetch-tatoeba.sh && test -s tests/fixtures/tatoeba-mini.tsv && command -v bzcat && grep -q "2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373" scripts/fetch-tatoeba.sh && cargo test --locked --release --test fetch_tatoeba && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: no

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T003: added scripts/fetch-tatoeba.sh (args --out/--lines/--input; pinned Wayback URL + sha256 in script; TACITYPE_TATOEBA_SHA256 override warns on stderr; --out resolved with realpath -m and rejected when inside the repo root derived from the script; curl to a mktemp dir inside --out then rename; reuses a verified cached jpn_sentences.tsv.bz2; bzcat | awk checks every row for exactly 3 tab columns and column 2 = jpn, reporting the row number; writes column 3 of the first N rows to a temp file then renames to tatoeba-jpn-<N>.txt; prints bz2_sha256/text_sha256/lines/text). Added tests/fixtures/tatoeba-mini.tsv (10 self-written rows) and tests/fetch_tatoeba.rs (8 tests: file-order column 3, --lines 3, stdout 4-line shape with text_sha256 = sha256sum of the file, sha mismatch pinned and override, 4-column row incl. beyond the --lines window, eng row, in-repo --out (subdir and repo root), --lines 0, missing --out; failures keep an earlier text byte-for-byte and leave no extra files). No network in tests.
- 2026-11-28 — build_T003 wave-1 spike: one real fetch `nix develop -c scripts/fetch-tatoeba.sh --out ~/.cache/tacitype/corpus/tatoeba` (outside the repo, not committed): bz2 3,418,173 bytes, bz2_sha256 2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373 (matches the pin), 248,947 rows after bzcat, all rows passed the 3-column/jpn check; default --lines 5000 → lines 5000, text_sha256 9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb (364,573 bytes). A second run reused the cached bz2 (no fetch) and printed the same 4 values.
- 2026-11-28 — build_T003 Verify (task command) passed; tail: `test result: ok. 8 passed; 0 failed; 0 ignored` … `check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）` / `check-privacy: すべて ok`. git status shows only the task file, scripts/fetch-tatoeba.sh, tests/fetch_tatoeba.rs, tests/fixtures/.
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
     Compiling tempfile v3.27.0
     Compiling fancy-regex v0.13.0
     Compiling regex v1.13.2
     Compiling clap v4.6.10
     Compiling sweet-zenz v0.8.6 (https://github.com/frost-1256/sweet-ime?rev=aff073b69154d25b11965e54181141508e1abb9c#aff073b6)
     Compiling toml_datetime v0.6.11
     Compiling serde_spanned v0.6.9
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t003-verify)
      Finished `release` profile [optimized] target(s) in 12.58s
       Running tests/fetch_tatoeba.rs (target/release/deps/fetch_tatoeba-0ae3b48df3124b84)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
