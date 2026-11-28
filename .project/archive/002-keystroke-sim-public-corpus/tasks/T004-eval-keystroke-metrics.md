---
id: T004
title: eval に打鍵ベースの指標・原子的な出力・掃引の文数上限・進捗と所要時間を入れる
wave: 2
deps: [T001]
status: done
agent: build_T004
base: a96990feff6d952b014a48197de26964cb59c0b7
worktree: null
task_branch: null
files:
  - src/eval/mod.rs
  - src/eval/metrics.rs
  - src/eval/compare.rs
  - src/sim/mod.rs
  - src/learn/mod.rs
  - src/cli.rs
  - src/output.rs
  - src/lib.rs
  - tests/eval_keystroke_metrics.rs
  - tests/eval_atomic.rs
  - tests/eval_metrics.rs
  - tests/eval_cli.rs
  - tests/eval_outputs.rs
  - tests/learn_cli.rs
---

# T004 — eval に打鍵ベースの指標・原子的な出力・掃引の文数上限・進捗と所要時間を入れる

## Context

SC2：打鍵単位の `metrics.csv` に確定遅れ打鍵数（平均・中央値・p95）、強制で流れた文節の割合、平均 preedit 長（かな文字数と打鍵数）を足し、M001 の列は名前・定義・順を変えずに先に置く（SYNTHESIS § 打鍵ベースの指標の列と既存の列の数え方）。SC5：公開例文の規模で完走し、進捗が標準エラーに出て、所要時間が `run.json` に記録され、比較用の掃引（保留数・読点・右文脈・閾値）は `--sweep-limit N`（既定 500）で採用後の先頭 N 文に絞れ、使った文数が出力に載る（SYNTHESIS § 掃引の文数上限オプション）。E11：いまの eval は主設定の結果を掃引の前に `std::fs::write` で書くため、途中で止めると新旧が混ざる（src/eval/mod.rs:60-135、src/sim/mod.rs の `write_outputs`）。共通の書き込み関数（同じディレクトリの一時名 `.名前.tmp` に書いて fsync 後 rename）で sim・eval・learn の出力をすべて書き、eval は主設定の `metrics.csv` と `run.json` を掃引の後に最後の 2 ファイルとして書く（SYNTHESIS § eval の出力の原子的な書き込み）。T001 が打鍵単位の記録（`StepRecord.judged`・`preedit_keys`、`GoldRecord.complete_step`・`chars_flushed_step`）を出している。

## Approach

- 列の定義（Interface contract の通り）。確定遅れ打鍵数は正解文節ごとに `chars_flushed_step - complete_step`（打った打鍵の数）で、強制で流れた文節も含めて分布を取る。中央値・p95 は既存の `nearest_rank`。強制の割合は `forced_flushed / gold_bunsetsu`。分母が 0 の指標は空欄（`f` の既存の方針、E5）。
- 既存の `mean_preedit_chars` と `reeval_p95_ms` は、打鍵単位では `judged == Some(false)` の行を除いた「判定した打鍵」の行だけで数える（文節単位は全ステップが判定なので M001 と同じ値。判定なしの 43 % の行で p95 が 0 側に引かれて良く見えることを防ぐ。N6・M001 SC11）。早期確定・誤確定は正解文節単位のまま。新しい `mean_preedit_kana`・`mean_preedit_keys` は全打鍵ステップで数える。
- 文節単位（`step = "bunsetsu"`）の `metrics.csv`・`compare.csv` はヘッダーも列も M001 のまま書く。T001 の `tests/sim_bunsetsu_compat.rs`（M001 とのバイト一致）を通し続けなければならない（このタスクは T001 のファイルを変えるので T001 の Verify も通す）。掃引の CSV（hold.csv など）の列は変えない。
- E11：途中で止めた実行（Ctrl-C、判定器のエラー、掃引の失敗）では新しい `metrics.csv`・`run.json` は現れず、前回のものは改名の瞬間まで上書きされない。再実行は最初からやり直す（再開の仕組みは作らない）。テスト用には、資産なしで eval の流れ（主設定 → 下書きのみの区切り → 掃引 → 最後の 2 ファイル）を判定器を差し替えて走らせられる関数を `src/eval/mod.rs` に用意する（`Engine::set_memo` の呼び出しなど Engine に固有の部分は coder が抽象化の形を決める）。
- 出力（steps.jsonl・log.jsonl・gold.jsonl）は打鍵数に比例して大きくなる（5000 行で数十 MB の見込み）。全行を 1 つのバッファに溜めず、一時ファイルへ逐次書き出してから改名する。
- `--sweep-limit N`：`prep` の採用後の文（JSONL の行）の先頭 N 文を掃引と下書きのみの区切りに使い、N が採用文数以上なら全文を使う（E12）。主設定の実行は常に全文。`run.json` の `sweep.limit`・`sweep.sentences` と標準出力の「掃引: 先頭 n 文（上限 N）」に出す。samples（90 文）では既定でも全文なので M001 と同じ掃引になる。
- 判断の禁止（INTENT N8、judgment）：「部分集合で走らせた掃引の結果を、全文での結果のように見せる」ことをしない。掃引の出力と docs に使った文数が載り、主設定の数字と区別されているかをレビューが見る。標準出力の要約で、主設定の指標の表と掃引の文数の行を別の行にし、掃引の CSV を主設定の指標と同じ見出しの下に並べない。
- 進捗：主設定の実行の間、100 文ごとと最後に `eval: main i/n 文` を標準エラーに出す（設定点の進捗 `eval: tradeoff 7/17` などは M001 のまま）。所要時間は `Instant` で測り `run.json` の `elapsed_s`（eval 全体）・`main_elapsed_s`（主設定の実行）に書く。
- `wilson_95` は Wilson の 95% 区間（z = 1.959963984540054）。標準出力の要約に誤確定率（÷ 早期確定数）の区間を出す。CSV の列にはしない。
- `tests/eval_cli.rs`・`tests/learn_cli.rs` の M001 のヘッダー前提（`METRICS_HEADER`）は、打鍵単位では `METRICS_HEADER_KEYSTROKE` に直す。src で `unwrap()`/`expect(` を使わない。

## Interface contract

- 【step の設定と CLI（T001 が定義）】
- `src/sim/config.rs`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Step { #[default] Keystroke, Bunsetsu }`（`crate::sim::Step` として公開）
- `src/sim/config.rs`: `SimConfig` に `#[serde(default)] pub step: Step` を足す（TOML のトップレベルのキー `step = "keystroke" | "bunsetsu"`、省略時は keystroke）。`config/default.toml` は `step = "keystroke"` を書く
- `src/cli.rs`: `SimArgs`・`EvalArgs`・`LearnArgs` のそれぞれに `#[arg(long, value_enum)] pub step: Option<crate::sim::Step>`（設定ファイルの `step` を上書きする）と `#[arg(long, default_value = "config/romaji.tsv")] pub romaji: std::path::PathBuf` を足す
- コマンド: `tacitype sim|eval|learn [--step keystroke|bunsetsu] [--romaji config/romaji.tsv] …`（既存の引数と既定値はそのまま）

- 【打鍵単位の記録と駆動（T001 が定義）】
- `src/sim/mod.rs`: `pub fn install_romaji(path: &std::path::Path) -> anyhow::Result<()>`（表を `sweet_engine::romaji::parse_rules` で読み、`sweet_engine::romaji::set_rules` でプロセス全体に入れる。読めない・有効な行がなければエラー）
- `src/sim/mod.rs`: `pub fn run<J: Judge>(judge: &mut J, sentences: &[Sentence], cfg: &SimConfig, learned: &LearnedSets) -> anyhow::Result<SimLog>`（署名は M001 のまま。`cfg.step` で駆動を選ぶ。打鍵単位は `install_romaji` で入れた表の `Composer` を使う）
- 打鍵単位では `StepRecord.step`・`HistoryEntry.step`・`SegmentRecord.decided_step`・`SegmentRecord.flushed_step`・`GoldRecord.flushed_step` は実行全体の打鍵の通し番号（0 始まり）。文節単位では M001 どおり文節のステップ番号
- `StepRecord` に足すフィールド（すべて `#[serde(default, skip_serializing_if = "Option::is_none")]`、文節単位では `None`）: `pub key: Option<String>`（この打鍵の 1 文字）、`pub kana: Option<String>`（この打鍵の後の preedit の読み＝流れていない変換済みのかな）、`pub pending: Option<String>`（未変換のローマ字）、`pub judged: Option<bool>`（この打鍵の後に判定したか）、`pub preedit_keys: Option<usize>`（流れた部分の最後の文字が読みに入った打鍵より後に打った打鍵の数、この打鍵を含む）。打鍵単位の `preedit_chars` は `kana` の文字数、`judged == Some(false)` の行の `elapsed_us` は 0
- `GoldRecord` に足すフィールド（同じ属性、文節単位では `None`）: `pub complete_step: Option<u64>`（この正解文節の読みが読みに入りきった打鍵の通し番号。E2 の場合は次の文節の 1 打鍵目）、`pub chars_flushed_step: Option<u64>`（この正解文節の区間に重なるエンジン文節の `flushed_step` の最大）

- 【eval の出力と掃引上限（T004 が定義）】
- `src/cli.rs`: `EvalArgs` に `#[arg(long, default_value_t = 500, value_parser = clap::value_parser!(u64).range(1..))] pub sweep_limit: u64` を足す。コマンド: `tacitype eval [--corpus …] [--config …] [--model …] [--step …] [--romaji …] [--sweep-limit N] [--out out/eval]`
- `src/eval/metrics.rs`: `pub const METRICS_HEADER_KEYSTROKE: &str`＝`METRICS_HEADER` の後に `,step,lag_keys_mean,lag_keys_median,lag_keys_p95,forced_flush_share,mean_preedit_kana,mean_preedit_keys`。打鍵単位の `metrics.csv`（eval）と `compare.csv`（learn）はこのヘッダーで、`step` の値は `keystroke`。文節単位はヘッダー・列とも `METRICS_HEADER`（M001）のまま
- 列の定義: `lag_keys_mean`・`lag_keys_median`・`lag_keys_p95` は全正解文節（強制で流れたものを含む）の `chars_flushed_step - complete_step` の平均（f64）・nearest-rank 中央値・nearest-rank p95。`forced_flush_share` は `forced_flushed / gold_bunsetsu`。`mean_preedit_kana`・`mean_preedit_keys` は全打鍵ステップの `preedit_chars`・`preedit_keys` の平均。打鍵単位の既存の `mean_preedit_chars`・`reeval_p95_ms` は `judged == Some(false)` の行を除いて数える。分母 0 は空欄
- `src/eval/metrics.rs`: `pub fn wilson_95(k: u64, n: u64) -> Option<(f64, f64)>`（Wilson の 95% 区間、z = 1.959963984540054。`n == 0` なら `None`。下限・上限は 0..=1 に収める）
- eval の `run.json`: sim の `run.json` のキー（`config`・`model`・`cpu`・`sentences`・`steps`）に加え、`"elapsed_s"`（eval 全体の経過秒、f64）、`"main_elapsed_s"`（主設定の実行の経過秒、f64）、`"sweep": {"limit": N, "sentences": 掃引に使った文数}`。`metrics.csv` と `run.json` は eval の最後に一時名から改名して書く
- eval の標準出力の要約: `掃引: 先頭 {sentences} 文（上限 {limit}）` の行と `誤確定率の 95% 区間（Wilson）: {lo} – {hi}` の行（百分率、小数 2 桁。早期確定 0 件なら `-`）。標準エラー: 主設定の進捗 `eval: main {i}/{n} 文`（100 文ごとと最後）

## Intent coverage

- SC2
- SC5

## Acceptance criteria

1. (SC2) 打鍵単位の `eval` の `metrics.csv` が `METRICS_HEADER_KEYSTROKE` のヘッダーで、M001 の 20 列（早期確定率、誤確定率 2 通り、rule-of-three の上限、文末の正解率、平均 preedit 長、再評価時間 p95 など）を同じ名前・順で先に持ち、末尾に `step`・`lag_keys_mean`・`lag_keys_median`・`lag_keys_p95`・`forced_flush_share`・`mean_preedit_kana`・`mean_preedit_keys` を持つ。早期確定・誤確定の数え方は正解文節単位のまま。`tests/eval_keystroke_metrics.rs`（模擬の判定器）が各列の値を手で数えた値と照合し、既存の `mean_preedit_chars`・`reeval_p95_ms` が判定した打鍵の行だけで数えられていることを確かめる。
2. (E4) `tests/eval_keystroke_metrics.rs` が確かめる — ruling held-out：「確定遅れ打鍵数は、正解文節の最後の打鍵を 0 として、その文節の全文字が流れた時点までに打った打鍵数。最後の打鍵で流れたら 0。句点類・改行・段落末で強制的に流れた文節もこの分布に含め、その割合を別の列で出す。エンジン文節が正解文節の一部だけを先に流した場合は、残りが流れた時点で数える。」最後の打鍵で流れた文節が 0、句点・段落末で強制的に流れた文節が分布に含まれ `forced_flush_share` に数えられること、正解文節の一部だけが先に流れた場合に残りが流れた打鍵で数えられることを、手で作った文で確かめる。
3. (E11) `tests/eval_atomic.rs`（資産なし、掃引の途中で失敗する判定器）が確かめる — ruling held-out：「途中で止めた実行は完了扱いにならない：`metrics.csv` と `run.json` は書き終えてから一時名から改名し、止めた場合はそれらが残らない（前回の出力は上書き前に消さない）。再実行は最初からやり直す。」空の出力先では失敗後に `metrics.csv`・`run.json` がなく、前回の出力がある出力先では両ファイルが前回のバイト列のままで、失敗しない再実行では両ファイルが新しい内容で現れることを確かめる。
4. (SC5) `tests/eval_cli.rs`（実モデル、`#[ignore = "needs assets"]`）が samples で、既定の eval の `run.json` に `elapsed_s`・`main_elapsed_s` と `sweep.limit = 500`・`sweep.sentences = 90` があり、標準エラーに `eval: main` の進捗が出ること、`--sweep-limit 10` で `sweep.sentences = 10` と標準出力の「掃引: 先頭 10 文（上限 10）」が出ること、`--sweep-limit 0` が非 0 になることを確かめる。
5. (E12 の確認) `tests/eval_outputs.rs` か `tests/eval_atomic.rs`（模擬の判定器）が、`--sweep-limit` 相当の上限が採用後の文の先頭から数えられ、上限が文数以上なら全文が使われることを確かめる。
6. 文節単位の `metrics.csv`・`compare.csv` は M001 のヘッダー・列のままで、T001 の `tests/sim_bunsetsu_compat.rs` が通り続ける。`wilson_95` が既知の値（例 k = 0, n = 600、k = 2, n = 87）で文献どおりの区間を返すことを `tests/eval_keystroke_metrics.rs` が確かめる。sim・eval・learn の出力はすべて一時名＋改名で書かれる。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/eval_keystroke_metrics.rs && test -f tests/eval_atomic.rs && test -f src/output.rs && scripts/fetch-assets.sh && cargo test --locked --release && cargo test --locked --release --test eval_keystroke_metrics --test eval_atomic --test eval_cli --test learn_cli --test sim_bunsetsu_compat --test sim_cli -- --include-ignored --test-threads=1 && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T004 (coder, serial round, base a96990f): implemented.
  - src/output.rs (new): `write_atomic`/`write_atomic_with`/`write_jsonl_atomic` — `.名前.tmp` in the same dir, BufWriter streaming, flush + fsync + rename, tmp removed on error, best-effort dir fsync. sim (`write_logs`/`run_json`/`write_outputs`), eval (all CSV/SVG/JSONL/run.json) and learn (compare.csv, sets.json) write through it.
  - src/sim/mod.rs: `run_with_progress(judge, sentences, cfg, learned, &mut FnMut(done, n))`; `run` keeps its M001 signature and calls it with a no-op. `write_outputs` split into `write_logs` + `run_json` (run.json bytes unchanged for sim).
  - src/eval/metrics.rs: `METRICS_HEADER_KEYSTROKE`, `metrics_header(step)`, `Keystroke` struct (`Metrics.keystroke: Option<_>`, Some when any step has `judged`), `metrics_csv(cfg, rows)`, `wilson_95`, `wilson_line`; `mean_preedit_chars`/`reeval_p95_ms` filter `judged != Some(false)`; row adds the 7 keystroke columns only when `cfg.step == Keystroke` (bunsetsu row/header = M001). `format_table` adds keystroke rows and the Wilson line. lag = `chars_flushed_step - complete_step` (saturating) over every gold bunsetsu with both fields. `mean_preedit_kana` uses `preedit_chars` as recorded by T001 (measured before the same keystroke's hold flush, per wave-1 warning).
  - src/eval/compare.rs: comma.csv preedit median/p95/max now over the same judged steps as its `preedit_mean` (= mean_preedit_chars); columns unchanged, bunsetsu values unchanged.
  - src/eval/mod.rs: `EvalJudge: Judge { set_scoring_memo }` (impl for Engine), `sweep_sentences`, `EvalRun`, `EvalReport`, `run_eval` (main run all sentences with `eval: main i/n 文` every 100 and at end → logs/exclusions/misdecisions → draft + points over first N → comparisons → metrics.csv → run.json last with `elapsed_s`, `main_elapsed_s`, `sweep {limit, sentences}`). Memo is switched off even when run_points fails. Stdout: main table under `主設定の指標（全 n 文）`, then separate line `掃引: 先頭 n 文（上限 N）` plus a line stating the sweep CSVs are counted on those sentences only (N8).
  - src/cli.rs: `EvalArgs.sweep_limit` as contracted. src/lib.rs: `pub mod output`.
  - Tests: new tests/eval_keystroke_metrics.rs (8: header, hand-counted all columns incl. judged-only old columns, blank denominators, E4 partial flush 2/2/0, period+paragraph-end forced 4/1/0 share 1, bunsetsu no columns, Wilson 0/600 and 2/87, table line), tests/eval_atomic.rs (4: fail in sweep → no metrics.csv/run.json/tmp; previous bytes kept then replaced on rerun; write order; E12 first-N via draft calls and hold.csv counts, limit > count uses all). Updated eval_cli.rs (keystroke header, run.json compared minus time keys, SC5 keys/progress/stdout; new ignored `--sweep-limit 10` test; non-ignored `--sweep-limit 0` fails), learn_cli.rs/eval_outputs.rs (keystroke header), eval_metrics.rs (EvalArgs literal `sweep_limit`).
  - Verify (full task command) EXIT 0. Tail:
    eval_cli: test result: ok. 3 passed; 0 failed; 0 ignored; finished in 304.76s
    learn_cli: ok. 2 passed (33.88s); sim_bunsetsu_compat: ok. 1 passed (62.13s); sim_cli: ok. 1 passed (23.62s)
    check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
    check-privacy: すべて ok
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
  ```
       Running tests/prep_romaji.rs (target/release/deps/prep_romaji-3d2ab150c24f4baa)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
       Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-9471db18e0e28997)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-63f572cad039a699)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/eval_atomic.rs (target/release/deps/eval_atomic-e568b38398b3a92c)
       Running tests/eval_cli.rs (target/release/deps/eval_cli-aabea50a356b647b)
       Running tests/eval_keystroke_metrics.rs (target/release/deps/eval_keystroke_metrics-3031abc2e2f56411)
       Running tests/learn_cli.rs (target/release/deps/learn_cli-de180ea237361a89)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
- 2026-11-28 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
  ```
       Running tests/prep_filter.rs (target/release/deps/prep_filter-8d8c78e402c7d635)
       Running tests/prep_romaji.rs (target/release/deps/prep_romaji-3d2ab150c24f4baa)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
       Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-9471db18e0e28997)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-63f572cad039a699)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/eval_cli.rs (target/release/deps/eval_cli-aabea50a356b647b)
       Running tests/learn_cli.rs (target/release/deps/learn_cli-de180ea237361a89)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
       Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-9471db18e0e28997)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
