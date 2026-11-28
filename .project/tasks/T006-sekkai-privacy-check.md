---
id: T006
title: sekkai の秘匿検査（5 検査）と許可リストを新しく作り、違反を仕込んだ写しで落ちることを固定する
wave: 2
deps: [T005]
status: done
agent: build_T006
base: 4128cd4fed36a77f6aa7fa2b9c170781a61535e8
member_base: b2ecf9a8f52719e15512dfc6e20f403071de94a0
worktree: null
task_branch: null
repo: sekkai
files:
  - scripts/check-privacy.sh
  - scripts/privacy-allowlist.tsv
  - scripts/privacy-tsv-allowlist.tsv
  - scripts/tests/check-privacy-test.sh
---

# T006 — sekkai の秘匿検査（5 検査）と許可リストを新しく作り、違反を仕込んだ写しで落ちることを固定する

## Context

SYNTHESIS「秘匿検査」: sekkai には tacitype の `scripts/check-privacy.sh` を語の規則ごと流用せず（tacitype の検査 3 は `src/` に `Session`・`simeji` の語があるだけで落ちる tacitype 固有の規則）、同じ 5 検査の骨組み（作業ツリー clean・追跡ファイルの拡張子・コードの語・クレート・依存ソースの許可リスト完全一致）で sekkai 用を新しく書く。SC8: 5 検査とも通り、範囲外のクレート・simeji・更新確認・`reports.rs` がなく、fcitx5 クレートと状態機械から禁止の参照も通信の語もないことを示す（E10 の探索範囲は sekkai の追跡ファイル・ワークスペースのクレート・`Cargo.lock` に載る依存のソース、確認は `scripts/check-privacy.sh`、無いことの結果は 5 検査とも ok で exit 0）。辞書もモデルも追跡されていないことも検査 2 が示す（E2）。T005 の landing 後の木（旧 `Session`・simeji・`reports.rs` が削除済み）の上で作る。tacitype の検査は M001 では変えない（tacitype の検査が通ることは project verify が確かめる）。

## Approach

- 構成は tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/scripts/check-privacy.sh` と `scripts/privacy-allowlist.tsv`（読むだけ）の骨組みに倣う: 環境変数 `CHECK_PRIVACY_ONLY`（`tree,index,code,crates,deps` の部分集合）・`CHECK_PRIVACY_SCOPE`（`all` | `generated`）・`CHECK_PRIVACY_ALLOWLIST`、各検査の結果を 1 行ずつ日本語で出し、どれかが落ちたら非 0。ファイルの冒頭のコメントに 5 検査の中身・静的な走査の限界・許可リストの更新の仕方を書く。
- 検査 1（tree）: 既定は `git status --porcelain` が空。`CHECK_PRIVACY_SCOPE=generated` では、`git status --porcelain --untracked-files=all` の項目のうち `target/`・`result`・`result-*`・`data/`・`third_party/` の下と `*.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log` に当たるものだけを数える（task Verify 用。LESSONS 001）。
- 検査 2（index）: `git ls-files` に `*.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log` がない。`*.tsv` は `scripts/privacy-tsv-allowlist.tsv` に名指しした上流の同梱データ（いまの追跡ファイルの `crates/engine/src/*.tsv`・`crates/dictc/src/*.tsv`・`crates/cli/data/terms.tsv`・`eval/*.tsv` のうち残っているもの、各行に理由）と許可リスト自身だけ。あわせて、範囲外のクレートと通信の部分がないこと: `crates/{tsf,tsf-shim,macos,android,installer,settings,ui}`・`android/`・`macos/`・crates/engine/src の simeji.rs（T005 で削除済み）・crates/engine/src の reports.rs（T005 で削除済み）・settings の更新確認の update.rs（crates/settings ごと T001 で削除済み）・crates/engine/src の session.rs（T005 で削除済み）・crates/engine/src の session ディレクトリ（T005 で削除済み）・`crates/engine/tests/session.rs`・`crates/fcitx5/cpp/ui.cpp` の下に追跡ファイルが 0 件。
- 検査 3（code）: `crates/` の Rust・C・C++ のソース（`*.rs *.c *.cc *.cpp *.h`。`english_words.txt` などのデータファイルは見ない）で、コメントだけの行（先頭の空白の後が `//`）を数えずに、`curl`・`simeji`・`std::net`・`TcpStream`・`UdpSocket`・`TcpListener`・HTTP クライアントのクレート名（`reqwest`・`ureq`・`hyper`・`isahc`）・`deleteSurroundingText`・`delete_surrounding_text`・`surroundingText` がなく、`Command::new` は許可リスト（検査 3 の許可は台本の中に、ファイルと箇所数と理由を名指しして書く。いまは 0 件のはず）の外にない。fcitx5 クレート（`crates/fcitx5/src`・`crates/fcitx5/cpp`）と状態機械（`crates/input/src`）には、さらに `ZenzReranker`・`with_reranker`・`with_history`・`with_user_dict`・`correct_with_gain`・`UndoCommit` の参照がない（`crates/zenz` の `ZenzReranker` のソースは上流との差分を小さくするため残し、参照だけを禁じる）。
- 検査 4（crates）: `cargo tree --workspace --locked --offline -e normal` に `reqwest`・`ureq`・`hyper`・`curl`・`isahc`・`eframe` がない。
- 検査 5（deps）: tacitype の検査 5 と同じ方法（`cargo metadata --format-version 1 --locked --offline --filter-platform x86_64-unknown-linux-gnu` の `resolve` から通常の辺で届く crate、lib・proc-macro は src_path のディレクトリの下の `.rs`、build script はその 1 ファイル、コメント行を除く）で、外部の crate（ワークスペースのメンバーは検査 3 が見るので除く）の `exec_cmd`（std::process の Command を import したファイルの `Command::new`）・`socket`・`exec_libc`・`dlopen` の箇所を数え、`(role, crate, version, path, pattern, count)` の集合が `scripts/privacy-allowlist.tsv` と完全に一致すること（増えても減っても落ち、差分を出す）。
- judgment の禁止 N11（INTENT Prohibitions、judgment）: Must not「検査を通すために許可リストを広く取りすぎ、実質的に何も検査しなくなる」。Detail「許可リストの各項目が具体的なファイルと箇所数を持ち、理由が書かれ、ワイルドカードで依存全体を許していないかを見る（tacitype M002 N3 と同じ）」。`privacy-allowlist.tsv`・`privacy-tsv-allowlist.tsv`・検査 3 の許可は、1 行 1 ファイル（と 1 パターンと箇所数）で、理由の列を空にせず、`*`・ディレクトリ単位・crate 全体の許可を書かない。台本はそういう行を読み込んだら落ちる。
- 違反を仕込んだ確認 `scripts/tests/check-privacy-test.sh`: リポジトリの外（`mktemp -d`）に、いまの作業ツリーの追跡ファイルと未追跡で無視されていないファイル（`git ls-files -z --cached --others --exclude-standard`。task Verify の sidecar ではこのタスクの台本が未コミットなので、`git clone` では写らない）を写して `git init`・`git add -A`・`git commit` した写しを作り、それぞれに 1 つの違反（`*.dict` のファイルを追跡に足す・名指しにない `*.tsv` を足す・`crates/input/src` に `TcpStream` の行を足す・`crates/fcitx5/src` に `ZenzReranker` の行を足す・コメントの行にだけ `simeji` を足す（落ちてはいけない）・crates/engine/src の simeji.rs（T005 で削除済み） を戻す・許可リストに 1 行足す・許可リストの箇所数を変える・許可リストに `*` の行を足す）を入れて `scripts/check-privacy.sh` を走らせ、落ちるべきものは非 0、コメントの行だけのものと手を加えない写しは 0 になることを確かめる。写しは終わったら必ず消す（`trap`）。sekkai の作業ツリーそのものは変えない。依存ソースの検査は `~/.cargo` を読むだけ。
- 実行は devShell の中（`cargo`・`git`・`bash`・`jq` か `python3`。JSON の処理に要るものが devShell になければ、T001 の `flake.nix` を変えずに `python3` で書く）。
- 検査の対象の配置（T003・T004 の配置、T001・T005 の削除）: 状態機械のソースは `crates/input/src`、fcitx5 クレートのソースは `crates/fcitx5/src` と `crates/fcitx5/cpp`。既定の厳しい形（`bash scripts/check-privacy.sh`）は project verify が、`CHECK_PRIVACY_SCOPE=generated` は task Verify が使う。
- 仕様参照は `sekkai M001 SC8`・`sekkai M001 E10`・`sekkai M001 N11` の接頭辞で書く。

## Interface contract

- None

## Intent coverage

- SC8

## Acceptance criteria

1. SC8・E10: sekkai のルートで devShell の中の `CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が tree・index・code・crates・deps の 5 検査をそれぞれ ok と出して exit 0 を返し、既定の厳しい形も clean な checkout で exit 0 を返す（project verify で確かめる）
2. SC8・E2: 検査 2 が `git ls-files` の `*.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log` と名指しにない `*.tsv`、範囲外のクレート・`android/`・`macos/`・simeji・`reports.rs`・settings の更新確認・旧 `Session` とそのテストのパスを検査し、検査 3 が `crates/` のソースの通信の語・HTTP クライアント・許可リスト外の `Command::new`・surrounding text の読み書きと、fcitx5 クレートと状態機械からの `ZenzReranker`・`with_reranker`・`with_history`・`with_user_dict`・`correct_with_gain`・`UndoCommit` の参照を、コメントだけの行を数えずに検査する
3. SC8: `bash scripts/tests/check-privacy-test.sh` が、Approach に挙げた違反を 1 つずつ仕込んだ写しで `scripts/check-privacy.sh` が非 0、コメントの行だけの写しと手を加えない写しで 0 になることを確かめて exit 0 を返し、終わった後にリポジトリの外の写しを残さない
4. N11: `scripts/privacy-allowlist.tsv`・`scripts/privacy-tsv-allowlist.tsv`・検査 3 の許可のどの行も、具体的なファイル（と crate・版・パターン・箇所数）と空でない理由を持ち、`*` やディレクトリ単位・crate 全体の許可がなく、そういう行があると `scripts/check-privacy.sh` が落ちる（`check-privacy-test.sh` の `*` の行の確認）

## Verify

```bash
git add -A && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh' && git reset -q
```

Heavy: no

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T006: scripts/check-privacy.sh を新設（5 検査 tree・index・code・crates・deps、CHECK_PRIVACY_ONLY/SCOPE/ALLOWLIST、検査 5 は jq が devShell にないため python3 -I で metadata の解析と走査、ワークスペースのメンバーから通常の辺で届く外部 crate）。scripts/privacy-allowlist.tsv は実測の 7 行（anyhow・libc・proc-macro2・quote・serde・serde_core・zmij の build.rs exec_cmd、各行に理由）、scripts/privacy-tsv-allowlist.tsv は追跡中の 10 個の *.tsv を 1 行ずつ理由つきで名指し。検査 3 の Command::new 許可（CODE_COMMAND_ALLOW）は 0 件。N11: 3 つの許可はワイルドカード・ディレクトリ・crate 全体・空の理由・正でない箇所数を読み込むと落ちる。scripts/tests/check-privacy-test.sh は 13 件（手を加えない写し・コメント行の simeji は exit 0、*.dict・名指しにない *.tsv・TcpStream・ZenzReranker・simeji.rs・許可リストの行の追加・箇所数の変更・* の行・ディレクトリの行・空の理由・tsv 許可の * の行は非 0 と該当の NG）。違反は見つからず、files の外は変えていない。
- 2026-11-28 — build_T006 Verify: `git add -A && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh' && git reset -q` → exit 0（5 検査とも ok、deps 7 件一致、check-privacy-test 13 件すべて期待どおり）。git diff --cached は空、/tmp に写しは残っていない。
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T006): pass, exit 0; output tail:
  ```
  check-privacy-test: ok   crates/fcitx5/src に ZenzReranker の行を足す（exit 1、NG code:）
  check-privacy-test: ok   crates/engine/src/simeji.rs を戻す（exit 1、NG index:）
  check-privacy-test: ok   許可リストに 1 行足す（exit 1、NG deps: 依存のソース）
  check-privacy-test: ok   許可リストの箇所数を変える（exit 1、NG deps: 依存のソース）
  check-privacy-test: ok   許可リストに * の行を足す（exit 1、NG deps: 許可リスト）
  check-privacy-test: ok   許可リストにディレクトリの行を足す（exit 1、NG deps: 許可リスト）
  check-privacy-test: ok   許可リストに理由の空の行を足す（exit 1、NG deps: 許可リスト）
  check-privacy-test: ok   tsv の許可リストに * の行を足す（exit 1、NG index: 許可リスト）
  check-privacy-test: 13 件すべて期待どおり
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T006' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレートと状態機械に ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit の参照はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
