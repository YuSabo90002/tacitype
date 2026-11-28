---
id: T005
title: 呼び出し元のなくなった旧 Session とそのテスト・simeji・reports.rs・葉のモジュールを sweet-engine から削除する
wave: 2
deps: [T001, T004]
status: done
agent: build_T005
base: f305370121fa1e9a07b02f7bb5270ba0cfe2d4ee
member_base: db1a5ab7af8fa0d6d6d4027b28ff899b5d97a9e8
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/engine/src
  - crates/engine/examples
  - crates/engine/tests/session.rs
---

# T005 — 呼び出し元のなくなった旧 Session とそのテスト・simeji・reports.rs・葉のモジュールを sweet-engine から削除する

## Context

SYNTHESIS「入力セッション」「取り外し」: 旧 `sweet_engine::Session`（`crates/engine/src/session.rs` と `session/`、約 2,350 行）とそのテスト `crates/engine/tests/session.rs`（1,914 行）は削除する（SC7・E9）。通信の経路（`simeji.rs`、curl を起動する）と `reports.rs`（issue の URL）は無条件に削除する（SC8）。打ち間違いの補正・学習・利用者辞書・`UndoCommit`・アプリ別モード・テーマは旧 `Session` の削除で呼び出し元がなくなるので、ほかから参照されない葉のモジュールは削除し、`Converter` が型として参照していて外せないもの（`learning`・`user_dict` など）は呼び出しのないまま残す（参照の禁止は T006 の秘匿検査）。T004 の landing で fcitx5 クレートはこれらを参照しなくなっている（前提の効果）。settings の更新確認は T001 がクレートごと外した。sweet-engine の converter・dict・romaji・english・width と sweet-zenz・sweet-dictc はほぼ無変更で残す（SYNTHESIS Settled「変換エンジン」）。

## Approach

- 削除するもの: `crates/engine/src/session.rs`・`crates/engine/src/session/`（`conversion.rs`・`live.rs`・`options.rs`・`url.rs`）・`crates/engine/tests/session.rs`・`crates/engine/src/simeji.rs`・`crates/engine/src/reports.rs`、旧 `Session` を使う examples（`keystroke_bench.rs`・`live_trace.rs`）、`Converter::refine_live` を使う `crates/engine/src/live.rs`（`LiveConversionWorker`。T004 が fcitx5 クレートに判定の作業スレッドを持った）、`session::Key` に依存する `crates/engine/src/keymap.rs`。ほかのモジュール（`typo.rs`・`app_modes.rs`・`theme.rs`・`special.rs`・`number.rs` など）は、`git grep` で残すモジュール（converter・dict・romaji・english・width・learning・user_dict・paths・text_file・word_keys）と `crates/zenz`・`crates/dictc`・`crates/cli` からの参照を調べ、参照がない葉なら削除し（その葉だけを使う examples も削除）、参照があれば残す。残したものと理由（どこから参照されるか）を Log に書く（ROADMAP Risks の accept risk）。
- `Converter::apply_options(&crate::Options)` などが `session::options::Options` を参照しているので、`Options` は削除するか、`Converter` が要る最小の形を `crates/engine/src/` の中に移すか、`apply_options` ごと削除する（fcitx5 クレートは T004 の後 `apply_options` を呼ばない）。上流との差分が小さいほうを選び Log に書く。`Converter` の公開 API のうち `sekkai_rule::Engine` が呼ぶもの（`Converter::new`・`configure`・`set_english_words`・`convert`・`segment_candidates`、`Dictionary::open`・`lookup`）と、`crates/cli`・`crates/dictc`・`crates/zenz` が呼ぶものは変えない。
- `crates/engine/src/paths.rs` は、削除したモジュール（`Options`・テーマ・アプリ別モード・報告など）への参照を外す。`config_dir`・`data_dir` の `sekkai` の置き場（Interface contract）と、T001 の `crates/engine/tests/paths_sekkai.rs` は変えない。`with_user_data`・`history_file`・`user_dict_file` は呼び出し元がないので削除してよい（残すなら呼び出し元がないこと）。
- `crates/engine/src/lib.rs` の `pub mod`・`pub use` から削除したものを外す。`pub struct Session` が sekkai の追跡ファイルのどこにも残らないこと（E9 の探索範囲は `git ls-files`、確認は該当パスと `pub struct Session` の検索、無いことの結果は 0 件）。
- `crates/engine/src` に `simeji`・`curl`・`Command::new`・`std::process`・`std::net` が残らない（コメントの行と `english_words.txt` などのデータファイルの語を除く）。
- このタスクは `crates/engine/src/paths.rs` を T001 と共有するので、T001 の Verify（`nix build` と出力の検査・最初のコミットの検査・`paths_sekkai`）も通して landing する。`Cargo.toml`・`Cargo.lock` は変えない（依存の宣言は残してよい）。
- 仕様参照は `sekkai M001 SC7`・`sekkai M001 E9` の接頭辞で書く（コメントを足す場合）。

## Interface contract

- 【利用者の置き場（T001 が定義、T004・T005 が使う）】
- `sweet_engine::paths::config_dir()` は `$XDG_CONFIG_HOME/sekkai`（`XDG_CONFIG_HOME` が未設定か相対なら `$HOME/.config/sekkai`）、`sweet_engine::paths::data_dir()` は `$XDG_DATA_HOME/sekkai`（同じく `$HOME/.local/share/sekkai`）を返す。`sweet-ime` の名前のディレクトリは読みも書きもしない

## Intent coverage

- SC7
- SC8

## Acceptance criteria

1. SC7・E9: `git ls-files` に `crates/engine/src/session.rs`・`crates/engine/src/session/` の下のファイル・`crates/engine/tests/session.rs` がなく、`crates/engine` の追跡ファイルに行頭（空白の後）の `pub struct Session` が 0 件
2. SC8: `crates/engine/src/simeji.rs`・`crates/engine/src/reports.rs` が `git ls-files` になく、`crates/engine/src` の Rust のソースに `simeji`・`curl`・`Command::new`・`std::process`・`std::net` がない（コメントの行を除く）
3. `crates/engine/src/keymap.rs`・`crates/engine/src/live.rs` と、旧 `Session` を使う examples が削除され、`nix develop -c cargo test --workspace --locked --release` がワークスペース全体（examples を含む）でビルドとテストを通す
4. 削除しなかったモジュール（少なくとも `learning`・`user_dict`）と、その理由（`Converter` などからの参照）、`Options` の扱いが Log に書かれ、`crates/engine/src/paths.rs` の `config_dir`・`data_dir` は `sekkai` の置き場を返したまま（T001 の `paths_sekkai` が通る）

## Verify

```bash
git add -A && test -z "$(git ls-files crates/engine/src/session.rs crates/engine/src/session crates/engine/tests/session.rs crates/engine/src/simeji.rs crates/engine/src/reports.rs crates/engine/src/keymap.rs crates/engine/src/live.rs)" && ! git grep -n -E '^[[:space:]]*pub(\([a-z]+\))? struct Session([^A-Za-z0-9_]|$)' -- crates/engine && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked --release && git reset -q
```

Heavy: no

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — coder: deleted `crates/engine/src/session.rs`, `crates/engine/src/session/` (conversion/live/options/url), `crates/engine/tests/session.rs`, `simeji.rs`, `reports.rs`, `live.rs` (LiveConversionWorker), `keymap.rs`, and the examples using the old `Session` (`keystroke_bench.rs`, `live_trace.rs`). Leaf modules found by `git grep` from the kept modules and `crates/{cli,dictc,zenz,rule,input,fcitx5}` and deleted: `typo.rs` (used only by examples `typo_eval.rs`/`typo_probe.rs`, also deleted), `app_modes.rs` and `theme.rs` (used only by `paths.rs` load/save functions, removed). Kept with reason: `learning` (`converter.rs` `use crate::learning::UserHistory`), `user_dict` (`converter.rs` and `converter/extras.rs` `pos_feature`; `crates/cli/src/main.rs` `UserDictionary::with_file`), `special` (`converter/lattice.rs` `is_ephemeral_candidate`), `number` (`converter/extras.rs` `parse_prefixes`/`to_kanji`/`to_arabic_big`), `text_file` (`paths::read_romaji_table`), `word_keys` (`english.rs`, `build.rs`), `romaji_probe.rs` example (romaji only). `Options`: deleted with `session/options.rs`, and `Converter::apply_options` deleted with it (no caller after T004; smaller diff than moving `Options`); `Converter::new`/`configure`/`set_english_words`/`convert`/`segment_candidates` and `Dictionary` API unchanged. `paths.rs`: removed theme, history/reports/user_dict files, `with_user_data`, options, app modes, keymap and `reset_keymap`; `config_dir`/`data_dir`/`config_file` unchanged. `std::process::id()` in temp-file names (`paths.rs` romaji save, `learning.rs`, `user_dict.rs` incl. their tests) replaced by a new `pub(crate) text_file::unique_suffix()` (time in ns + counter) so AC2's `std::process` search is empty. Remaining dead-code warnings (11, e.g. `special::bracket_candidate`, `lattice` cost-lattice/typo helpers, `english` spelling helpers) are callers lost with `Session`/`typo`; left in place (no adjacent cleanup), build passes. `Cargo.toml`/`Cargo.lock` unchanged.
- 2026-11-28 — coder Verify: task Verify exit 0 (`cargo test --workspace --locked --release` all ok, 0 failed; path checks and `pub struct Session` grep empty). AC2 grep (`simeji|curl|Command::new|std::process|std::net` over crates/engine/src Rust) 0 hits. T001 regression Verify exit 0 (nix build ok, check-nix-output ok, check-provenance ok, paths_sekkai 1 passed, flake.lock unchanged). Removed ignored `target/`. Index clean.
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T005): pass, exit 0; output tail:
  ```
       Running tests/stale.rs (target/release/deps/stale-e3daa8cc011e76a2)
       Running unittests src/lib.rs (target/release/deps/sekkai_rule-659057f7648d3771)
       Running tests/engine_model.rs (target/release/deps/engine_model-69538aef4e9f3c70)
       Running tests/logic.rs (target/release/deps/logic-9cb8f7b3b9b41c13)
       Running tests/rule_core.rs (target/release/deps/rule_core-2dde65f4de558045)
       Running unittests src/main.rs (target/release/deps/sweet_cli-c859c95792a63118)
       Running unittests src/main.rs (target/release/deps/sweet_dictc-92304daa05d05eee)
       Running unittests src/lib.rs (target/release/deps/sweet_engine-f0a3a4dbc5e7f9cc)
       Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-15b33c34666b028e)
       Running tests/romaji_table.rs (target/release/deps/romaji_table-2247b64cd21ff6aa)
       Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-22ee83e4d62df899)
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
       Running unittests src/lib.rs (target/release/deps/sweet_zenz-d1cb4b0d92585702)
       Running unittests src/bin/sweet-zenz-pack.rs (target/release/deps/sweet_zenz_pack-e56aed490224f104)
       Running tests/tokenizer.rs (target/release/deps/tokenizer-982c5b933cb0be32)
     Doc-tests sekkai_input
     Doc-tests sekkai_rule
     Doc-tests sweet_engine
     Doc-tests sweet_fcitx5
     Doc-tests sweet_zenz
  ```
- 2026-11-28 — orchestrator regression Verify of T001 (isolate gsd-path-task/tacitype-T005): pass, exit 0; output tail:
  ```
     --> crates/engine/src/english.rs:188:15
      |
  188 | pub(crate) fn has_bundled_part(text: &str) -> bool {
      |               ^^^^^^^^^^^^^^^^
  
  warning: function `display_romaji` is never used
     --> crates/engine/src/romaji.rs:382:15
      |
  382 | pub(crate) fn display_romaji(reading: &str) -> String {
      |               ^^^^^^^^^^^^^^
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 3.93s
       Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-38fcb1a0184746be)
  ```
