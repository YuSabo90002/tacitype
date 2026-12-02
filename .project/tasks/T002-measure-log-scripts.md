---
id: T002
title: 作者が流す測定の手順 measure-log.sh と、run.json から表と判断を出す log-table.sh をテストつきで作る
wave: 1
deps: [T001]
status: done
agent: build_T002
base: 5ab70464d0a271d113c6da240b1296754f1aac60
worktree: null
task_branch: null
files:
  - scripts/measure-log.sh
  - scripts/log-table.sh
  - tests/measure_log.rs
---

# T002 — 作者が流す測定の手順 measure-log.sh と、run.json から表と判断を出す log-table.sh をテストつきで作る

## Context

M009 の測定は 1 本の手順（スクリプト）で、作者がそれを流し、出た集計の表だけを記録に写す。エージェントは作者のログ（`~/.local/state/sekkai`）もその派生物（`~/.cache/tacitype/log`）も読まない（INTENT E7・N5・Constraints）。SYNTHESIS「待つ側の設定を回す方法」で、手順は import-log → prep を 1 回ずつ、基準と待つ側の 6 点を 1 点ずつ eval で回し、各点の `run.json` から表と判断を作ってリポジトリの外の表ファイルと標準出力に出すこと、表と判断を作る部分は run.json の置き場を受け取る別の入口（jq を使う）に分けてモデルなしでテストすることに決まった。判断は SYNTHESIS Decisions「必要な量」の 3 段（量の門 → E5 → 選択）で、表の各行の丸める前の値から機械的に出す。T001 が eval に `--threshold-nats`・`--hold` と `run.json` の `metrics`（区間を含む）を足す。

## Approach

- 2 つの bash スクリプト（`set -euo pipefail`、jq は devShell にある）。既存の `scripts/fetch-tatoeba.sh` の書き方（使い方の注釈、`die`、リポジトリの中の拒否）と `tests/fetch_tatoeba.rs` のテストの形に倣う。
- `scripts/log-table.sh EVAL_DIR`: Interface contract「測定の標準出力の形」の表・判定・`判断:`・見積もりの行を出す。判断の規則は Interface contract のとおりで、比較は `run.json` の丸める前の数（jq の数）で行い、表の表示だけを丸める。7 つの `run.json` のどれかがない・読めないときは理由を 1 行出して終了コード 1。
- `scripts/measure-log.sh [--log-dir DIR] [--out DIR]`: 下の「手順の形」のとおり。書き出し先の検査は最初に行い、git のリポジトリの中（書き出し先か、そのいちばん近い既にある祖先から上に `.git` がある）なら何も作らず終了コード 2（import-log の拒否と同じ規則。E10）。`--log-dir` を省いたら import-log にも渡さない（sekkai の既定の置き場は import-log が解決する）。各サブコマンドの標準出力・標準エラーは `<out>/run-logs/<段階>.txt` に入れ、端末には出さない（prep・eval の出力にコーパスの文が混ざりうるため。N3）。進みは標準エラーに `measure-log: ` で始まる 1 行ずつ。サブコマンドが失敗したら、その `run-logs` のパスを 1 行出して 0 以外で終わる。tacitype の rev は `git -C <リポジトリ> rev-parse HEAD`（作業ツリーが汚れていれば ` (dirty)` を付ける）、sekkai の rev は `Cargo.toml` の sekkai の `rev = "…"`。
- 手順の形（このタスクが決める。T003 は使わない）:
  - `scripts/measure-log.sh [--log-dir DIR] [--out DIR]`。`--out` の既定は `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log/measure`（空の値はないものとみなす）。書き出し先の下に `<out>/import/`（import-log の `--out`）、`<out>/prep/corpus.jsonl`（prep の `--out`）、`<out>/eval/<設定>/`（eval の `--out`）、`<out>/run-logs/`、`<out>/table.md` を作る。書き出し先が git のリポジトリの中なら終了コード 2 で何も作らない。
  - 7 点の設定の名前・順と eval の引数（どれも `--corpus <out>/prep/corpus.jsonl --config <リポジトリ>/config/default.toml --step keystroke --rule m003 --sweep-limit 1 --out <out>/eval/<設定>` を付ける）:
    - `base`: `--counting eng --punct attach --threshold-nats 3.0 --hold 3`
    - `threshold-4.0`: `--counting eng --punct attach --threshold-nats 4.0 --hold 3`
    - `threshold-5.0`: `--counting eng --punct attach --threshold-nats 5.0 --hold 3`
    - `threshold-6.0`: `--counting eng --punct attach --threshold-nats 6.0 --hold 3`
    - `hold-4`: `--counting eng --punct attach --threshold-nats 3.0 --hold 4`
    - `stable-2`: `--counting stable:2 --punct attach --threshold-nats 3.0 --hold 3`
    - `stable-3`: `--counting stable:3 --punct attach --threshold-nats 3.0 --hold 3`
  - `scripts/log-table.sh EVAL_DIR` は `EVAL_DIR/<設定>/run.json` を上の 7 つの順に読む。
- 実行するバイナリ: 環境変数 `TACITYPE_BIN` があればそのコマンドを使い（テストのスタブ用）、なければリポジトリで `cargo build --release --locked` してから `target/release/tacitype` を使う。
- N3（judgment）— Must not: 記録・タスクの Log・返答に、ログや確定文字列の本文を引く。Detail: 記録と Log に件数・率以外の文字列がないかを見る。→ 標準出力と `table.md` には Interface contract の行だけを出し、ログ・コーパス・確定文字列の本文や文ごとの行を出さない。
- N5（judgment）— Must not: エージェントが作者のログ・その派生物を読んで測る。Detail: 測定は作者が手順を流し、集計だけが記録に入っているかを見る（E7）。→ テスト・開発で作者の置き場や既定の書き出し先を使わない。テストは必ず一時ディレクトリの `--log-dir`・`--out` を渡し、子プロセスの `XDG_STATE_HOME` も一時ディレクトリにする（Verify の環境の `TACITYPE_CACHE`・`XDG_CACHE_HOME` は変えない。`scripts/fetch-assets.sh` がキャッシュ済みの資産をそこから使うため）。
- N4（judgment）— Must not: 区間が重なるのに既定値を変える。Detail: 判断が E5 の規則どおりかを、記録の数字で見る。→ 判定の境界（下のテスト）を固定する。
- テスト `tests/measure_log.rs`: 資産なしで、
  - log-table: 一時ディレクトリに 7 つの `run.json`（Interface contract「eval の CLI と出力」の形の作った値）を置いて流し、(a) 基準 1999 件 → 全設定 `量が足りない`・`判断: 判断できない（量が足りない）`、(b) 基準 2000 件・ある設定 1499 件で区間が離れている → その設定は `量が足りない`、(c) 基準 2000 件・設定 1500 件で区間の上端が基準の下端と等しい → `差は言えない`、ほかに候補がなければ `判断: 変えない（差は言えない）`、(d) 区間が離れた候補が 2 つで `lag_keys_mean` が小さいほうが `候補（選択）`・`判断: 変える（<その設定>）`、`lag_keys_mean` が同じなら `lag_keys_median`、さらに同じなら表の並びで決まる、(e) `early_flushed` 0（区間 null）の行は `-` で `量が足りない`、(f) 見積もりの行（基準の `early_flushed` が 0 なら `-`）、(g) `run.json` が 1 つ欠けると終了コード 1、を固定する。表の見出しの行と 7 行の順を文字列で固定する。
  - measure-log: `TACITYPE_BIN` に、受けた引数を一時ファイルに書き、import-log・prep・eval の出力（`import-summary.json`、`corpus.jsonl` と要約、各点の `run.json`）を作った値で書くスタブのスクリプトを渡して流し、(h) 7 点の eval に Interface contract の引数が渡ること、(i) 標準出力が Interface contract の形で、`<out>/table.md` と同じであること、(j) 同じ入力で 2 回流すと `table.md` が同じこと（E7）、(k) `--out` がこのリポジトリの中なら終了コード 2 で何も作らないこと（E10）、(l) スタブの eval が失敗すると 0 以外で終わること、(m) サブコマンドの出力（スタブが標準出力に書いた目印の文字列）が端末の標準出力に出ないこと、を固定する。
  - 資産が要る 1 件（`#[ignore = "needs assets"]`）: 作った中立の文の sekkai のログ（README の「tacitype import-log」の節の「ログの例」と同じ形。tests/import_log_cli.rs の作り方を参考に）を一時ディレクトリに作り、本物の tacitype（`TACITYPE_BIN` なし）で measure-log を流して、7 行の表と `判断: 判断できない（量が足りない）` が出て終了コード 0 であることを見る（LESSONS 006・008: 作者に渡す行を一度流す）。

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
- 【測定の標準出力の形（T002 が定義し、T003 が使う）】
- `scripts/measure-log.sh` の標準出力（と `<out>/table.md`）は次の行だけで、この順:

```text
tacitype: <40 桁の rev>[ (dirty)]
sekkai: <40 桁の rev>
ログ: ファイル <files> / 行 <lines> / 段落 <paragraphs> / 流した文節 <flushes>
代理指標: erased_rate <率> / partly_erased_rate <率>
文: <base の run.json の sentences>

| 設定 | counting | punct | threshold_nats | hold | sentences | early_flushed | early_wrong | 誤確定率 | 誤確定率 95% 区間 | 早期確定率 | 早期確定率 95% 区間 | lag_keys_mean | lag_keys_median | lag_keys_p95 | forced_flush_share | 判定 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | eng | attach | 3.0 | 3 | … | 基準 |
| threshold-4.0 | … |
| threshold-5.0 | … |
| threshold-6.0 | … |
| hold-4 | … |
| stable-2 | … |
| stable-3 | … |

判断: <判断>
基準 2000 件までのおよその文数: <整数か ->
```

  `ログ:`・`代理指標:` の値は import-log の `import-summary.json` の `files`・`lines`・`paragraphs`・`flushes`・`erased_rate`・`partly_erased_rate`。空行より下（表・`判断:`・見積もりの行）は `scripts/log-table.sh` の標準出力そのもの。
- 表の値の書き方: 率は百分率で小数 2 桁（`4.12%`）、区間は `0.64% – 4.16%`（前後に空白のある en dash、`wilson_line` と同じ）、`threshold_nats` は小数 1 桁（`3.0`）、`hold`・件数・`lag_keys_median`・`lag_keys_p95` は整数、`lag_keys_mean` は小数 2 桁、`forced_flush_share` は百分率で小数 2 桁、null は `-`。
- 判定の列の値: `base` の行は `基準`、ほかは `量が足りない`・`差は言えない`・`候補`・`候補（選択）` のどれか。
- 規則: 基準が門を通るのは `base` の `early_flushed` が 2000 以上のとき。設定が門を通るのは、基準が門を通り、その設定の `early_flushed` が 1500 以上のとき（通らなければ `量が足りない`）。門を通った設定のうち、その誤確定率の区間の上端が基準の誤確定率の区間の下端より小さい（丸める前の値。等しいときは候補にしない）ものが `候補`、そうでなければ `差は言えない`。候補のうち `lag_keys_mean` がいちばん小さいもの（同じなら `lag_keys_median`、`lag_keys_p95`、表の並びの順。null はいちばん大きいとみなす）が `候補（選択）`。
- `判断:` の行は次のどれか 1 つ: `判断: 変える（<設定>）`（候補があるとき。`<設定>` は `候補（選択）` の行の名前）、`判断: 変えない（差は言えない）`（候補がなく、門を通った設定が 1 つ以上あるとき）、`判断: 判断できない（量が足りない）`（門を通った設定がないとき）。
- 見積もりの行の整数は、`base` の `early_flushed` が 1 以上なら `ceil(2000 × sentences ÷ early_flushed)`（`base` の値）、0 なら `-`。

## Intent coverage

- SC1
- SC2
- SC4

## Acceptance criteria

1. `scripts/measure-log.sh` が import-log → prep → 7 点の eval を Interface contract の引数で回し、標準出力と `<out>/table.md` に Interface contract「測定の標準出力の形」の行だけを出す（sekkai M009 SC1・E3・E4）。
2. 同じログ・同じ版から 2 回流すと同じ `table.md` が出る（E7）。
3. `scripts/log-table.sh` の判定と `判断:` の行が Interface contract の規則どおりで、門の境界（1999/2000・1499/1500）、区間が接する場合、0 件、選択の順がテストで固定されている（SC2・E5・E1・N4）。
4. ログが少ないときも止めずに件数と区間を出し、`判断: 判断できない（量が足りない）` と見積もりの行を出す（E1）。
5. 書き出し先が git のリポジトリの中なら終了コード 2 で何も作らない。サブコマンドの出力（コーパスの文が混ざりうるもの）は `<out>/run-logs/` に入り、標準出力には出ない（SC4・E10・N3）。
6. 資産つきのテストで、作った中立のログから本物の tacitype で手順が通り、7 行の表と判断の行が出る（作者に渡す行を一度流した証拠。LESSONS 006・008）。

## Verify

```bash
export XDG_STATE_HOME="$(mktemp -d)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release --test measure_log -- --include-ignored --test-threads=1 && bash -n scripts/measure-log.sh && bash -n scripts/log-table.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-12-02 — created by planner
- 2026-12-02 — build_T002 implemented: `scripts/log-table.sh EVAL_DIR`（7 つの run.json を表の順に検査し、ない・形が違うものは 1 行で終了コード 1。jq が丸める前の数で門 2000/1500・区間の上端 < 基準の下端・選択の順 mean→median→p95→表の順（null は infinite）・判断・見積もり ceil を整数演算で決め、TSV で渡した値を awk（LC_ALL=C の printf）が表示だけ丸める）。`scripts/measure-log.sh [--log-dir DIR] [--out DIR]`（--out の既定は Approach どおり。書き出し先の字面の絶対パスと realpath の両方で祖先に `.git` があれば終了コード 2 で何も作らない。使い方の誤りも 2。rev は `git rev-parse HEAD`＋`status --porcelain --untracked-files=no` が空でなければ ` (dirty)`、sekkai は Cargo.toml の rev が 1 つであることを確かめる。TACITYPE_BIN がなければ `cargo build --release --locked`（出力は run-logs/build.txt）。import-log → prep（`--romaji <repo>/config/romaji.tsv` を明示）→ 7 点の eval（各 eval の前に `<out>/eval/<設定>` を消す）、出力は `<out>/run-logs/<段階>.txt`、進みは `measure-log: ` の行、失敗はその run-logs のパスを出して終了コード 1。table.md は一時ファイル＋mv、標準出力は table.md の中身）。`代理指標:` の率は表と同じ百分率小数 2 桁で出す（例 `erased_rate 20.00%`）。テスト tests/measure_log.rs: log-table (a)〜(g) と表の見出し・行の形、measure-log はスタブで (h)〜(m)（--log-dir なしで import-log に渡さないこと、別の git リポジトリ・相対パスの拒否も）、資産つき 1 件は sekkai_log で作った中立の 9 行のログを本物の tacitype で流す。
- 2026-12-02 — build_T002 Verify（task の Verify そのまま）: exit 0。measure_log 15 passed（--include-ignored、本物の tacitype の 1 件を含む）、bash -n 2 本 ok、check-privacy（generated）すべて ok。作者のログ・キャッシュは読んでいない（テストは一時ディレクトリの --log-dir・--out と XDG_STATE_HOME）。
- 2026-12-02 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
      Finished `release` profile [optimized] target(s) in 12.31s
     Compiling bitflags v2.13.2
     Compiling rustix v1.1.6
     Compiling getrandom v0.4.3
     Compiling linux-raw-sys v0.12.1
     Compiling fastrand v2.5.0
     Compiling once_cell v1.21.4
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling tempfile v3.27.0
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t002-verify)
      Finished `release` profile [optimized] target(s) in 6.24s
       Running tests/measure_log.rs (target/release/deps/measure_log-d59a3f2824cbe4cf)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
