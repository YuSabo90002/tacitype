---
id: T005
title: 公開例文（Tatoeba）で主設定と文節単位を測り docs/public-corpus.md に集計値を記録する
wave: 2
deps: [T003, T004]
status: done
agent: build_T005
base: c1165114acb7b7c2d54907636d0637cb4b94b994
worktree: null
task_branch: null
files:
  - docs/public-corpus.md
  - tests/public_corpus_doc.rs
---

# T005 — 公開例文（Tatoeba）で主設定と文節単位を測り docs/public-corpus.md に集計値を記録する

## Context

SC4：Tatoeba の日本語文（固定スナップショット）をリポジトリ外に取得し、1 行 1 文に変換して `prep` に渡し、主設定（打鍵単位）での `eval` の結果を `docs/public-corpus.md` に記録する。記録する項目は入力ファイルの sha256、採用文数と除外文数（理由別）、正解文節数、早期確定数、早期確定率、誤確定率とその 95% 信頼区間（Wilson）、確定遅れ打鍵数、実行時間、M001 方式（文節単位）との比較。早期確定が 600 文節に満たない場合は結論を書かずに「件数不足」と記し（E9）、区間の上限が 0.5% 以上なら「0.5% 未満とは言えない」とそのまま書く（E8）。SC5：主設定の eval を早期確定 600 以上が得られる文数で走らせ、所要時間を記録する。主設定の規模は `scripts/fetch-tatoeba.sh` の既定 `--lines 5000`（採用は約 4,700 文、20 分前後の見込み）で、600 に届かなければ `--lines` を増やして（例 10000）作り直して走らせ直し、使った行数を書く（SYNTHESIS § 主設定の規模、Confidence low）。比較の掃引は `--sweep-limit 500`（既定）の部分集合で、その文数を書く。

## Approach

- 実行の手順（coder が行う。通信は `scripts/fetch-tatoeba.sh` の取得だけ）：リポジトリ外のディレクトリ `D`（例 `~/.cache/tacitype/tatoeba`）に `scripts/fetch-tatoeba.sh --out "$D"` → `target/release/tacitype prep "$D/tatoeba-jpn-5000.txt" --out "$D/prep/corpus.jsonl"` → `target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --out "$D/eval-keystroke"`（主設定、`--sweep-limit 500`）→ 同じコーパスで `--step bunsetsu --out "$D/eval-bunsetsu"`（M001 方式との比較）。前処理 JSONL・ログ・誤確定一覧・`out/` の中身はリポジトリに入れない。文書に載せるのは集計値だけで、例文の本文は 1 文も引用しない（INTENT N1・SC8）。docs/public-corpus.md に再現の手順としてこのコマンド列を書く。
- 文書の値は eval の出力（`metrics.csv`・`exclusions.csv`・`run.json`・標準出力の要約）と `fetch-tatoeba.sh` の標準出力から写す。手で丸めた値は、元の値（CSV の丸めない値）から決まる桁で書く。
- docs/public-corpus.md には機械で読める要約の表（固定の見出しと項目名、1 行 1 項目）を置き、`tests/public_corpus_doc.rs` がそれを読む。項目名と表の形は coder が決め、テストと文書で揃える。最低限の項目：取得 URL、元サーバーの Last-Modified（`Sat, 31 Oct 2026 06:41:22 GMT`）、bz2 の sha256、変換後テキストの sha256、取得行数（`--lines`）、採用文数、除外文数と理由別内訳、正解文節数、早期確定数、誤確定数、早期確定率、誤確定率、誤確定率の Wilson 95% 区間、確定遅れ打鍵数（平均・中央値・p95）、強制で流れた割合、再評価時間 p95、主設定の実行時間（`run.json` の `main_elapsed_s` と `elapsed_s`）、掃引に使った文数と上限、結論、の主設定の列と、文節単位の列（同じ項目のうち該当するもの）。
- 結論の書き方（SC4・E8・E9、SYNTHESIS § Settled）：早期確定が 600 未満なら「件数不足」と記し、方式についての結論は書かず、SC4 の文言どおり「0.5% 未満とは言えない」と添える（「0.5% 未満」とは書かない）。600 以上で区間の上限が 0.5% 以上なら「0.5% 未満とは言えない」。上限が 0.5% 未満のときだけ「0.5% 未満」と書ける。
- 所見として書くこと：保留は正解文節の数で数えている（実際の IME は文節の区切りを知らないので楽な側の近似）こと、samples で判定回数・打鍵数で数えた場合の値（誤確定率 8.6 %／8.7 %／10.2 %）、打鍵単位では M001 の既定値のまま誤確定率が上がること（打ちかけの末尾の文節での決定）と部分集合の掃引（閾値・保留・右文脈・読点）の結果、E2 の場面（文節をまたぐ「っ」）が prep の綴り（`xtu`）のため実データで 0 件であること、zenz v3.1 の学習データと Tatoeba の重なりは一次資料で確認できず「不明（ありうる）」であること、Tatoeba は短く翻訳調・教科書調の文が多いこと、`out/` の大きさ（`du`）と、測れたなら最大常駐メモリ。出典：Tatoeba（https://tatoeba.org）、ライセンス CC BY 2.0 FR、取得 URL と sha256、本文は同梱しないこと。
- 判断の禁止（INTENT N2、judgment）：「公開例文での数字が、ユーザー本人の文章での結果や方式の最終結論として書かれる」ことをしない。docs/public-corpus.md で、他人の書いた代わりのコーパスでの値であること、学習効果は測っていないこと、本人の文章での測定は未了であることが明記されているかをレビューが見る。
- 判断の禁止（INTENT N8、judgment）：「部分集合で走らせた掃引の結果を、全文での結果のように見せる」ことをしない。掃引の表には「掃引は先頭 N 文」と使った文数を見出しの近くに書き、主設定（全文）の数字の表と分けて置く。
- 速度の停止規則（INTENT § Constraints）：主設定の再評価時間 p95 が 50 ms 以上、または判定 1 回の時間が M001 の README 値の 2 倍以上になったら、文書に書く前に止めて NEEDS-ORCHESTRATOR で報告する。早期確定 600 に届かないまま行数を増やしても実行時間が数時間を超える見込みになったら、件数不足のまま記録してよいかを NEEDS-ORCHESTRATOR で尋ねる。
- `tests/public_corpus_doc.rs`（普通の `#[test]`、資産なし）は文書の要約の表を読み、`tacitype::eval::metrics::wilson_95` で早期確定数・誤確定数から区間を計算し直して文書の値（書いた桁）と一致すること、結論の文言が E8・E9 の規則に合っていること、bz2 の sha256 が `scripts/fetch-tatoeba.sh` の固定値（ファイルから読む）と一致すること、変換後テキストの sha256 が 64 桁の 16 進であること、採用文数＋除外文数＝取得行数のような件数の整合（prep が文を分けるので、成り立つ式は coder が実データで確かめて選ぶ）、早期確定率＝早期確定数÷正解文節数、文節単位の比較の行と掃引の文数があること、N2 の 3 点（代わりのコーパス・学習効果未測定・本人の文章未測定）と「CC BY 2.0 FR」「不明」の記述があることを確かめる。

## Interface contract

- 【eval の出力と掃引上限（T004 が定義）】
- `src/cli.rs`: `EvalArgs` に `#[arg(long, default_value_t = 500, value_parser = clap::value_parser!(u64).range(1..))] pub sweep_limit: u64` を足す。コマンド: `tacitype eval [--corpus …] [--config …] [--model …] [--step …] [--romaji …] [--sweep-limit N] [--out out/eval]`
- `src/eval/metrics.rs`: `pub const METRICS_HEADER_KEYSTROKE: &str`＝`METRICS_HEADER` の後に `,step,lag_keys_mean,lag_keys_median,lag_keys_p95,forced_flush_share,mean_preedit_kana,mean_preedit_keys`。打鍵単位の `metrics.csv`（eval）と `compare.csv`（learn）はこのヘッダーで、`step` の値は `keystroke`。文節単位はヘッダー・列とも `METRICS_HEADER`（M001）のまま
- 列の定義: `lag_keys_mean`・`lag_keys_median`・`lag_keys_p95` は全正解文節（強制で流れたものを含む）の `chars_flushed_step - complete_step` の平均（f64）・nearest-rank 中央値・nearest-rank p95。`forced_flush_share` は `forced_flushed / gold_bunsetsu`。`mean_preedit_kana`・`mean_preedit_keys` は全打鍵ステップの `preedit_chars`・`preedit_keys` の平均。打鍵単位の既存の `mean_preedit_chars`・`reeval_p95_ms` は `judged == Some(false)` の行を除いて数える。分母 0 は空欄
- `src/eval/metrics.rs`: `pub fn wilson_95(k: u64, n: u64) -> Option<(f64, f64)>`（Wilson の 95% 区間、z = 1.959963984540054。`n == 0` なら `None`。下限・上限は 0..=1 に収める）
- eval の `run.json`: sim の `run.json` のキー（`config`・`model`・`cpu`・`sentences`・`steps`）に加え、`"elapsed_s"`（eval 全体の経過秒、f64）、`"main_elapsed_s"`（主設定の実行の経過秒、f64）、`"sweep": {"limit": N, "sentences": 掃引に使った文数}`。`metrics.csv` と `run.json` は eval の最後に一時名から改名して書く
- eval の標準出力の要約: `掃引: 先頭 {sentences} 文（上限 {limit}）` の行と `誤確定率の 95% 区間（Wilson）: {lo} – {hi}` の行（百分率、小数 2 桁。早期確定 0 件なら `-`）。標準エラー: 主設定の進捗 `eval: main {i}/{n} 文`（100 文ごとと最後）

- 【公開例文の取得・変換スクリプト（T003 が定義）】
- コマンド: `scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input <FILE.tsv.bz2>]`（devShell の中で実行。`--lines` の既定は 5000、N ≥ 1）
- 取得元（固定）: `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`、期待する sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373`（環境変数 `TACITYPE_TATOEBA_SHA256` はテスト専用の置き換え）
- 出力: `<DIR>/jpn_sentences.tsv.bz2`（`--input` のないとき取得したもの）と `<DIR>/tatoeba-jpn-<N>.txt`（3 列目をファイル順に先頭 N 行、1 行 1 文、UTF-8、LF）。`<DIR>` がリポジトリの作業ツリーの内側なら非 0 で何も書かない
- 標準出力（この順の 4 行）: `bz2_sha256 <64 桁の16進>`、`text_sha256 <64 桁の16進>`、`lines <書いた行数>`、`text <テキストの絶対パス>`
- 失敗: sha256 不一致、3 列でない行・2 列目が `jpn` でない行（行番号を示す）、`--out` がない・リポジトリ内、`--lines` が 1 未満は非 0 で、テキストを書かない（前回のテキストは消さない）

## Intent coverage

- SC4
- SC5

## Acceptance criteria

1. (SC4) `docs/public-corpus.md` に、主設定（打鍵単位）の eval の結果として入力ファイル（bz2 と変換後テキスト）の sha256、採用文数と除外文数（理由別）、正解文節数、早期確定数、早期確定率、誤確定率とその Wilson 95% 区間、確定遅れ打鍵数（平均・中央値・p95）、実行時間、M001 方式（`--step bunsetsu`）との比較が、取得・変換・評価の再現手順のコマンドとともに載る。結論は SC4・E8・E9 の規則どおり（600 未満は「件数不足」と「0.5% 未満とは言えない」、上限 0.5% 以上は「0.5% 未満とは言えない」、「0.5% 未満」と書けるのは 600 以上かつ上限 0.5% 未満のときだけ）。
2. `tests/public_corpus_doc.rs` が文書の要約の表を読み、Wilson 区間を `wilson_95` で計算し直して一致すること、結論の文言の規則、bz2 の sha256 が `scripts/fetch-tatoeba.sh` の固定値と一致すること、件数と率の整合、比較と掃引の文数の記載、N2 の 3 点と出典（Tatoeba・CC BY 2.0 FR）と zenz の重なり「不明」の記述を確かめる。
3. (SC5) 主設定の eval が公開例文の規模（早期確定 600 以上が得られる行数。届かなかった場合はその旨と使った最大の行数）で完走し、その所要時間（`main_elapsed_s`・`elapsed_s`）と使った文数・行数、掃引の文数（先頭 N 文）が docs/public-corpus.md に記録される。
4. 例文の本文・前処理 JSONL・ログ・誤確定一覧・eval の出力はリポジトリに入らない（`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` が ok）。文書に例文の本文の引用がない。
5. 所見として、保留を正解文節の数で数える近似、打鍵単位での誤確定率の悪化と部分集合の掃引の結果、E2 の場面が実データで 0 件であること、Tatoeba の文体の偏り、`out/` の大きさが書かれる。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -s docs/public-corpus.md && test -f tests/public_corpus_doc.rs && cargo test --locked --release --test public_corpus_doc && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: no

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T005 measurement (outputs outside the repo under ~/.cache/tacitype/corpus/tatoeba; nothing committed, no sentence text quoted): `scripts/fetch-tatoeba.sh --out ~/.cache/tacitype/corpus/tatoeba` reused the cached bz2 (bz2_sha256 2aa65d2d…f373 = pin, text_sha256 9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb, lines 5000). prep: 5000 lines → 5640 split sentences, adopted 5144 (gold bunsetsu 26149), excluded 496 (all disallowed_char). E2 check on corpus.jsonl: 0 bunsetsu keys end in a consonant (no cross-bunsetsu っ), 12 end in `xtu`.
  - keystroke (main, `--step keystroke --sweep-limit 500`): early 1730, wrong 138, early_commit_rate 6.62 %, misdecision 7.98 % (Wilson 6.79 %–9.35 %), final_accuracy 79.64 %, forced share 93.38 %, lag keys mean 21.94 / median 19 / p95 61, mean preedit 15.00 chars (judged) / 14.35 kana / 25.15 keys, **reeval_p95_ms 119.409**, main_elapsed_s 4135.0, elapsed_s 4665.1 (wall 1:17:45, max RSS 892 MB), sweep 500/500, out dir 72 MB. Another heavy process (another worktree, ~640 % CPU, load ≈ 15) shared the CPU during most of this run.
  - bunsetsu (`--step bunsetsu`): early 2989, wrong 85, early_commit_rate 11.43 %, misdecision 2.84 % (Wilson 2.31 %–3.50 %), final_accuracy 85.75 %, **reeval_p95_ms 66.091**, main_elapsed_s 545.3, elapsed_s 666.9 (wall 11:07, max RSS 472 MB), out dir 29 MB.
  - Speed stop rule check: keystroke judged-step time by preedit length — ≤5 kana p95 7.3 ms, 6–10 p95 12.8 ms, 11–20 p95 42.0 ms, >20 kana (28,758 of 127,149 judged steps) mean 91.1 ms / p95 287.9 ms. Cause: early commits are rare on Tatoeba, so the preedit grows toward the whole sentence and scoring time grows with it (M001's bunsetsu method also exceeds 50 ms here). Per-call speed is not slow: `tacitype bench --model xsmall` Zenz::score mean 3.089 ms, ratio 0.909 vs README 3.4 ms (< 2).
  - Stopped before writing docs/public-corpus.md per the Approach speed stop rule (reeval p95 ≥ 50 ms). tests/public_corpus_doc.rs is drafted (summary-table parser, Wilson/rate/count/conclusion/statement checks) and kept; docs/public-corpus.md not written; Verify not run (doc absent).
- NEEDS-ORCHESTRATOR: The main-setting reeval p95 on Tatoeba is 119.41 ms (bunsetsu 66.09 ms), over the 50 ms stop rule, caused by long preedits (>20 kana) rather than a slow machine (bench ratio 0.91) — may I record these results in docs/public-corpus.md with the p95 exceedance and its cause stated as a finding, or must the build stop for a user ruling? — readings: (a) record as measured, state the p95 exceedance, the by-preedit-length breakdown and the CPU contention as findings, no rule/default change (consistent with R1 "report degradation as findings"); (b) halt T005 and escalate to the user (e.g. rerun on an idle machine, or decide on a preedit/left-context cap, which is outside INTENT scope).
- Orchestrator answer: (a) record as measured; p95 50 ms is a target (INTENT § Constraints 「目安」), the stop rule is bench ≥2× README (ratio 0.91, not triggered), R1 keeps defaults — INTENT § Constraints, SYNTHESIS § User rulings R1
- 2026-11-28 — build_T005 (after orchestrator answer (a)): wrote docs/public-corpus.md (N2 statements, source/licence CC BY 2.0 FR, reproduction commands, machine-readable `## 要約の表` with keystroke and bunsetsu columns from metrics.csv/run.json/exclusions.csv/fetch stdout, conclusion 「0.5% 未満とは言えない」 for both (early 1730/2989 ≥ 600, Wilson upper 9.35 %/3.50 %), comparison, speed section stating p95 119.41 ms exceeds the 50 ms target with the by-preedit-length breakdown, CPU contention (~640 %) so elapsed times are upper bounds, bench ratio 0.91; separate sweep table under 「掃引は先頭 500 文」; findings: hold counted in gold bunsetsu (samples 8.6/8.7/10.2 %), E2 0 cases, zenz overlap 不明（ありうる）, Tatoeba style bias, out size 72/29 MB, max RSS 892/472 MB). No sentence text quoted. Count identity chosen from real data: adopted 5144 + excluded 496 = split sentences 5640 (≥ lines 5000). tests/public_corpus_doc.rs finalized (4 tests).
- 2026-11-28 — build_T005 Verify (task command): EXIT 0; tail:
  test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
     Compiling tempfile v3.27.0
     Compiling regex v1.13.2
     Compiling fancy-regex v0.13.0
     Compiling sweet-zenz v0.8.6 (https://github.com/frost-1256/sweet-ime?rev=aff073b69154d25b11965e54181141508e1abb9c#aff073b6)
     Compiling clap v4.6.10
     Compiling serde_spanned v0.6.9
     Compiling toml_datetime v0.6.11
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t005-verify)
      Finished `release` profile [optimized] target(s) in 12.38s
       Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-efaef4ec4f59f0b9)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
