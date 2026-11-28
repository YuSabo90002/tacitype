# 公開例文（Tatoeba）での測定

Tatoeba の日本語文の固定スナップショットを代わりのコーパスとして、主設定（打鍵単位）と
M001 方式の文節単位（`--step bunsetsu`）で `tacitype eval` を走らせた結果の集計値。測定日 2026-11-28。

## この数字の位置づけ

- これは**他人の書いた代わりのコーパス**での値で、ユーザー本人の文章での結果ではない。
  方式の最終結論としては扱わない。
- **学習効果は測っていない**（`learn` は走らせていない。E10 により公開例文の learn の結果は対象外）。
- **本人の文章での測定は未了**で、本人のコーパスが集まってからの後のマイルストーンに回す。
- 文書に載せるのは集計値だけで、例文の本文は 1 文も引用しない。前処理 JSONL・ログ・誤確定一覧・
  eval の出力はリポジトリの外（`~/.cache/tacitype/corpus/tatoeba`）に置き、コミットしない。

## 出典とライセンス

- 出典: Tatoeba（https://tatoeba.org）の日本語文の言語別書き出し `jpn_sentences.tsv.bz2`
- ライセンス: CC BY 2.0 FR。本文は同梱しない（取得手順だけを置く）。
- 取得 URL（Wayback Machine の元バイト列）:
  `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`
- 元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`
- bz2 の sha256 は `scripts/fetch-tatoeba.sh` に固定した値と一致した（下の表）。

## 再現の手順

devShell の中で、リポジトリの直下から（`D` はリポジトリの外のディレクトリ）:

```bash
D=~/.cache/tacitype/corpus/tatoeba
cargo build --locked --release
scripts/fetch-tatoeba.sh --out "$D"            # 既定 --lines 5000。通信はこの取得だけ
target/release/tacitype prep "$D/tatoeba-jpn-5000.txt" --out "$D/prep/corpus.jsonl"
target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --sweep-limit 500 --out "$D/eval-keystroke"
target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --step bunsetsu --sweep-limit 500 --out "$D/eval-bunsetsu"
```

主設定は既定の `step = "keystroke"`（測定では `--step keystroke` を明示して走らせた）。設定は
`config/default.toml` のまま（閾値 3.0 nats・strong 1.39 nats・保留 3・右の文脈 3・読点 plain・xsmall）で、
既定値も決定・保留の規則も変えていない（SYNTHESIS § User rulings R1）。

## 要約の表

主設定の全文（採用 5144 文）での値。率は百分率。`-` は該当しない項目。

| key | 主設定（打鍵単位） | 文節単位（M001 方式） |
|-----|-------------------|----------------------|
| source_url | https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2 | https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2 |
| last_modified | Sat, 31 Oct 2026 06:41:22 GMT | Sat, 31 Oct 2026 06:41:22 GMT |
| bz2_sha256 | 2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373 | 2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373 |
| text_sha256 | 9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb | 9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb |
| lines | 5000 | 5000 |
| split_sentences | 5640 | 5640 |
| adopted_sentences | 5144 | 5144 |
| excluded_sentences | 496 | 496 |
| excluded_disallowed_char | 496 | 496 |
| excluded_no_reading | 0 | 0 |
| excluded_romaji_mismatch | 0 | 0 |
| excluded_surface_mismatch | 0 | 0 |
| excluded_unmapped_kana | 0 | 0 |
| gold_bunsetsu | 26149 | 26149 |
| early_flushed | 1730 | 2989 |
| early_wrong | 138 | 85 |
| early_commit_rate_pct | 6.62 | 11.43 |
| misdecision_rate_pct | 7.98 | 2.84 |
| wilson_lo_pct | 6.79 | 2.31 |
| wilson_hi_pct | 9.35 | 3.50 |
| final_accuracy_pct | 79.64 | 85.75 |
| lag_keys_mean | 21.94 | - |
| lag_keys_median | 19 | - |
| lag_keys_p95 | 61 | - |
| forced_flush_share_pct | 93.38 | - |
| mean_preedit_chars | 15.00 | 16.26 |
| reeval_p95_ms | 119.41 | 66.09 |
| steps | 222949 | 26149 |
| main_elapsed_s | 4135.0 | 545.3 |
| elapsed_s | 4665.1 | 666.9 |
| max_rss_mb | 892 | 472 |
| out_size_mb | 72 | 29 |
| sweep_limit | 500 | 500 |
| sweep_sentences | 500 | 500 |
| conclusion | 0.5% 未満とは言えない（早期確定 1730 で 600 以上、誤確定率 7.98%、Wilson 95% 区間の上限 9.35%） | 0.5% 未満とは言えない（早期確定 2989 で 600 以上、誤確定率 2.84%、Wilson 95% 区間の上限 3.50%） |

項目の出どころ:

- `bz2_sha256`・`text_sha256`・`lines` は `scripts/fetch-tatoeba.sh` の標準出力（bz2 はキャッシュ済みの
  検証済みファイルを再利用し、新たな取得はしていない）。
- `split_sentences` は prep が 5000 行を文に分けた後の文数（採用 + 除外。1 行に複数の文がある行があるので
  取得行数より多い）。採用・除外と理由別内訳は prep の要約と `exclusions.csv`。除外はすべて
  M001 の文字規則（英字・数字など、E7）による。
- 正解文節数から `mean_preedit_chars`・`reeval_p95_ms` までは `metrics.csv` の `main` 行（丸めない値から小数 2 桁）。
  打鍵単位の `mean_preedit_chars`・`reeval_p95_ms` は判定した打鍵の行だけで数えている。
- `steps`・`main_elapsed_s`・`elapsed_s`・`sweep_*` は `run.json`。`max_rss_mb` は GNU time の最大常駐メモリ、
  `out_size_mb` は出力ディレクトリの `du -sh`（`out/` に書いた場合の大きさに当たる）。
- 誤確定率は ÷ 早期確定数。÷ 全正解文節数では打鍵単位 0.53%、文節単位 0.33%。

## 結論

- 主設定（打鍵単位）: 早期確定 1730 件（600 以上）、誤確定 138 件、誤確定率 7.98%、Wilson 95% 区間
  6.79% – 9.35%。区間の上限が 0.5% 以上なので、**0.5% 未満とは言えない**。
- 文節単位（M001 方式）: 早期確定 2989 件、誤確定 85 件、誤確定率 2.84%、区間 2.31% – 3.50%。
  これも**0.5% 未満とは言えない**。
- どちらも代わりのコーパスでの値で、本人の文章での結論ではない（上の「この数字の位置づけ」）。

## M001 方式（文節単位）との比較

同じコーパス・同じ既定値で、打鍵単位にすると:

- 早期確定率は 11.43% → 6.62%、誤確定率は 2.84% → 7.98%、文末の正解率は 85.75% → 79.64% に下がる。
- 打鍵単位では正解文節の 93.38% が句点類・改行・段落末で強制的に流れ、確定遅れは平均 21.94 打鍵
  （中央値 19、p95 61）。
- 悪化の主な原因は、打ちかけの末尾の文節でエンジンが決定してしまうこと（samples での調査では決定の
  約 6 割が正解の区切りでない位置で終わる。evidence-pitfalls.md）。規則・既定値は変えず、所見として報告する
  （SYNTHESIS § User rulings R1）。

## 速度と実行時間

- **主設定の再評価時間 p95 は 119.41 ms で、目安の 50 ms を超えた**（文節単位でも 66.09 ms で超えた）。
- 原因は preedit の長さ。Tatoeba では早期確定が少ないので、preedit が文全体に向かって伸び、採点の時間も
  伸びる。打鍵単位の判定した打鍵の時間を preedit のかな文字数で分けると:

  | preedit（かな） | 判定数 | 平均 | p95 |
  |----------------|-------:|-----:|----:|
  | 5 以下 | 24497 | 3.44 ms | 7.28 ms |
  | 6〜10 | 25197 | 5.80 ms | 12.79 ms |
  | 11〜20 | 48697 | 14.57 ms | 41.96 ms |
  | 21 以上 | 28758 | 91.12 ms | 287.88 ms |

- 機械が遅いわけではない: 測定後の `tacitype bench --model xsmall` は `Zenz::score` 1 回の平均 3.089 ms で、
  README 値 3.4 ms との比は 0.91（停止の基準の 2 倍に届かない）。
- 打鍵単位の実行の大半の間、別の重い処理（別のワークツリーのプロセス、CPU 約 640%）が同じ機械で動いていた。
  所要時間（`main_elapsed_s` 4135.0 秒・`elapsed_s` 4665.1 秒、壁時計 1 時間 17 分 45 秒）と再評価時間は
  上限側の値として読む。文節単位の実行（壁時計 11 分 7 秒）のときは負荷が下がっていた。
- 主設定は早期確定 600 件以上が既定の 5000 行（採用 5144 文）で得られたので、行数は増やしていない。

## 比較の掃引（主設定とは別の部分集合）

**掃引は先頭 500 文**（`--sweep-limit 500`、採用後の文で先頭から数える）で走らせた打鍵単位の値で、
上の主設定（全 5144 文）の数字とは別物。件数が少なく、区間推定には足りない。

| 軸 | 値 | 早期確定 | 誤確定 | 誤確定率 |
|----|----|--------:|------:|--------:|
| 閾値（nats） | 2.0 | 171 | 9 | 5.26% |
| 閾値（nats） | 3.0（既定） | 164 | 6 | 3.66% |
| 閾値（nats） | 4.0 | 156 | 10 | 6.41% |
| 閾値（nats） | 5.0 | 124 | 4 | 3.23% |
| 閾値（nats） | 6.0 | 101 | 0 | 0.00% |
| 閾値（nats） | 8.0 | 60 | 0 | 0.00% |
| 保留数 | 1 | 389 | 26 | 6.68% |
| 保留数 | 2 | 258 | 13 | 5.04% |
| 保留数 | 3（既定） | 164 | 6 | 3.66% |
| 右の文脈 | 0 | 66 | 2 | 3.03% |
| 右の文脈 | 1 | 145 | 6 | 4.14% |
| 右の文脈 | 3（既定） | 164 | 6 | 3.66% |
| 読点 | plain（既定） | 164 | 6 | 3.66% |
| 読点 | period | 142 | 2 | 1.41% |

- 閾値を上げると誤確定は減り、6.0 nats 以上では 0 件になるが、早期確定も減る（先頭 500 文の正解文節に
  対する早期確定率は 3.0 で 7.79%、6.0 で 4.80%、8.0 で 2.85%）。
- 先頭 500 文の既定設定（3.66%）は全文の主設定（7.98%）より低く、部分集合の値は全文の値の代わりにならない。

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

## 所見

- **保留は正解文節の数で数える**（保留の時計は正解文節の読みが入りきった打鍵で 1 進む）。実際の IME は
  文節の区切りを知らないので、これは楽な側の近似。samples での調査では、保留を正解文節・判定の回数・
  打鍵の数で数えると誤確定率が 8.6 %・8.7 %・10.2 % と違った（evidence-pitfalls.md）。
- E2 の場面（文節をまたぐ「っ」）は実データで 0 件。prep が文節末の「っ」を `xtu` と綴るため
  （このコーパスでは `xtu` で終わる文節が 12、子音で終わる文節が 0）。
- zenz v3.1 の学習データと Tatoeba の重なりは一次資料で確認できず、**不明（ありうる）**。重なっていれば
  公開例文での数字は甘く出る。
- Tatoeba の文は短く、翻訳調・教科書調のものが多く、本人の普段の文章と文体が違う。4 文節以下の短い文では
  早期確定がほとんど出ないので、早期確定率は低めに出やすい。
- 出力の大きさは打鍵単位 72 MB・文節単位 29 MB（5144 文）、最大常駐メモリは 892 MB・472 MB。
