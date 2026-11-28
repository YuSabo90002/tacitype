---
id: T001
title: シミュレーターを打鍵単位で駆動し、文節単位を選択肢として M001 と一致させる
wave: 1
deps: []
status: done
agent: build_T001
base: c4c91297e22396e75505212937b45140a11eb5de
worktree: null
task_branch: null
files:
  - src/sim/mod.rs
  - src/sim/config.rs
  - src/sim/keystroke.rs
  - src/cli.rs
  - src/eval/mod.rs
  - src/learn/mod.rs
  - config/default.toml
  - tests/sim_keystroke.rs
  - tests/sim_bunsetsu_compat.rs
  - tests/fixtures/m001-samples-metrics.csv
  - tests/sim_rules.rs
  - tests/sim_cli.rs
  - tests/eval_cli.rs
  - tests/eval_metrics.rs
  - tests/eval_outputs.rs
  - tests/learn_split.rs
  - tests/learn_cli.rs
  - tests/default_config.rs
---

# T001 — シミュレーターを打鍵単位で駆動し、文節単位を選択肢として M001 と一致させる

## Context

M001 の `sim::run`（src/sim/mod.rs）は 1 ステップで正解文節 1 つ分の読みを足す文節単位で、prep の `keys` は使われていない（src/sim/mod.rs:280-281 付近）。M002 はこれを既定で打鍵単位にする（SC1）：文ごとに 1 つの `sweet_engine::romaji::Composer` に各文節の `keys` を連結した順で 1 打鍵ずつ `push` し、各打鍵の後に `kana()`（読み）と `pending()`（未変換ローマ字）を取り、読みが前の打鍵から変わったときだけ判定・決定・流しを行う。未変換のローマ字はエンジンに渡さない（SYNTHESIS § 打鍵→かなの逐次変換の置き場所）。M001 の進め方は設定 `step = "bunsetsu"`・CLI `--step bunsetsu` で選べ、その `eval` の `metrics.csv` は時間の列を除いて base `28f6ad0` とバイト一致しなければならない（SC3・E6）。判定・決定・流しの本体は 1 つの関数に切り出して両方の駆動が呼び、保留の時計（`since`・`appear` と比べる値）はステップ番号と別の値にして、打鍵単位でも「読みが完了した正解文節の数」で進める（SYNTHESIS § 文節単位（SC3）を M001 とバイト一致に保つ作り、§ 打鍵単位での保留数・延長の数え方）。決定規則と既定値は変えない（User rulings R1）。

## Approach

- まず、コードを変える前に base `28f6ad0`（いまの HEAD と同じコード）で `tacitype prep samples` → `tacitype eval` を実行し、その `metrics.csv` の `reeval_p95_ms` の値を空にしたものを `tests/fixtures/m001-samples-metrics.csv` に置く（数値と設定だけで本文を含まない）。以後この fixture は変えない。
- `tests/sim_bunsetsu_compat.rs`（`#[ignore = "needs assets"]`）は、一時ディレクトリに `prep samples` → `eval --step bunsetsu` を実行し、`metrics.csv` の `reeval_p95_ms` を空にしたものが fixture とバイト単位で一致することを確かめる。あわせて `--step bunsetsu` の `steps.jsonl`・`gold.jsonl` の行に新しいフィールド（`key`・`kana`・`pending`・`judged`・`preedit_keys`・`complete_step`・`chars_flushed_step`）が現れないことを確かめる。
- 文節単位では M001 のループの意味をそのまま保つ：保留の時計はステップ番号と同じに進み、出力の形（ヘッダー・フィールド・順）も同じ。新しいフィールドは `Option` に `#[serde(default, skip_serializing_if = "Option::is_none")]` で出さない。
- 打鍵単位の契約（Interface contract の通り）：`step` は実行全体の打鍵の通し番号。読みが変わらない打鍵（`k`・`ky` の途中、文節末の `n` が次の打鍵を待つ間、「っ」の 1 打鍵目）でもステップは記録し `judged: false` とする（E1）。preedit の読みは `kana()` のうち流れていない部分だけで、`pending()` は Request に入れない。打鍵を通したかなは、各時点で文の正解の読みの連結の先頭と一致していなければならず、文の最後の打鍵の後に完全一致しなければ（未変換のローマ字が残る場合を含め）文の番号を示してエラーで止める（黙って続けない）。
- 保留の時計は、正解文節の読みが読みに入りきった打鍵で 1 進む。流す条件 `時計 - since >= hold` と延長の判定 `時計 - appear >= hold` はこの時計で数える（打鍵数や判定回数で数えない。数え方を掃引の軸にもしない）。
- 句点類「。．？！?!」（`comma = "period"` なら読点類も）は 1 打鍵として与え、その打鍵で読みに入った時点で判定してから保留をすべて決定し、流すのは次の打鍵の時点（E3、M001 と同じ）。文の最後の打鍵で同じ段落の文が続く場合は M001 と同じく句点扱い、段落末・`context_break` の前では全部流して左文脈を空にする。
- E2：Composer は文ごとに 1 つで文節の `keys` を連結して与えるので、前の文節末の子音と次の文節の 1 打鍵目で重ね子音が成立すれば「っ」は前の文節の読みに入る。その文節の `complete_step` はその 2 打鍵目。prep の `keys`（`RomajiTable::to_keys`、文節末の「っ」は `xtu`）は変えない。
- `sweet_engine::romaji::set_rules` はプロセス全体の表を差し替える。`install_romaji` は sim・eval・learn の `run_cli` の最初に `--romaji` で 1 回呼ぶ。テストでも `config/romaji.tsv` を `install_romaji` で入れてから打鍵単位を回す（`--test-threads=1` でなくても同じ表なので安全だが、別の表を入れるテストは作らない）。
- `src/sim/keystroke.rs` に Composer の駆動（打鍵ごとの読み・未変換・完了した正解文節の数）を置き、規則の本体は `src/sim/mod.rs` の共通関数に置く（置き場は coder が決めてよい）。`eval`・`learn` の `run_cli` は `--step` で `cfg.step` を上書きし、`--romaji` を入れるだけにする（指標・出力の変更は T004）。
- 判断の禁止（INTENT N5、judgment）：「打鍵単位を名乗りながら、実際は文節ごとにまとめて判定する（打ちかけの判定を省く）ことで数字を良く見せる」ことをしない。steps.jsonl の判定が読みの変わった打鍵ごとに起きているか、文節の途中での決定・流しが数えられているかをレビューが見る。判定を間引く最適化（文節の完了時だけ判定するなど）は入れない。
- 既存のテストの `SimConfig` のリテラル（tests/sim_rules.rs・eval_metrics.rs・eval_outputs.rs・learn_split.rs）は `step: Step::Bunsetsu` にして M001 の規則の回帰として残す。資産を使う tests/sim_cli.rs・eval_cli.rs・learn_cli.rs は、M001 の件数の前提（`steps.len() == gold_total` など）がある箇所を `--step bunsetsu` にするか、打鍵単位の前提（ステップ数＝打鍵総数）に直す。`tests/default_config.rs` に `step = "keystroke"` の確認を足す。
- src で `unwrap()`/`expect(` を使わない。ユーザー向けメッセージは日本語。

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

## Intent coverage

- SC1
- SC3

## Acceptance criteria

1. (SC1) `tacitype sim`・`eval`・`learn` が設定ファイルの既定（`step = "keystroke"`）で打鍵単位に進む。正解文節の `keys` を 1 打鍵ずつ与え、打鍵ごとに preedit の読みを更新し、読みが変わった打鍵の後にだけ判定と決定・流しの規則を適用する。
2. (SC1) `tests/sim_cli.rs`（実モデル、`#[ignore = "needs assets"]`）が samples で `tacitype sim` を実行し、`steps.jsonl` の行数が正解文節数より多く、`corpus.jsonl` の全 `keys` の文字数の合計（打鍵総数）と一致し、各行に打鍵の通し番号（`step`）・`key`・`kana`・`pending`・`judged` があることを確かめる。
3. (E1) `tests/sim_keystroke.rs`（模擬の判定器、資産なし）が確かめる — ruling held-out：「打ちかけのローマ字（例 `k`、`ky`、文節末の `n`）は読みに含めずエンジンに渡さない。読みが変わらない打鍵では判定しない（ステップは記録し、判定なしと明示）。`n` は次の打鍵で「ん」か な行かが決まるまで未変換として扱い、文の最後の `nn` で「ん」になる。」判定器に渡った `Request.reading` に ASCII の文字が一度も含まれず、読みの変わらない打鍵の行が `judged: false` で判定器が呼ばれていないこと、`n` の後に母音・`n`・子音が来る場合の読みと判定の有無を確かめる。
4. (E2) `tests/sim_keystroke.rs` が確かめる — ruling held-out：「「っ」（`kk` など子音の重ね）は 2 打鍵目で「っ」＋次の文字の子音が確定する。1 打鍵目の時点では未変換のまま。正解文節の境界をまたぐ重ね子音（前の文節末の「っ」）は、2 打鍵目が次の文節の打鍵でも前の文節の「っ」として読みに入る。」手で作った `keys`（例：前の文節 `ak`＝「あっ」、次の文節 `kara`＝「から」）の文で、1 打鍵目の `k` の後は `pending = "k"` で判定なし、2 打鍵目の後に読みが「あっ」で `pending = "k"`、前の文節の `complete_step` がその 2 打鍵目であることを確かめる。
5. (SC3) `tests/sim_bunsetsu_compat.rs`（`#[ignore = "needs assets"]`）が samples で `eval --step bunsetsu` を実行し、`metrics.csv` の `reeval_p95_ms` を空にしたものが base `28f6ad0` で作った `tests/fixtures/m001-samples-metrics.csv` とバイト単位で一致すること、`steps.jsonl`・`gold.jsonl` に新しいフィールドが出ないことを確かめる。設定 `step = "bunsetsu"` でも CLI `--step bunsetsu` でも同じ結果になる。
6. `tests/sim_keystroke.rs` が、保留の時計が正解文節の完了で進むこと（`hold = 3` の決定済み文節は、その表記になってから 3 つの正解文節の読みが入りきった打鍵で流れ、その前の打鍵では流れない）、句点類の打鍵の後に判定してから保留をすべて決定し次の打鍵で流すこと、打鍵を通したかなが正解の読みと一致しない文でエラーになることを確かめる。
7. 既存のテスト（tests/sim_rules.rs・eval_metrics.rs・eval_outputs.rs・learn_split.rs は `step: Step::Bunsetsu` で、tests/eval_cli.rs・learn_cli.rs は打鍵単位か `--step bunsetsu` で）と `tests/default_config.rs`（`step = "keystroke"` を含む）がすべて通る。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/sim_keystroke.rs && test -f tests/sim_bunsetsu_compat.rs && test -s tests/fixtures/m001-samples-metrics.csv && grep -q "^step = \"keystroke\"" config/default.toml && scripts/fetch-assets.sh && cargo test --locked --release && cargo test --locked --release --test sim_keystroke --test sim_bunsetsu_compat --test sim_cli --test eval_cli --test learn_cli -- --include-ignored --test-threads=1 && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T001: fixture tests/fixtures/m001-samples-metrics.csv made first from the unchanged code (src/tests/config identical to 28f6ad0) with `prep samples` → `eval`, reeval_p95_ms blanked (numbers/settings only). Added `Step` (config.rs, default keystroke), `--step`/`--romaji` on sim/eval/learn, `sim::install_romaji` called first in each run_cli. Rules body moved to one `judge_and_apply` in src/sim/mod.rs used by both drivers; hold clock separate from step (bunsetsu: clock = step; keystroke: +1 per gold bunsetsu whose reading completed at that keystroke, `since`/`appear` compared with it). Keystroke driver (src/sim/keystroke.rs `KeyFeed`): one Composer per sentence over concatenated keys; judge only when kana grew; period-class char in the added kana triggers decide-all, flush at next keystroke; reading must stay a prefix of gold and end complete with empty pending, else error naming 文 N. StepRecord `kana`/`preedit_chars`/`preedit_keys` are measured at judge time (after the pending period flush, before this keystroke's hold flush), matching M001's preedit_chars meaning. New fields are Option + skip_serializing_if; bunsetsu mode emits none. Existing tests set `step: Step::Bunsetsu`; sim_cli/eval_cli now assert keystroke step counts (= total keys). Observed (not graded): samples keystroke eval takes ~2m17s vs ~39s bunsetsu.
- 2026-11-28 — build_T001 Verify: pass (EXIT 0). Tail: sim_keystroke 8 passed; sim_cli 1 passed (28.63s); sim_bunsetsu_compat 1 passed (73.36s); learn_cli 2 passed (35.13s); eval_cli 1 passed (287.63s); `check-privacy: すべて ok`.
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
       Running tests/learn_split.rs (target/release/deps/learn_split-d82dc0e4f620f8f2)
       Running tests/prep_cli.rs (target/release/deps/prep_cli-cad33e0155f6f913)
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
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: すべて ok
  ```
