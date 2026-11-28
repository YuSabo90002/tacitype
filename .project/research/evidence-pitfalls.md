# Evidence — pitfalls

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: pitfalls
Questions assigned: 打鍵単位での判定回数と所要時間の見積もり、主設定で早期確定 600 文節を得るのに要る文数、掃引を部分集合にする既定の文数。; 打鍵単位で M001 の閾値・保留条件の既定値がそのまま使えるか（使えない場合は、既定値を変えずに掃引の結果として報告する）。

測定の条件（全 Finding 共通）: HEAD 28f6ad0 のスクラッチクローン（`/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m002-pitfalls/repo`、`nix develop -c scripts/fetch-assets.sh` は全資産 cached、`cargo build --release`）。入力は `samples/` のみ（90 文採用・正解文節 480）。CPU は AMD Ryzen 7 9800X3D、xsmall、メモなし（掃引のみメモあり）、直列。打鍵単位の挙動は、スクラッチ専用の使い捨て例 `examples/probe_ks.rs`（src/sim/mod.rs の規則を写し、`prep` の `keys` を `sweet_engine::romaji::Composer`＋`config/romaji.tsv` に 1 打鍵ずつ与え、かなが増えた打鍵の後だけ判定する。検出（detect）は省略）で測った。ソースのワークツリーは変更していない。「1 文 1 段落」は Tatoeba の 1 行 1 文を模して、サンプルの各文を別段落にした派生入力（スクラッチ内 `out/prep/lines.jsonl`）。

## Finding: 打鍵単位の判定回数は文節単位の 4.49 倍、打鍵の 43 % は読みを変えない

- **Claim**: samples（90 文・正解文節 480）の `keys` を連結して Composer に通すと、打鍵 3773（7.86 / 文節、41.9 / 文）、かなが増える打鍵 2153（4.49 / 文節）、増えない打鍵 1620（42.9 %）。文ごとの往復（打鍵→かな＝読み）の不一致 0 件。判定を「読みが変わった打鍵の後」に限ると判定回数は 2153 で、文節単位（480）の 4.49 倍。
- **Source**: `probe_ks out/prep/corpus.jsonl stats` の出力（上記スクラッチクローンで実行）；config/romaji.tsv；sweet-ime aff073b `crates/engine/src/romaji.rs` `Composer::push`/`kana`/`pending`（~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b）
- **Confidence**: high
- **Why it matters here**: SC1 の判定回数と SC5 の所要時間の倍率の土台。steps.jsonl の行数は打鍵数（文節数の 7.86 倍）になり、そのうち 43 % は「判定なし」と明示する行になる（E1）。

## Finding: 1 判定あたりの時間は文節単位とほぼ同じで、総時間は判定回数に比例する（約 4.2〜4.4 倍）

- **Claim**: 判定時間の合計は、文節単位 `sim::run` 4.78 s（480 判定、平均 9.96 ms、score 呼び出し 1897）に対し、打鍵単位 20.2 s（2153 判定、平均 9.37 ms、p50 7.47 ms、p95 36.4 ms、max 129 ms、score 呼び出し 6798）。1 文 1 段落の入力では 22.0 s（0.244 s / 文、45.8 ms / 正解文節）。メモなしの最大常駐メモリは 249 MB。
- **Source**: `probe_ks … bunsetsu`／`ks-gold` の出力；`tacitype sim` の steps.jsonl（480 行、平均 9.39 ms、p95 24.7 ms）
- **Confidence**: high
- **Why it matters here**: 再評価時間の目安（p95 < 50 ms、Constraints）は打鍵単位でも満たす（36.4 ms）。所要時間は「正解文節数 × 約 46 ms」で見積もれる。

## Finding: 掃引 23 点（メモあり）は主設定の約 4.7 倍かかり、メモのメモリが文数に比例して増える

- **Claim**: 1 文 1 段落の samples で、M001 と同じ点（保留 1・2・3、読点 period、右文脈 0・1・2、閾値 0〜8 の 3.0 以外 16 点＝実行される 23 点）を打鍵単位・メモありで直列に回すと 103.3 s（1.15 s / 文）、主設定（メモなし）22.0 s の約 4.7 倍。メモは掃引の間ずっと保持され（src/eval/mod.rs:127-131）、最大常駐メモリは 425 MB（メモなし 249 MB との差 約 175 MB / 90 文）。参考：M001 の文節単位 `eval` 全体は 36.3 s（主設定＋掃引）。
- **Source**: `probe_ks out/prep/lines.jsonl ks-sweep` の出力（`VmHWM`）；`time target/release/tacitype eval`；src/eval/compare.rs:80-120；src/engine/mod.rs:181-197（メモは (prompt, 候補列) をキーに無制限の HashMap）
- **Confidence**: medium
- **Why it matters here**: SC5 の部分集合の既定文数を決める制約。線形外挿では掃引 1000 文でメモ 約 1.9 GB・約 19 分、2000 文で 約 3.9 GB・約 38 分（estimate）。

## Finding: 打鍵単位では M001 の既定値（閾値 3.0・保留 3）のまま誤確定率が 2.3 % から 7〜10 % に上がる

- **Claim**: samples・既定設定で、文節単位は早期確定 87・誤確定 2（2.30 %）・文末の正解率 93.96 %。打鍵単位（保留を正解文節の数で数える場合）は早期確定 81・誤確定 7（8.64 %）・文末の正解率 84.2 %。保留を判定の回数で数えると 104・9（8.65 %）、打鍵の数で数えると 108・11（10.2 %）。1 文 1 段落では 85・6（7.06 %）。
- **Source**: `probe_ks out/prep/corpus.jsonl ks-gold|ks-judge|ks-key` と `bunsetsu` の出力；`tacitype eval` の出力（87 / 2）
- **Confidence**: medium
- **Why it matters here**: 「既定値がそのまま使えるか」（Q2）への直接の答えで、使えない。SC4 の結論や docs/public-corpus.md の比較で、既定値での打鍵単位の誤確定率が高く出る前提で読む必要がある。

## Finding: 誤確定は打ちかけの末尾の文節で決定することから来る（決定の 6 割が正解の区切りでない位置で終わる）

- **Claim**: 打鍵単位・既定設定で、決定 520 件のうち 310 件（59.6 %）は区間の終わりが正解文節の区切りでない（打ちかけの語で決定している）。文節の途中の打鍵で決定して早期に流れたエンジン文節 102 のうち 26 が誤り（25 %）。一度決定すると区切りが固定されるため、文末の正解率も 94 % → 84 % に落ちる。検証のため「右に 1 文節以上ないと決定しない」を足すと（規則の変更で、既定値ではない）、誤確定は 3/112（2.68 %）、文末の正解率 93.3 % に戻り、早期確定は 112（23.3 %）に増える。
- **Source**: `probe_ks … ks-gold`（`decided_total=520 decided_end_not_gold_boundary=310 mid_dec_early_segs=102 mid_dec_early_wrong_segs=26`）と `REQUIRE_RIGHT=1 probe_ks … ks-gold` の出力；src/sim/mod.rs:358-384（決定の条件で右文脈が要るのは同音語の条件だけ）
- **Confidence**: medium
- **Why it matters here**: Risks の「打ちかけの読みで第一候補が揺れ、閾値が合わない」が実際に起きていることを示す。規則を変えるかは INTENT の範囲（既定値を変えずに報告）を超えるので、decide か NEEDS-USER で扱う論点。

## Finding: 打鍵単位の閾値掃引では誤確定が閾値で下がる（5.0 で 1/85）

- **Claim**: 1 文 1 段落の samples・打鍵単位の掃引で、閾値 t ごとの（早期確定, 誤確定）は 0: (90, 21)、1: (80, 16)、2: (79, 10)、3: (85, 6)、4: (84, 3)、5: (85, 1)、5.5: (81, 1)、6: (66, 1)、6.5〜8: 誤確定 0（早期確定 53→31）。保留 1・2・3 は (127, 8)・(98, 7)・(85, 6)、読点 period は (35, 0)、右文脈 0・1・2 は (36, 1)・(77, 5)・(81, 5)。文節単位（M001）では閾値 3〜5 で誤確定 2→1 とほぼ平らだった。
- **Source**: `probe_ks out/prep/lines.jsonl ks-sweep` の出力；`tacitype eval` の out/eval/tradeoff.csv・hold.csv
- **Confidence**: low
- **Why it matters here**: 既定値を変えず、SC5 の掃引の結果として「打鍵単位では閾値の高い側が良い可能性」を報告する根拠になる。600 件規模での再測定が要る。

## Finding: 保留数を何で数えるかでコードの意味が黙って変わる

- **Claim**: 流す条件 `t - tr.since >= hold` と延長の判定 `t - tr.appear >= hold` はステップ番号 `t` の差で数える（src/sim/mod.rs:384, 404）。ステップを打鍵にそのまま置き換えると「保留 3 文節」が「3 打鍵」になる。測定では、保留を正解文節・判定回数・打鍵数で数えた場合で早期確定率が 16.9 %・21.7 %・22.5 %、誤確定率が 8.6 %・8.7 %・10.2 % と違う。同じく `mean_preedit_chars` と `reeval_p95_ms` はステップ全体で平均・p95 を取る（src/eval/metrics.rs:70-75）ため、判定しない打鍵（43 %）を行に含めると、平均 preedit 長が変わり、p95 が 0 µs の行で下がって見える。
- **Source**: src/sim/mod.rs:358-404；src/eval/metrics.rs:60-90；`probe_ks` 3 方式の出力
- **Confidence**: high
- **Why it matters here**: SC2（既存の列の定義を変えない）・N5・N6・M001 SC11 の「良く見せない」に直接かかる。planner は保留の単位と、時間・preedit の列をどの行で数えるかを契約に書く必要がある。

## Finding: 早期確定は短い文ではほとんど出ず、文数の見積もりは文の長さで大きく変わる

- **Claim**: samples の文節単位・既定設定で、正解文節 2〜4 個の文（27 文・92 文節）は早期確定 0 件、5 個 10.6 %、6 個 19.9 %、7 個 32.7 %。打鍵単位（1 文 1 段落）では 2〜3 個 0 件、4 個 11/68（0.65 件 / 文）、5 個 11/85、6 個 22/156、7 個 28/98。全体では早期確定 0.94 件 / 文（85/90、平均 5.33 文節 / 文）。
- **Source**: out/eval/gold.jsonl の文ごと集計（`tacitype eval`）；`probe_ks out/prep/lines.jsonl ks-gold` の `len=` 行
- **Confidence**: medium
- **Why it matters here**: Tatoeba の文は短い（Risks）ので、早期確定 600 を得る文数はサンプルからの単純な比例より多くなる。保留 3 と文末の強制流しで、4 文節以下の文はほぼ寄与しない。

## Finding: prep の `keys` は文節ごとに綴るため、E1・E2 の境界の打鍵が出てこない

- **Claim**: `RomajiTable::to_keys` は文節の読みの末尾を入力の終わりとして扱い、文節末の「ん」を `nn`、「っ」を `xtu` と綴る（src/corpus/romaji.rs:17-18、src/corpus/mod.rs:222-229 で文節ごとに呼ぶ）。このため文節をまたぐ重ね子音（E2）は `keys` を連結しても現れず、文節の最後の打鍵の後に未変換のローマ字が残る場合は samples で 0 件（測定）。
- **Source**: src/corpus/romaji.rs:1-20, 125-160；src/corpus/mod.rs:220-232；`probe_ks … stats`（`pending_at_bunsetsu_end=0 bunsetsu_ending_small_tsu=0 bunsetsu_ending_n=1`）
- **Confidence**: high
- **Why it matters here**: SC1 は「`prep` の `keys` を 1 打鍵ずつ与える」と書き、E2 は文節をまたぐ「っ」を held-out にしている。今の `keys` のままでは E2 の場面が実データで起きず、テストで作るか、文単位で綴り直すか（prep の出力が変わり SC3 の一致に響く）の判断が要る。

## Finding: eval は主設定の結果を掃引の前に書き、書き込みはすべて非原子的

- **Claim**: `eval` は主設定の `log/gold/steps.jsonl`・`run.json`・`metrics.csv` を書いてから掃引に入る（src/eval/mod.rs:122-132）。書き込みはすべて `std::fs::write` で一時名と改名を使わない（src/eval/mod.rs:68-69、src/sim/mod.rs:537-567、src/learn/mod.rs:130-134）。掃引の途中で止めると、新しい `metrics.csv`・`run.json` と前回の `tradeoff.csv` などが混ざって残る。`write_jsonl` は全行をメモリに溜めてから書く。
- **Source**: src/eval/mod.rs:60-135；src/sim/mod.rs:537-567
- **Confidence**: high
- **Why it matters here**: E11（止めた実行が完了扱いにならない）は今のコードでは満たされない。打鍵単位で実行時間が延びる（掃引が数十分）ほど、途中停止が現実の場面になる。

## Finding: 出力ファイルの大きさは打鍵数に比例して増える（estimate）

- **Claim**: M001 の steps.jsonl は 1 行 約 77 バイト（480 行で 36.8 KB）、log.jsonl は 310 KB / 90 文。打鍵単位では steps.jsonl が打鍵数（文節の 7.86 倍）の行になり、SC1 で読み・未変換ローマ字・打鍵を足すと 1 行 約 150 バイト（estimate）で、約 6 KB / 文、1 万文で 約 60 MB。log.jsonl の `history` は表記が変わるたびに増え、打鍵単位では 1 文節あたりの判定が 4.5 倍になる。
- **Source**: `ls -la out/sim out/eval`；src/sim/mod.rs:105-160（StepRecord・SegmentRecord）
- **Confidence**: low
- **Why it matters here**: SC5 の規模で `out/` が数百 MB になりうる。`out/` は追跡されない（SC8）が、ディスク・メモリ（全行をメモリに溜める）の見積もりに入る。

## Finding: 左文脈は sweet-zenz 側で 40 文字に切られ、KV キャッシュは 1 枠だけ

- **Claim**: `Zenz::prompt` は左文脈の末尾 `MAX_CONTEXT_CHARS = 40` 文字だけを使う。KV キャッシュはプロンプト接頭部の 1 枠（`prefix_cache: Mutex<Option<PrefixCache>>`）で、1 回の `judge` で全体の読み・切り詰めた読み・左文脈なしの同音語採点を交互に呼ぶため、毎回入れ替わる。それでも 1 判定の平均時間は文節単位 9.96 ms、打鍵単位 9.37 ms とほぼ同じだった。
- **Source**: sweet-ime aff073b `crates/zenz/src/lib.rs:25, 27-39, 82-107, 119-163`；src/engine/mod.rs:9-15, 294-300；`probe_ks` の判定時間
- **Confidence**: high
- **Why it matters here**: 打鍵単位で preedit が 1 字ずつ伸びても、キャッシュの効き方による悪化は測定では見えず、所要時間は判定回数で見積もってよい。preedit や左文脈を 40 文字より長く取る前提の設計は効かない。

## Assigned questions — answers

- 打鍵単位での判定回数と所要時間の見積もり、主設定で早期確定 600 文節を得るのに要る文数、掃引を部分集合にする既定の文数。 → 判定回数は正解文節あたり 4.49 回（samples、打鍵 7.86 / 文節のうち 43 % は判定なし）で文節単位の 4.49 倍。主設定の所要時間は実測で 0.244 s / 文（45.8 ms / 正解文節、p95 36.4 ms）、23 点の掃引はメモありで 1.15 s / 文（主設定の約 4.7 倍）、メモで 約 175 MB / 90 文増える。打鍵単位の早期確定は samples で 0.94 件 / 文（17.7 %）なので 600 件には 約 640 文が要るが、4 文節以下の文はほぼ寄与しないため、短い Tatoeba では 0.4〜0.65 件 / 文として 約 920〜1500 文（estimate）。主設定は全採用文（少なくとも 2000 文、主設定 約 8 分）で走らせて実際の早期確定数を確かめ、掃引の部分集合の既定は 500 文（約 10 分、メモ 約 1 GB、estimate）が目安（出典: probe_ks の stats・ks-gold・ks-sweep の実測と線形外挿）。
- 打鍵単位で M001 の閾値・保留条件の既定値がそのまま使えるか（使えない場合は、既定値を変えずに掃引の結果として報告する）。 → そのままは使えない。samples で既定値（3.0 / 1.39 nats・保留 3）のまま打鍵単位にすると誤確定率は 2.3 %（2/87）から 7.1〜10.2 %（6/85〜11/108）、文末の正解率は 94 % から 84 % に下がる。原因は打ちかけの末尾の文節での決定（決定の 59.6 % が正解の区切りでない位置で終わる）で、閾値の掃引では 4.0 で 3/84、5.0 で 1/85 と下がり、保留を何で数えるか（正解文節・判定・打鍵）でも結果が変わる。既定値は変えず、閾値・保留の掃引と、保留の数え方を明記した結果として報告する。件数は 0〜21 件で区間推定には足りない（出典: probe_ks の bunsetsu・ks-gold・ks-judge・ks-key・ks-sweep、REQUIRE_RIGHT 比較）。

## Dead ends

- Tatoeba の文の長さ・文節数の分布 — 入力を samples に限る指示のため測っていない（domain の担当）。文数の見積もりは samples の文の長さ別の早期確定数からの推定に留まる。
- `/usr/bin/time -v` での最大常駐メモリ — この環境にない。プローブ内で `/proc/self/status` の `VmHWM` を読んで代えた。
- 本物の打鍵単位の `eval`（SC2 の確定遅れ打鍵数の正式な定義、detect を含む規則）— まだ実装がないため、スクラッチの近似実装での値。確定遅れ打鍵数（平均 16.4、中央値 16、p95 36、強制流しの割合 0.83）は数え方が近似で、Finding には入れていない。
