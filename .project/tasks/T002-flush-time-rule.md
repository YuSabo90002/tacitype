---
id: T002
title: 流す時点で決める規則（rule = "m003"）を既定にし、M002 の規則を rule = "m002" で選べるようにする
wave: 1
deps: [T001]
status: done
agent: build_T002
base: 155782991a335425a4f27bcc21c27393691f109f
worktree: null
task_branch: null
files:
  - src/sim/config.rs
  - src/sim/mod.rs
  - src/sim/keystroke.rs
  - src/cli.rs
  - src/eval/mod.rs
  - src/learn/mod.rs
  - config/default.toml
  - tests/sim_flush_rule.rs
  - tests/sim_flush_samples.rs
  - tests/sim_keystroke_compat.rs
  - tests/sim_bunsetsu_compat.rs
  - tests/sim_rules.rs
  - tests/sim_keystroke.rs
  - tests/sim_cli.rs
  - tests/eval_metrics.rs
  - tests/eval_atomic.rs
  - tests/eval_keystroke_metrics.rs
  - tests/eval_outputs.rs
  - tests/eval_cli.rs
  - tests/learn_split.rs
  - tests/learn_cli.rs
  - tests/default_config.rs
---

# T002 — 流す時点で決める規則（rule = "m003"）を既定にし、M002 の規則を rule = "m002" で選べるようにする

## Context

SC1：新規則を `sim`・`eval`・`learn` の既定にする。preedit の各文節は判定のたびに preedit 全体の変換で表記が決まり直し、流すまで表記も区切りも変わってよい。いちばん左の文節は、(1) その文節より右に入力済みの正解文節が `hold` 個（既定 3）以上あり（入力中の文節は数えない）、(2) その判定で確信が閾値以上・下書きと zenz が一致・有効な保留条件に当たらない、の 2 つを同じ判定で満たしたときだけ流れ、どちらかが欠ければ流れず右の文節も流れない。左の文脈は流し済みの文字列（文頭から段落の切れ目まで、既存の `left`）。句点類と段落末は M002 と同じで、preedit の長さや文節数を理由に流れることはない。`steps.jsonl` には流れた文節ごとに右の入力済み正解文節の数・margin・強制かどうかが載る。SC2：M002 の規則を `rule = "m002"`（`--rule m002`）で選べ、`--step bunsetsu --rule m002` は M001 の fixture と、打鍵単位の `--rule m002` は M002 の fixture（T001）と、時間の列を除いて一致する。SYNTHESIS の決定（規則の置き場所、右の読みの 2 案 U1、同音語保留、`--step bunsetsu` との組み合わせ、固定・検出・決定ステップ・即決定語・hold.csv、steps.jsonl の記録）はすべて settled で、下の Approach に写した。

## Approach

- 置き場所（SYNTHESIS § 規則の選択の置き場所）：`rule` と `right_reading` は `step` と同じく `SimConfig` の直下に `#[serde(default)]` で置き、`Decision` には入れない（`metrics.csv` の列と掃引の重複判定 `p.decision == cfg.decision` に入れない）。`judge_and_apply` の M002 の決定・流しの本体は**手を付けずに残し**、新規則は別の関数にして規則で呼び分ける（数値の一致をコードの構造で守る）。M002 の検査（返り値が決定済み表記を変えたらエラー、`check_response` の固定の検査）は `--rule m002` 側にだけ残す。
- 数え方（SYNTHESIS § Settled 数え方の式、E1・E2）：いちばん左のエンジン文節 `tr` について `right_done = #{ j < done : start_j >= tr.end }`。`start_j` は正解文節 j-1 の終わり（j=0 は 0）で、文の読みのバイト位置で比べる（`Track.start/end` と同じ座標）。`ends` は単調なので `partition_point` 1 回で済む。`done` はその判定の時点（打鍵を読みに足した後）に読みが入りきった正解文節の数（`KeyFeed::done()`）。文節単位の駆動では追加済みの正解文節の数（いま足した文節も入る）。文ごとの正解文節の終わりの位置と `done` は `SentenceState` に持たせる（`KeyFeed.ends` のアクセサを `src/sim/keystroke.rs` に足すか、mod.rs の `finish_sentence` と同じ方法で `sent.bunsetsu` から作る）。対応表は作らない。`src/align.rs` や保留の時計 `clock` は数え方に使わない（evidence-stack Dead ends）。
- 落とし穴（evidence-pitfalls）：終わり位置で比べる（`ends[j] > tr.end`、残りを数える緩い数え方）と、試作では判定の 9.1 % で流す条件が変わり、ずれた文節を早く流して楽観側に偏る。開始位置 `start_j >= tr.end` で比べること。入力中の正解文節（`j >= done`）は数えない。
- 新規則の流しの関数（SYNTHESIS § 規則の選択、E3）：判定 → いちばん左から「`right_done >= hold` かつ、この判定の View で margin >= 閾値・agree・有効な保留条件なし」を左から続く限り流し、最初に満たさない文節で止める。保留条件の判定は M002 と同じ式（閾値・同音語 `right_available = min(right_context, n - 1 - i) < 1`・選び直し・食い違い・未知語。設定値で評価したまま）。即決定語（`LearnedSets::instant`）は閾値と同音語保留を飛ばすが `right_done >= hold` は他と同じに課す（E5）。`hold_reasons` の記録と `extended`（`appear` から計算）は M002 と同じ考え方で残す。
- 新規則では流すまで何も固定しない（SYNTHESIS § 新規則での固定・暴走検出・決定ステップ）：判定器に渡す `fixed` は常に空、`detect` は偽。各文節の表記は判定ごとに返り値の表記に置き換わり、流した時点の表記が `SegmentRecord.surface` になる。`decided_step` には流しの条件を満たして流れた判定のステップを入れる（強制の流しは M002 と同じ扱い）。`learn` の即決定語の集合はこの `decided_step` から M002 と同じ数え方で作る（src/learn/mod.rs:47-60）。`hold.csv` の `detected_in_grace`・`undetected_after_grace` の列は残し、新規則では猶予中の検出がないので `detected_in_grace` は 0 になる。
- 強制の流し（SC1・E4・N2）：句点類（と `comma = "period"` の読点）の判定では M002 と同じく保留をすべて決定し、流しの条件を評価せず、次の入力で強制で流す。段落末・文脈の切れ目は全部流して左の文脈を消す（既存の `flush_all` と `left.clear()`）。新規則に、preedit の長さ・文字数・文節数・時間を理由にした流しを作らない（N2：「preedit の長さ・文字数・文節数・時間を理由に、確信が閾値に届かない文節を流して数字を良く見せる」ことをしない）。
- 右の読み（SYNTHESIS § 新規則での判定に使う右の読み、U1）：`right_reading = "preedit"` は `Request.cut = Some(preedit.len())`（切り詰めない preedit 全体、打ちかけの読みを含む）、`"completed"` は `done >= 1` かつ `ends[done-1] > offset` のとき `cut = Some(ends[done-1] - offset)`（入りきった最後の正解文節の終わり、入力中の文節を推論に入れない）、そうでなければ `Some(preedit.len())`（その判定では流せる文節がないので結果に影響しない）。`--rule m002` は常に `cut: None`。暫定の既定は `preedit`（U1 の「差が言えなければ preedit」）。最終の既定は T003 が測って決める。`right_context` は新規則の判定の読みには使わない（同音語保留の式には設定値のまま残る）。
- 流しの記録（SYNTHESIS § steps.jsonl の流しの記録）：`StepRecord` に省略可能な `flushes` を Interface contract のとおり足す。新規則では、流れたエンジン文節がそれぞれちょうど 1 回、その `flushed_step` と同じ `step` の行に載る（句点類の次の入力の流しはその入力の行、文末の `continues` の流しは次の文の最初の行、段落末・文脈の切れ目の流しはその文の最後の行）。強制の流しの `margin` は、その文節に判定の値があれば最後の判定の値、なければ `null`。流しのない行には `flushes` を出さない。`--rule m002` の行には出さない。
- 互換（SC2・E7・N5）：`tests/sim_bunsetsu_compat.rs` と `tests/sim_keystroke_compat.rs` の実行に `--rule m002` を明示する（互換テストは `config/default.toml` を使うので、既定の変更で黙って新規則を測らないように — evidence-pitfalls）。設定ファイルの経路（`rule = "m002"` を書いた写し）も CLI と同じ結果になることを確かめる。`NEW_STEP_FIELDS` に `flushes` を加え、`--rule m002` の行に無いことを検査する。fixture（`tests/fixtures/m001-samples-metrics.csv`・`tests/fixtures/m002-samples-keystroke-metrics.csv`）は変えない。
- 既存の模擬の判定器のテスト（tests/sim_rules.rs・sim_keystroke.rs・eval_metrics.rs・eval_atomic.rs・eval_keystroke_metrics.rs・eval_outputs.rs・learn_split.rs の `SimConfig` リテラル）は M002 の動作を固定しているので `rule: Rule::M002` を足して期待値を変えない（tests/sim_rules.rs:377-394 の同音語保留のテストも `--rule m002` 側で残る）。資産要の CLI テスト（sim_cli・eval_cli・learn_cli）は既定（新規則）で通るように直してよいが、M002 の動作を確かめている検査は `--rule m002` を渡して残し、検査を弱めない。
- `config/default.toml` に `rule = "m003"` と `right_reading = "preedit"` をコメント付きで足し、`right_context` のコメントに「新規則では判定の読みに使わない（同音語保留の式と `--rule m002` で使う）」、`hold` のコメントに「新規則では右の入力済み正解文節の数」と書く。数値の既定は変えない。`tests/default_config.rs` は `rule` が `"m003"`、`right_reading` が `"preedit"` か `"completed"` のどちらかであることを確かめる（T003 が既定を変えても通るように特定の値に固定しない）。
- 新規則の samples の `learn` で即決定語が 0 なら、その理由（例：前半の文で `decided_step` の付いた読みの回数が `instant_min_count` に届かない）を Log に書く（SYNTHESIS § For the planner の落とし穴）。
- evidence-pitfalls の試作値（samples 打鍵単位の主設定：早期確定 74、誤確定 1、`reeval_p95_ms` 49.65、`main_elapsed_s` 34.56）は参考値で、合否の基準ではない。実装後の samples の値を Log に書く。

## Interface contract

- 【判定要求の切り位置（T001 が定義、T002 が使う）】
- `src/engine/mod.rs`: `pub struct Request<'a>` に `pub cut: Option<usize>` を足す（他のフィールド `left_context`・`reading`・`fixed`・`right_context`・`detect` はそのまま）
- `cut: None`：M002 までと同じ（判定対象の文節 i ごとに、エンジン文節 `min(i + right_context, n - 1)` の終わりで読みを切り詰めて判定）
- `cut: Some(c)`：`0 < c <= reading.len()` かつ `c` が `reading` の文字境界でなければ判定器のエラー（`Err`）。`right_context` は使わない。全文の判定の top が文節を決め、判定対象の文節のうち `end <= c` のものは `reading[..c]` の判定（`c == reading.len()` なら全文の判定）から表記・margin・agree・候補を取り、`end > c` のものは全文の判定から取る。切り詰めた判定の top にその文節の区間がなければ、今と同じく margin 0・agree false
- 返り値 `Response` の形は変えない（`segments` は `reading` を左から隙間なく覆う）
- 【M002 打鍵単位の一致の柵（T001 が定義、T002 が拡張）】
- `tests/fixtures/m002-samples-keystroke-metrics.csv`：base `476a1f6` の samples の打鍵単位 `eval` の `metrics.csv` で、`reeval_p95_ms` の値を空にしたもの（ヘッダーは `METRICS_HEADER_KEYSTROKE`）。T001 以降どのタスクも変えない
- `tests/sim_keystroke_compat.rs`：資産要テストが samples で `prep` → 打鍵単位の `eval` を実行し、時間の列を空にした `metrics.csv` と fixture のバイト一致を確かめる。T002 はその `eval` に `--rule m002` を渡し、`steps.jsonl` の行に `flushes` がないことの検査を足す
- 【規則の設定と CLI（T002 が定義、T003・T004 が使う）】
- `src/sim/config.rs`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Rule { #[default] M003, M002 }`（TOML・CLI の値は `m003`・`m002`）と、同じ derive の `pub enum RightReading { #[default] Preedit, Completed }`（値は `preedit`・`completed`）。どちらも `crate::sim::Rule`・`crate::sim::RightReading` として公開
- `SimConfig` に `#[serde(default)] pub rule: Rule` と `#[serde(default)] pub right_reading: RightReading` を足す（TOML のトップレベルのキー `rule`・`right_reading`、省略時はそれぞれの `#[default]`）。`run.json` の `config` に両方が載る。`metrics.csv` の列には入らない
- `config/default.toml`: トップレベルに `rule = "m003"` と `right_reading = "<既定>"` の行（T002 の時点では `"preedit"`、T003 が測定で決めた値に直す）
- `src/cli.rs`: `SimArgs`・`EvalArgs`・`LearnArgs` のそれぞれに `#[arg(long, value_enum)] pub rule: Option<crate::sim::Rule>` と `#[arg(long, value_enum)] pub right_reading: Option<crate::sim::RightReading>`（設定ファイルの値を上書きする）。コマンド: `tacitype sim|eval|learn [--rule m003|m002] [--right-reading preedit|completed] …`（既存の引数と既定値はそのまま）
- 【流しの記録（T002 が定義、T004 が文書に書く）】
- `src/sim/mod.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct FlushRecord { pub start: usize, pub end: usize, pub right_done: u32, pub margin: Option<f64>, pub forced: bool }`（`start`・`end` は `SegmentRecord` と同じ文の読みのバイト位置、`right_done` は流した時点の右の入力済み正解文節の数、`margin` はその判定の margin（強制で判定の値がなければ `null`）、`forced` は強制の流しか）
- `StepRecord` に `#[serde(default, skip_serializing_if = "Option::is_none")] pub flushes: Option<Vec<FlushRecord>>` を足す。新規則では、流しのあった行だけ `Some`（流れた順）。`--rule m002` では常に `None`（行に現れない）

## Intent coverage

- SC1
- SC2

## Acceptance criteria

1. (SC1) `config/default.toml` が `rule = "m003"` を持ち、`tacitype sim`・`eval`・`learn` が既定で新規則で動く。新規則では、いちばん左の文節は「`right_done >= hold`」と「その判定で margin >= 閾値・agree・有効な保留条件なし」を同じ判定で満たしたときだけ流れ、判定器への `fixed` は常に空・`detect` は偽で、preedit の各文節の表記は判定ごとに返り値の表記に置き換わる。左の文脈は流し済みの表記（段落の切れ目で空）。
2. (SC1) 新規則の `steps.jsonl` では、流れたエンジン文節がそれぞれちょうど 1 回、その `flushed_step` と同じ `step` の行の `flushes` に `start`・`end`・`right_done`・`margin`・`forced` 付きで載り、`forced` は `log.jsonl` の同じ文節の `forced` と一致する。流しのない行と `--rule m002` の行には `flushes` がない。
3. (SC1) `tests/sim_flush_samples.rs`（実モデル、`#[ignore = "needs assets"]`）が samples で既定の `tacitype sim` を実行し、`flushes` の `forced: false` の項目がすべて `right_done >= hold`（3）かつ `margin` が `null` でなく `>= threshold_nats`（3.0）であること、項目の総数が `log.jsonl` の行数と同じであること、`run.json` の `config.rule` が `m003` であることを確かめる。同じテストが既定の `tacitype learn` を実行して `sets.json` を読み、即決定語の件数を出す（0 なら Log に理由）。
4. (SC1, N2) 強制の流しは句点類（次の入力）・段落末・文脈の切れ目だけで起きる。`tests/sim_flush_rule.rs` が、margin が閾値に届かない文節が多数続く長い preedit（模擬の判定器）で、句点類か段落末まで何も流れないことを確かめる。
5. (E1) `tests/sim_flush_rule.rs`（模擬の判定器、資産なし）が確かめる — ruling held-out：「右の入力済み正解文節の数は、いちばん左のエンジン文節の終わりより右にあって、読みが入りきった正解文節の数。入力中（読みが未完）の正解文節は数えない。数がちょうど `hold` なら流せる、`hold - 1` なら流さない。」手で作った文で、数がちょうど `hold` の判定で流れ、`hold - 1` の判定（入力中の正解文節が右にあっても）では流れないこと、そのときの `flushes` の `right_done` を確かめる。
6. (E2) `tests/sim_flush_rule.rs` が確かめる — ruling held-out：「いちばん左のエンジン文節が正解文節の途中で終わる場合、その正解文節の残りの部分は「右の入力済み文節」に数えない。数えるのは、そのエンジン文節の終わり以降に始まる正解文節だけ。」模擬の判定器が正解文節の途中で切ったいちばん左の文節について、残りを数えると `hold` に届くが開始位置で数えると `hold - 1` の場面で流れないことを確かめる。
7. (E3) `tests/sim_flush_rule.rs` が確かめる — ruling held-out：「流す条件を満たす判定で margin が閾値未満（または不一致・保留条件あり）なら、その文節は流れず、右の文節も流れない。以後の判定のたびに評価し直し、条件を満たした判定で流す。同じ判定で条件を満たす文節が左から続けば、まとめて流す。」margin 不足の左の文節が、条件を満たす右の文節の流しを止めること、後の判定で margin が閾値に届いたときに流れること、同じ判定で 2 文節がまとめて流れることを確かめる。
8. (E5) `tests/sim_flush_rule.rs` が確かめる — ruling held-out：「即決定語（learn の instant）は閾値と同音語保留を飛ばすが、右の入力済み正解文節が `hold` 個以上という流す条件は他の文節と同じ。」`LearnedSets::instant` に入った読みが、margin が閾値未満でも `right_done >= hold` の判定で流れ、`right_done < hold` の判定では流れないことを確かめる。
9. (E6) `tests/sim_flush_rule.rs` が確かめる — ruling held-out：「流し済みの文字列は以後変わらない（左の文脈として渡すだけで、変換の対象に含めない）。preedit 内の表記は判定ごとに変わってよく、流した時点の表記が評価の対象になる。」模擬の判定器が判定ごとに表記を変える文で、流れた文節の `surface` が流した判定の表記であること、以後の判定器への `Request.reading` に流し済みの読みが含まれず、`left_context` が流し済みの表記の連結であることを確かめる。
10. (SC2) `tests/sim_keystroke_compat.rs` が samples の打鍵単位 `eval --rule m002` の `metrics.csv`（時間の列を空に）と `tests/fixtures/m002-samples-keystroke-metrics.csv` のバイト一致を、`tests/sim_bunsetsu_compat.rs` が `eval --step bunsetsu --rule m002` と設定ファイル（`step = "bunsetsu"`・`rule = "m002"`）の両経路で `tests/fixtures/m001-samples-metrics.csv` とのバイト一致を確かめ、どちらも `steps.jsonl` の行に `flushes`（と M002 の新フィールド検査の対象）がないことを確かめる。
11. (SC2, N5) `metrics.csv` のヘッダー・列の名前・順・定義は両規則で M002 と同じ（`rule`・`right_reading` は `run.json` の `config` にだけ載る）。早期確定・誤確定は正解文節単位のまま。
12. `right_reading = "preedit"` では判定器に `cut = Some(preedit.len())`、`"completed"` では `cut = Some(ends[done-1] - offset)`（入りきった正解文節が preedit になければ `Some(preedit.len())`）、`--rule m002` では `cut = None` が渡ることを `tests/sim_flush_rule.rs` が模擬の判定器の記録で確かめる。`--right-reading` と設定キーの両方で選べる。
13. `--step bunsetsu` と新規則の組み合わせが動き、数え方は打鍵単位と同じ式で `done` が追加済みの正解文節の数（いま足した文節を含む）であることを `tests/sim_flush_rule.rs` が確かめる。
14. 新規則で `decided_step` は流しの条件を満たして流れた判定のステップ（`flushed_step` と同じ）で、learn の即決定語はそこから作られる。`hold.csv` の `detected_in_grace` は新規則で 0。
15. 既存のテスト（模擬の判定器のテストは `rule: Rule::M002` で期待値を変えずに、資産要の CLI テストは既定または `--rule m002` で）と `tests/default_config.rs`（`rule = "m003"`、`right_reading` が `preedit` か `completed`）がすべて通る。コード中の仕様参照は `M003 SCn`・`M003 En`。

## Verify

```bash
CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'test -f tests/sim_flush_rule.rs && test -f tests/sim_flush_samples.rs && grep -q "^rule = \"m003\"" config/default.toml && scripts/fetch-assets.sh && cargo test --locked --release && cargo test --locked --release --test sim_flush_rule --test sim_flush_samples --test sim_keystroke_compat --test sim_bunsetsu_compat --test sim_cli --test eval_cli --test learn_cli --test default_config -- --include-ignored --test-threads=1 && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-28 — created by planner
- NEEDS-ORCHESTRATOR: 判定器の margin が +∞（対抗候補なし、src/engine/logic.rs:193-208 `margin` が `f64::INFINITY` を返す）の文節が強制でなく流れたとき、`FlushRecord.margin`（`Option<f64>`）を steps.jsonl にどう書くか。serde_json は非有限の f64 を `null` に書くので、契約どおりの derive のままだと「判定の値がない」の `null` と区別できず、AC3（強制でない流しの margin が null でなく >= 3.0）が samples で落ちる（実測：`FlushRecord { start: 21, end: 24, right_done: 3, margin: None, forced: false }`）— readings: (a) 型は `Option<f64>` のまま `margin` に `#[serde(with = …)]` を付け、+∞ を文字列 `"inf"` で書いて読み戻す（推奨：値を偽らず null と区別できる。T004 の文書に「対抗候補がないとき "inf"」と書く）; (b) +∞ を有限の `f64::MAX` に置き換えて数値で書く（JSON の数値のまま読めるが値が変わる）; (c) 契約どおり null のままにし、AC3 の検査を「null は +∞ を含む」と読み替える（null の意味が 2 つになり契約の「判定の値がなければ null」と食い違う）
- 2026-11-28 — build_T002（blocked、上の質問のみ未決）：実装は済み。`Rule`・`RightReading`（src/sim/config.rs）、`SimConfig.rule`・`right_reading`、CLI `--rule`・`--right-reading`（sim・eval・learn）、新規則の関数 `judge_and_flush`（`judge_and_apply` は Track の新フィールド `margin: None` の初期化以外は無変更、`judge_step` で呼び分け）、`SentenceState` に正解文節の終わり・`gold_done`・数え方 `right_done`（partition_point）、`FlushRecord`・`StepRecord.flushes`（句点類の次の入力の行／文末 continues は次の文の最初の行／段落末はその文の最後の行）、config/default.toml の `rule = "m003"`・`right_reading = "preedit"` とコメント、既存テストの `rule: Rule::M002`・`flushes: None`、互換テストの `--rule m002` と設定ファイル経路・`NEW_STEP_FIELDS` の `flushes`、tests/sim_flush_rule.rs（11 件）・tests/sim_flush_samples.rs。実行結果：`cargo test --locked --release` 全件 pass；`--include-ignored --test-threads=1` で sim_flush_rule 11/11・default_config 8/8・sim_keystroke_compat 1/1（M002 fixture とバイト一致）・sim_bunsetsu_compat 1/1（M001 fixture、CLI と設定ファイルの両経路）・sim_cli 1/1・eval_cli 3/3・learn_cli 2/2 pass；sim_flush_samples は上の +∞ margin で fail（learn の即決定語の件数と samples の値はこのテストが通った後に記録する）。check-privacy は未実行。Verify 全体は未通過。
- Orchestrator answer: (a) — `FlushRecord.margin` は `Option<f64>` のまま、`#[serde(with = …)]` で +∞ を文字列 `"inf"` と書き、読み戻しで +∞ に戻す。`null` は「その文節に判定の値がない」（強制の流しのみ）に限る。非強制の流しの AC3（margin が非 null かつ閾値以上）は +∞ を閾値以上として満たす。— T002 Interface contract（`margin: Option<f64>`、強制の流しで判定がなければ `null`）と AC3 を同時に満たすのは (a) だけ（(b) は値を変え、(c) は `null` に 2 つの意味を持たせて契約と矛盾）。書式の文書化は T004（README の steps.jsonl の説明）に含める。
- 2026-11-28 — build_T002（ready）：Orchestrator answer (a) を実装。`FlushRecord.margin` は `Option<f64>` のまま `#[serde(with = "margin_json")]`（src/sim/mod.rs）で、有限値は数値、+∞／-∞ は文字列 `"inf"`／`"-inf"`、判定の値なしは `null`。読み戻しも同じ（不正な文字列はエラー）。tests/sim_flush_rule.rs に +∞・null・有限値の往復と、模擬の +∞ margin の流しのテストを追加（12 件）。tests/sim_flush_samples.rs は +∞ の件数も出す。samples（既定 = m003・preedit、打鍵単位）の実測：sim のエンジン文節 564、強制でない流し 86（うち margin +∞ 1）、すべて right_done >= 3・margin >= 3.0。eval 主設定：正解文節 480、早期確定 77、誤確定 1（1.30 %、Wilson 0.23–7.00 %）、早期確定率 16.04 %、強制で流れた割合 83.96 %、平均 preedit 12.14 文字、reeval_p95_ms 26.90、main_elapsed_s 25.97（全体 81.2 秒、負荷なし）。参考の試作値（74・1・49.65・34.56）と並べて記録。hold.csv の detected_in_grace は hold 1・2・3 とも 0。learn（既定）：危険語 17・即決定語 8（0 ではない）、learn_off／learn_on とも早期確定率 15.13 %・誤確定 0/36。Verify（task の Verify コマンドそのまま）：exit 0 — `cargo test --locked --release` 全件 pass；`--include-ignored --test-threads=1` で sim_flush_rule 12/12、sim_flush_samples 1/1、sim_keystroke_compat 1/1、sim_bunsetsu_compat 1/1、sim_cli 1/1、eval_cli 3/3、learn_cli 2/2、default_config 8/8 pass；`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` すべて ok。
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
       Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-9471db18e0e28997)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-5b53a7f5800b4727)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-63f572cad039a699)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/default_config.rs (target/release/deps/default_config-fc5a60394af5ff9e)
       Running tests/eval_cli.rs (target/release/deps/eval_cli-aabea50a356b647b)
       Running tests/learn_cli.rs (target/release/deps/learn_cli-de180ea237361a89)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
       Running tests/sim_flush_rule.rs (target/release/deps/sim_flush_rule-8dd9603818649bcb)
       Running tests/sim_flush_samples.rs (target/release/deps/sim_flush_samples-01dedf06ae6437b8)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-5b53a7f5800b4727)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
