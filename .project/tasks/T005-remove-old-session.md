---
id: T005
title: 呼び出し元のなくなった旧 Session とそのテスト・simeji・reports.rs・葉のモジュールを sweet-engine から削除する
wave: 2
deps: [T001, T004]
status: pending
agent: null
base: null
worktree: null
task_branch: null
member_base: null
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
