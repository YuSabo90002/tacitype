# 公開例文（Tatoeba）での測定

Tatoeba の日本語文の固定スナップショットを代わりのコーパスとして、M003 の新規則（流す時点で決める規則、
`rule = "m003"`）の主設定（打鍵単位）で `tacitype eval` を走らせた結果の集計値。測定日 2026-11-28（M003）。
比較のため、M002 で同じ入力に対して記録した M002 規則（打鍵単位）と M001 方式の文節単位（`--step bunsetsu`）の
値を並べる。M005 で測った数え方ごとの値（句読点の扱い `attach`）と sekkai の既定の決め方は、下の
「数え方の比較（M005）」にある。

## この数字の位置づけ

- これは**他人の書いた代わりのコーパス**での値で、ユーザー本人の文章での結果ではない。
  方式の最終結論としては扱わない。
- **学習効果は測っていない**（`learn` は走らせていない。公開例文の learn の結果は対象外）。
- **本人のログでの測定は [docs/author-log.md](author-log.md) にあり**、この文書の数字とは別の記録である（sekkai M009）。
- **入りきった文節は正解の文節境界で数えている**。新規則で「流す左の文節の右に、読みが入りきった正解文節が
  `hold` 個（既定 3）以上ある」かどうかは、コーパスの正解の文節境界で数える。実際の IME は正解の文節境界を
  知り得ないので、これは**楽な近似**で、ここの数字は IME で実現できる数字ではない（M003 N3）。
  `completed`（`right_reading = "completed"`）を選ぶと、推論の右端（判定に使う読みの右端）も正解の文節境界で切るので、
  その分も同じ近似になる（既定は `preedit` で、推論には打ちかけを含む preedit 全体の読みを使う）。
  これは数え方 `gold`（既定）の値で、M005 で足した `eng`（エンジンの文節）・`stable:K`（区切りが続けて生き延びたエンジンの文節）は
  正解境界を使わない IME の数え方である（tacitype の `stable:K` は IME の数え方の近似。下の「数え方の比較（M005）」）。
  楽観分の大きさの目安: 主設定の Tatoeba の出力（M003、数え方 `gold`・句読点の扱い `count`。リポジトリの外の
  `eval-m003/log.jsonl`・`gold.jsonl` の集計）では、強制でなく流れたエンジン文節 3674 のうち 538（14.64%）は終わりが
  正解の文節境界でない位置にあり、その流しでは「右の入りきった文節」を IME の知り得ない正解の区切りで数えている。
  また samples（数え方 `gold`・句読点の扱い `count`、M003・M004 の扱い。M004 の調査 evidence-pitfalls.md）では、
  強制でない流し 86 回のうち 64 回（74.4%）は、入力中のいちばん右を除いた右のエンジン文節が 3 未満のまま流れ
  （エンジンの文節で数えていれば流れなかった流し）、86 回のうち 18 回（20.9%）は終わりが正解の文節境界でない位置
  （位置ずれ）だった。新しい既定の句読点の扱い `attach`（数え方 `gold`）では、samples の位置ずれは 85 回のうち 0 回になる
  （M005 の調査 evidence-pitfalls.md。位置ずれはすべて句読点の位置から来ていた）。
- 左の文脈は、流し済みの文字列を文頭から（段落の切れ目まで）渡すが、sweet-zenz の内部で**直近 40 文字に切り詰められる**
  ので、長い文では文頭からにはならない（[docs/sweet-ime-gaps.md](sweet-ime-gaps.md)「その他の観察」）。
- 文書に載せるのは集計値だけで、例文の本文は 1 文も引用しない。前処理 JSONL・ログ・誤確定一覧・
  eval の出力はリポジトリの外（`~/.cache/tacitype/corpus/tatoeba`）に置き、コミットしない。

## 出典とライセンス

- 出典: Tatoeba（https://tatoeba.org）の日本語文の言語別書き出し `jpn_sentences.tsv.bz2`
- ライセンス: CC BY 2.0 FR。本文は同梱しない（取得手順だけを置く）。
- 取得 URL（Wayback Machine の元バイト列）:
  `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`
- 元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`
- bz2 の sha256 は `scripts/fetch-tatoeba.sh` に固定した値と一致した（下の表）。変換後のテキスト（先頭 5000 行）の
  sha256 も M002 と同じで、prep の出力 `corpus.jsonl` も M002 のものとバイト単位で一致した
  （sha256 `175023fb5b26afd007ec700c006ce9d7b335e6d4ae7a2a5f0a74fb508e96b7a7`）。

## 再現の手順

devShell の中で、リポジトリの直下から（`D` はリポジトリの外のディレクトリ）:

```bash
D=~/.cache/tacitype/corpus/tatoeba
cargo build --locked --release
scripts/fetch-tatoeba.sh --out "$D"            # 既定 --lines 5000。通信はこの取得だけ（2 回目以降はキャッシュ）
target/release/tacitype prep "$D/tatoeba-jpn-5000.txt" --out "$D/prep/corpus.jsonl"
target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --sweep-limit 500 --out "$D/eval-m003"
# 比較の列（M002 で記録した値。M003 では再実行していない）を作り直すとき:
target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --rule m002 --sweep-limit 500 --out "$D/eval-keystroke"
target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --step bunsetsu --rule m002 --sweep-limit 500 --out "$D/eval-bunsetsu"
# M005 の数え方の比較（下の「数え方の比較（M005）」）:
target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --punct attach --sweep-limit 500 --counting gold --out "$D/eval-m005-gold"
target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --punct attach --sweep-limit 500 --counting eng --out "$D/eval-m005-eng"
target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --punct attach --sweep-limit 500 --counting stable:3 --out "$D/eval-m005-stable3"
```

M003 の主設定は既定のまま（`step = "keystroke"`・`rule = "m003"`・`right_reading = "preedit"`、閾値 3.0 nats・
strong 1.39 nats・保留 3・右の文脈 3・読点 plain・xsmall）。既定値は変えていない（INTENT § Constraints）。
測定では `/usr/bin/env time -v` で最大常駐メモリを取り、開始と終了の `uptime` を記録した。

## 要約の表

全文（採用 5144 文）での値。率は百分率。`-` は該当しない項目。M003 の列はこのマイルストーンの測定、ほかの 2 列は
M002（base `476a1f6`）で同じ入力に対して記録した値をそのまま写したもの。

| key | M003 主設定（打鍵単位） | M002 規則（打鍵単位） | M001 方式（文節単位） |
|-----|------------------------|----------------------|----------------------|
| rule | m003 | m002 | m002 |
| step | keystroke | keystroke | bunsetsu |
| measured_in | M003（2026-11-28） | M002（base `476a1f6`、2026-11-28） | M002（base `476a1f6`、2026-11-28） |
| load | 重い同居処理なし（1 分平均負荷 開始 5.09・終了 6.18、eval 自身が平均 619%） | 大半の間 別の重い処理（CPU 約 640%）が同居 | 負荷は下がっていた |
| source_url | https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2 | https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2 | https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2 |
| last_modified | Sat, 31 Oct 2026 06:41:22 GMT | Sat, 31 Oct 2026 06:41:22 GMT | Sat, 31 Oct 2026 06:41:22 GMT |
| bz2_sha256 | 2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373 | 2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373 | 2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373 |
| text_sha256 | 9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb | 9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb | 9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb |
| lines | 5000 | 5000 | 5000 |
| split_sentences | 5640 | 5640 | 5640 |
| adopted_sentences | 5144 | 5144 | 5144 |
| excluded_sentences | 496 | 496 | 496 |
| excluded_disallowed_char | 496 | 496 | 496 |
| excluded_no_reading | 0 | 0 | 0 |
| excluded_romaji_mismatch | 0 | 0 | 0 |
| excluded_surface_mismatch | 0 | 0 | 0 |
| excluded_unmapped_kana | 0 | 0 | 0 |
| gold_bunsetsu | 26149 | 26149 | 26149 |
| early_flushed | 3483 | 1730 | 2989 |
| early_wrong | 194 | 138 | 85 |
| early_commit_rate_pct | 13.32 | 6.62 | 11.43 |
| misdecision_rate_pct | 5.57 | 7.98 | 2.84 |
| wilson_lo_pct | 4.86 | 6.79 | 2.31 |
| wilson_hi_pct | 6.38 | 9.35 | 3.50 |
| final_accuracy_pct | 85.42 | 79.64 | 85.75 |
| lag_keys_mean | 20.43 | 21.94 | - |
| lag_keys_median | 19 | 19 | - |
| lag_keys_p95 | 53 | 61 | - |
| forced_flush_share_pct | 86.68 | 93.38 | - |
| mean_preedit_chars | 14.65 | 15.00 | 16.26 |
| reeval_p95_ms | 42.38 | 119.41 | 66.09 |
| steps | 222949 | 222949 | 26149 |
| main_elapsed_s | 1872.9 | 4135.0 | 545.3 |
| elapsed_s | 2125.0 | 4665.1 | 666.9 |
| max_rss_mb | 807 | 892 | 472 |
| out_size_mb | 74 | 72 | 29 |
| sweep_limit | 500 | 500 | 500 |
| sweep_sentences | 500 | 500 | 500 |
| conclusion | 0.5% 未満とは言えない（早期確定 3483 で 600 以上、誤確定率 5.57%、Wilson 95% 区間の上限 6.38%） | 0.5% 未満とは言えない（早期確定 1730 で 600 以上、誤確定率 7.98%、Wilson 95% 区間の上限 9.35%） | 0.5% 未満とは言えない（早期確定 2989 で 600 以上、誤確定率 2.84%、Wilson 95% 区間の上限 3.50%） |

項目の出どころ:

- `bz2_sha256`・`text_sha256`・`lines` は `scripts/fetch-tatoeba.sh` の標準出力（bz2 はキャッシュ済みの
  検証済みファイルを再利用し、新たな取得はしていない）。
- `split_sentences` は prep が 5000 行を文に分けた後の文数（採用 + 除外。1 行に複数の文がある行があるので
  取得行数より多い）。採用・除外と理由別内訳は prep の要約と `exclusions.csv`。除外はすべて
  M001 の文字規則（英字・数字など）による。
- 正解文節数から `mean_preedit_chars`・`reeval_p95_ms` までは `metrics.csv` の `main` 行（丸めない値から小数 2 桁）。
  打鍵単位の `mean_preedit_chars`・`reeval_p95_ms` は判定した打鍵の行だけで数えている。
- `steps`・`main_elapsed_s`・`elapsed_s`・`sweep_*` は `run.json`。`max_rss_mb` は GNU time の最大常駐メモリ
  （kB ÷ 1000）、`out_size_mb` は出力ディレクトリの `du -sh`（`out/` に書いた場合の大きさに当たる）。
- `load` の M003 の値は開始・終了の `uptime` と GNU time の CPU 使用率。開始時の `top` では CPU の 97% が空いていた。
  16 論理 CPU の機械で、終了時の 15 分平均負荷 8.18 のうち約 6 は eval 自身で、ほかはブラウザなどの軽い処理。
- 誤確定率は ÷ 早期確定数。÷ 全正解文節数では M003 0.74%、M002 規則 0.53%、文節単位 0.33%。

## 結論

- M003 主設定（新規則・打鍵単位）: 早期確定 3483 件（600 以上）、誤確定 194 件、誤確定率 5.57%、Wilson 95% 区間
  4.86% – 6.38%。区間の上限が 0.5% 以上なので、**0.5% 未満とは言えない**。
- M002 規則（打鍵単位）の 7.98%（6.79% – 9.35%）とは区間が重ならず、このコーパスでは新規則のほうが誤確定率が低い。
  M001 方式（文節単位）の 2.84%（2.31% – 3.50%）とも重ならず、それよりは高い。
- この数字は、入りきった文節を**正解の文節境界で数えている**ので、IME が知り得ない区切りを使った**楽な近似**で、
  実際の IME で出せる数字ではない（上の「この数字の位置づけ」）。
- どれも代わりのコーパスでの値で、本人の文章での結論ではない。

## M002 規則・M001 方式との比較

比較の 2 列は M002（base `476a1f6`）で同じ入力（bz2・テキスト・`corpus.jsonl` の sha256 が同じ）に対して記録した値で、
M003 では Tatoeba で M002 規則を再実行していない（SYNTHESIS § 比較表の M002 規則・M001 方式の値の出所）。
`--rule m002` が M002 と同じ数字（時間の列以外）を出すことは、samples の fixture テスト（T001・T002、
tests/sim_keystroke_compat.rs・tests/sim_bunsetsu_compat.rs が `tests/fixtures/` の M002・M001 の出力と比べる）で示している。

| 項目 | M003 主設定（打鍵単位） | M002 規則（打鍵単位） | M001 方式（文節単位） |
|------|------------------------:|---------------------:|---------------------:|
| 早期確定率 | 13.32% | 6.62% | 11.43% |
| 誤確定率（Wilson 95%） | 5.57%（4.86 – 6.38） | 7.98%（6.79 – 9.35） | 2.84%（2.31 – 3.50） |
| 文末の正解率 | 85.42% | 79.64% | 85.75% |
| 確定遅れ（平均・中央値・p95 打鍵） | 20.43・19・53 | 21.94・19・61 | - |
| 強制的に流れた割合 | 86.68% | 93.38% | - |
| `reeval_p95_ms` | 42.38 | 119.41 | 66.09 |
| `main_elapsed_s`（壁時計） | 1872.9 秒（31 分） | 4135.0 秒（69 分） | 545.3 秒（9 分） |
| 測定時の負荷 | 重い同居処理なし | 大半の間 CPU 約 640% の別処理 | 負荷は下がっていた |

- **`reeval_p95_ms` の注記**: M002 規則の値は暴走検出（detect）の時間を含まず、新規則には detect がないので、
  同じ列でも新規則が不利に見える。列と定義は変えていない（M003 N5）。規則の重さは壁時計の `main_elapsed_s` と
  測定時の負荷の有無を並べて比べる。
- **壁時計の比較**: M003 の主設定は 1872.9 秒で、M002 規則の 4135.0 秒より短い。ただし M002 規則の実行は大半の間
  別の重い処理（CPU 約 640%）と同居しており、M003 は重い同居処理なしで走ったので、この差を規則の速さの差とは
  読めない（調査の見積もりは新規則が M002 の 1.3〜1.9 倍）。同じ負荷での比較は T003 の部分集合
  （下の「右の読みの 2 案」）と samples の値を見る。
- 新規則では早期確定が 1730 → 3483 に増え、誤確定率は 7.98% → 5.57% に下がり、文末の正解率は 79.64% → 85.42% で
  文節単位（85.75%）に近づいた。M002 で悪化の主因だった「打ちかけの末尾の文節が決まって固定される」ことが、
  流すまで表記を固定しない新規則ではなくなったため、と読める。

## 速度と実行時間

- **主設定の再評価時間 p95 は 42.38 ms で、目安の 50 ms を下回った**。目安は停止条件ではない（INTENT § Constraints）。
- preedit のかな文字数で分けると、長い preedit では目安を超える。打鍵単位の判定した打鍵の時間
  （`steps.jsonl` の `judged` の行の `elapsed_us` を `preedit_chars` で分けた集計）:

  | preedit（かな） | 判定数 | 平均 | p95 |
  |----------------|-------:|-----:|----:|
  | 5 以下 | 24497 | 2.96 ms | 5.91 ms |
  | 6〜10 | 24278 | 6.57 ms | 11.75 ms |
  | 11〜20 | 49740 | 13.38 ms | 23.84 ms |
  | 21 以上 | 28634 | 34.02 ms | 78.15 ms |

- 原因は M002 と同じく preedit の長さで、21 かな以上の判定（全判定の 22%）の p95 が 78 ms ある。
  M002 規則の表（同じ区分で 21 以上の p95 287.88 ms）より大幅に短いが、M002 の値は重い同居処理の下の値なので、
  この差も負荷の差を含む。
- 機械が遅いわけではない: 測定後の `tacitype bench --model xsmall` は `Zenz::score` 1 回の平均 3.575 ms で、
  README 値 3.4 ms との比は 1.051（停止の基準の 2 倍に届かない）。
- 所要時間は主設定 `main_elapsed_s` 1872.9 秒・全体 `elapsed_s` 2125.0 秒（壁時計 35 分 25 秒、掃引を含む）、
  最大常駐メモリ 807 MB、出力 74 MB。調査の見積もり（主設定で約 1.5〜2.2 時間）より短かった。
- 早期確定 600 件以上が既定の 5000 行（採用 5144 文）で得られたので、行数は増やしていない。

## 新規則の掃引（主設定とは別の部分集合）

**掃引は先頭 500 文**（`--sweep-limit 500`、採用後の文で先頭から数える。正解文節 2104）で走らせた新規則
（`rule = "m003"`、打鍵単位）の値で、上の主設定（全 5144 文）の数字とは別物。件数が少なく、区間推定には足りない。
既定値は変えていない（所見として報告するだけ）。

| 軸 | 値 | 早期確定 | 誤確定 | 誤確定率 |
|----|----|--------:|------:|--------:|
| 閾値（nats） | 0.0 | 336 | 15 | 4.46% |
| 閾値（nats） | 1.0 | 313 | 8 | 2.56% |
| 閾値（nats） | 2.0 | 290 | 4 | 1.38% |
| 閾値（nats） | 3.0（既定） | 243 | 4 | 1.65% |
| 閾値（nats） | 4.0 | 214 | 5 | 2.34% |
| 閾値（nats） | 5.0 | 170 | 4 | 2.35% |
| 閾値（nats） | 6.0 | 145 | 2 | 1.38% |
| 閾値（nats） | 8.0 | 69 | 1 | 1.45% |
| 保留数 | 1 | 558 | 14 | 2.51% |
| 保留数 | 2 | 374 | 8 | 2.14% |
| 保留数 | 3（既定） | 243 | 4 | 1.65% |
| 右の文脈 | 0 | 167 | 3 | 1.80% |
| 右の文脈 | 1 | 243 | 4 | 1.65% |
| 右の文脈 | 2 | 243 | 4 | 1.65% |
| 右の文脈 | 3（既定） | 243 | 4 | 1.65% |
| 読点 | plain（既定） | 243 | 4 | 1.65% |
| 読点 | period | 211 | 2 | 0.95% |

- 閾値の掃引は `tradeoff.csv` の 0〜8 nats の 0.5 刻み 17 点のうち整数の点を載せた。早期確定率（先頭 500 文の
  正解文節に対する）は 3.0 で 11.55%、6.0 で 6.89%、8.0 で 3.28%。誤確定は 2.0〜5.0 nats の間で 4〜5 件とほぼ変わらず、
  件数が少ないので閾値の優劣は言えない。
- 保留数（`hold`）を 1・2 に下げると早期確定は増える（558・374）が、誤確定率も上がる（2.51%・2.14%）。
- **右の文脈の掃引は 1・2・3 で同じ値になった**。新規則では `right_context` を判定の読みに使わないため。
  0 だけ値が変わる（早期確定 167）のは、同音語保留の式（`right_available = min(right_context, …) < 1`）が
  `right_context = 0` のときだけ流しの候補で成り立ち、保留が増えるため（README・SYNTHESIS § 新規則での同音語保留）。
- 先頭 500 文の既定設定（1.65%）は全文の主設定（5.57%）より低く、部分集合の値は全文の値の代わりにならない
  （M002 でも同じ傾向: 3.66% と 7.98%）。

## 右の読みの 2 案（部分集合）

**Tatoeba の先頭 500 文**（採用後の文で先頭から数える。`--sweep-limit 500` が使うのと同じ 500 文、正解文節 2104）
で、M003 の規則（`rule = "m003"`、打鍵単位、ほかは `config/default.toml` の既定値）の判定に使う右の読みを
2 案で走らせた値（測定日 2026-11-28）。上の主設定（全 5144 文）の数字とは別物で、全文の値の代わりにならない。

- `preedit`: preedit 全体（打ちかけの文節の読みを含む）を変換して判定する。
- `completed`: preedit を、読みが入りきった最後の正解文節の終わりで切って判定する。
- 入りきった文節は**正解の文節境界**で数えている。`completed` では推論に使う右端も正解の文節境界で切るので、
  これは IME が知り得ない近似で、実際の IME で出せる数字ではない（M003 N3）。
- 部分集合の作り方: prep の出力 `corpus.jsonl`（採用した文を 1 行 1 文で入力順に書く。sha256 は M002 と同じ
  `text_sha256` の入力から作り直して M002 のものとバイト単位で一致）の先頭 500 行をリポジトリの外の
  `head500.jsonl` に切り出し、要約は文数だけ 500 に直して写した（除外の件数は全文の prep の 496 のままで、
  下の指標には入らない。除外された文は prep の時点で `corpus.jsonl` に入っていないので、切り出しは
  `--sweep-limit 500` の「採用後の先頭 500 文」と同じ集合になる）。両案は同じファイル
  （sha256 `9a42c84d068e5f65e5c07ef6539eee025ba43b1ecd8c3192573313070396181c`）を読み、`run.json` の文数・
  正解文節数も一致した。

```bash
head -n 500 "$D/prep/corpus.jsonl" > "$D/prep/head500.jsonl"   # 要約 head500.summary.json は文数を 500 に
target/release/tacitype eval --corpus "$D/prep/head500.jsonl" --right-reading preedit --out "$D/m003-rr-preedit"
target/release/tacitype eval --corpus "$D/prep/head500.jsonl" --right-reading completed --out "$D/m003-rr-completed"
```

率は百分率で書く（`metrics.csv` の `main` 行の丸めない値から下 2 桁まで。`main_elapsed_s` は `run.json`）。

| key | preedit | completed |
|-----|---------|-----------|
| sentences | 500 | 500 |
| gold_bunsetsu | 2104 | 2104 |
| early_flushed | 243 | 217 |
| early_wrong | 4 | 4 |
| early_commit_rate | 11.55 | 10.31 |
| misdecision_rate | 1.65 | 1.84 |
| wilson_lo | 0.64 | 0.72 |
| wilson_hi | 4.16 | 4.64 |
| final_accuracy | 88.97 | 88.97 |
| forced_flush_share | 88.45 | 89.69 |
| reeval_p95_ms | 33.17 | 63.77 |
| main_elapsed_s | 118.75 | 208.30 |

既定: preedit

- 決め方（SYNTHESIS U1）: 両案の Wilson 95% 区間が重ならないときだけ誤確定率の低いほう、重なるなら `preedit`。
  区間は 0.64% – 4.16% と 0.72% – 4.64% で重なるので、規則どおり `preedit` を既定にした
  （`config/default.toml` の `right_reading` と `RightReading` の既定）。`completed` は `--right-reading completed`
  か設定ファイルで選べる。
- 早期確定は各 200 件台で、区間は広い。誤確定数は両案とも 4 件で、文末の正解率も同じ。
- 再評価時間 p95 と所要時間は `completed` のほうが長く出た（壁時計 `preedit` 5 分 55 秒、`completed` 7 分 37 秒）。
  2 つの実行は続けて走らせ、同じ機械の 1 分平均負荷は開始前 3.46、`preedit` の終わり 6.83、`completed` の
  終わり 7.45（16 論理 CPU、eval 自身が約 600% を使う）。時間の値は所見で、決め方には使っていない。
- 測定後の `tacitype bench --model xsmall` は `Zenz::score` 1 回の平均 3.450 ms、README 値 3.4 ms との比 1.015
  （停止の基準の 2 倍に届かない）。

samples（同梱の 90 文、正解文節 480）で両案の `eval` を走らせた値と、試作（案 A、evidence-pitfalls.md）の値の並び。
測った条件は句読点の扱い `count`（M003 の値。既定の `attach` では early_flushed / early_wrong が `preedit` 90 / 2・
`completed` 84 / 2）で、表の値は `--punct count` で再現する。
試作の欄は記録のある項目だけで、`-` は記録がない項目。

| key | preedit | completed | 試作（案 A） |
|-----|---------|-----------|-------------|
| early_flushed | 77 | 72 | 74 |
| early_wrong | 1 | 1 | 1 |
| misdecision_rate | 1.30 | 1.39 | - |
| final_accuracy | 92.71 | 92.71 | - |
| reeval_p95_ms | 52.56 | 39.73 | 49.65 |
| main_elapsed_s | 43.08 | 37.75 | 34.56 |

- samples の実行時も別の負荷があり（1 分平均負荷 7.63 → 8.18）、時間の値は上限側として読む。samples では
  `completed` のほうが速く、部分集合とは逆になった。負荷が一定でなかったので、時間の差からどちらが速いとは言えない。

## 数え方の比較（M005）

M005（sekkai M005 SC3）で、Tatoeba 全文（採用 5144 文、正解文節 26149）の主設定（`rule = "m003"`・打鍵単位・xsmall・
閾値 3.0 nats・strong 1.39 nats・`hold = 3`・`right_reading = "preedit"`）を、句読点の新しい既定の扱い `attach`
（「、」「。」などを前の文節に付けて一緒に流し、単独の文節として数えない）で、右の入力済み文節の数え方 3 通りで測った値
（測定日 2026-11-29、tacitype base `155208e`、sekkai rev `dfb66bd`）。参考として M003 の主設定（`gold`、句読点の扱い `count`）を
1 行目に並べる。比べる基準は同じ `attach` で測り直した `gold` で、M003 の 5.57% は扱いが違うので参考の行にとどめる。

- `gold`: 読みが入りきった正解文節を数える。正解の文節境界で数えているので、IME が知り得ない区切りを使った楽な近似で、
  IME で実現できる数字ではない。
- `eng`: エンジンの文節（いちばん右の入力中の文節を除く）を数える。IME の数え方。
- `stable:3`: 区切りが 2 回の判定を続けて生き延びたエンジンの文節を数える。IME（sekkai）は主ループで反映された判定ごとに
  数え、流しのあとの打鍵なしの再判定も数えるが、tacitype はかなが増えた打鍵ごとの判定で 1 回数え、流しのあとに判定し直さない
  ので、tacitype の `stable:K` は IME の数え方の近似である。

率は百分率で、`metrics.csv` の `main` 行（`early_flushed`・`early_wrong`・`misdecision_rate`・`final_accuracy`）から写した。
Wilson 95% 区間は早期確定・誤確定の数から tacitype の eval と同じ式（`WILSON_Z`）で求め、表示は小数 2 桁に丸めた。
句読点の扱い・数え方・hold は各本の `run.json` の `config.punct`・`config.counting`・`config.decision.hold` の値。

| 句読点の扱い | 数え方 | hold | 早期確定 | 誤確定 | 誤確定率 | Wilson 下限 | Wilson 上限 | 文末の正解率 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `count` | `gold` | 3 | 3483 | 194 | 5.57 | 4.86 | 6.38 | 85.42 |
| `attach` | `gold` | 3 | 4044 | 237 | 5.86 | 5.18 | 6.63 | 86.44 |
| `attach` | `eng` | 3 | 4247 | 243 | 5.72 | 5.06 | 6.46 | 86.42 |
| `attach` | `stable:3` | 3 | 3730 | 207 | 5.55 | 4.86 | 6.33 | 86.47 |

- 1 行目は M003（2026-11-28、上の「要約の表」の M003 列）の参考の行で、M005 では走らせていない。ほかの 3 行は M005 の測定。
- 入力の sha256（bz2）: `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373`
- 入力の sha256（テキスト）: `9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb`
- 入力の sha256（corpus.jsonl）: `175023fb5b26afd007ec700c006ce9d7b335e6d4ae7a2a5f0a74fb508e96b7a7`
- 3 本の入力は M002・M003 と同じ（bz2・テキスト・`corpus.jsonl` の sha256 が一致）。出力はリポジトリの外
  （`~/.cache/tacitype/corpus/tatoeba/eval-m005-gold`・`eval-m005-eng`・`eval-m005-stable3`）に置き、コミットしない。
- 所要時間（所見で、決め方には使っていない）: 壁時計 `gold` 31 分 01 秒・`eng` 28 分 30 秒・`stable:3` 29 分 09 秒、
  最大常駐メモリ 677 MB・581 MB・558 MB。3 本は続けて走らせ、1 分平均負荷は開始前 3.94、各本の終わり 7.86・6.80・8.46
  （16 論理 CPU、eval 自身が約 660〜690% を使う）。

E5 の判定（「重なる」は 2 つの閉区間が共通部分を持つこと、丸める前の値で判定）:

- (1) `eng` の区間 5.06% – 6.46% は、`attach` の `gold` の区間 5.18% – 6.63% と重なる。E5 は (1) で決まり、既定の数え方は `eng`。
- (2) `stable:3`（4.86% – 6.33%、これも `gold` と重なる）と (3) hold 4 の `eng` は、(1) で決まったので判定に使わない。
  hold 4 の `eng` は走らせていない。`stable:3` の値は測ったので記録として残す。
- 理由: 正解境界を使わない IME の数え方 `eng` の誤確定率が、正解境界で数える楽な近似 `gold` と区間で区別できず、
  E5 の手順の最初の段が `eng` を選ぶため。誤確定率の値の大小（`stable:3` が最も低い）では選んでいない。

- sekkai の既定: `stable_k = 1`・`hold = 3`（E5 の (1)）

## 所見

- **強制的に流れた割合が高いまま残るのは構造上の上限のため**で、規則の失敗ではない。新規則で早期に流れうるのは、
  同じ文の中で右に正解文節が 3 つ以上ある正解文節だけ（右の 3 文節は同じ文の中にしかない）。Tatoeba の
  `gold.jsonl` から数えると、それは 26149 のうち 11727（44.85%）で、強制的に流れる割合の下限は 55.15% になる
  （1 文あたり 5.08 文節。samples では上限 45.0%、1 文あたり 5.33 文節）。実測の 86.68% のうち、この下限を超える
  分が、閾値・保留条件で流れなかった分に当たる。
- 強制でない流しの記録（`steps.jsonl` の `flushes` で `forced` が false の 3674 件）は、右の入りきった正解文節
  （`right_done`）がすべて 3 以上（ちょうど 3 が 3286 件）だった。
- **保留は正解文節の数で数える**（入りきった正解文節の数で流す条件を見る）。実際の IME は文節の区切りを知らないので、
  これは楽な側の近似（上の「この数字の位置づけ」）。M002 の調査では、保留を正解文節・判定の回数・打鍵の数で数えると
  samples の誤確定率が 8.6 %・8.7 %・10.2 % と違った（M002 の evidence-pitfalls.md）。
- **M002 の 7.98% との差の読み方**: M003 の区間 4.86% – 6.38% と M002 規則の区間 6.79% – 9.35% は重ならないので、
  同じ入力では新規則の誤確定率のほうが低いと言える。文節単位（2.31% – 3.50%）との区間も重ならず、まだそれより高い。
  どちらの差も、正解の文節境界で数える近似の上での差である。
- **再評価時間 p95 は 42.38 ms**（目安 50 ms は停止条件ではない）。21 かな以上の preedit の判定では p95 78.15 ms で
  目安を超える（上の「速度と実行時間」の内訳）。
- zenz v3.1 の学習データと Tatoeba の重なりは一次資料で確認できず、**不明（ありうる）**。重なっていれば
  公開例文での数字は甘く出る。
- Tatoeba の文は短く、翻訳調・教科書調のものが多く、本人の普段の文章と文体が違う。3 文節以下の短い文では
  早期確定が出ないので、早期確定率は低めに出やすい。
- 出力の大きさは M003 主設定 74 MB（5144 文）、最大常駐メモリは 807 MB（M002 規則 892 MB、文節単位 472 MB）。
