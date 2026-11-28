---
id: T003
title: 右の読みの 2 案を Tatoeba の部分集合で測り、U1 の規則で right_reading の既定を決めて記録する
wave: 1
deps: [T002]
status: done
agent: build_T003
base: 58aa1fe4ea0038b465a385f72b4806b6f39900cc
worktree: null
task_branch: null
files:
  - config/default.toml
  - src/sim/config.rs
  - docs/public-corpus.md
  - tests/right_reading_doc.rs
---

# T003 — 右の読みの 2 案を Tatoeba の部分集合で測り、U1 の規則で right_reading の既定を決めて記録する

## Context

SYNTHESIS User rulings U1：「右の読みは 2 案を wave 1 で測って決める」。新規則で判定に使う右の読みを、`right_reading = "preedit"`（preedit 全体、打ちかけの読みを含む）と `"completed"`（入りきった最後の正解文節の終わりで切る）の両方で、Tatoeba の部分集合（`--sweep-limit 500` と同じ先頭 500 採用文）で走らせ、誤確定率の低いほうを既定にする。Wilson 区間が重なって差が言えなければ、速い `preedit` を既定にする。もう一方は選択肢として残し、docs/public-corpus.md に両方の部分集合の値を載せる（SYNTHESIS § 新規則での判定に使う右の読み、§ For the planner Wave-1 blocker 2）。samples の値は試作の値（早期確定 74、誤確定 1、`reeval_p95_ms` 49.65、`main_elapsed_s` 34.56）と並べる。部分集合の実行は task Verify に入れず、このタスクの記録とする。

## Approach

- 入力は M002 と同じ Tatoeba 5000 行：リポジトリ外のディレクトリ `D`（例 `~/.cache/tacitype/corpus/tatoeba`、M002 で取得済みならキャッシュを再利用）で `scripts/fetch-tatoeba.sh --out "$D"` → 標準出力の `bz2_sha256` が固定値 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373`、`text_sha256` が M002 と同じ `9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb` であることを確かめる → `target/release/tacitype prep "$D/tatoeba-jpn-5000.txt" --out "$D/prep/corpus.jsonl"`。
- 部分集合：`--sweep-limit 500` が使うのと同じ「採用後の先頭 500 文」。eval の主設定は常に全文なので、その 500 文をリポジトリ外のファイル（例 `$D/prep/head500.jsonl`）に切り出す。切り出し方（除外された文の扱いを含む）と、両案で同じ文の集合であることの確かめ方は coder が決め、Log と文書に書く。
- 実行：同じ部分集合で `target/release/tacitype eval --corpus <部分集合> --right-reading preedit --out "$D/m003-rr-preedit"` と `--right-reading completed --out "$D/m003-rr-completed"`（どちらも既定の `rule = "m003"`・打鍵単位）。samples でも両案の `eval` を走らせる（`--out out/…`、コミットしない）。出力・前処理 JSONL・ログはすべてリポジトリ外か `out/` で、コミットしない。文書に例文の本文を引用しない（INTENT N1）。
- 比べる値：誤確定率と Wilson 95 % 区間（`tacitype::eval::metrics::wilson_95`）・早期確定数と率・誤確定数・文末正解率・強制的に流れた割合・`reeval_p95_ms`・`main_elapsed_s`（と測定時の負荷の有無、`uptime` などで記録）。決定の規則（U1）：両案の Wilson 区間が重ならない（一方の上限 < 他方の下限）ときだけ誤確定率の低いほう、重なるなら `preedit`。
- 決めた既定を `config/default.toml` の `right_reading` と `src/sim/config.rs` の `RightReading` の `#[default]` の両方に書く（設定ファイルにキーがないときと既定の設定ファイルで同じになる）。T002 の暫定値 `preedit` のままなら、そのまま残す。他の既定値は変えない。
- docs/public-corpus.md に Interface contract の節を足す。表の値は eval の出力（`metrics.csv`・`run.json`）から写し、丸める場合は元の値から決まる桁で書く。部分集合の結果を全文の結果のように書かない（使った文数を見出しの近くに書く）。正解の文節境界で数えていること、`completed` では推論の右端も正解境界で切ること（IME が知り得ない近似、INTENT N3）を節の中に 1 行書く。既存の M002 の節と `## 要約の表` は変えない（T005 が書き直す）。既存の `tests/public_corpus_doc.rs` が通るままにする。
- `tests/right_reading_doc.rs`（普通の `#[test]`、資産なし）は、この節の表を読み、両案の文数が同じで 500 以下であること、早期確定数・誤確定数から `wilson_95` で区間を計算し直して文書の値（書いた桁）と一致すること、U1 の規則で選ばれる案が `既定:` 行と一致すること、`config/default.toml` の `right_reading` と、`right_reading` を書かない設定を `SimConfig` として読んだときの値（`#[default]`）がその案と一致することを確かめる。
- 速度の停止規則（INTENT § Constraints の文言どおり）：「速度実測が README 値の 2 倍以上遅い」とき（`tacitype bench --model xsmall` の比が 2.0 以上）だけ止めて NEEDS-ORCHESTRATOR で報告する。再評価時間 p95（目安 50 ms）と所要時間は所見として実測をそのまま記録し、止める理由にしない（LESSONS.md 002 行）。
- 早期確定が少なく区間が広いのは想定内（500 文で区間が重なれば規則どおり `preedit`）。行数を増やして測り直さない（部分集合での比較は U1 の指定）。

## Interface contract

- 【規則の設定と CLI（T002 が定義、T003・T004 が使う）】
- `src/sim/config.rs`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Rule { #[default] M003, M002 }`（TOML・CLI の値は `m003`・`m002`）と、同じ derive の `pub enum RightReading { #[default] Preedit, Completed }`（値は `preedit`・`completed`）。どちらも `crate::sim::Rule`・`crate::sim::RightReading` として公開
- `SimConfig` に `#[serde(default)] pub rule: Rule` と `#[serde(default)] pub right_reading: RightReading` を足す（TOML のトップレベルのキー `rule`・`right_reading`、省略時はそれぞれの `#[default]`）。`run.json` の `config` に両方が載る。`metrics.csv` の列には入らない
- `config/default.toml`: トップレベルに `rule = "m003"` と `right_reading = "<既定>"` の行（T002 の時点では `"preedit"`、T003 が測定で決めた値に直す）
- `src/cli.rs`: `SimArgs`・`EvalArgs`・`LearnArgs` のそれぞれに `#[arg(long, value_enum)] pub rule: Option<crate::sim::Rule>` と `#[arg(long, value_enum)] pub right_reading: Option<crate::sim::RightReading>`（設定ファイルの値を上書きする）。コマンド: `tacitype sim|eval|learn [--rule m003|m002] [--right-reading preedit|completed] …`（既存の引数と既定値はそのまま）
- 【右の読みの 2 案の節（T003 が定義、T005 が残す）】
- `docs/public-corpus.md` の見出し `## 右の読みの 2 案（部分集合）` の下に、`| key | preedit | completed |` の表（1 行 1 項目）。key は少なくとも `sentences`・`gold_bunsetsu`・`early_flushed`・`early_wrong`・`early_commit_rate`・`misdecision_rate`・`wilson_lo`・`wilson_hi`・`final_accuracy`・`forced_flush_share`・`reeval_p95_ms`・`main_elapsed_s`（率は百分率で書くか小数で書くかを表の直前の 1 行で示す）。表の後に `既定: preedit` か `既定: completed` の 1 行
- T005 は docs/public-corpus.md を書き直すとき、この見出し・表・`既定:` 行を値を変えずに残す（位置は動かしてよい）。`tests/right_reading_doc.rs` は T005 の後も通る

## Intent coverage

- None

## Acceptance criteria

1. 両案（`preedit`・`completed`）が Tatoeba の同じ部分集合（`--sweep-limit 500` と同じ先頭 500 採用文、M002 と同じ sha256 の入力）で完走し、使ったコマンド・入力の sha256・部分集合の作り方・各案の `metrics.csv` の主な値・`main_elapsed_s`・測定時の負荷が Log にある。task Verify はこの実行を含まない。
2. docs/public-corpus.md に `## 右の読みの 2 案（部分集合）` の節があり、Interface contract の表と `既定:` 行、使った文数、samples での両案の値と試作の値（早期確定 74、誤確定 1、`reeval_p95_ms` 49.65、`main_elapsed_s` 34.56）の並び、正解境界で数える近似の 1 行がある。例文の本文の引用はない。
3. 既定は U1 の規則どおり（Wilson 区間が重ならないときだけ誤確定率の低いほう、重なれば `preedit`）で、`config/default.toml` の `right_reading` と `RightReading` の `#[default]` がその案になっている。他の既定値は変わらない。
4. `tests/right_reading_doc.rs` が表の Wilson 区間の再計算、文数、U1 の規則による選択と `既定:` 行・`config/default.toml`・`#[default]` の一致を確かめて通る。既存の `tests/public_corpus_doc.rs` と `tests/default_config.rs` も通る。
5. 部分集合の出力・前処理 JSONL はリポジトリに入らない（`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` が ok）。

## Verify

```bash
CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'test -f tests/right_reading_doc.rs && grep -q "^## 右の読みの 2 案（部分集合）" docs/public-corpus.md && grep -q "^right_reading = " config/default.toml && cargo test --locked --release && cargo test --locked --release --test right_reading_doc --test public_corpus_doc --test default_config && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: no

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T003 (coder): 実装と測定。
  - 入力: `D=~/.cache/tacitype/corpus/tatoeba`。`scripts/fetch-tatoeba.sh --out "$D"` → ok (cached)、`bz2_sha256 2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373`、`text_sha256 9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb`、lines 5000（M002 と同じ）。`target/release/tacitype prep "$D/tatoeba-jpn-5000.txt" --out "$D/prep/corpus.jsonl"` → 採用 5144、除外 496（disallowed_char 496）、正解文節 26149。`corpus.jsonl` sha256 `175023fb5b26afd007ec700c006ce9d7b335e6d4ae7a2a5f0a74fb508e96b7a7`（作り直す前の M002 のファイルと一致）。
  - 部分集合: `head -n 500 "$D/prep/corpus.jsonl" > "$D/prep/head500.jsonl"`（prep は採用文を 1 行 1 文・入力順に書き、除外文は含まないので、`sweep_sentences(&sentences, 500)` = `&sentences[..500]` と同じ集合）。`cmp` で先頭 500 行と一致を確認。要約 `head500.summary.json` は全文の要約の写しで `sentences` だけ 500（除外件数 496 は全文の prep の値、比較の指標に入らない）。head500.jsonl sha256 `9a42c84d068e5f65e5c07ef6539eee025ba43b1ecd8c3192573313070396181c`。両案は同じファイルを読み、両 `run.json` の sentences 500・steps 17177、`metrics.csv` の gold_bunsetsu 2104 が一致。
  - コマンド（直列、バックグラウンド、GNU time）: `target/release/tacitype eval --corpus "$D/prep/head500.jsonl" --right-reading preedit --out "$D/m003-rr-preedit"`、同 `--right-reading completed --out "$D/m003-rr-completed"`（既定 rule m003・keystroke・sweep-limit 500）。両方 exit 0。
  - preedit: early_flushed 243、early_wrong 4、early_commit_rate 0.11549、misdecision_rate 0.01646（Wilson 0.64–4.16 %）、final_accuracy 0.88973、forced_flush_share 0.88451、reeval_p95_ms 33.174、main_elapsed_s 118.75、elapsed_s 354.99、壁時計 5:55.00、CPU 601 %、max RSS 468 MB。負荷: 開始 17:46:24 loadavg 3.46/6.69/7.23、終了 17:52:19 6.83/7.09/7.26（16 論理 CPU）。
  - completed: early_flushed 217、early_wrong 4、early_commit_rate 0.10314、misdecision_rate 0.01843（Wilson 0.72–4.64 %）、final_accuracy 0.88973、forced_flush_share 0.89686、reeval_p95_ms 63.767、main_elapsed_s 208.30、elapsed_s 456.64、壁時計 7:36.66、CPU 576 %、max RSS 563 MB。負荷: 終了 17:59:56 loadavg 7.45/8.07/7.77。
  - U1: 区間が重なる（0.72 < 4.16）→ 既定 `preedit`（T002 の暫定値のまま）。`config/default.toml` の `right_reading = "preedit"` と `RightReading` の `#[default] Preedit` は値を変えず、コメントだけ測定の根拠に更新。他の既定値は不変。
  - samples（`tacitype prep samples`、out/prep/corpus.jsonl sha256 `465ddfc3de2eaee32ac496d31f72c665635cc983535889722477b20b67dfcd54`; `eval --right-reading preedit|completed --out out/m003-rr-*`、コミットしない）: preedit 早期確定 77・誤確定 1・p95 52.558・main_elapsed_s 43.08、completed 72・1・39.731・37.75（試作 74・1・49.65・34.56）。負荷 18:00:08 loadavg 7.63 → 18:03:29 8.18。
  - 速度の停止規則: 測定後 `tacitype bench --model xsmall` 平均 3.450 ms、README 3.4 ms 比 1.015 < 2.0 → 停止しない。p95・所要時間は所見として docs に記録。
  - docs/public-corpus.md に `## 右の読みの 2 案（部分集合）`（表・`既定: preedit`・文数・samples と試作の並び・正解境界の近似の行）を `## 所見` の前に追加。既存の M002 の節と `## 要約の表` は不変。例文の本文は引用なし。tests/right_reading_doc.rs を追加（4 テスト）。
  - Verify: 実行して exit 0（cargo test --locked --release 全件 ok、right_reading_doc 4 passed・public_corpus_doc・default_config ok、check-privacy すべて ok）。check-docs も ok。sweet-ime は未変更。
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
       Running tests/right_reading_doc.rs (target/release/deps/right_reading_doc-939f162a953b5c87)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
       Running tests/sim_flush_rule.rs (target/release/deps/sim_flush_rule-8dd9603818649bcb)
       Running tests/sim_flush_samples.rs (target/release/deps/sim_flush_samples-01dedf06ae6437b8)
       Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-9471db18e0e28997)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-5b53a7f5800b4727)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-63f572cad039a699)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/default_config.rs (target/release/deps/default_config-fc5a60394af5ff9e)
       Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-efaef4ec4f59f0b9)
       Running tests/right_reading_doc.rs (target/release/deps/right_reading_doc-939f162a953b5c87)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
