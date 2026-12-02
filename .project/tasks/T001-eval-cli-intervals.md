---
id: T001
title: eval に閾値と hold の CLI の指定を足し、誤確定率と早期確定率の Wilson 95% 区間を run.json と metrics.csv に出す
wave: 1
deps: []
status: done
agent: build_T001
base: 099b55dbcd96ce07c4610dc7424cb3dd5d6473ff
worktree: null
task_branch: null
files:
  - src/cli.rs
  - src/sim/mod.rs
  - src/sim/config.rs
  - src/eval/mod.rs
  - src/eval/metrics.rs
  - src/learn/mod.rs
  - README.md
  - scripts/check-docs.sh
  - tests/eval_intervals.rs
  - tests/eval_cli.rs
  - tests/eval_atomic.rs
  - tests/eval_outputs.rs
  - tests/eval_metrics.rs
  - tests/eval_keystroke_metrics.rs
  - tests/learn_cli.rs
  - tests/learn_split.rs
  - tests/sim_counting.rs
  - tests/sim_keystroke_compat.rs
  - tests/sim_bunsetsu_compat.rs
  - tests/m003_samples_values.rs
  - tests/default_config.rs
---

# T001 — eval に閾値と hold の CLI の指定を足し、誤確定率と早期確定率の Wilson 95% 区間を run.json と metrics.csv に出す

## Context

M009 は作者の入力ログを import-log → prep → eval で測り、sekkai の既定（`--counting eng --punct attach`・閾値 3.0・hold 3）と待つ側の 6 点（閾値 4.0・5.0・6.0、hold 4、`stable:2`・`stable:3`）の誤確定率を区間つきで比べる（INTENT SC1・E3）。今の eval は閾値と hold を TOML でしか変えられず（`--model --step --rule --right-reading --counting --punct` だけ）、Wilson 95 % 区間は誤確定率だけを標準出力にだけ出す（`src/eval/metrics.rs` の `wilson_95`・`wilson_line`）。`run.json` には指標が入っていない（`config`・`model`・`cpu`・`sentences`・`steps`・`elapsed_s`・`main_elapsed_s`・`sweep` だけ）。SYNTHESIS「待つ側の設定を回す方法」で、eval に `--threshold-nats <f64>` と `--hold <u8>` を足し、測定の手順（T002）が各点の `run.json` から表を作ることに決まった。INTENT E2（held-out）は、誤確定率と早期確定率の 95 % の Wilson 区間を `run.json` と `metrics.csv` に出してテストで固定することを求める。

## Approach

- CLI: `src/cli.rs` の `EvalArgs` に `--threshold-nats` と `--hold` を足す（`sim` には足さない）。上書きは TOML を読んだ後に当て、既存の範囲の検査（`src/sim/config.rs` の hold 1..=4 は sekkai-rule の `check_hold`、閾値は有限で 0 以上）を上書きの後の値にもかける。CLI の値が範囲外なら `sim::UsageError`（終了コード 2）で、何も書かない（`run_cli` の最初、資産の読み込みの前。sekkai M005 E2 と同じ）。`sim::Overrides` に項目を足すなら、`Overrides` を全項目で作る所（`src/sim/mod.rs` の `run_cli`、`src/eval/mod.rs` の `run_cli`）をすべて直す。
- 区間: 誤確定率の区間は `wilson_95(early_wrong, early_flushed)`、早期確定率の区間は `wilson_95(early_flushed, gold_bunsetsu)`。既存の `wilson_95` をそのまま使い、式も z も変えない。`Metrics`・`Keystroke` に項目を足すより、出力の時点で件数から計算するほうが既存のテストを壊さない（足すなら、それを全項目のリテラルで作るテストを直す。LESSONS 005）。
- `metrics.csv`: 4 列 `misdecision_rate_lo95,misdecision_rate_hi95,early_commit_rate_lo95,early_commit_rate_hi95` を、見出しの定数 `METRICS_HEADER`・`METRICS_HEADER_KEYSTROKE` の最後に足し、`metrics_csv_row` の最後に値を足す。既存の列の名前・順・値は変えない（INTENT Current state「Must not break」「列を足すのは可」）。値は丸めない（`{}`）、決まらないときは空欄（既存の NaN と同じ）。`learn` の `compare.csv` は同じ `metrics_csv` で書くので同じ列が付く。掃引の CSV は変えない。
- fixture: `tests/fixtures/m001-samples-metrics.csv`・`tests/fixtures/m002-samples-keystroke-metrics.csv` は変えない。`tests/sim_keystroke_compat.rs`・`tests/sim_bunsetsu_compat.rs` は、fixture の見出しの列（今の見出し）を出力の見出しから名前で引いて比べる形に直し、値の一致は今のまま厳しく見る（足した列だけを比べない）。`starts_with(METRICS_HEADER…)` の確かめは fixture の見出しが新しい見出しの先頭と一致する形に直す。
- `run.json`（eval の主設定だけ。`sim` の `run.json` は変えない）: Interface contract の `metrics` を足す。既存のキーと値は変えない。`config` は今のまま `SimConfig` を書くので、CLI の上書きが `config.decision.threshold_nats`・`config.decision.hold` に出る。書き方は今の `write_atomic` のまま（最後に一時名から改名。tests/eval_atomic.rs が固定）。
- 標準出力の表は既存の行を変えない。早期確定率の区間の行を 1 行足すのは可。
- README.md の「`tacitype eval`」の節に、`--threshold-nats`・`--hold`（TOML の上書き、範囲、範囲外は終了コード 2 で何も書かない）、`metrics.csv` の 4 列（定義と空欄の条件。`compare.csv` にも付く）、`run.json` の `metrics` を書く。`scripts/check-docs.sh` に、README の `--threshold-nats`・`--hold`・`misdecision_rate_lo95` の `need` 行を足す。
- テスト `tests/eval_intervals.rs`（新規、held-out E2）: 資産なしで、(a) 既知の件数の区間の値（docs/public-corpus.md の Tatoeba 先頭 500 文の行 `early_flushed` 243・`early_wrong` 4 → 0.64 %–4.16 %、全文 4247 件・243 件 → 5.06 %–6.46 % を丸めて一致）、(b) `metrics_csv_row` の 4 列が `wilson_95` の値と一致し、`early_flushed` 0 のとき誤確定率の 2 列が空、`gold_bunsetsu` 0 のとき早期確定率の 2 列も空、(c) tests/eval_atomic.rs と同じモックの judge で `eval::run_eval` を回したときの `run.json` の `metrics` の各キー（区間が配列、決まらないときは null）、(d) バイナリの `eval --hold 5`・`--hold 0`・`--threshold-nats -1`・`--threshold-nats nan` が終了コード 2 で出力先に何も作らないこと、を固定する。資産が要る 1 件（`#[ignore = "needs assets"]`）で、samples を prep して `eval --counting eng --punct attach --hold 4 --threshold-nats 4.0 --sweep-limit 1` を流し、`run.json` の `config.decision.hold` が 4、`threshold_nats` が 4.0、`config.counting` が `"eng"`、`metrics` の区間が `wilson_95` と一致することを見る（walking skeleton）。
- 既存のテスト（tests/eval_cli.rs・tests/eval_outputs.rs・tests/eval_keystroke_metrics.rs・tests/learn_cli.rs・tests/learn_split.rs・tests/sim_counting.rs・tests/m003_samples_values.rs ほか files のもの）は、見出しの列数・定数の比較が新しい列で落ちる所だけを直す。値の固定（samples の値、M003 の値）は変えない。

## Interface contract

- 【eval の CLI と出力（T001 が定義し、T002 が使う）】
- `tacitype eval` の新しい指定: `--threshold-nats <F64>`（`[decision].threshold_nats` を上書き。有限で 0 以上、そうでなければ終了コード 2 で何も書かない）、`--hold <N>`（`[decision].hold` を上書き。1..=4、そうでなければ終了コード 2 で何も書かない）。既存の指定（`--config --corpus --out --model --step --rule --right-reading --counting --punct --romaji --sweep-limit`）は変えない。
- eval の主設定の `run.json` に、既存のキーに加えてトップレベルのキー `metrics` を書く。形（数は丸めない。`f64` の NaN は null）:

```json
"metrics": {
  "gold_bunsetsu": 0,
  "early_flushed": 0,
  "early_wrong": 0,
  "forced_flushed": 0,
  "early_commit_rate": null,
  "misdecision_rate": null,
  "misdecision_rate_wilson95": null,
  "early_commit_rate_wilson95": null,
  "lag_keys_mean": null,
  "lag_keys_median": null,
  "lag_keys_p95": null,
  "forced_flush_share": null
}
```

  `misdecision_rate_wilson95` は `wilson_95(early_wrong, early_flushed)` の `[lo, hi]`（`early_flushed` が 0 なら null）、`early_commit_rate_wilson95` は `wilson_95(early_flushed, gold_bunsetsu)` の `[lo, hi]`（`gold_bunsetsu` が 0 なら null）。`lag_keys_median`・`lag_keys_p95` は整数か null、`lag_keys_mean`・`forced_flush_share` は数か null（打鍵の列がない実行では null）。上の例は 0 件のときの値。
- `run.json` の `config.decision.threshold_nats`（数）・`config.decision.hold`（整数）・`config.counting`（`"gold"`・`"eng"`・`"stable:K"`）・`config.punct`（`"attach"`・`"count"`）に、上書きの後の値が出る（今の形のまま）。`sentences` は採用した文の数（今のまま）。

## Intent coverage

- SC1

## Acceptance criteria

1. `tacitype eval --threshold-nats 4.0 --hold 4` が TOML の `threshold_nats`・`hold` を上書きし、`run.json` の `config.decision` にその値が出る。`--hold 5`・`--hold 0`・`--threshold-nats -1`・`--threshold-nats nan` は終了コード 2 で、出力先に何も作らない（sekkai M009 E3）。
2. E2（held-out）: 「誤確定率と早期確定率の 95% の Wilson 区間を、eval の `run.json` と `metrics.csv` に出す（今は誤確定率だけ、標準出力だけ）。テストで固定する。」— `tests/eval_intervals.rs` が、`run.json` の `metrics.misdecision_rate_wilson95`・`metrics.early_commit_rate_wilson95` と `metrics.csv` の 4 列が `wilson_95` の値（既知の件数 243・4 → 0.64 %–4.16 %、4247・243 → 5.06 %–6.46 %）と一致し、分母が 0 のとき null・空欄になることを固定する。
3. `run.json` の `metrics` が Interface contract の 12 のキーをすべて持ち、既存のキー（`config`・`model`・`cpu`・`sentences`・`steps`・`elapsed_s`・`main_elapsed_s`・`sweep`）とその値は変わらない。
4. `metrics.csv` の既存の列の名前・順・値は変わらず、fixture の 2 ファイルは変わらない。互換のテスト（`sim_keystroke_compat`・`sim_bunsetsu_compat`）と samples の値のテスト（`m003_samples_values`）が資産つきで通る。
5. README の eval の節に新しい指定・4 列・`run.json` の `metrics` が書かれ、`scripts/check-docs.sh` がそれを `need` で確かめて通る。

## Verify

```bash
export XDG_STATE_HOME="$(mktemp -d)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'test -f tests/eval_intervals.rs && scripts/fetch-assets.sh && cargo test --locked --release --test eval_intervals --test eval_cli --test eval_atomic --test eval_outputs --test eval_metrics --test eval_keystroke_metrics --test learn_cli --test learn_split --test sim_counting --test default_config --test sim_keystroke_compat --test sim_bunsetsu_compat --test m003_samples_values -- --include-ignored --test-threads=1 && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-12-02 — created by planner
- 2026-12-02 — build_T001 implemented: `EvalArgs` に `--threshold-nats <F64>`（allow_negative_numbers）・`--hold <N>`（i64 で受けて範囲検査へ）。`sim::Overrides` に `threshold_nats`・`hold` を足し、`load_with_overrides` が TOML 読み込み後に上書きし範囲外（非有限・負、check_hold 1..=4 外）を `UsageError`（終了コード 2、資産・出力の前）にする。sim の `run_cli` は None。`metrics.rs`: 両見出しの末尾に `misdecision_rate_lo95,misdecision_rate_hi95,early_commit_rate_lo95,early_commit_rate_hi95`、`metrics_csv_row` 末尾に `wilson_95` の値（丸めない、分母 0 で空欄）、`intervals`・`metrics_json`（12 キー、NaN/なしは null）・`early_wilson_line`（標準出力に 1 行追加）。eval の `run.json` に `metrics` を追加（既存キーそのまま、write_atomic のまま）。Metrics/Keystroke は不変。テスト: 新規 tests/eval_intervals.rs（a〜d と資産つき walking skeleton）、compat 2 本は fixture の見出しの列を名前で引いて全行比較（fixture 不変）、eval_keystroke_metrics の列数・接頭の比較を新しい列に合わせ、eval_metrics の `EvalArgs` リテラルに 2 項目。README の eval 節と check-docs.sh の need 5 行。src/sim/config.rs・src/learn/mod.rs は変更不要。
- 2026-12-02 — build_T001 Verify (task の Verify そのまま、TACITYPE_ASSETS 上書きなし、fetch-assets はキャッシュから): exit 0。13 テストバイナリすべて ok（--include-ignored、資産つきを含む）、check-docs ok、check-privacy（generated）すべて ok。
- 2026-12-02 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
       Running tests/eval_cli.rs (target/release/deps/eval_cli-278b9d4eaedb0c49)
       Running tests/eval_intervals.rs (target/release/deps/eval_intervals-715666ae39383f33)
       Running tests/eval_keystroke_metrics.rs (target/release/deps/eval_keystroke_metrics-096f5d5dc22c5e60)
       Running tests/eval_metrics.rs (target/release/deps/eval_metrics-a90d4799fd651762)
       Running tests/eval_outputs.rs (target/release/deps/eval_outputs-3cea98e65dc0c128)
       Running tests/learn_cli.rs (target/release/deps/learn_cli-bfa7bfc1b4040a77)
       Running tests/learn_split.rs (target/release/deps/learn_split-6d6ea466adb60951)
       Running tests/m003_samples_values.rs (target/release/deps/m003_samples_values-fb614569b6c58d7a)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-e8cfe54203ee1844)
       Running tests/sim_counting.rs (target/release/deps/sim_counting-d8d614d514ef6e25)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-c5b0142343aada1c)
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
