---
id: T002
title: 互換の柵 — 依存を sekkai 6ceb66e に切り替え、規則の中心を共有クレートに替えて fixture と M003 の samples の値を固定し、秘匿検査の検査 2・5 を直す
wave: 1
deps: []
status: done
agent: build_T002
base: 5705fa899d1b3189b98d164c45194a9aa9f2697d
worktree: null
task_branch: null
files:
  - Cargo.toml
  - Cargo.lock
  - src/lib.rs
  - src/engine/mod.rs
  - src/engine/logic.rs
  - src/assets.rs
  - src/sim/mod.rs
  - src/eval/mod.rs
  - src/learn/mod.rs
  - examples/calibrate.rs
  - tests/engine_model.rs
  - tests/m003_samples_values.rs
  - scripts/check-privacy.sh
  - scripts/privacy-allowlist.tsv
  - scripts/privacy-tsv-allowlist.tsv
  - tests/check_privacy.rs
---

# T002 — 互換の柵 — 依存を sekkai 6ceb66e に切り替え、規則の中心を共有クレートに替えて fixture と M003 の samples の値を固定し、秘匿検査の検査 2・5 を直す

## Context

tacitype の判定層（`src/engine`）は sekkai の `sekkai-rule` と二重にあり（logic は同一、engine は `load` の引数だけが違う）、`judge_and_flush` は `hold_reasons`・`flush_count` と同じ式を自前で持つ（evidence-codebase）。SYNTHESIS の planner brief の wave-1 blocker 2 は、まず公開済みの sekkai main `6ceb66e` に切り替えて互換の柵を立てること: 依存の切り替え、`tacitype::engine` の再公開、`Engine::load` の 6 箇所、`judge_and_flush` の共有の `hold_reasons`・`flush_count` への差し替えを入れ、M001・M002 の fixture のバイト一致（時間の列を除く）と M003 の samples の値を固定する。research の使い捨てのクローンでは、依存の切り替えだけなら fixture はバイト一致した（evidence-stack）。規則の中心の差し替えと M003 の samples の値は未確認で、これがこのタスクの危険。後で T003 が rev を公開した commit に付け替えるときは Cargo.toml・Cargo.lock の差し替えだけになるようにする。あわせて、依存の切り替えで秘匿検査の検査 5 から simeji の 1 行が消えるので許可リストとテストを直し、検査 2 に `*.log`・`*.tsv` を足す（INTENT SC6、ROADMAP Scope: in）。

## Approach

- 依存（SYNTHESIS「依存の出どころを sekkai に移す範囲…」「`tacitype::engine` の残し方」）: Cargo.toml の `sweet-engine`・`sweet-zenz` を sekkai の git 依存にし、`sekkai-rule` を足す（Interface contract の 3 行、URL と rev は 3 行で完全に同じ文字列）。`sudachi` ほかの依存は変えない。`scripts/fetch-assets.sh` の `sweet-dictc`（sweet-ime `aff073b`）は移さない（このタスクの files にない）。Cargo.lock の差分は sekkai の 3 パッケージの追加・source の変更と sweet-ime の行の削除だけ（research では +14/-2 行）。6ceb66e が `~/.cargo/git/db` になければ、実装中に 1 回だけネットワークありの `nix develop -c cargo fetch` を実行して Log に書く（Verify には入れない）。
- `src/engine/mod.rs`・`src/engine/logic.rs` を消し、`src/lib.rs` で `pub use sekkai_rule as engine;`。tests の `use tacitype::engine::…` は書き換えない（evidence-stack: tests 10 ファイルは無変更でコンパイルが通った）。`Engine::load` を呼ぶ 6 箇所（`src/sim/mod.rs`・`src/eval/mod.rs`・`src/learn/mod.rs`・`examples/calibrate.rs` の 2 箇所・`tests/engine_model.rs`）は `Assets::load_engine` を通す。
- `judge_and_flush`（`src/sim/mod.rs`、m003）: 自前の判定条件の 5 種の式を `sekkai_rule::hold_reasons` の呼び出しに、左からの流しのループを `sekkai_rule::flush_count` に替える。右の入力済み文節の数は今までどおり正解境界の `st.right_done(tr.end)` で数えて配列で渡す（流しは `gold_done` を変えないので、先に全部数えても結果は同じ）。`RuleConfig` は `Rules` の `decision`・`conditions`・`hold`・`right_context` から作る。tacitype の `HoldReason`（serde の snake_case と `order()`）、`Track` への `add_reason`、`clock - appear >= hold` での `extended` の副作用、句点類の強制の決定、`SentenceState`・`gold_done`・`KeyFeed`・`Track` は tacitype に残す（ROADMAP Scope: in 1 行目、SYNTHESIS Settled「tacitype の `judge_and_flush`」）。共有の `HoldReason` から tacitype の `HoldReason` への写しは同じ順（Threshold・Homophones・Reselected・Disagreement・UnknownWord）。`judge_and_apply`（m002）とその経路は変えない（N5）。`PERIODS`・`COMMAS` は tacitype の定数のままでも共有クレートの再公開でもよい（値は同じ）。
- M003 の samples の値（evidence-codebase「切り替え前の基準値は d27ddb1 の samples で再現している」）: 新しい `tests/m003_samples_values.rs`（`#[ignore = "needs assets"]`、ほかの資産が要るテストと同じ `TACITYPE_ASSETS` と `CARGO_BIN_EXE_tacitype` の書き方。`tests/sim_keystroke_compat.rs` が手本）で、`prep samples` のあと既定の設定の `eval`（打鍵単位）と `eval --step bunsetsu` を走らせ、metrics.csv の `main` 行を読む。打鍵単位は `early_flushed` 77・`early_wrong` 1・`misdecision_rate` が 1/77・`final_accuracy` が 0.927083…（6 桁で比べてよい）、文節単位は 72・1・1/72・0.927083…。このテストは T003 で句読点の扱い `count` を明示する形に直されるので、設定ファイルのパスか CLI の引数を 1 箇所で足せる書き方にしておく。
- 秘匿検査の検査 5: 依存の切り替えで `scripts/privacy-allowlist.tsv` の `sweet-engine 0.8.6 src/simeji.rs exec_cmd 3` の行が実測から消える（evidence-stack: 差分はこの 1 行だけ、実測 10 行）。その行を消し、`tests/check_privacy.rs` の simeji の行を前提にした 2 件（`allowlist_without_simeji_fails_the_deps_check` と `changed_count_fails_the_deps_check`）を、残る行（例: sudachi の dlopen）を使う形に書き直す。検査 3（`Session`・`simeji` の語）はそのまま通る。
- 秘匿検査の検査 2: 追跡されている `*.log` と `*.tsv` を禁止に足し、名指しの許可を新しい `scripts/privacy-tsv-allowlist.tsv`（sekkai の同名のファイルと同じ考え方）に置く。今追跡されている `*.tsv` は `config/romaji.tsv`・`scripts/privacy-allowlist.tsv`・`tests/fixtures/tatoeba-mini.tsv` の 3 つと新しい許可リスト自身。`*.log` は 0 件で、許可しない。判断（INTENT N8）: 許可リストを広く取りすぎない。許可リストの各行は、具体的なファイルのパス・理由（何のファイルで、なぜ公開例文や入力の記録ではないか）を持ち、ワイルドカード・ディレクトリ単位の行を書かない。検査 5 の許可リストの行も、具体的なファイル・版・箇所数・理由を持つ今の書式を保つ（M004 N11 と同じ）。
- `tests/check_privacy.rs` に検査 2 の自己テストを足す: 写した木で、名指しにない `*.tsv` を追跡に足すと NG、`*.log` を足すと NG、変えない木は ok。手本は今の検査 3・5 の自己テスト（`copy_dir` と環境変数 `CHECK_PRIVACY_*`）。
- 文書（README・docs/sweet-ime-gaps.md の「フォークしていない」、`src/engine` を名指しする行）は T006 が直す。このタスクでは文書を変えない（check-docs は文言だけを見るので、このタスクの後も通る）。
- 資産が要るテストは `scripts/fetch-assets.sh`（キャッシュ済み）の後に `--include-ignored --test-threads=1` で走らせる。所要時間（fixture の 2 本で約 5 分、samples の 2 本で約 3 分）は所見。

## Interface contract

- 【tacitype の sekkai への rev 固定（T002 が 6ceb66e で書き、T003 が公開した rev に替える）】
- Cargo.toml の `[dependencies]` に次の 3 行を、この順・この 1 行ずつの書式で置く。URL は 3 行とも完全に同じ文字列 `https://github.com/YuSabo90002/sekkai`（`.git` を付けない）、rev は 3 行とも同じ 40 桁の小文字の 16 進。T002 では rev は `6ceb66e16c875178c8189be62b54217a8368b363`、T003 では wave 1 の後に公開した sekkai の bound branch `gsd-path/tacitype-M005` の commit:

```toml
sekkai-rule = { git = "https://github.com/YuSabo90002/sekkai", rev = "6ceb66e16c875178c8189be62b54217a8368b363" }
sweet-engine = { git = "https://github.com/YuSabo90002/sekkai", rev = "6ceb66e16c875178c8189be62b54217a8368b363" }
sweet-zenz = { git = "https://github.com/YuSabo90002/sekkai", rev = "6ceb66e16c875178c8189be62b54217a8368b363" }
```

- Cargo.lock の `sekkai-rule`・`sweet-engine`・`sweet-zenz` の `source` は 3 つとも `git+https://github.com/YuSabo90002/sekkai?rev=REV#REV`（REV は上の rev）。sweet-ime（`frost-1256/sweet-ime`）の出どころは Cargo.lock に残らない。`cargo tree -d` に `sweet-`・`sekkai-` で始まる重複は出ない
- `src/lib.rs` は `pub use sekkai_rule as engine;` を持ち、`tacitype::engine::{Engine, EngineOptions, EngineStats, FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate}` と `tacitype::engine::logic` はこの再公開で見える（tacitype の中に判定層の写しを持たない）
- `Engine::load` は sekkai-rule の形（辞書のパス・モデルのパス・`EngineOptions`）。tacitype の呼び出しはすべて `src/assets.rs` の `impl Assets { pub fn load_engine(&self, model: Model, opts: EngineOptions) -> anyhow::Result<Engine> }`（`system_dict()` と `zenz_dir(model)` を渡す）を通す

## Intent coverage

- SC1
- SC6

## Acceptance criteria

1. SC1: Cargo.toml に Interface contract の 3 行が rev `6ceb66e16c875178c8189be62b54217a8368b363` で、URL と rev が 3 行とも完全に同じ文字列で置かれ、Cargo.lock に `frost-1256/sweet-ime` の出どころがなく、`cargo tree -d` に `sweet-`・`sekkai-` で始まる重複が出ない
2. SC1: `src/engine` のディレクトリが消え、`src/lib.rs` が `pub use sekkai_rule as engine;` を持ち、tests の `use tacitype::engine::…` は変わらず、`Engine::load` の呼び出しはすべて `Assets::load_engine` を通る
3. SC1: `judge_and_flush` が `sekkai_rule::hold_reasons` と `sekkai_rule::flush_count` を呼び、自前の判定条件の式（閾値・同音語・選び直し・食い違い・未知語の 5 つの `if`）と左からの流しのループを持たない。tacitype の `HoldReason` の serde の名前と `order()`、`extended` と `add_reason` の扱い、`judge_and_apply`（m002）は変わらない
4. SC1（M005 E1、N5）: `tests/sim_keystroke_compat.rs` と `tests/sim_bunsetsu_compat.rs` が `--include-ignored` で通る（`--rule m002` の打鍵単位・文節単位の metrics.csv が時間の列を除いて fixture とバイト一致する）
5. SC1: `tests/m003_samples_values.rs`（資産が要る）が、samples の既定の設定で、打鍵単位の `main` 行が早期確定 77・誤確定 1・誤確定率 1/77・文末の正解率 0.927083…、文節単位の `main` 行が 72・1・1/72・0.927083… であることを固定して通る。`tests/sim_flush_samples.rs` も `--include-ignored` で変えずに通る
6. SC6: `scripts/privacy-allowlist.tsv` から simeji の行が消え、検査 5 の実測と許可リストが一致し（10 行）、`tests/check_privacy.rs` の書き直した 2 件を含む全件が `--include-ignored` で通る
7. SC6（N8）: 検査 2 が追跡されている `*.log` と、`scripts/privacy-tsv-allowlist.tsv` に名指しのない `*.tsv` を NG にし、許可リストの各行は具体的なパスと空でない理由を持ち、ワイルドカード・ディレクトリの行がない。`tests/check_privacy.rs` の新しい自己テストが、名指しにない `*.tsv` と `*.log` の追加で NG、変えない木で ok を固定して通る
8. 資産なしの `cargo test --locked --release` が全部通り、`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` が ok で終わる

## Verify

```bash
test "$(grep -cF 'git = "https://github.com/YuSabo90002/sekkai", rev = "6ceb66e16c875178c8189be62b54217a8368b363" }' Cargo.toml)" = 3 && ! grep -q 'frost-1256/sweet-ime' Cargo.lock && test ! -e src/engine && test -s tests/m003_samples_values.rs && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo test --locked --release && cargo test --locked --release --test m003_samples_values --test sim_keystroke_compat --test sim_bunsetsu_compat --test sim_flush_samples --test engine_model --test check_privacy -- --include-ignored --test-threads=1 && ! cargo tree --locked -d -e normal | grep -qE "^(sweet-|sekkai-)" && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T002: sekkai 6ceb66e は ~/.cargo/git/db にあったので、ネットワークありの cargo fetch は実行していない。Cargo.toml を sekkai の 3 行（sekkai-rule・sweet-engine・sweet-zenz、同じ URL と rev）にし、Cargo.lock は +14/-2。src/engine を消し、src/lib.rs に `pub use sekkai_rule as engine;`。`Assets::load_engine` を足し、Engine::load の 6 箇所をそれに替えた（tests の use は無変更）。`judge_and_flush` は `hold_reasons`（RuleConfig は Decision・Conditions・hold・right_context から作る）と `flush_count`（右の入力済みの数は `st.right_done(tr.end)` で先に全部数える）を呼ぶ。HoldReason は From で同じ順に写す。`judge_and_apply` は無変更。
- 2026-11-29 — build_T002: 秘匿検査。privacy-allowlist.tsv から simeji の行を消した（実測 10 件と一致）。検査 2 に *.log（許可なし）と、新しい scripts/privacy-tsv-allowlist.tsv（config/romaji.tsv・tests/fixtures/tatoeba-mini.tsv を名指し、2 つの許可リスト自身は台本が許す、名指しで追跡されていない行も NG）を足した。検査 2 は CHECK_PRIVACY_ROOT の git の索引と許可リストを読む。tests/check_privacy.rs の simeji の 2 件を sudachi の loader.rs の行で書き直し（1 件は allowlist_without_sudachi_loader_fails_the_deps_check に改名）、検査 2 の自己テスト 3 件（写した git の木で変えなければ ok・名指しにない notes.tsv で NG・logs/run.log で NG）を足した。tests/m003_samples_values.rs を新設（設定の追加は EXTRA_ARGS の 1 箇所）。
- 2026-11-29 — build_T002: 実装中に誤って `git rm --cached src/engine` で索引を変えたが、直後に `git restore --staged src/engine` で索引を HEAD に戻した（作業ツリーの削除だけが残る）。cargo fmt --check は base でもすでに差分がある（このタスクでは触れていない）。
- 2026-11-29 — build_T002: Verify（task の全コマンド）を実行 → exit 0。--include-ignored の回: m003_samples_values 2 passed（91 秒）、sim_keystroke_compat 1・sim_bunsetsu_compat 1・sim_flush_samples 1 passed、engine_model 14・check_privacy 9 passed、cargo tree -d に sweet-/sekkai- の重複なし、CHECK_PRIVACY_SCOPE=generated で「すべて ok」。
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
       Running tests/sim_flush_samples.rs (target/release/deps/sim_flush_samples-f76703dc19519ffd)
       Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-c61f5f1ffde1d1a8)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-72297631a4e14454)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-6dc1fe8f790caa36)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/check_privacy.rs (target/release/deps/check_privacy-854a2930b8606da4)
       Running tests/engine_model.rs (target/release/deps/engine_model-ad915c70561a37fb)
       Running tests/m003_samples_values.rs (target/release/deps/m003_samples_values-ecac19dfb202a49f)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-415ac1964f29feba)
       Running tests/sim_flush_samples.rs (target/release/deps/sim_flush_samples-f76703dc19519ffd)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-72297631a4e14454)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
