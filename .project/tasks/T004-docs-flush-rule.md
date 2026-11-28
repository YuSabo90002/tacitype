---
id: T004
title: README の決定・切り離しの説明を新規則に合わせ、sweet-zenz の左文脈 40 文字の制限を docs に記録する
wave: 2
deps: [T002, T003]
status: done
agent: build_T004
base: ede47b86a5dd2f11a0253e8cd6c8534d28e66ccf
worktree: null
task_branch: null
files:
  - README.md
  - docs/sweet-ime-gaps.md
  - scripts/check-docs.sh
---

# T004 — README の決定・切り離しの説明を新規則に合わせ、sweet-zenz の左文脈 40 文字の制限を docs に記録する

## Context

SC4 の 1・2 点目：README の決定・切り離しの説明は SC1 の新規則と `rule = "m002"` の選択肢を書く。`docs/sweet-ime-gaps.md` には、sweet-zenz が左の文脈を直近 40 文字に切り詰めること（`MAX_CONTEXT_CHARS`、crates/zenz/src/lib.rs:25、aff073b）と、そのため設計の「左は文頭から」とは長い文で一致しないことを記録する。SYNTHESIS は、新規則で意味が変わる設定（`right_context` は新規則では判定の読みに使わない、同音語保留は `right_context = 0` のときだけ効く、hold.csv の検出列は新規則で 0）を README・docs で書き分けること、M001 方式の再現は `--step bunsetsu --rule m002` と書くこと、正解の文節境界で数える近似（`completed` では推論の右端も正解境界で切る）を README に書くことを求めている（§ 新規則での判定に使う右の読み、§ 同音語保留の扱い、§ `--step bunsetsu` と新規則の組み合わせ、§ 新規則での固定・暴走検出・決定ステップ・即決定語・hold.csv、§ Settled 正解境界の近似の明記）。公開例文の数字・所要時間の目安（#12）と `threads` の説明（#11）は T005 が書く。

## Approach

- README の変える箇所：「背景」の「決定」「切り離し」の 2 行と打鍵の再現の段落（新規則：preedit の各文節は判定のたびに preedit 全体の変換で表記が決まり直し、流すまで表記も区切りも変わってよい。いちばん左の文節は、右に入力済みの正解文節が `hold` 個以上あり、かつ同じ判定で確信が閾値以上・下書きと zenz が一致・保留条件に当たらないときだけ流れる。満たさなければ流れず、右も流れない。左の文脈は流し済みの文字列。句点類と段落末の扱い。M002 の規則（決定済みの表記を固定し、決定後に `hold` 文節入ったら流す）は `rule = "m002"`／`--rule m002`）、`tacitype sim`・`eval`・`learn` の節（`--rule m003|m002`・`--right-reading preedit|completed` の引数、新規則の `steps.jsonl` の `flushes`（`start`・`end`・`right_done`・`margin`・`forced`）、`hold.csv` の `detected_in_grace` が新規則で 0 になること、M001 方式の再現は `--step bunsetsu --rule m002`）、「設定と既定値」の節（`rule`・`right_reading` のキーと既定（`config/default.toml` と docs/public-corpus.md の `## 右の読みの 2 案（部分集合）` の `既定:` 行の値）、`right_context` は新規則では判定の読みに使わないこと、同音語保留は新規則では流しの候補の右に必ずエンジン文節があるので `right_context = 0` のときだけ効き、既定では流しを変えないこと、`hold` は新規則では右の入力済み正解文節の数）。
- 近似の注記（INTENT N3、SC4 の 3 点目の README 側）：入力済みの文節を正解の文節境界で数えていること、IME は正解の文節境界を知り得ないので楽な近似であること、`right_reading = "completed"` では推論の右端も正解境界で切ることを README の「設定と既定値」に書く。数字を IME で実現できる値のように書かない。
- 判断の禁止（INTENT N4、judgment）：「左の文脈が 40 文字に切り詰められているのに、『文頭から使っている』と書く」ことをしない。README と `docs/sweet-ime-gaps.md` の左の文脈の説明は、「流し済みの文字列を文頭から（段落の切れ目まで）渡すが、sweet-zenz の内部で直近 40 文字に切り詰められる」と sweet-zenz の制限に一致させる。レビューはこの一致を見る。
- `docs/sweet-ime-gaps.md`：「その他の観察」に、`Zenz::prompt` が左の文脈を正規化後の直近 `MAX_CONTEXT_CHARS = 40` 文字に切ってプロンプトに入れること（sweet-ime aff073b の sweet-zenz クレートの lib.rs の L25 の定義と L82–95 の使用。依存のソース（`~/.cargo/git/checkouts/sweet-ime-*/aff073b/`）で行番号を確かめる）、sweet-ime を変えない制約（フォークしない）のため外していないこと、そのため長い文では設計の「左は文頭から」と一致しないことを書く。「手を入れた箇所：なし」は変えない。
- `scripts/check-docs.sh` に、README の `rule = "m002"`・`--rule m002`・`right_reading`・`--step bunsetsu --rule m002`、`docs/sweet-ime-gaps.md` の `MAX_CONTEXT_CHARS` と sweet-zenz の lib.rs の位置（INTENT SC4 と同じ書き方で、Context に引いた lib.rs:25 の行）の need を足す。既存の need・reject は消さない。README の古い「切り離し」の文（「決定済みの文節は、後ろに N 文節（既定 3）入力された時点で」）の reject を足す。
- README の `<!-- sample-run:begin -->`〜`<!-- sample-run:end -->` のブロックは、出力のファイル一式が変わらないので必要なときだけ直す（`scripts/sample-run.sh` が通ること）。
- 「公開例文で測る」の節の所要時間・メモリの目安（#12）と、CPU・スレッド数の記録の文（#11）には触れない（T005 が書く）。

## Interface contract

- 【規則の設定と CLI（T002 が定義、T003・T004 が使う）】
- `src/sim/config.rs`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Rule { #[default] M003, M002 }`（TOML・CLI の値は `m003`・`m002`）と、同じ derive の `pub enum RightReading { #[default] Preedit, Completed }`（値は `preedit`・`completed`）。どちらも `crate::sim::Rule`・`crate::sim::RightReading` として公開
- `SimConfig` に `#[serde(default)] pub rule: Rule` と `#[serde(default)] pub right_reading: RightReading` を足す（TOML のトップレベルのキー `rule`・`right_reading`、省略時はそれぞれの `#[default]`）。`run.json` の `config` に両方が載る。`metrics.csv` の列には入らない
- `config/default.toml`: トップレベルに `rule = "m003"` と `right_reading = "<既定>"` の行（T002 の時点では `"preedit"`、T003 が測定で決めた値に直す）
- `src/cli.rs`: `SimArgs`・`EvalArgs`・`LearnArgs` のそれぞれに `#[arg(long, value_enum)] pub rule: Option<crate::sim::Rule>` と `#[arg(long, value_enum)] pub right_reading: Option<crate::sim::RightReading>`（設定ファイルの値を上書きする）。コマンド: `tacitype sim|eval|learn [--rule m003|m002] [--right-reading preedit|completed] …`（既存の引数と既定値はそのまま）
- 【流しの記録（T002 が定義、T004 が文書に書く）】
- `src/sim/mod.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct FlushRecord { pub start: usize, pub end: usize, pub right_done: u32, pub margin: Option<f64>, pub forced: bool }`（`start`・`end` は `SegmentRecord` と同じ文の読みのバイト位置、`right_done` は流した時点の右の入力済み正解文節の数、`margin` はその判定の margin（強制で判定の値がなければ `null`）、`forced` は強制の流しか）
- `StepRecord` に `#[serde(default, skip_serializing_if = "Option::is_none")] pub flushes: Option<Vec<FlushRecord>>` を足す。新規則では、流しのあった行だけ `Some`（流れた順）。`--rule m002` では常に `None`（行に現れない）
- 【README の分担（T004 → T005）】
- T004 は README の「公開例文で測る」の節の所要時間・メモリの目安の文と、CPU 名・AVX2/FMA・スレッド数の記録の文を変えない。T005 がそこを書き直し、`scripts/check-docs.sh` に #11・#12 の need・reject を足す

## Intent coverage

- SC4

## Acceptance criteria

1. (SC4) README の「背景」と `tacitype sim` の節の決定・切り離しの説明が SC1 の新規則（右の入力済み正解文節 `hold` 個以上と、同じ判定での閾値・一致・保留条件。満たさなければ流れず右も流れない。流すまで preedit の表記は変わってよい。左の文脈は流し済みの文字列。句点類・段落末は M002 と同じ）になり、`rule = "m002"`／`--rule m002` で M002 の規則を、`--step bunsetsu --rule m002` で M001 方式を選べること、`--right-reading` と `right_reading` の既定、新規則の `steps.jsonl` の `flushes`（`margin` が +∞ なら文字列 `"inf"`、判定の値がなければ `null` — T002 Log の Orchestrator answer）、`right_context`・同音語保留・hold.csv の検出列の新規則での意味、入力済みの文節を正解の文節境界で数える近似（IME が知り得ない、`completed` では推論の右端も正解境界）が書かれる。
2. (SC4, N4) `docs/sweet-ime-gaps.md` に sweet-zenz が左の文脈を直近 40 文字に切り詰めること（`MAX_CONTEXT_CHARS`、crates/zenz/src/lib.rs:25、aff073b）と、そのため設計の「左は文頭から」とは長い文で一致しないことが書かれ、README の左の文脈の説明がこれと矛盾しない（「文頭から使っている」とだけ書かない）。
3. `scripts/check-docs.sh` が AC1・AC2 の文言の need と古い切り離しの文の reject を持ち、`check-docs: ok` を返す。わざと need の文言を README から消すと NG になる。
4. `scripts/sample-run.sh` が通る（README のサンプル実行ブロックが新規則の既定で動く）。

## Verify

```bash
CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'test -s docs/sweet-ime-gaps.md && grep -q "MAX_CONTEXT_CHARS" docs/sweet-ime-gaps.md && grep -q -- "--rule m002" README.md && scripts/fetch-assets.sh && cargo build --locked --release && scripts/sample-run.sh && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T004（ready）：Preflight ok（files 3 件・SC4・Interface contract の T002/T005 記述・Verify のパスを確認。MAX_CONTEXT_CHARS は sweet-ime aff073b crates/zenz/src/lib.rs:25、使用は `prompt` の L82–96 を依存ソースで確認）。README：「背景」の決定・切り離しを新規則（preedit の表記は判定ごとに決まり直す／右の入りきった正解文節 `hold` 個以上と同じ判定での閾値・一致・保留条件、欠ければ右も流れない／左の文脈は流し済みの文字列を文頭から段落の切れ目まで、ただし sweet-zenz で直近 40 文字に切り詰め／句点類・段落末は M002 と同じ、長さ等では流さない）に書き換え、M002 の規則は `rule = "m002"`／`--rule m002`。打鍵の再現の段落に `--step bunsetsu --rule m002`（M001 方式）。sim・eval・learn のコマンド行に `--rule m003|m002`・`--right-reading preedit|completed`、sim に `steps.jsonl` の `flushes`（`start`・`end`・`right_done`・`margin`（+∞ は文字列 `"inf"`、判定の値なしは `null`）・`forced`）、eval の hold.csv 行に新規則で `detected_in_grace` が 0、learn に即決定語の扱い（E5）。「設定と既定値」に `rule`・`right_reading`（既定 preedit、docs/public-corpus.md の部分集合の決め方）・`hold`・`right_context`（新規則では判定の読みに使わない）・同音語保留（`right_context = 0` のときだけ効く）・左の文脈の 40 文字と、正解の文節境界で数える近似（IME が知り得ない、`completed` は推論の右端も正解境界）を追記。#11・#12 の文とサンプル実行ブロックは不変。docs/sweet-ime-gaps.md「その他の観察」に 40 文字の切り詰めと長い文で「左は文頭から」と一致しないことを追記（「手を入れた箇所：なし」は不変）。scripts/check-docs.sh に README の M003 の need 14 件・古い切り離しの文の reject、GAPS の need 3 件を追加（既存は不変）。負の確認：README の `--rule m002` を消した写しで NG・exit 1、古い文を足した写しで reject の NG・exit 1。Verify（task の Verify コマンドそのまま）：exit 0 — sample-run: ok（出力 22 件）、check-docs: ok、check-privacy（generated）すべて ok。
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
  ```
  eval: tradeoff 7/17
  eval: tradeoff 8/17
  eval: tradeoff 9/17
  eval: tradeoff 10/17
  eval: tradeoff 11/17
  eval: tradeoff 12/17
  eval: tradeoff 13/17
  eval: tradeoff 14/17
  eval: tradeoff 15/17
  eval: tradeoff 16/17
  eval: tradeoff 17/17
  sample-run: ok — sim・eval・learn の出力 22 件がそろいました
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
