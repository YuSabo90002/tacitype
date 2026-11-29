# Evidence — pitfalls

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: pitfalls
Questions assigned: `stable:K` の正確な定義（M004 の捨てコードの定義をそのまま仕様にするか）と、IME の「主ループに反映された判定の回数」を tacitype の「読みが伸びた打鍵ごとの判定の回数」と同じものとして扱ってよいか; hold 4 の予備の測定に備えて `decision.hold` の範囲の検査（1..=3）を広げることを、この milestone の範囲に入れるか

測定の条件（samples の finding 共通）: 使い捨てのクローン `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m005-pitfalls/tacitype`（d27ddb1 の checkout）だけで実行した。M004 の捨てコード `m004-pitfalls/count-variants.patch` をそのまま当て、さらに使い捨ての 2 点を足した。(1) 環境変数 `TACITYPE_PUNCT=attach` のとき、`judge_and_flush` で応答の文節を後処理する。読みの頭の句読点（E10 の 6 文字）を前の文節の読み・表記・end に移し、句読点だけの文節は前の文節に合わせる。前の文節がない句読点だけの文節は、判定を待たずに流す。(2) `TACITYPE_MATCH=loose` のとき、判定をまたぐ文節の対応づけを「start が同じで、末尾の句読点を除いた読みが同じ」に緩める。hold 4 のために、クローンの中だけで `src/sim/config.rs` の検査を 1..=9 に広げた。手順は `CARGO_NET_OFFLINE=true nix develop -c` の中で、`scripts/fetch-assets.sh`（すべて cached）→ `cargo build --locked --release` → `tacitype prep samples`（採用 90 文・正解文節 480）→ 組み合わせごとに `tacitype sim`（既定設定: m003・打鍵単位・hold 3・閾値 3.0・preedit・xsmall）の順。集計は `m005-pitfalls/an.py`（M004 の an.py と同じ式）で行った。採点は、どの組み合わせでも従来どおり正解文節との整列で行っている。Tatoeba と `~/.cache/tacitype/corpus` は読んでも走らせてもいない。例文の本文は引用しない。sim 1 本の所要は 23〜40 秒（負荷のある機械）。

## Finding: 句読点の扱いを応答の後処理として m003 の経路だけに入れれば、`punct = "count"` では M003 の samples の値がそのまま出る

- **Claim**: 後処理を切った状態（`TACITYPE_PUNCT=count`）の gold の値は、早期確定 77・誤確定 1・1.30 %（Wilson 0.2–7.0）・文末の正解率 92.71 % だった。これは evidence-codebase と docs/public-corpus.md の M003 の samples の値（77・1・1.30・92.71）と一致する。eng（76・2・2.63 %）と stable:3（73・1・1.37 %）も、M004 の記録と一致した。打鍵単位の新しい処理は、`judge_and_flush`（m003）の応答を受け取った直後だけで分岐する。`judge_and_apply`（m002）の経路には触れない。
- **Source**: 使い捨てクローンの `out/sim-c-{gold,eng,st3}/gold.jsonl`・`steps.jsonl` を an.py で集計した結果。src/sim/mod.rs `judge_step`（m002・m003 の分岐）と `judge_and_flush` の `check_response` の直後。.project/archive/004-sekkai-implicit-commit-skeleton/research/evidence-pitfalls.md
- **Confidence**: high
- **Why it matters here**: SC1・E1 の「`punct = "count"` で M003 の samples の値が一致」と N5（M001・M002 の出力を変えない）は、句読点の処理を m003 の応答の後処理に閉じ込め、`count` のときはその処理を丸ごと飛ばす形なら守れる。m002 の経路や、エンジンに渡す読みを変える形は、fixture を崩す危険がある。

## Finding: 句読点を前の文節に付けると、`gold` の数え方の値そのものが動く

- **Claim**: samples の gold を `attach` で走らせると、早期確定は 77 → 90、誤確定は 1 → 2（2.22 %、Wilson 0.6–7.7）、文末の正解率は 92.71 % → 93.96 % になった。正解文節 480 のうち区切りが合う文節（`boundary_ok`）は 309 → 400、強制で流れた文節は 403 → 390 だった。正解文節は句読点を前の文節に付けている（src/corpus/bunsetsu.rs:6-8）。一方、エンジンは「、」を次の文節の頭に置く。このため `count` では、正解との整列で 2 つの正解文節が 1 つのグループにまとまり、片方が強制ならグループ全体が強制扱いになっていた（src/sim/mod.rs `finish_sentence` の `forced = outs.iter().any(...)`）。`attach` ではこのまとまりがほどける。
- **Source**: 使い捨てクローンの `out/sim-c-gold`・`out/sim-a-gold` の `gold.jsonl`（`forced`・`correct`・`boundary_ok`）の集計。src/sim/mod.rs `finish_sentence`。src/corpus/bunsetsu.rs:1-8
- **Confidence**: medium
- **Why it matters here**: INTENT の Risks で予想していたとおり、SC3 の比べる基準は M003 の 5.57 % ではなく、`attach` で測り直した Tatoeba の `gold` にする必要がある。文末の正解率も動くので、「句読点の扱いを変えても正解率は変わらない」という前提は使えない。E4・E5 の重なりの判定では、同じ扱いで測った gold・eng・stable:3 を並べ、扱いを記録に書く必要がある（SC7）。

## Finding: samples では、正解境界でない位置の流し（位置ずれ）はすべて句読点の位置から来ていた

- **Claim**: 強制でない流しのうち、終わりが正解境界でないものの数は次のとおり。gold は 86 中 18（20.9 %）→ `attach` で 85 中 0。eng は 95 中 26 → 84 中 1。stable:3 は 85 中 19 → 74 中 0。eng の流しで右の入りきった正解文節が 3 未満のものも、95 中 35（36.8 %）→ 84 中 13（15.5 %）に減った。stable:3 では 85 中 16 → 74 中 3。後処理の内訳（gold の実行の延べの回数）は、頭の句読点の移動 679・句読点だけの文節の合流 470・表記が句読点で始まらない例 0・前の文節がない例 0 だった。
- **Source**: 使い捨てクローンの `out/sim-{c,a}-{gold,eng,st3}/steps.jsonl` の `aligned`・`right_done` の集計。stderr の `PUNCTSTAT` 行の件数（`out/err-a-*.log`）。docs/public-corpus.md「この数字の位置づけ」
- **Confidence**: medium
- **Why it matters here**: SC5 で書く「位置ずれ 20.9 %」と「楽観分 74.4 %」は、`count`（M003・M004 の扱い）で測った値になる。新しい既定の `attach` では、samples の位置ずれは 0 になる。N2 の書き分けと同じく、文書では数字ごとに句読点の扱いを明記する必要がある。書かないと、既定の扱いの値と誤読される。

## Finding: M004 の `stable:K` の定義は E2 の「`stable:1` は `eng` と同じ」を満たすが、`attach` では読点が付いた瞬間に生存回数が 0 に戻る

- **Claim**: 捨てコードの定義は 3 点ある。(a) `Track.seen` は、直前の判定に同じ start・end の文節があれば +1 し、なければ 0 から始める。表記が変わっても数は続く。(b) 流す候補 `tracks[0]` を除き、いちばん右も除いた `tracks[1..len-1]` のうち、`seen + 1 >= K` のものを数え、hold 以上か比べる。(c) 流す候補自身の安定は問わない。この定義では、`stable:1` の gold.jsonl は `eng` とバイト一致した（`count`・`attach` の両方）。`attach` では、読点を打った時点で前の文節の end が読点の分だけ伸びる。そのため start・end の一致では別の文節とみなされ、回数が 0 に戻る。緩めた対応づけ（start と、末尾の句読点を除いた読み）で数を引き継いだ例は、samples で延べ 162 回あった。それでも早期確定 79・誤確定 1・1.27 %・文末 93.96 % は変わらなかった。右の正解文節の分布が 1 件動いただけだった。
- **Source**: scratchpad `m004-pitfalls/count-variants.patch`。使い捨てクローンの `cmp out/sim-c-eng/gold.jsonl out/sim-c-st1/gold.jsonl`（一致）、`cmp out/sim-a-eng/gold.jsonl out/sim-a-st1/gold.jsonl`（一致）。`out/sim-a-st3` と `out/sim-a-st3loose` の集計と、`PUNCTSTAT loose_kept` の件数
- **Confidence**: medium
- **Why it matters here**: 捨てコードの (a)〜(c) は、そのまま仕様にできる。ただし `attach` と組み合わせるときの対応づけを、仕様に 1 行足す必要がある（後処理の後の境界で start・end を比べるか、句読点を除いて比べるか）。samples では結果が同じなので、どちらを選んでも SC3 の数字は変わらない見込み（Tatoeba では未確認）。決めないと、sekkai と tacitype で別の数え方になり、SC7 の単体テストが両方で同じ値を固定できない。

## Finding: `attach` のときの samples の値は、eng が gold より悪く、stable:3 が gold 並み。ただし区間はすべて重なる

- **Claim**: `attach`・hold 3 の値（早期確定・誤確定・率・Wilson 95 %・確定遅れ平均）は次のとおり。gold 90・2・2.22 %（0.6–7.7）・16.70。eng 88・3・3.41 %（1.2–9.5）・17.22。stable:3 79・1・1.27 %（0.2–6.8）・17.79。文末の正解率は 3 つとも 93.96 %。
- **Source**: 使い捨てクローンの `out/sim-a-{gold,eng,st3}` を an.py で集計した結果
- **Confidence**: medium
- **Why it matters here**: samples では E5 の手順の分岐を決められない（誤確定は 1〜3 件）。SC3 の既定の決定は、Tatoeba 全文で `attach` の gold・eng・stable:3 を 1 本ずつ測る必要がある。eng が samples と同じ向きで外れると、E5 の (2) の stable:3 に進む。

## Finding: IME で主ループに反映される判定の回数は、tacitype の「読みが伸びた打鍵ごとの判定」と、2 つの向きでずれる

- **Claim**: sekkai の作業スレッドは最新の依頼だけを持ち、まだ始まっていない依頼を置き換える（crates/fcitx5/src/worker.rs `submit`）。古い世代・古い読みへの結果は `apply_judgment` で捨てられる（crates/input/src/lib.rs:247-249）。世代は読みが変わるたびに上がり、BackSpace でも上がる（lib.rs `refresh`）。このため、判定の所要時間より速く打つと、反映される判定は打鍵数より少なくなる（xsmall の判定時間は p95 20.19 ms、docs/calibration.md:136）。逆向きのずれもある。流しのあとは読みが短くなるので、`apply_live` が打鍵なしで次の判定を依頼する（crates/fcitx5/src/lib.rs `apply_live` の「A flush changes the reading, which needs a new judgment」）。tacitype の sim は、かなが増えた打鍵でだけ判定する（src/sim/mod.rs の `judged = !added.is_empty()`）。流しのあとに判定し直すことはない。ローマ字の打ちかけで読みが変わらない打鍵では、どちらも判定しない。この点は同じ。
- **Source**: sekkai 6ceb66e crates/fcitx5/src/worker.rs、crates/fcitx5/src/lib.rs:186-221、crates/input/src/lib.rs:233-306。tacitype d27ddb1 src/sim/mod.rs（Keystroke の経路）。docs/calibration.md:136-139
- **Confidence**: high
- **Why it matters here**: 同じものとして扱えるのは、判定が次の打鍵より前に必ず反映され、流しのあとの再判定を数えない場合に限る。流しのあとの再判定は回数を増やし、K に早く届く（楽観側）。打鍵より遅い判定は回数を減らす（慎重側）。向きが打つ速さで変わるので、tacitype の stable:K の値は IME の近似になる。SC4 の単体テストは、模擬の判定器で「反映された判定」ごとに数えることを固定する。流しのあとの再判定を数えるかどうかは、仕様で明示する必要がある。数えない形なら tacitype と一致し、数える形なら IME の主ループとは一致するが sim とはずれる。

## Finding: 文節単位（`--step bunsetsu`）では、いちばん右の文節は入りきっているので、`eng` は gold より 1 つ慎重になる

- **Claim**: samples の文節単位で、gold は早期確定 72・誤確定 1・1.39 %（M003 の文節単位の値と一致）だった。`eng`（いちばん右を除く）は 48・1・2.08 %、`engall`（いちばん右を含む）は 71・1・1.41 % だった。文節単位では正解文節を 1 つずつ丸ごと入れるので、いちばん右の文節は打ちかけではない。gold の `gold_done` も「入れた文節、いまの文節を含む」を数える（src/sim/mod.rs `SentenceState.gold_done` の注釈）。
- **Source**: 使い捨てクローンの `out/sim-cb-{gold,eng,engall}/gold.jsonl`・`steps.jsonl` の集計。src/sim/mod.rs:300-327
- **Confidence**: medium
- **Why it matters here**: SC2 で sim・eval が `eng`・`stable:K` を受け取るとき、文節単位で「いちばん右を除く」をそのまま当てると、実質 hold が 1 増えた値になる。文節単位で `eng`・`stable:K` をエラーにするか、意味を定めるかを、計画で決める必要がある（E2 の CLI のエラーの扱いと同じ所）。

## Finding: `decision.hold = 4` は今の検査で止まり、検査を広げても既定・掃引・fixture は変わらない

- **Claim**: hold 4 の設定ファイルで `tacitype sim` を走らせると、`エラー: 設定ファイルの値が範囲外です: …: decision.hold = 4 は 1..=3 の外です` で exit 1 になった。範囲を決めているのは `SimConfig::validate`（src/sim/config.rs:122-126）だけで、型は `u8`。eval の hold の掃引は別の定数 `HOLDS: [u8; 3] = [1, 2, 3]`（src/eval/compare.rs:31）で、`tests/eval_outputs.rs:343` が列 1・2・3 を固定している。`tests/default_config.rs:107-108` が 1..=3 を確かめるのは、既定値 3 だけ。sekkai の `RuleConfig.hold` は `usize` で、範囲の検査はない（crates/rule/src/rule.rs）。クローンで検査だけを 1..=9 にすると、hold 4 の値（早期確定・誤確定・率）が取れた。`count` の eng は 49・1・2.04 %（0.4–10.7）、`attach` の eng は 44・0・0.00 %（0.0–8.0）、`attach` の gold は 49・0・0.00 %（0.0–7.3）だった。
- **Source**: 使い捨てクローンの `tacitype sim --config ../hold4.toml` の出力（検査を広げる前）。`out/sim-{c-eng,a-eng,a-gold}-h4` の集計。src/sim/config.rs:122-126、src/eval/compare.rs:31、tests/eval_outputs.rs:343、tests/default_config.rs:107-108、config/default.toml:10（注記「整数 1..=3」）
- **Confidence**: high
- **Why it matters here**: E5 の (3) に進んだ場合、検査を広げていないと Tatoeba の測定がその場で止まる。使い捨ての作業ツリーで検査を書き換えて測ると、SC3 の記録が「製品のコードで測った値」でなくなる。検査を広げる変更は、validate の 1 行・その注釈・default.toml の注記・検査のテストに収まる。`HOLDS` を変えなければ、eval の出力と M001〜M003 の fixture は変わらない。hold 4 が既定に選ばれた場合は、sekkai の config.txt の hold の範囲も 4 を受け付ける必要がある。

## Finding: 既存の `PERIODS`・`COMMAS` の定数は、E10 の句読点の 6 文字と一致しない

- **Claim**: tacitype と sekkai の両方で、`PERIODS = ['。','．','？','！','?','!']`、`COMMAS = ['、','，',',']` になっている（tacitype src/sim/mod.rs:75-77、sekkai crates/rule/src/rule.rs:14-16）。どちらも半角の `?`・`!`・`,` を含む。E10 の句読点は全角の 6 文字だけ。ローマ字表は `,`→「、」・`.`→「。」・`!`→「！」・`?`→「？」に変える（config/romaji.tsv:226-243）。`z.`→「…」・`z,`→「‥」は E10 では句読点に入らず、文節として扱う。
- **Source**: tacitype config/romaji.tsv:226-243、src/sim/mod.rs:75-77。sekkai crates/rule/src/rule.rs:14-21
- **Confidence**: high
- **Why it matters here**: 句読点を付ける処理の文字の集合に `PERIODS ∪ COMMAS` をそのまま使うと、E10 より広くなる（半角の 3 文字が入る）。SC7 の単体テストで E10 の 6 文字を固定し、「・」「…」が今までどおり文節として扱われることも固定する必要がある。

## Finding: E9 の「前の文節がないときはすぐ流す」は samples では一度も起きず、sekkai の句点の流しの順序とぶつかる

- **Claim**: samples の `attach` の実行では、前の文節がない句読点だけの文節（すぐ流す経路）は 0 回だった。sim では、句点のあとの次の打鍵でまず全部を流す（`pending_flush` → `st.flush_all`）。sekkai でも、句点のあとの打鍵はまず句点までを流し、その打鍵で新しい preedit を始める（crates/input/src/lib.rs:146-155、sekkai M001 SC6）。このため「！？」のように句読点が続くと、2 文字目の打鍵が 1 文字目までを流す。2 文字目は前の文節のない句読点として残り、E9 の「続く句読点はすべて前の文節に付ける」ではなく「すぐ流す」の経路に入る。
- **Source**: 使い捨てクローンの `PUNCTSTAT no_prev`・`immediate_flush` の件数（0）。sekkai 6ceb66e crates/input/src/lib.rs:146-155, 265-286。tacitype src/sim/mod.rs の Keystroke の経路（`pending_flush.take()`）
- **Confidence**: medium
- **Why it matters here**: E9 の held-out のテストは samples の測定では裏付けられないので、模擬の判定器での単体テストだけが頼りになる。句読点が続くときに、先に句点の流しを当てるか、先に前の文節へ付けるかの順序を、sekkai-input と tacitype の両方で決めて固定する必要がある。どちらの順でも出力の文字列は同じで、違うのは流れる回数と左の文脈の時点。M004 の「句点の次の打鍵で流す」動作（INTENT の Must not break）を崩さない順序を選ぶ必要がある。

## Assigned questions — answers

- `stable:K` の正確な定義（M004 の捨てコードの定義をそのまま仕様にするか）と、IME の「主ループに反映された判定の回数」を tacitype の「読みが伸びた打鍵ごとの判定の回数」と同じものとして扱ってよいか → 定義は捨てコードの (a)〜(c) をそのまま仕様にできる。(a) 同じ start・end が続いた判定の回数を数え、表記の変化では 0 に戻さない。(b) 流す候補といちばん右を除いた右の文節のうち、K 回以上残ったものの数を hold と比べる。(c) 流す候補自身の安定は問わない。samples では `stable:1` の gold.jsonl が `eng` とバイト一致した（E2）。足す必要があるのは 3 点。(1) `attach` では読点が付くと end が伸びて回数が 0 に戻るので、対応づけを後処理の後の境界で行うか、句読点を除いて行うかを決める（samples では結果が同じ: 79・1・1.27 %）。(2) 文節単位では、いちばん右を除くと gold より 1 つ慎重になる（48 対 72）。(3) 同一視は近似としてだけ扱える。IME では、最新の依頼だけを持つ作業スレッドと世代の検査で、遅い判定が抜ける（慎重側）。逆に、流しのあとには打鍵なしの再判定が入る（楽観側、crates/fcitx5/src/lib.rs `apply_live`）。これは sim にない。仕様では、流しのあとの再判定を数えるかを明示し、tacitype の値は IME の近似と書く必要がある。
- hold 4 の予備の測定に備えて `decision.hold` の範囲の検査（1..=3）を広げることを、この milestone の範囲に入れるか → 入れるほうが安全で、手間も小さい。今のままでは hold 4 の設定は `decision.hold = 4 は 1..=3 の外です` で exit 1 になり、E5 の (3) に進んだ時点で測定が止まる。使い捨ての書き換えで測ると、SC3 の記録が製品のコードで測った値でなくなる。変更は `SimConfig::validate`・その注釈・default.toml の注記・検査のテストに収まる。eval の掃引 `HOLDS = [1,2,3]` を変えなければ、出力と M001〜M003 の fixture は変わらない。samples の hold 4 の値（`attach` の eng）は 44・0・0.00 % だった。sekkai の `RuleConfig.hold` には検査がないので、config.txt で決める範囲も 4 を含める必要がある。

## Dead ends

- samples の測定で E5 の分岐（eng・stable:3・hold 4 のどれが gold と重なるか）を決める — `attach` でも誤確定は 0〜3 件で、Wilson 区間がすべて重なる。Tatoeba 全文でしか決まらない。
- steps.jsonl のバイト一致で `stable:1` と `eng` の同一を確かめる — `elapsed_us`（実時間）が入るので一致しない。gold.jsonl で比べた（一致）。
- 緩めた対応づけ（`TACITYPE_MATCH=loose`）で `attach` の stable:3 の差を見る — samples では早期確定・誤確定・文末の正解率が変わらず、どちらの対応づけがよいかの根拠にならなかった。
