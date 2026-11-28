---
id: T001
title: M002 打鍵単位の一致の柵を立て、判定要求に右の読みの切り位置 cut を足す
wave: 1
deps: []
status: done
agent: build_T001
base: 7641b91521fd2a8cc63b7be30da8ea4480e842fd
worktree: null
task_branch: null
files:
  - tests/fixtures/m002-samples-keystroke-metrics.csv
  - tests/sim_keystroke_compat.rs
  - src/engine/mod.rs
  - src/engine/logic.rs
  - src/sim/mod.rs
  - examples/calibrate.rs
  - tests/engine_logic.rs
  - tests/engine_model.rs
---

# T001 — M002 打鍵単位の一致の柵を立て、判定要求に右の読みの切り位置 cut を足す

## Context

SC2 は「打鍵単位の `--rule m002` の samples の `metrics.csv` が、時間の列を除いて M002（base `476a1f6`）の出力と一致する」ことを求める。SYNTHESIS § 規則の選択の置き場所と `--rule m002` のバイト一致 と § For the planner（Wave-1 blocker 1）は、規則の分岐を入れる前に base `476a1f6` の打鍵単位 samples の `metrics.csv`（時間の列を空に）を `tests/fixtures/` に固定し、資産要テストで比べる柵を立てることを求めている。このタスクの base は `476a1f6`（またはその上の `.project/` だけのコミット）なので、コードはまだ M002 のまま。あわせて、新規則の右の読みの 2 案（U1）のうち `completed` は「入りきった最後の正解文節の終わり」で読みを切って判定するので、エンジンの `Request` に切り位置の省略可能な項目を足す（SYNTHESIS § 新規則での判定に使う右の読み）。`None` なら M002 と同じ動作で、柵と M001 の文節単位 fixture の一致がそのまま保たれる。

## Approach

- fixture は**コードを変える前に**、このタスクの base で作る：`scripts/fetch-assets.sh` → `cargo build --locked --release` → `target/release/tacitype prep samples --out <一時>/corpus.jsonl` → `target/release/tacitype eval --corpus <一時>/corpus.jsonl --out <一時>/eval`（既定＝打鍵単位、`--sweep-limit` は既定の 500。テストと同じ引数）→ `metrics.csv` の `reeval_p95_ms` の値を空にして `tests/fixtures/m002-samples-keystroke-metrics.csv` に置く。数字と設定だけで、例文の本文は入らない。使ったコマンド・base の SHA・fixture の sha256 を Log に書く。
- 既存の `tests/sim_bunsetsu_compat.rs` の `metrics_without_time` と同じ考え方で時間の列を空にする。打鍵単位のヘッダーは `tacitype::eval::metrics::METRICS_HEADER_KEYSTROKE`（`reeval_p95_ms` の位置はヘッダーから求める）。打鍵単位の `metrics.csv` に時間の列が他にあれば同じく空にし、どの列を空にしたかをテストのドキュメントコメントと Log に書く。
- `tests/sim_keystroke_compat.rs`（資産要、`#[ignore = "needs assets"]`）は samples で `prep` → `eval`（打鍵単位、`config/default.toml`）を実行し、時間の列を空にした `metrics.csv` が fixture とバイト単位で一致することを確かめる。T002 がこの実行に `--rule m002` を足すので、実行の引数を 1 か所にまとめておく。
- `Request` の `cut` の意味は Interface contract のとおり。実装は `src/engine/mod.rs` の `impl Judge for Engine` と `src/engine/logic.rs` の `cut_points`（または並ぶ純関数）で行う。`None` のときの採点の回数・順・返り値は今と同じにする（M002 のバイト一致と、掃引の採点のメモの当たり方を変えない）。`Some(c)` のとき `right_context` は使わない。`c` が `reading.len()` と等しい切り位置は既存の「末尾なら全文の判定を使う」経路に乗せ、余分な `decide` を呼ばない。
- 判定対象の文節を絞る項目は足さない（SYNTHESIS § 判定対象の絞り込み — M003 では行わない）。
- `Request` のリテラルは src/sim/mod.rs:336（`cut: None` を足すだけ。規則の分岐は T002）、tests/engine_model.rs:13、examples/calibrate.rs の 3 か所。sim の動作は変えない。
- `tests/engine_logic.rs`（資産なし）に切り位置の純関数のテスト、`tests/engine_model.rs`（資産要）に実モデルでの `cut` のテスト（`Some(reading.len())` の返り値の文節・表記・margin が全文の判定と同じ、`Some(c)` で `end <= c` の文節の margin が `reading[..c]` の判定から来る、範囲外・文字境界でない `c` はエラー）を足す。

## Interface contract

- 【判定要求の切り位置（T001 が定義、T002 が使う）】
- `src/engine/mod.rs`: `pub struct Request<'a>` に `pub cut: Option<usize>` を足す（他のフィールド `left_context`・`reading`・`fixed`・`right_context`・`detect` はそのまま）
- `cut: None`：M002 までと同じ（判定対象の文節 i ごとに、エンジン文節 `min(i + right_context, n - 1)` の終わりで読みを切り詰めて判定）
- `cut: Some(c)`：`0 < c <= reading.len()` かつ `c` が `reading` の文字境界でなければ判定器のエラー（`Err`）。`right_context` は使わない。全文の判定の top が文節を決め、判定対象の文節のうち `end <= c` のものは `reading[..c]` の判定（`c == reading.len()` なら全文の判定）から表記・margin・agree・候補を取り、`end > c` のものは全文の判定から取る。切り詰めた判定の top にその文節の区間がなければ、今と同じく margin 0・agree false
- 返り値 `Response` の形は変えない（`segments` は `reading` を左から隙間なく覆う）
- 【M002 打鍵単位の一致の柵（T001 が定義、T002 が拡張）】
- `tests/fixtures/m002-samples-keystroke-metrics.csv`：base `476a1f6` の samples の打鍵単位 `eval` の `metrics.csv` で、`reeval_p95_ms` の値を空にしたもの（ヘッダーは `METRICS_HEADER_KEYSTROKE`）。T001 以降どのタスクも変えない
- `tests/sim_keystroke_compat.rs`：資産要テストが samples で `prep` → 打鍵単位の `eval` を実行し、時間の列を空にした `metrics.csv` と fixture のバイト一致を確かめる。T002 はその `eval` に `--rule m002` を渡し、`steps.jsonl` の行に `flushes` がないことの検査を足す

## Intent coverage

- None

## Acceptance criteria

1. `tests/fixtures/m002-samples-keystroke-metrics.csv` が、このタスクの base（コード変更前、M002 の `476a1f6` と同じコード）で samples の打鍵単位 `eval` を実行し `reeval_p95_ms` を空にしたものとして置かれ、作ったコマンド・base の SHA・sha256 が Log にある。ヘッダーは `METRICS_HEADER_KEYSTROKE` と同じ。
2. `tests/sim_keystroke_compat.rs`（`#[ignore = "needs assets"]`）が、変更後のコードで samples の打鍵単位 `eval` の `metrics.csv`（時間の列を空に）が fixture とバイト単位で一致することを確かめて通る。既存の `tests/sim_bunsetsu_compat.rs`（M001 の fixture）も変更なしで通る。
3. `Request` に `cut: Option<usize>` があり、`None` のときエンジンの採点の回数と返り値が変更前と同じ（AC2 の一致と、`tests/engine_model.rs` の既存テストの合格で示す）。
4. `cut: Some(c)` の意味が Interface contract どおりで、`tests/engine_logic.rs`（資産なし）が切り位置の純関数を、`tests/engine_model.rs`（実モデル、資産要）が `Some(reading.len())` は全文の判定と同じ結果、`end <= c` の文節は `reading[..c]` の判定から margin を取ること、範囲外・文字境界でない `c` がエラーになることを確かめる。
5. `examples/calibrate.rs` を含めてビルドが通り（`cargo test` が examples もビルドする）、既存のテストがすべて通る。sim の決定・流しの動作は変わらない。

## Verify

```bash
CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'test -s tests/fixtures/m002-samples-keystroke-metrics.csv && test -f tests/sim_keystroke_compat.rs && scripts/fetch-assets.sh && cargo test --locked --release && cargo test --locked --release --test engine_logic --test engine_model --test sim_keystroke_compat --test sim_bunsetsu_compat -- --include-ignored --test-threads=1 && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T001: fixture をコード変更前に作成。base `7641b91521fd2a8cc63b7be30da8ea4480e842fd`（`git diff 476a1f6 HEAD -- . ':!.project'` は空＝M002 と同じコード）で、primary worktree にて `scripts/fetch-assets.sh` → `cargo build --locked --release` → `target/release/tacitype prep samples --out <scratch>/corpus.jsonl` → `target/release/tacitype eval --corpus <scratch>/corpus.jsonl --out <scratch>/eval`（既定＝打鍵単位、`--sweep-limit` 既定 500）→ awk で `reeval_p95_ms` 列（ヘッダーから位置を求めた 19 列目）の値を空にして `tests/fixtures/m002-samples-keystroke-metrics.csv`。sha256 `66e3379f32677156312493d6c328c329d8711b71b67bd7b77b8a0c7097ba08a7`（元の metrics.csv は `372f2094…6e62`）。`METRICS_HEADER_KEYSTROKE` の時間の列は `reeval_p95_ms` だけ（`lag_keys_*` は打鍵数）なので空にしたのはその 1 列。
- 2026-11-28 — build_T001: `Request` に `pub cut: Option<usize>` を追加。`logic::check_cut`（`0 < c <= len` かつ文字境界、違えば Err）と `logic::cut_points_at`（`end <= c` の判定対象は c、それ以外は全文の終わり）を追加し、`impl Judge for Engine` で `cut` が `Some` のときだけ `cut_points_at` を使う（`None` は従来の `cut_points` のまま、採点の回数・順は不変。`c == len` は既存の「末尾は全文」経路で余分な decide なし）。リテラルは src/sim/mod.rs・examples/calibrate.rs（3 か所）・tests/engine_model.rs に `cut: None`。テスト追加: tests/engine_logic.rs `fixed_cut_splits_segments_at_c`・`fixed_cut_is_checked`、tests/engine_model.rs `cut_at_the_end_is_the_full_judgment`（Some(len) の返り値と score 回数が全文の判定と同じ）・`cut_segments_take_the_truncated_judgment`・`bad_cut_is_an_error`、tests/sim_keystroke_compat.rs（`keystroke_eval` に引数を集約、`--config config/default.toml --step keystroke`）。
- 2026-11-28 — build_T001: Verify（task の Verify コマンドそのまま）pass、EXIT=0。cargo test 全件 ok、engine_logic 14・engine_model 14・sim_keystroke_compat 1・sim_bunsetsu_compat 1 が --include-ignored で ok、check-privacy すべて ok。
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
       Running tests/prep_romaji.rs (target/release/deps/prep_romaji-3d2ab150c24f4baa)
       Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-efaef4ec4f59f0b9)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
       Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-9471db18e0e28997)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-5b53a7f5800b4727)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-63f572cad039a699)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/engine_logic.rs (target/release/deps/engine_logic-d587a92caff0bb80)
       Running tests/engine_model.rs (target/release/deps/engine_model-9edccb8782cf48ab)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-5b53a7f5800b4727)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
