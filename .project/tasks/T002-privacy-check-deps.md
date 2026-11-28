---
id: T002
title: check-privacy.sh に Session・simeji の不使用と依存の外部コマンド・通信箇所の許可リスト照合を足す
wave: 1
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - scripts/check-privacy.sh
  - scripts/privacy-allowlist.tsv
  - tests/check_privacy.rs
  - flake.nix
---

# T002 — check-privacy.sh に Session・simeji の不使用と依存の外部コマンド・通信箇所の許可リスト照合を足す

## Context

文書監査 #3・#4・#9（fix-code）：README と docs/sweet-ime-gaps.md は「依存の木にネットワークの手段がない」「`Session` を使わないことを check-privacy.sh が静的に確かめる」と書くが、いまの検査（scripts/check-privacy.sh の検査 3・4）は tacitype の `src/`・`examples/` のネットワーク語と、依存の木のネットワーク系クレート名しか見ない。依存の sweet-engine src/simeji.rs は外部の `curl` コマンドを起動し、呼び出し元は `Session` だけである。SC7 は、(a) `src/`・`examples/` に `Session`・`simeji` の参照があれば非 0、(b) `Cargo.lock` に載るクレートのソースの外部コマンド起動・ソケット通信の箇所を、リポジトリに置いた許可リスト（クレート・ファイル・箇所数と、tacitype から届かない理由）と照合し、リストにない箇所があれば非 0、を求め、わざと崩した場合に落ちることを自己検査で確かめる（SYNTHESIS § check-privacy の拡張の実装、§ 許可リストの形式と置き場所、§ check-privacy の自己検査の方法）。研究時点の絞った照合の当たりは 11 件（実行時に関わるのは 3 件）。

## Approach

- 実装は bash＋jq（SYNTHESIS）。`flake.nix` の devShell の `packages` に `jq` と `bzip2`（T003 の `fetch-tatoeba.sh` が使う）を足す。`flake.lock` は変えない（nixpkgs の同じ rev のパッケージ）。`nix develop -i -c bash -c 'command -v jq && command -v bzcat'` が通ることを確かめる。
- 新しい検査 5（依存の外部コマンド・通信・動的ロード）：`cargo metadata --format-version 1 --locked --offline --filter-platform x86_64-unknown-linux-gnu` の `resolve` を root から normal 辺（`dep_kinds[].kind == null`）だけでたどったクレートの、lib・proc-macro・build スクリプトの target の `src_path` があるディレクトリ以下の `.rs` を走査する。行頭（空白の後）が `//` の行（`///`・`//!` を含む）は数えない。パターンは `exec_cmd`＝`Command::new`（`std::process` を取り込むファイルだけ）、`socket`＝`TcpStream|UdpSocket|TcpListener|UnixStream|UnixListener|UnixDatagram|tokio::net|mio::net|libc::(socket|connect)`、`exec_libc`＝`libc::(exec[a-z]*|fork|posix_spawn[a-z]*|system|popen)`、`dlopen`＝`Library::new`。`role`（`lib`・`proc-macro`・`build`）・`crate`・`version`・`path`（`manifest_path` のディレクトリからの相対パス）・`pattern`・`count` の 6 列の集合を、許可リストの同じ 6 列と完全一致で比べ、差があれば `diff` を表示して NG（E14：箇所数が増えても減っても落ちる）。
- 検査 3（tacitype 自身）に、`src/`・`examples/` で `\bSession\b`・`\bsimeji\b` を禁止する照合を足す（コメント行は除く。LESSONS.md）。既存のネットワーク語の照合もコメント行を除く形に揃えてよいが、検査範囲を狭めない。
- 既存の検査 1・2・4 と `CHECK_PRIVACY_SCOPE=all|generated`、出力の形 `check-privacy: ok …`／`check-privacy: NG …`、最後の `check-privacy: すべて ok`／`check-privacy: 失敗` は保つ（SYNTHESIS § Settled「入口」）。
- 許可リスト `scripts/privacy-allowlist.tsv` の初期内容は、今日の当たり（sweet-engine src/simeji.rs exec_cmd 3、sudachi src/plugin/loader.rs dlopen 1、libloading src/safe.rs dlopen 1、build.rs 8 行）を実際に走らせて確かめた値にする。研究の 11 件と違えば、実測の値を使い Log に差を書く。理由の例：simeji.rs は「tacitype は `Session`・`simeji` を参照しない（検査 3 が確かめる）」、dlopen は「tacitype は設定ファイルを渡さず同梱の `com.worksap.nlp.sudachi.*` プラグインだけを使う（src/corpus/analyzer.rs）」、build.rs は「ビルド時に rustc の版などを調べるだけで実行時のバイナリに入らない」。
- 判断の禁止（INTENT N3、judgment）：「検査を通すために許可リストを広く取りすぎ、実質的に何も検査しなくなる」ことをしない。許可リストの各項目が具体的なファイルと箇所数を持ち、tacitype から届かない理由が書かれ、ワイルドカードで依存全体を許していないかをレビューが見る。1 行 1 ファイル 1 パターンで、`*`・`?`・正規表現・ディレクトリ単位の行は書かず、`reason` が空の行は NG にする。
- 自己検査 `tests/check_privacy.rs`（cargo の依存ソースが要るので `#[ignore = "needs assets"]`）：(1) 一時ディレクトリに作業ツリーの `src/`・`examples/` を（未コミットのパッチごと）コピーし、`src/lib.rs` に `use sweet_engine::Session;` を足して `CHECK_PRIVACY_ROOT=<一時> CHECK_PRIVACY_ONLY=code` で非 0 と NG の行を確かめる、(2) 許可リストから `simeji.rs` の行を除いた一時ファイルを `CHECK_PRIVACY_ALLOWLIST` に渡し `CHECK_PRIVACY_ONLY=deps` で非 0 と差分の表示（`simeji.rs` を含む行）を確かめる、(3) 箇所数を 1 増やした行の許可リストでも非 0、(4) 何も変えない場合は `CHECK_PRIVACY_ONLY=code,deps` で 0。作業ツリーには何も書かない（`git archive HEAD` は使わない：Verify はパッチを未コミットで運ぶ）。
- cargo metadata が失敗したら「devShell の中で、依存を取得済みで実行してください」と NG にする。静的照合で拾えない経路（マクロ展開・別名の取り込み）があることはスクリプトの冒頭コメントに書く（README の説明は T006）。

## Interface contract

- 【秘匿検査の入口と許可リスト（T002 が定義）】
- 入口: `scripts/check-privacy.sh`（引数なし、devShell の中で実行）。各検査が標準エラーに `check-privacy: ok <説明>` か `check-privacy: NG <説明>` を出し、最後に `check-privacy: すべて ok`（終了コード 0）か `check-privacy: 失敗`（終了コード 1）
- 検査: 1 `tree`（作業ツリー、`CHECK_PRIVACY_SCOPE=all|generated` は M001 のまま）、2 `index`（`git ls-files`）、3 `code`（`src/`・`examples/` に `std::net|TcpStream|UdpSocket|reqwest|ureq|hyper|isahc|Command::new` と `\bSession\b`・`\bsimeji\b` がない。コメント行は除く）、4 `crates`（`cargo tree --locked -e normal` にネットワーク系クレートがない）、5 `deps`（依存ソースの外部コマンド・通信・動的ロードの箇所が許可リストと完全一致）
- 環境変数: `CHECK_PRIVACY_ONLY`（`tree`・`index`・`code`・`crates`・`deps` のカンマ区切り、既定は全部）、`CHECK_PRIVACY_ROOT`（検査 3 を走らせるディレクトリ、既定はリポジトリ）、`CHECK_PRIVACY_ALLOWLIST`（許可リストのパス、既定 `scripts/privacy-allowlist.tsv`）
- 許可リスト `scripts/privacy-allowlist.tsv`: UTF-8、タブ区切り、`#` で始まる行はコメント。列は `role`（`lib`・`proc-macro`・`build`）・`crate`・`version`・`path`（`manifest_path` のディレクトリからの相対パス）・`pattern`（`exec_cmd`・`socket`・`exec_libc`・`dlopen`）・`count`・`reason`。1 行 1 ファイル 1 パターン、ワイルドカードなし、`reason` は空にしない。照合は `reason` を除く 6 列の完全一致。許可リストの更新は理由を書いたコミットで行う

## Intent coverage

- SC7

## Acceptance criteria

1. (SC7) `scripts/check-privacy.sh` が (a) `src/`・`examples/` に `Session`・`simeji` の参照（コメント行を除く）があれば非 0 で落ち、(b) `Cargo.lock` に載るクレート（normal 辺でたどった実行時の依存と build スクリプト）のソースの外部コマンド起動・ソケット通信・動的ロードの箇所を `scripts/privacy-allowlist.tsv` と照合し、リストにない箇所・箇所数の違い・リストにあって見つからない箇所があれば差分を表示して非 0 で落ちる（E14）。今のリポジトリでは全検査が ok で 0 を返す。
2. `tests/check_privacy.rs`（`#[ignore = "needs assets"]`）が、わざと `use sweet_engine::Session;` を足した一時コピーで `CHECK_PRIVACY_ONLY=code` が非 0、許可リストから `simeji.rs` の行を消した写しで `CHECK_PRIVACY_ONLY=deps` が非 0 で差分に `simeji.rs` が出ること、箇所数を変えた写しでも非 0、何も変えなければ 0 であることを確かめ、作業ツリーに何も書かない。
3. `scripts/privacy-allowlist.tsv` の各行が具体的なクレート・版・ファイル・パターン・箇所数と、tacitype から届かない理由を持ち、ワイルドカードやディレクトリ単位の行がない。`reason` が空の行や列数の違う行があると検査 5 が行番号を示して NG になる。
4. devShell（`nix develop -i`）で `jq` と `bzcat` が使え、`flake.lock` は変わらない。既存の検査 1・2・4 と `CHECK_PRIVACY_SCOPE=generated` の振る舞いと出力の形は変わらない。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/check_privacy.rs && test -s scripts/privacy-allowlist.tsv && command -v jq && command -v bzcat && git diff --quiet -- flake.lock && cargo test --locked --release --test check_privacy -- --include-ignored --test-threads=1 && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-28 — created by planner
