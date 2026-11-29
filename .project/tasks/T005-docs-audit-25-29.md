---
id: T005
title: tacitype の文書の古い記述 DOCS-AUDIT #25〜#29 を推奨どおりに直す
wave: 2
deps: []
status: done
agent: build_T005
base: 696ba7781fbe5558f4ee2e1712c0a4bdf10eb3b2
worktree: null
task_branch: null
files:
  - README.md
  - docs/sweet-ime-gaps.md
  - docs/public-corpus.md
---

# T005 — tacitype の文書の古い記述 DOCS-AUDIT #25〜#29 を推奨どおりに直す

## Context

INTENT SC9: tacitype の文書が DOCS-AUDIT #25〜#29 の推奨どおりに直り、tacitype の check-docs と秘匿検査が通る。#25〜#29 の行には、取り込んだ task の id が入っている。ユーザーの裁定は 5 件とも fix-doc（「推奨どおり：5 件とも fix-doc」、INTENT Current state「Doc-vs-code rulings」）。M005 で tacitype の依存の sweet-engine は sekkai rev `dfb66bd` のものに替わり（`Cargo.toml` の sekkai の 3 クレート）、そこには `simeji.rs` も `Session` もなく、`scripts/privacy-allowlist.tsv`（10 行）から sweet-engine の行は消えた。取り込み元の sweet-ime `aff073b` にはそれらがあった（DOCS-AUDIT #25〜#28 の根拠の列）。docs/public-corpus.md の samples の表（early_flushed 77 / 72 / 試作 74 など）は句読点の扱い `count`（M003 の値）で測ったもので、M005 で既定が `attach` に変わった（#29）。

## Approach

- 直すのは coordinator の DOCS-AUDIT.md（.project の research の下） の Remediation queue の #25〜#29 の Suggested action のとおり:
  - #25（README.md の「通信について」）: 依存の sweet-engine（sekkai `dfb66bd`）には `simeji.rs` も `Session` もない、と書き直す。取り込み元の sweet-ime `aff073b` にはあった、と注記してよい。
  - #26（README.md の検査 5 の説明）: 括弧書き「（`simeji.rs` の `Command::new` 3 箇所を含む）」を消す。
  - #27（docs/sweet-ime-gaps.md の simeji の段落）: 取り込み元の sweet-ime `aff073b` の観察だと明記し、tacitype が使う sekkai の sweet-engine にはこの経路自体がないと書き足す。
  - #28（docs/sweet-ime-gaps.md の検査 5 の括弧書き）: 「（検査 5。この `simeji.rs` の `Command::new` 3 箇所も許可リストの 1 行）」の括弧書きを消す（検査 5 の説明そのものは残す）。
  - #29（docs/public-corpus.md の samples の表）: 表か節の頭に、測った条件「句読点の扱い `count`（M003 の値。既定の `attach` では 90 / 2・84 / 2）」を書く。表の値はそのまま（`--punct count` で再現する）。
- 変えるのはこの 3 ファイルだけ。product code（`src/`・`tests/`・`examples/`）・`Cargo.toml`・`Cargo.lock`・`scripts/`・`config/` は変えない。coordinator の DOCS-AUDIT.md（.project の research の下） も編集しない（#25〜#29 の Planned 列に `T005` を入れるのは計画の承認の段階の phase owner）。
- `scripts/check-docs.sh` が `need` で求めている文言（`scripts/check-privacy.sh`・`scripts/privacy-allowlist.tsv` の参照など）と、`tests/public_corpus_doc.rs`・`tests/right_reading_doc.rs`・`tests/counting_doc.rs` が読む節・表の形を壊さない。
- 秘匿: 公開例文（Tatoeba）と samples の本文を引用しない。載せるのは集計値だけ。

## Interface contract

- None

## Intent coverage

- SC9

## Acceptance criteria

1. SC9（#25・#26）: README.md に「`simeji.rs`（外部の curl コマンドで Simeji のクラウドに問い合わせる）があるが」と「（`simeji.rs` の `Command::new` 3 箇所を含む）」がなく、「通信について」が依存の sweet-engine（sekkai `dfb66bd`）には `simeji.rs` も `Session` もないことを書いている。
2. SC9（#27・#28）: docs/sweet-ime-gaps.md の simeji の段落が取り込み元の sweet-ime `aff073b` の観察だと明記し、tacitype が使う sekkai の sweet-engine にはこの経路がないと書き、「この `simeji.rs` の `Command::new` 3 箇所も許可リストの 1 行」がない。
3. SC9（#29）: docs/public-corpus.md の samples の表（`| key | preedit | completed | 試作（案 A） |`）の前の文に、句読点の扱い `count`（M003 の値）で測ったことと、既定の `attach` では 90 / 2・84 / 2 であることが書かれ、表の値は変わっていない。
4. SC9: `scripts/check-docs.sh` と `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` が ok で終わり、文書の形を読むテスト（`tests/public_corpus_doc.rs`・`tests/right_reading_doc.rs`・`tests/counting_doc.rs`）が通る。coordinator の DOCS-AUDIT.md（.project の research の下） の User rulings の #25〜#29 の 5 行の Planned 列が `T005` である（計画の承認で入る）。差分は README.md・docs/sweet-ime-gaps.md・docs/public-corpus.md だけ。

## Verify

```bash
! grep -qF '（`simeji.rs` の `Command::new` 3 箇所を含む）' README.md && ! grep -qF '`simeji.rs`（外部の curl コマンドで Simeji のクラウドに問い合わせる）があるが' README.md && grep -qF 'dfb66bd' README.md && ! grep -qF 'この `simeji.rs` の `Command::new` 3 箇所も' docs/sweet-ime-gaps.md && grep -qF 'aff073b' docs/sweet-ime-gaps.md && grep -qF '90 / 2' docs/public-corpus.md && grep -qF '84 / 2' docs/public-corpus.md && grep -qF '| early_flushed | 77 | 72 | 74 |' docs/public-corpus.md && test "$(grep -cE '^\| (25|26|27|28|29) \| fix-doc \| .* \| T005 \|$' .project/research/DOCS-AUDIT.md)" -eq 5 && test -z "$(git status --porcelain -- src tests examples scripts config Cargo.toml Cargo.lock)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'cargo test --locked --release --test public_corpus_doc --test right_reading_doc --test counting_doc && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: no

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T005: README.md「通信について」を sekkai `dfb66bd` の sweet-engine に simeji.rs も Session もない（取り込み元 sweet-ime `aff073b` にはあった）と書き直し、検査 5 の simeji 括弧書きを削除（#25・#26）。docs/sweet-ime-gaps.md の simeji 段落を sweet-ime `aff073b` の観察と明記し sekkai の sweet-engine にはこの経路がないと追記、検査 5 の括弧書きを削除（#27・#28）。docs/public-corpus.md の samples 表の前に測定条件 `count`（M003）と既定 `attach` の preedit 90 / 2・completed 84 / 2 を追記、表の値は不変（#29）。Verify: exit 0（doc テスト 3 本 ok、check-docs: ok、check-privacy: すべて ok）。
- 2026-11-29 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
     Compiling serde_spanned v0.6.9
     Compiling toml_datetime v0.6.11
     Compiling sekkai-rule v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=dfb66bd871aa767620ce422e3573b4bc5e11c463#dfb66bd8)
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t005-verify)
      Finished `release` profile [optimized] target(s) in 12.85s
       Running tests/counting_doc.rs (target/release/deps/counting_doc-5ba529e76ef929d0)
       Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-121f7740d0cad696)
       Running tests/right_reading_doc.rs (target/release/deps/right_reading_doc-a3b084b7daf21f52)
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
