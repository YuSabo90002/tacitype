# Evidence — pitfalls

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: pitfalls
Questions assigned: エンジン文節と正解文節の区切りがずれる場合に、E1・E2 の数え方を実装する方法（文字位置の対応づけ）と、samples でのずれの頻度。; 新規則での判定回数・preedit 長・所要時間の見積もりと、Tatoeba 主設定が現実的な時間で完走するか。

測定の条件（全 finding 共通）: 使い捨てクローン `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m003-pitfalls/repo`（476a1f6 の clean checkout）だけで実行。`CARGO_NET_OFFLINE=true nix develop -c scripts/fetch-assets.sh`（全資産 cached）→ `cargo build --locked --release` → `tacitype prep samples` → `tacitype sim --out out/sim-m002`・`TACITYPE_PROTO_RULE=m003 TACITYPE_PROBE=out/probe.jsonl tacitype sim --out out/sim-m003` → `tacitype eval --out out/eval-m002`・`TACITYPE_PROTO_RULE=m003 tacitype eval --out out/eval-m003`（いずれも既定設定・打鍵単位・samples の 90 文 / 正解文節 480 / 3773 打鍵 / 判定 2153）。新規則は環境変数で切り替える使い捨ての試作（`src/sim/mod.rs` のみ、差分は `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m003-tools/proto-m003.patch`、129 行）: preedit に FixedSpan を渡さず（全文節を毎回変換し直す）、`detect` を切り、いちばん左の文節を「完了済みの正解文節で開始位置 ≥ その文節の終わりのものが `hold` 以上」かつ「その判定で保留理由なし」のときだけ流し、同じ判定で左から続けて評価する。句点類・段落末は M002 のまま。集計は `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m003-tools/an.py`・`pr.py`。機械は 16 スレッド、測定中の平均負荷率は 3.4〜9.5（別の処理が同居）。Tatoeba とキャッシュのコーパスは読んでも走らせてもいない。本文は引用しない。試作は SC1 の実装案ではなく見積もり用で、判定器（`Engine::judge`）は変えていない。

## Finding: M002 の samples では、早期に流れたエンジン文節の 61.6 % が正解文節の区切りでない位置で終わる

- **Claim**: M002 規則（base 476a1f6）の samples 打鍵単位で、エンジン文節 779 のうち終わりが正解文節の境界に一致しないものが 374（48.0 %）。強制でない（早期に）流れたエンジン文節 151 のうち 93（61.6 %）が境界でない位置で終わる（その 93 のうち align で正解は 70）。正解文節で `boundary_ok` は 69.6 %。
- **Source**: クローンの `out/sim-m002/log.jsonl`・`gold.jsonl` を `an.py` で集計（正解文節の読みのバイト長の累積で境界を作り、`SegmentRecord.end` と照合）；docs/public-corpus.md「M001 方式（文節単位）との比較」の「決定の約 6 割が正解の区切りでない位置で終わる」と一致
- **Confidence**: high
- **Why it matters here**: SC1・E2 の「いちばん左のエンジン文節が正解文節の途中で終わる」場面は例外ではなく常態で、E1・E2 の数え方が数字を大きく動かす前提になる。

## Finding: 新規則の試作では、いちばん左の文節が正解の区切りでない位置で終わる判定が 37.3 %、実際に流れたものでは 20.7 %

- **Claim**: 試作（新規則）の samples で、preedit のある判定 2061 回のうち、いちばん左のエンジン文節の終わりが正解文節の境界でないものは 37.3 %。数の条件（E1・E2 どおりに数えて 3 以上）を満たした評価 307 行では 27.0 %。実際に強制でなく流れた 82 文節では 17（20.7 %）が境界でない位置で終わり、その 17 のうち align で正解は 16。新規則ではエンジン文節数が 779 → 564 に減り、全エンジン文節の境界ずれは 30.7 %。
- **Source**: クローンの `out/probe.jsonl`（判定ごとに左端の `aligned`・`strict`・`right_eng`・`ok`・`flush` を記録）を `pr.py` で、`out/sim-m003/log.jsonl` を `an.py` で集計
- **Confidence**: medium
- **Why it matters here**: 確信度の注記: 試作による。samples 90 文で件数が少ない。E2 の厳しい数え方（正解文節の残りを数えない）だけで、ずれた左端の流れは M002 の 61.6 % から約 2 割に減る。ずれた流しはまだ残るので、E2 の held-out テストは「左端が正解文節の途中で終わる」場面を必ず含める必要がある。

## Finding: E2 を緩めて正解文節の残りを数えると、判定の 9 % で流す条件が変わり、楽観側にずれる

- **Claim**: 試作の判定 2061 回のうち 187 回（9.1 %）で、「終わりが左端の終わりより右にある完了済み正解文節の数」（残りを数える緩い数え方）は 3 以上だが、E2 どおりの「開始位置が左端の終わり以降の完了済み正解文節の数」は 3 未満だった。その 187 回のうち 132 回は margin・一致・保留条件もすべて満たしており、緩い数え方なら流れていた。これらはすべて左端が正解文節の途中で終わる場面（ずれた文節）である。
- **Source**: クローンの `out/probe.jsonl` の `loose`（`gends[j] > tr.end`）と `strict`（`gstarts[j] >= tr.end`）の比較（`pr.py`）
- **Confidence**: medium
- **Why it matters here**: 数え方の実装の取り違え（開始位置でなく終わり位置で判定する、入力中の正解文節を数える等）は、ずれた文節を早く流して早期確定率を上げ誤確定を増やす方向に効く。E2 の境界（開始位置 ≥ 左端の終わり）は数字を良く見せないための要の条件で、E1・E2 の held-out テストで固定する価値が高い。

## Finding: 正解文節で数えると、エンジンから見える右の文節が 3 未満のまま流れる場面がある（IME が知り得ない近似の楽観分）

- **Claim**: 試作で強制でなく流れた 82 回の、その判定でのいちばん左より右のエンジン文節数は 2 が 6 回（7.3 %）、3 が 58 回、4 が 18 回。0 は 0 回。流れたときの「右の完了済み正解文節数」は 82 回すべてちょうど 3。
- **Source**: クローンの `out/probe.jsonl` の `right_eng`（`st.tracks.len() - 1`）と `strict` の分布（`pr.py`）
- **Confidence**: medium
- **Why it matters here**: 正解の境界で数えることは INTENT の裁定（C7）だが、約 7 % の流しはエンジンの区切りで数えれば待つ場面で、N3（IME で実現できる数字のように書かない）の根拠になる数字。右のエンジン文節が 0 で流れる場面は samples で 0 件で、同音語保留の `right_available < 1` は新規則の流しの場面では samples 上で働かない（stack の質問 3 の材料）。

## Finding: 新規則では流せる正解文節に構造上の上限があり、強制的に流れる割合は高いまま残る

- **Claim**: samples で、文内で右に正解文節が 3 つ以上ある正解文節は 480 中 216（45.0 %）で、これが新規則で早期に流れうる上限（右の 3 文節は同じ文の中にしかないため）。試作の早期確定は 74（15.4 %）、`forced_flush_share` は M002 の 86.7 % から 84.6 %。Tatoeba は正解文節 26149 / 採用 5144 文で 1 文あたり 5.08 文節（samples は 5.33）。
- **Source**: クローンの `out/sim-m003/gold.jsonl`（文ごとの `max(0, 文節数 − 3)` の和）、`out/eval-m003/metrics.csv` の `main` 行；docs/public-corpus.md 要約の表（`gold_bunsetsu`・`adopted_sentences`）
- **Confidence**: medium
- **Why it matters here**: 確信度の注記: 上限は定義から確実。Tatoeba への当てはめは文の長さの分布を見ていないので推定。INTENT Risks の「強制の流しの割合がさらに上がる可能性」に対し、少なくとも samples では下がったが、半分以上の正解文節は句点類まで構造的に流れない。強制の割合の高さを規則の失敗と読まないよう、docs でこの上限を説明する必要がある。早期確定 600 件（E9）は Tatoeba で M002 の 1730 件と同程度以上と見込まれるが、samples の比からの粗い推定にすぎない。

## Finding: samples では新規則の試作で誤確定が 7 → 1 件に減ったが、件数が少なく区間推定には足りない

- **Claim**: samples 打鍵単位の `eval` 主設定で、M002 規則は早期確定 64・誤確定 7（10.94 %、rule-of-three 上限 4.69 %）・文末正解率 84.58 %、試作の新規則は早期確定 74・誤確定 1（1.35 %、同 4.05 %）・文末正解率 93.13 %。確定遅れ打鍵数の平均は 16.90 → 17.02、中央値 18 → 18、p95 35 → 36。
- **Source**: クローンの `out/eval-m002/metrics.csv`・`out/eval-m003/metrics.csv` の `main` 行（`early_flushed`・`early_wrong`・`misdecision_rate`・`rule_of_three_upper`・`final_accuracy`・`lag_keys_*`）
- **Confidence**: medium
- **Why it matters here**: 確信度の注記: 試作による。早期確定 74 は 600 未満で、E9 の「件数不足」に当たる規模。設計の意図（流す時点で右 3 文節を使って決める）は誤確定を減らす方向に働く兆候があり、遅れはほぼ増えない。ただし samples の値は結論に使えず、Tatoeba 主設定（SC3）が必須。試作の値は実装後の samples の参考値として planner が使える。

## Finding: 新規則では判定 1 回あたりの記録上の再評価時間がほぼ 2 倍になり、p95 は samples で 27 → 50 ms

- **Claim**: 判定回数は両規則とも 2153（判定は読みが伸びた打鍵で行うので規則に依らない）。preedit の平均は 11.54 → 12.16 文字（かな 10.89 → 11.51、打鍵 19.47 → 20.60）、最大 32 → 36、preedit 内のエンジン文節は平均 3.02・最大 7。記録された `elapsed_us` の合計は 16.8 s → 32.1 s（1.91 倍）、`reeval_p95_ms` は 27.44 → 49.65。preedit の長さ別の平均は 5 かな以下 3.35 → 3.87 ms、6〜10 で 4.04 → 7.36 ms、11〜20 で 8.70 → 16.42 ms、21 以上で 25.09 → 43.38 ms（21 以上の判定数は 162 → 232）。
- **Source**: クローンの `out/sim-m002/steps.jsonl`・`out/sim-m003/steps.jsonl`（`judged` 行）を `an.py` で集計；`out/eval-*/metrics.csv` の `reeval_p95_ms`；src/engine/mod.rs `Engine::decide`（決定済み文節は `decided_mask` で候補の差し込み対象から外れる）
- **Confidence**: medium
- **Why it matters here**: 確信度の注記: 同居負荷あり。倍率は同じ機械・同じ時間帯の比較。preedit 長の伸びは 5 % 程度で小さいが、決定済みの文節がなくなる（全文節を毎回変換し直し、全文節に候補を差し込んで採点する）ため、同じ preedit 長でも採点が重くなる。Tatoeba の p95 119 ms（21 かな以上で p95 288 ms）はさらに悪化しうる（目安 50 ms は停止条件ではない、INTENT Constraints）。

## Finding: M002 の再評価時間は暴走検出（detect）の時間を含まず、新規則との比較は記録値で 2 倍・壁時計で約 1.3 倍

- **Claim**: `Engine::judge` は `Response.elapsed` を detect（決定済みがあるときの制約なし変換と採点）の前で測り、detect の時間は `stats.last_detect` に入るだけで `elapsed_us`・`reeval_p95_ms` に入らない。新規則は決定済み文節を持たないので detect が走らない。壁時計では `eval` 主設定の `main_elapsed_s` が 26.38 → 34.56 s（1.31 倍）、`sim` 全体が 23.96 → 32.26 s（1.35 倍）で、記録上の 1.91 倍より小さい。
- **Source**: src/engine/mod.rs（`let elapsed = t0.elapsed();` の後に `if req.detect { … self.stats.last_detect = t1.elapsed(); }`）；src/eval/mod.rs:17；クローンの `out/eval-*/run.json`、`/usr/bin/env time -v` の Elapsed
- **Confidence**: medium
- **Why it matters here**: 確信度の内訳: コードについては high、倍率については medium。SC3 で M002 規則と新規則の `reeval_p95_ms` を並べると、同じ定義の列でも新規則が不利に見える（M002 側は detect 分を含まない）。列の定義は SC2・N5 で変えられないので、docs に「M002 の値は detect を含まない」ことを注記する必要がある。所要時間の見積もりは記録値でなく壁時計で行う。

## Finding: 掃引は新規則のほうが速い（採点のメモが規則の設定に依らず当たる）

- **Claim**: samples の `eval` 全体（主設定 + 掃引 13 設定前後、samples 90 文は `--sweep-limit 500` 未満なので全文）で `elapsed_s` は M002 規則 156.2 s、試作の新規則 96.6 s。主設定を除いた掃引部分は約 130 s → 約 62 s。
- **Source**: クローンの `out/eval-m002/run.json`・`out/eval-m003/run.json`（`elapsed_s`・`main_elapsed_s`）；src/eval/mod.rs:5-11（掃引は採点のメモを有効にして走る）；src/engine/mod.rs `Engine::score`（メモの鍵はプロンプトと候補の組）
- **Confidence**: medium
- **Why it matters here**: 確信度の注記: 原因はコードからの推論。メモの当たり数は測っていない。新規則では判定器への要求が決定の状態（FixedSpan）に依らないので、閾値・`hold` を変えた掃引で同じ要求が繰り返され、メモが当たる。SC3 の部分集合での閾値・`hold` 掃引は M002 より安く済む見込み。`right_context` の掃引は切り詰め位置が変わるので当たりにくい。

## Finding: Tatoeba 主設定の新規則での所要時間は M002 の 1.3〜1.9 倍、主設定で約 1.5〜2.2 時間の見積もり

- **Claim**: M002 の Tatoeba 打鍵単位主設定は `main_elapsed_s` 4135 s・`elapsed_s` 4665 s（同居負荷あり）。判定の記録時間は長さ別の判定数と平均から約 3560 s。壁時計の倍率 1.31 を当てると主設定は約 5400 s、記録時間の倍率 1.91（長さ別の倍率 1.16〜1.89 を当てると判定時間 約 6230 s）を当てると約 6800〜7400 s。掃引（M002 で約 530 s）はメモにより同程度以下と見込む。合計は約 1.5〜2.3 時間。最大常駐メモリは samples で 432 → 392 MB（eval）と増えていない。
- **Source**: docs/public-corpus.md 要約の表（`main_elapsed_s`・`elapsed_s`・`max_rss_mb`）と「速度と実行時間」の長さ別の表；クローンの samples 測定（上の 3 finding）；計算は `python3 -c` で長さ別の判定数 × 平均 × 倍率
- **Confidence**: low
- **Why it matters here**: 確信度の注記: Tatoeba の preedit は samples より長く 21 かな以上が判定の 23 % を占め、そこでの倍率は samples の 1.73 からの外挿。負荷の状態にも依る。SC3 の主設定は現実的な時間（数時間以内）で完走すると見込めるが、1 時間を大きく超える。LESSONS.md M002 行どおり、task Verify に Tatoeba 規模の eval を入れず、目安の時間や p95 を停止条件にしない（停止条件は「速度実測が README 値の 2 倍以上遅い」だけ）。README の所要時間の目安（SC5 #12）は M003 の実測と負荷の有無で書き直す必要がある。

## Finding: 新規則の判定では左端以外の文節の margin も毎回計算しており、これが重さの主因になりうる

- **Claim**: 新規則で流しの判断に使うのは左端（と同じ判定で続けて流す左からの文節）の margin・一致・保留条件だけだが、`Engine::judge` は preedit の全文節を判定対象にし、`cut_points` で文節ごとに `segs[i + right_context]` の終わりで切った読みを別に `decide` する（2 回の `Zenz::score`）。試作で同じ判定で 2 文節以上続けて流れたのは 82 回中 1 回だけ。
- **Source**: src/engine/mod.rs `impl Judge for Engine`（`judged` マスク、`group_cuts` ごとの `self.decide`）、src/engine/logic.rs:244-263（`cut_points`・`group_cuts`）；クローンの `out/probe.jsonl`（`k > 0` の flush 1 件）
- **Confidence**: medium
- **Why it matters here**: 確信度の注記: どの部分が時間の何割かは測っていない。判定対象を「数の条件を満たす左からの文節」だけに絞れば判定 1 回あたりの採点を減らせる余地がある。ただし `steps.jsonl` に各文節の margin を記録する（SC1）範囲や Judge の要求の形を変えることになり、M002 規則の出力の一致（SC2・E7）を壊さない形にする必要がある。E3 の「左から続けてまとめて流す」は samples でほぼ起きないので、held-out テストは合成の判定器で作る必要がある。

## Assigned questions — answers

- エンジン文節と正解文節の区切りがずれる場合に、E1・E2 の数え方を実装する方法（文字位置の対応づけ）と、samples でのずれの頻度。 → 頻度（pitfalls 担当分）: M002 規則の samples では早期に流れたエンジン文節の 61.6 %（151 中 93）、全エンジン文節の 48.0 % が正解文節の境界でない位置で終わる。新規則の試作では判定時の左端の 37.3 %、流れた左端の 20.7 %（82 中 17）がずれる。E2 を緩めて正解文節の残りを数えると判定の 9.1 % で流す条件が変わり、ずれた文節を早く流す楽観側に偏る。正解の境界で数えることで、エンジンの右の文節が 2 しかないまま流れる流しが 7.3 % ある（楽観側の近似）。対応づけの試作は「完了済み正解文節 j で、文の読みのバイト位置で開始位置 ≥ 左端のエンジン文節の終わり」で数えた（実装方法の詳細は stack 担当）。出典: クローンの probe.jsonl・log.jsonl の集計（上の finding）。
- 新規則での判定回数・preedit 長・所要時間の見積もりと、Tatoeba 主設定が現実的な時間で完走するか。 → 判定回数は規則に依らず同じ（samples 2153）。preedit は平均 +5 %（かな 10.89 → 11.51）、最大 32 → 36 文字。記録上の再評価時間は約 1.9 倍（samples p95 27 → 50 ms）だが、M002 の記録は detect を含まず、壁時計では主設定 1.31 倍。掃引はメモで速くなる（samples 約 130 → 62 s）。Tatoeba 主設定は約 5400〜7400 s、全体で約 1.5〜2.3 時間と見積もり、完走は現実的だが task Verify には入れられない（LESSONS.md M002 行）。出典: クローンの samples 測定と docs/public-corpus.md の M002 記録。

## Dead ends

- エンジンの統計（`EngineStats.score_calls`・`truncated_judged`）で採点回数の内訳を出す — `sim`・`eval` の出力に載らず、取り出すには計装の追加が要るので見送った。時間の内訳は壁時計と記録時間の差でだけ推定した。
- Tatoeba の文の長さの分布から構造上の上限（右に 3 文節ある正解文節の数）を出す — コーパスを読まない制約のため不可。docs/public-corpus.md の正解文節数と文数の平均だけを使った。
- 試作で早期確定 600 件の見込みを出す — samples の早期確定 74 件からの比の外挿しかできず、Tatoeba で M002 の 6.62 % がどう変わるかは測定しないと分からない。
