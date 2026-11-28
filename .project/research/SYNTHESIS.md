# Synthesis

<!-- Written by the decider role. The planner treats Decisions as settled. -->
<!-- Scope: milestone M005 shared-rule-core-counting（program sekkai。coordinator tacitype、member sekkai）。program の決定は `.project/SYNTHESIS.md` にあり、ここでは引用だけする。 -->

## Settled

- 規則の中心の共有 — sekkai のワークスペースの `sekkai-rule` に判定層と規則の中心（判定条件と左からの流し）を置き、tacitype は git の rev 固定で依存する。正解境界での数え方（`SentenceState`・`gold_done`・`KeyFeed`・`Track`）は tacitype の `src/sim` に残す（program SYNTHESIS「M003 の規則の中心を tacitype と sekkai で共有する方法」、ROADMAP M005 Scope: in 1 行目）
- tacitype の `judge_and_flush` — 自前の判定条件と流しのループを、共有クレートの `hold_reasons`・`flush_count` の呼び出しに替える。`HoldReason` の写し（serde 名と `order()`）と `extended`・`add_reason` の副作用は tacitype に残す（program SYNTHESIS 同上、evidence-codebase.md § tacitype の `judge_and_flush` は規則の中心をまだ自前で持ち…）
- IME の数え方の候補 — `eng`（いちばん右の入力中を除く）と区切りの安定 K。`engall` とかな数・打鍵数の数え方は採らない（program SYNTHESIS「正解の境界なしに『右の入力済み文節』を数える方法と、その測定」）
- tacitype の既定の数え方 — `gold`。指定がないときの出力の表示も `gold`（INTENT SC2、E3）
- 句読点の新しい扱い — 既定は `attach`（前の文節に付けて流し、右の入力済み文節に数えない）。旧来の扱いは `punct = "count"` で選べる。`gold`・`eng`・`stable:K` のどれでも同じに扱う（INTENT SC7、E1、Corrections C1）
- 続く句読点と前の文節がない句読点 — 続く句読点はすべて前の文節に付け、前の文節が preedit にないときはすぐ流す（INTENT E9）
- 句読点の文字 — 「、」「。」「，」「．」「？」「！」の 6 文字。「・」「…」などは今までどおり文節（INTENT E10）
- `stable:K` の K — 1 以上の整数。0・負・整数でない値は設定でも CLI でもエラー（CLI は終了コード 2）。`stable:1` は `eng` と同じ数（INTENT E2）
- 既定を決める手順 — `eng` → `stable:3` → hold 4 の `eng` の順に、Wilson 95 % 区間が gold と共通部分を持つかで決め、どれでもなければ NEEDS-USER にして既定を決めない。数字は metrics.csv から写し、丸めは元の値で判定する（INTENT E4、E5、N3）
- 規則の既定値 — 閾値 3.0・strong 1.39・hold 3 は変えない。hold 4 は E5 の (3) の測定にだけ使う（INTENT Constraints）
- config.txt の扱い — 知らない key は無視して fcitx5 のログに 1 行。不正な値の key はその key だけ既定値に戻してログに 1 行。IME は落ちず打鍵を失わない。ファイルがない・空なら測定で決めた既定値。preedit が空でないときの書き換えは次の判定から効き、いまの preedit を流さず消さない（INTENT E6、E7、E8）
- config.txt の読み込みで打った内容を書かない・送らない（INTENT N4）
- 秘匿検査の合格の条件 — tacitype は `scripts/check-privacy.sh` が exit 0（`git ls-files` と Cargo.lock の依存のソースを調べる）。sekkai は `scripts/check-privacy.sh` の 5 検査がすべて ok（INTENT E12）
- tacitype の秘匿検査の更新 — 検査 2 に `*.log`・`*.tsv`（名指しの許可を除く）を足し、検査 5 の許可リストを依存の出どころに合わせる。許可リストの各行は具体的なファイル・版・箇所数・理由を持ち、ワイルドカードを使わない（ROADMAP M005 Scope: in、program SYNTHESIS「秘匿検査」、INTENT N8）
- Tatoeba 全文の測定 — 使い捨ての作業ツリーで走らせ、task Verify に入れない。本文と派生物はコミットも引用もせず、集計値と sha256 だけを載せる（INTENT Constraints、N1、LESSONS 002）
- 速度の目安 — 所見として扱い、止める条件にしない（CHARTER Constraints、LESSONS 002）
- 設定画面は作らない。設定は `$XDG_CONFIG_HOME/sekkai/config.txt` の `key = value`（CHARTER Full scope: out 2 行目、program SYNTHESIS「規則の設定と zenz のモデルの大きさ」）
- zenz のモデル — IME の既定は xsmall、small を設定で選べる（program SYNTHESIS「規則の設定と zenz のモデルの大きさ」、INTENT SC4）
- Nix の `outputHashes` — 共有の向きが tacitype → sekkai なので、どちらのリポジトリにも当たらない。危険から外す（evidence-codebase.md § ROADMAP が危険として挙げる Nix の `outputHashes` は…当たらない）
- 依存の取得 — 依存の取得のための通信は許されている（CHARTER Constraints「推論はすべてローカル」の但し書き）
- 範囲外 — 入力ログと `import-log`（M008）、英日の判別の測定、sweet-zenz の 40 文字の制限の変更（M009）、操作体系と表示（M006）、`ZenzReranker`・補正・学習・呼び戻し・流し終わった文節の書き換え（INTENT Scope: out）
- DOCS-AUDIT — #10 は fix-doc で M005 に取り込み、打鍵単位の所要時間も一緒に直す。#1・#2・#6・#13〜#24 は accept-drift のまま（INTENT Current state「Doc-vs-code rulings」）
- 出典番号 — `sekkai M005 SCn` と書く（INTENT Constraints）

## Decisions

### sekkai の変更を tacitype の rev 固定より前に公開する方法

- **Decision**: 案 A（ユーザーの裁定 U1「A: 途中で 1 回だけ公開を認める」）。以下は検討した案の記録。
  - **案 A（推奨）**: sekkai の共有クレートの task（区切りの安定 K、句読点の付け方、値の検査）が sekkai の bound branch に着地した後、その commit を含む bound branch を、ユーザーの裁定による 1 回だけの例外として origin に push する。tacitype はその commit を 3 クレート同じ rev で固定する。理由: プログラムの決定（K と規則の中心は共有クレートに置く）と ROADMAP の範囲を変えずに SC1・SC7 を満たせる唯一の案で、direct の integration は bound branch の commit を main の第 2 親に残すので、固定した rev は ship 後も main から到達できる。帰結: (1) その commit は公開済みになり、`$gsd-path-undo` で戻せなくなる。(2) 固定した後は sekkai の `crates/rule`・`crates/engine`・`crates/zenz` を変えない（変えると 2 回目の公開と固定し直しが要る）。(3) member の pre-push hook が入っている場合は、ユーザー自身が push するか、hook が許す手順をユーザーが指示する。
  - **案 B**: tacitype は公開済みの sekkai main `6ceb66e` を固定する（SC1 は満たせる）。`eng`・`stable:K`・句読点の付け方を tacitype の `src/sim` に自前で書いて測り、sekkai には同じ規則を別に書く。build 中の公開は要らない。欠点: program SYNTHESIS と ROADMAP M005 Scope: in の「区切りの安定 K を共有クレートに入れる」に反し（真実の出どころの食い違いとして、ユーザーの裁定が要る）、INTENT Problem が直そうとしている「規則のコードの二重化」を K と句読点で新たに作る。SC3 の測定が IME の使うコードの測定でなくなる。
  - **案 C**: M005 を切り直す。sekkai 側（共有クレートの K と句読点、config.txt）を先のマイルストーンで ship・integration し、tacitype の固定・測定・文書を次のマイルストーンにする。欠点: ROADMAP の切り直しは milestone の境界でしかできず、active の M005 を abandon するか、define からやり直す必要がある。測定で決める sekkai の既定値が、sekkai の ship の後になる。
- **Runner-up**: 案 B — build 中の公開が要らず手順として閉じているが、プログラムの決定と ROADMAP の範囲に反し、規則の二重化を増やすので負けた。runtime に build 中の member の公開を足す案は、GSD Path の実行時の変更で、このプロジェクトの範囲の外なので候補にしない。
- **Evidence**: evidence-stack.md § パイプラインの実行時は、メンバーの作業を build 中に push する手順を持たない。member の push は ship の integration だけで行う; evidence-stack.md § direct の integration は、メンバーの commit を main の 2 番目の親として残すので、bound branch 上の rev の固定は ship の後も有効なまま; evidence-codebase.md § sekkai の rev は cargo の git キャッシュになく、オフラインの Verify では最初の切り替えが取得できない; evidence-stack.md § rev を固定した後は、`cargo fetch` を 1 回実行すれば、以後の check・test はオフラインで通る
- **Confidence**: medium

### 依存の出どころを sekkai に移す範囲と、文書の「フォークしていない」

- **Decision**: Cargo.toml は `sekkai-rule`・`sweet-engine`・`sweet-zenz` の 3 つを、完全に同じ git URL の文字列と同じ 40 桁の rev で指定する（同じ文字列であることを受け入れ条件にする）。`fetch-assets.sh` の `sweet-dictc` は sweet-ime `aff073b` のまま移さない（system.dict のキャッシュと M001〜M003 の辞書をそのまま使う）。文書は、sweet-engine・sweet-zenz が sekkai（sweet-ime `aff073b` を取り込んだフォーク）から来ることに書き換え、docs/sweet-ime-gaps.md・README.md:347, 372 の「フォークしていない」を事実に合わせる。`check-docs.sh:117` の「フォークしていない」の要求は新しい文言の要求に替え、`aff073b…` の要求（:96, :119）は取り込み元と sweet-dictc の出どころとして残す。
- **Runner-up**: sweet-dictc も sekkai に移す案 — crates/dictc は取り込み以後変わっていないので得るものがなく、system.dict の作り直しと辞書のバイト一致の確認が増えるので負けた。ROADMAP が名指しするのも sweet-engine・sweet-zenz だけ。
- **Evidence**: evidence-stack.md § 同じ git URL と rev で 3 クレートを指定すると、sweet-engine は 1 つの出どころにまとまり、Cargo.lock の差分は小さい; evidence-stack.md § sweet-dictc の出どころは、移しても辞書の中身は変わらないはずだが、取得と再ビルドが 1 回要る; evidence-stack.md § 依存を sekkai に移すと、check-docs が要求する「フォークしていない」が事実に合わなくなる; evidence-codebase.md § 文書と取得の手順は sweet-ime の commit を名指しで固定している
- **Confidence**: high

### `tacitype::engine` の残し方

- **Decision**: `src/engine` を消し、src/lib.rs で `pub use sekkai_rule as engine;` と再公開する。tests の `use tacitype::engine::…` は書き換えない。`Engine::load` の 6 箇所（src/sim/mod.rs、src/eval/mod.rs、src/learn/mod.rs、examples/calibrate.rs の 2 箇所、tests/engine_model.rs）は、`Assets` から辞書とモデルのパスを渡す小さな関数を 1 つ置いて直す。
- **Runner-up**: 参照を `sekkai_rule` に書き換える案 — 挙動は同じで差分（tests 23 行）と task の `files` が増えるだけなので負けた。
- **Evidence**: evidence-stack.md § `tacitype::engine` は `pub use sekkai_rule as engine;` で保てる。直すのは `Engine::load` の 6 箇所だけ; evidence-stack.md § sekkai の git 依存（6ceb66e）に切り替え、`tacitype::engine` を再公開にしても、M001・M002 の fixture はバイト一致する
- **Confidence**: high

### 出力に数え方を出す場所と形

- **Decision**: `SimConfig` に `#[serde(default)]` の欄 `counting`（既定 `"gold"`）と `punct`（既定 `"attach"`）を足し、run.json の `config.counting`・`config.punct` に出す。`counting` の値は CLI の指定と同じ文字列（`"gold"`・`"eng"`・`"stable:3"`）にする。metrics.csv には列を足さない。SC3 の記録には、metrics.csv の値と、同じ出力先の run.json の `config.counting`・`config.punct` を併記する。
- **Runner-up**: metrics.csv に列を足す案 — ヘッダーが M001・M002 の fixture と食い違い SC1 を崩すので負けた。`stable:K` を `{kind, k}` で表す案は、CLI の文字列と別の表記が増え、E3 の「表示が `gold`」と比べにくいので採らない。
- **Evidence**: evidence-stack.md § 数え方は SimConfig の欄にすると run.json に自動で出る。この形は M003 の `rule`・`right_reading` で使った前例どおり; evidence-codebase.md § metrics.csv には数え方の列がなく、fixture はその列の並びでバイト一致を比べる。一方、run.json は SimConfig 全体を書く
- **Confidence**: high

### 区切りの安定 K の仕様

- **Decision**: M004 の捨てコードの (a)〜(c) を仕様にし、2 点を足す。(a) 文節ごとに生存回数を持ち、直前の判定に同じ区切りの文節があれば +1、なければ 0 から始める。表記が変わっても続ける。(b) 流す候補といちばん右を除いた右の文節のうち、回数 + 1 ≥ K のものを数え、hold 以上か比べる。(c) 流す候補自身の安定は問わない。追加 1（対応づけ）: 「同じ区切り」は、start が同じで、末尾の E10 の句読点を除いた end（読み）が同じこととする。読点が付いて end が伸びても回数を 0 に戻さない。比べる位置は、流しで読みが短くなっても変わらない座標（流した長さを足した位置）で持つ。追加 2（数える判定）: sekkai では、主ループで `apply_judgment` に反映された判定ごとに 1 回数える。流しのあとの打鍵なしの再判定も、反映されれば数える。世代や読みが古くて捨てた結果は数えない（INTENT SC4、ROADMAP「K は主ループに反映された判定の回数で数える」）。tacitype では、かなが増えた打鍵ごとの判定で数え、流しのあとの再判定はしない。この差は文書と SC3 の記録で「tacitype の stable:K は IME の近似」と書く。対応づけと回数の関数は `sekkai-rule` に置き、tacitype と sekkai の両方がそれを呼ぶ。
- **Runner-up**: 対応づけを句読点を付けた後の start・end の完全一致で行う案 — 単純だが、読点を打つたびに前の文節の回数が 0 に戻り、区切りが変わっていないのに K に届かなくなるので負けた。samples では両案の結果が同じ（79・1・1.27 %）なので、SC3 の数字への影響は小さい見込み。
- **Evidence**: evidence-pitfalls.md § M004 の `stable:K` の定義は E2 の「`stable:1` は `eng` と同じ」を満たすが、`attach` では読点が付いた瞬間に生存回数が 0 に戻る; evidence-pitfalls.md § IME で主ループに反映される判定の回数は、tacitype の「読みが伸びた打鍵ごとの判定」と、2 つの向きでずれる; evidence-codebase.md § 区切りの安定 K はまだどちらにもなく、sekkai-input は判定ごとに文節を作り直すので、生き延びた回数を持てない
- **Confidence**: medium

### 文節単位（`--step bunsetsu`）と `--rule m002` での `eng`・`stable:K`

- **Decision**: `eng`・`stable:K` は、打鍵単位の `--rule m003` の経路でだけ受け付ける。`--step bunsetsu` または `--rule m002` と `gold` 以外の数え方を組み合わせたときは、設定でも CLI でもエラーにする（CLI は終了コード 2、E2 と同じ扱い）。句読点の付け方（`punct`）も m003 の応答の後処理にだけ入れ、m002 の経路（`judge_and_apply`）と文節単位の経路には触れない。
- **Runner-up**: 文節単位では、いちばん右の文節も入りきっているので含めて数えると定義する案 — 意味は通るが、どの成功基準も文節単位の `eng` を求めておらず、M001 の互換の経路に新しい分岐を入れることになるので負けた。いちばん右を除く定義をそのまま当てる案は、実質 hold が 1 増えた値（48 対 72）になるので採らない。
- **Evidence**: evidence-pitfalls.md § 文節単位（`--step bunsetsu`）では、いちばん右の文節は入りきっているので、`eng` は gold より 1 つ慎重になる; evidence-pitfalls.md § 句読点の扱いを応答の後処理として m003 の経路だけに入れれば、`punct = "count"` では M003 の samples の値がそのまま出る
- **Confidence**: medium

### `decision.hold` の範囲の検査

- **Decision**: この milestone に入れる。tacitype の `SimConfig::validate` の範囲を 1..=4 に広げ、その注釈・config/default.toml の注記・検査のテストを直す。eval の掃引 `HOLDS = [1, 2, 3]` は変えない。sekkai の config.txt の hold も 1..=4 を受け付け、範囲の外は E6 どおりその key だけ既定値に戻す。値の検査は `sekkai-rule` に置いて両方で使う。
- **Runner-up**: 範囲を広げず、E5 の (3) に進んだときに使い捨ての書き換えで測る案 — SC3 の記録が製品のコードで測った値でなくなるので負けた。1..=9 まで広げる案は、測った値が 4 までしかないので採らない。
- **Evidence**: evidence-pitfalls.md § `decision.hold = 4` は今の検査で止まり、検査を広げても既定・掃引・fixture は変わらない; evidence-codebase.md § `hold` は設定の検査で 1..=3 に縛られていて、ROADMAP の予備の測定「hold 4 の `eng`」はそのままでは走らない
- **Confidence**: high

### SC3 の比べる基準（`attach` での `gold`）

- **Decision**: E5 の重なりの判定の基準は、新しい既定の `attach` で Tatoeba 全文の主設定を測り直した `gold` にする。Tatoeba 全文の測定は `attach` の `gold`・`eng`・`stable:3`（必要なら hold 4 の `eng`）を 1 本ずつ走らせる。記録には、M003 の `gold` 5.57 %（`count` の扱い）を参考の行として並べ、各行に句読点の扱いと数え方を書く。これで SC3 の「`gold` の 5.57 % と並べて記録」と SC7 の「この扱いで数えた」を両方満たす。
- **Runner-up**: `count` の 5.57 % をそのまま基準にする案 — 句読点の扱いが違う数字どうしを比べることになり、samples でも `attach` で gold が 1.30 % → 2.22 % に動いたので負けた。INTENT Risks がこの解釈を research と decide で確かめるとしており、証拠はそれを支える。
- **Evidence**: evidence-pitfalls.md § 句読点を前の文節に付けると、`gold` の数え方の値そのものが動く; evidence-pitfalls.md § `attach` のときの samples の値は、eng が gold より悪く、stable:3 が gold 並み。ただし区間はすべて重なる; INTENT Risks 1 行目
- **Confidence**: high

### 句読点の文字の集合と、句点の流しとの順序

- **Decision**: 付ける文字の集合は、E10 の 6 文字だけの新しい定数として `sekkai-rule` に置き、既存の `PERIODS`・`COMMAS` は使わない（どちらも半角 `?` `!` `,` を含む）。`PERIODS`・`COMMAS` は今までの句点の強制の流しと読点の設定にだけ使い続ける。順序は、両方のリポジトリで「句点の流しが先」にする。句点のあとの打鍵では、まず句点までを流し（M004 の動作のまま）、その打鍵の句読点が preedit の中で前の文節を持たなければ E9 どおりすぐ流す。「！？」は「！」までが流れ、「？」がすぐ流れる。出力の文字列は変わらない。「、、」「、。」のように前の文節が preedit にあるときは、すべて前の文節に付ける。単体テストで、6 文字・「・」「…」が文節のままであること・「！？」と「、。」の順序を、sekkai と tacitype の両方で固定する。
- **Runner-up**: 句点の次の打鍵が句読点なら、先に前の文節へ付けてから一緒に流す案 — 流れる回数が 1 回減るが、M004 の「句点の次の打鍵で句点までを流し、その打鍵で新しい preedit を始める」動作（INTENT Must not break）を変えるので負けた。
- **Evidence**: evidence-pitfalls.md § 既存の `PERIODS`・`COMMAS` の定数は、E10 の句読点の 6 文字と一致しない; evidence-pitfalls.md § E9 の「前の文節がないときはすぐ流す」は samples では一度も起きず、sekkai の句点の流しの順序とぶつかる; evidence-codebase.md § 読点「、」は、正解では前の文節に付き、エンジンでは次の文節の頭に付くか、単独の文節になる…
- **Confidence**: medium

### 句読点の付け方の実装の置き場

- **Decision**: 「応答の文節列を受け取り、読みの頭の句読点を前の文節の読み・表記・end に移し、句読点だけの文節を前の文節に合わせ、前の文節がないものはすぐ流す印を付ける」純粋関数を `sekkai-rule` に置く。tacitype は `judge_and_flush`（m003）で応答を受け取った直後にだけこれを呼び、`punct = "count"` のときは丸ごと飛ばす。sekkai-input は `apply_judgment` で同じ関数を呼ぶ。エンジンに渡す読みは変えない。
- **Runner-up**: エンジンに渡す読みや lattice の側で句読点を前に付ける案 — m002 の経路と fixture を崩す危険があり、sweet-engine をほぼ無変更で残すプログラムの決定にも反するので負けた。
- **Evidence**: evidence-pitfalls.md § 句読点の扱いを応答の後処理として m003 の経路だけに入れれば、`punct = "count"` では M003 の samples の値がそのまま出る; evidence-pitfalls.md § samples では、正解境界でない位置の流し（位置ずれ）はすべて句読点の位置から来ていた; program SYNTHESIS Settled「変換エンジン」
- **Confidence**: medium

### config.txt の構文解析と項目

- **Decision**: 構文解析は新しく書く。上流から取り込むのは `key = value`・`#` の注釈の書き方だけ。解析は、テキストを受け取って値と警告の列を返す純粋関数にし、fcitx5 が警告を 1 件 1 行でログに出す（E6 の held-out テストはこの関数で行う）。値の検査（数え方・K ≥ 1・hold 1..=4・`punct = count|attach`・閾値）は `sekkai-rule` の関数にし、tacitype の CLI・設定の検査と同じ範囲を使う。行の解析と key の一覧は sekkai-input か fcitx5 の側に置く（共有クレートの固定の後でも作れる）。項目は閾値・strong・hold・保留条件・`punct`・区切りの安定 K（IME の数え方は K で表し、K=1 が `eng`）・zenz のモデル（`xsmall|small`）。IME の既定値は E5 の結果で決める（`eng` → K=1、`stable:3` → K=3、hold 4 の `eng` → hold=4・K=1）。既定値は sekkai の設定の層に置き、`sekkai-rule` の `RuleConfig::default()` は変えない（固定した rev を変えないため）。
- **Runner-up**: 上流 aff073b の `Options::parse` と `Options` の型を取り込む案 — 知らない key と不正な値を黙って捨て、ログを出さないので E6 を満たさず、項目も sweet-ime のものなので負けた。
- **Evidence**: evidence-stack.md § 上流の `Options::parse` は、E6 の「不正な値はその key だけ既定値に戻し、ログに 1 行」を満たさない。取り込める形は `key = value`・`#` の注釈だけ; evidence-stack.md § INTENT E1・E6・E8 は、設定の欄と読み込みの単体テストに乗せられる; evidence-codebase.md § sekkai の config.txt は置き場の関数があるだけで、読み込みも `settings_stamp` による再読込も今はない（M004 で削除された）
- **Confidence**: medium

### config.txt の再読込と、判定中の結果の扱い（E8）

- **Decision**: 上流の mtime の方式を、sekkai に残った `paths::config_file()`・`paths::modified()` で作り直す。`process_key` の入口で config.txt の mtime（消えたら `None`）を前と比べ、違えば読み直す。`InputMachine` に cfg を差し替える関数を足し、差し替えでは preedit の文字列に触れない。差し替えたときは世代を 1 つ上げ、作業スレッドで実行中の古い cfg の判定結果は捨て、いまの読みで新しい cfg の判定を依頼し直す。区切りの安定 K の生存回数は、cfg の差し替えでは 0 に戻さない。
- **Runner-up**: 実行中の判定の結果を新しい cfg で適用する案 — 古い `right_context` で依頼した結果に新しい hold・閾値を当てる混ざった判定になり、E8 の「新しい値は次の判定から効く」をテストで一意に固定しにくいので負けた。
- **Evidence**: evidence-stack.md § 上流の再読込は、打鍵ごとに設定ファイルの mtime を比べる方式で、sekkai に残った部品で作り直せる; evidence-pitfalls.md § IME で主ループに反映される判定の回数は、tacitype の「読みが伸びた打鍵ごとの判定」と、2 つの向きでずれる（世代の検査で古い結果を捨てる仕組み）
- **Confidence**: medium

### zenz の small の導入と、モデルの切り替え

- **Decision**: Nix で xsmall と同じ形の `fetchurl` を 1 組足し、small を `$out/share/sekkai/zenz-v3.1-small/` に入れる（rev `344612e331bf3ba752a9bfef6633c93c6b933ebb` と 4 ファイルの sha256 は tacitype の fetch-assets.sh から写す。CC BY-SA のライセンス文も足す）。探す場所は xsmall と同じ 3 つの規則を、モデル名ごとに当てる。SC4 の「再読込し、その値で流れ方が変わる」を文字どおり満たすため、再読込で `zenz_model` が変わったら判定器を作り直す。process 全体の `OnceLock` の判定器を差し替えられる持ち方にし、新しいモデルの読み込みは主ループを止めずに行う。読み込みが終わるまでは前のモデルで判定を続け、終わったら差し替えて世代を上げる。small が見つからない・読めないときは、ログに 1 行出して前のモデルのまま動く（E6 と同じく落ちない）。
- **Runner-up**: 利用者が置いたモデルを `data_dir/zenz-v3.1-small` から探す案 — Nix を変えずに済むが、SC4 の確認が手での導入に頼り、ハッシュの固定もなくなるので負けた。モデルの切り替えを次の起動から効かせる案は、SC4 の文言（再読込で流れ方が変わる）に合わないので採らない。
- **Evidence**: evidence-stack.md § zenz の small は、Nix で xsmall と同じ方法で導入できる。ハッシュは tacitype に固定済みだが、モデルを切り替えるには判定器の作り直しが要る; INTENT SC4
- **Confidence**: medium

### sekkai の秘匿検査での書き込みの確認（N4）

- **Decision**: 5 検査の数は変えず（E12）、検査 4（fcitx5 と状態機械の禁止の参照）の禁止の語に、ファイルへの書き込みの API（`fs::write`・`File::create`・`OpenOptions`・`create_dir`・`rename`・`remove_file` など）を足す。対象は `crates/fcitx5`・`crates/input`・`crates/rule` で、許可の行は置かない。あわせて、config.txt の読み込みが読むだけであること（解析の関数がパスでなく文字列を受け取ること）を単体テストで固定する。
- **Runner-up**: 6 番目の検査を足す案 — E12 の合格の条件「5 検査がすべて ok」と食い違うので負けた。単体テストだけにする案は、N4 の disposition（秘匿検査で確かめる）に合わないので採らない。M008 の入力ログで書き込みが要るようになったら、その milestone で許可の行を足す。
- **Evidence**: evidence-stack.md § sekkai の秘匿検査には、ファイルへの書き込みを調べる検査がない; INTENT N4、E12
- **Confidence**: medium

### tacitype の文書の数字の書き分け

- **Decision**: docs/public-corpus.md の楽観分 7.3 % の段落を、「samples・`gold`・句読点の扱い `count`（M003・M004 の扱い）で、強制でない流し 86 回のうち、入力中を除いた右のエンジン文節が 3 未満が 64 回（74.4 %）、終わりが正解境界でないもの（位置ずれ）が 18 回（20.9 %）」と、分母・扱い・出典を書いて直す。新しい既定の `attach` では samples の位置ずれが 0/85 になることを 1 文添え、数字ごとに句読点の扱いと数え方を明記する（N2）。check-docs とテストが要求する「正解の文節境界で数えている」「楽な近似」「IME が知り得ない」の文言は残す。README の samples の eval の所要時間は、文節単位を約 35 秒、打鍵単位を約 2 分（実測 124〜126 秒）に直し、DOCS-AUDIT #10 の Planned に task id を入れる。
- **Runner-up**: 74.4 %・20.9 % を扱いを書かずに載せる案 — 新しい既定の `attach` の値と誤読され、N2 に反するので負けた。
- **Evidence**: evidence-pitfalls.md § samples では、正解境界でない位置の流し（位置ずれ）はすべて句読点の位置から来ていた; evidence-codebase.md § 楽観分 7.3 % の記述は docs/public-corpus.md の 1 箇所にあり、近似の明記は check-docs とテストが文言で固定している; evidence-codebase.md § DOCS-AUDIT #10 は今回の実測でも食い違う。文節単位の eval は約 35 秒で、README は「1 分前後」
- **Confidence**: high

### ネットワークでの依存の取得の段階

- **Decision**: tacitype の rev を固定する task の中で、Cargo.toml・Cargo.lock を書いた後に、ネットワークありの `nix develop -c cargo fetch` を 1 回だけ実行する（取得は `~/.cargo/git/db` に入り、Verify の作業ツリーと共有される）。task Verify はすべて `CARGO_NET_OFFLINE=true` で走らせる。rev を変えるたびに取得を 1 回やり直す。
- **Runner-up**: Verify の中で取得する案 — Verify がネットワークに依存し、オフラインの慣習と再現性を崩すので負けた。
- **Evidence**: evidence-stack.md § rev を固定した後は、`cargo fetch` を 1 回実行すれば、以後の check・test はオフラインで通る; evidence-codebase.md § sekkai の rev は cargo の git キャッシュになく、オフラインの Verify では最初の切り替えが取得できない
- **Confidence**: high

## For the planner

- **Wave-1 blockers**:
  1. sekkai の公開の裁定（U1: 案 A）。sekkai の共有クレートの task を最初の wave に置き、その着地と公開の後でだけ、tacitype が新しい rev を固定する task を始める。案 A では公開の後に `crates/rule`・`crates/engine`・`crates/zenz` を変える task を置かない。
  2. 互換の柵を最初に立てる。tacitype の依存を公開済みの `6ceb66e` に切り替え、再公開・`Engine::load` の 6 箇所・`judge_and_flush` の共有の `hold_reasons`・`flush_count` への差し替えを入れ、M001・M002 の fixture のバイト一致（時間の列を除く）と M003 の samples の値（77・1・1.30 %・92.71 %、文節単位 72・1・1.39 %）を固定する。共有クレートの task と並べて走らせられる（ファイルが重ならない）。新しい rev への付け替えは、その後の Cargo.toml・Cargo.lock の差し替えだけにする。
  3. Tatoeba 全文の測定（`attach` の gold・eng・stable:3、必要なら hold 4 の eng。1 本約 31 分）は、句読点・数え方・hold の範囲を入れた tacitype の後に置き、その結果で sekkai の既定値の task を始める。E5 で決まらなければ build を止めて NEEDS-USER にする。
- **Walking skeleton**: `sekkai-rule` に E10 の定数・句読点の付け方の関数・安定 K の対応づけと数え方・値の検査を足す → 案 A の公開 → tacitype が 3 クレートを同じ rev で固定し、`cargo fetch` を 1 回 → `tacitype sim` が `--counting stable:3`（名前は計画で決める）と `punct` を受け取り、samples で run.json に `config.counting`・`config.punct` が出る → Tatoeba の 1 本 → sekkai の config.txt に `stable_k = 3`（名前は計画で決める）を書くと、導入済みの sekkai が再読込して流れ方が変わる。
- **Pitfalls → tasks**:
  - fixture のバイト一致が依存の切り替えや規則の中心の差し替えで崩れる → 互換の task を最初に置き、`sim_keystroke_compat`・`sim_bunsetsu_compat`（`--include-ignored`）と M003 の samples の値（`punct = "count"`）を Verify にする。以後の tacitype の task も、`punct = "count"` の samples と fixture を受け入れ条件に残す（evidence-stack.md、evidence-pitfalls.md § 句読点の扱いを応答の後処理として…）。
  - 3 クレートの URL の表記がずれると別の出どころになる → 固定の task の受け入れ条件に「3 行が同じ URL 文字列と同じ 40 桁の rev」「`cargo tree -d` に sweet-* が出ない」を書く（evidence-stack.md § 同じ git URL と rev で…）。
  - Tatoeba を Verify に入れると Verify が 30 分以上かかる → 測定の task の Verify は、記録（集計値・Wilson 区間・sha256・扱い・数え方）の形と E5 の判定の文言だけを確かめる。測定は使い捨ての作業ツリーで、本文を引用しない（LESSONS 002、INTENT Constraints）。
  - hold 4 の測定が範囲の検査で止まる → hold の範囲を広げる変更を、測定の task より前の tacitype の task に入れる（evidence-pitfalls.md § `decision.hold = 4`…）。
  - 検査 5 の許可リストから simeji の 1 行が消え、tests/check_privacy.rs の 2 件が落ちる → 依存の固定と同じ task で許可リストとテストを直す。検査 5 は git 依存を取得した後でしか実測できない（evidence-stack.md § 依存を切り替えると、検査 5 の実測から simeji の 1 行が消え…）。
  - 検査 2 に `*.tsv` を足すと、追跡中の 3 つの `*.tsv` が落ちる → 名指しの許可（ワイルドカードなし）を同じ task に入れる（evidence-codebase.md § tacitype の検査 2 は `*.log`・`*.tsv` を見ておらず…、INTENT N8）。
  - 「フォークしていない」の書き換えで check-docs と文言を固定するテストが落ちる → 文書の task に check-docs.sh と該当テストの更新を入れる。
  - 安定 K の対応づけが流しの後にずれる（sekkai-input は判定ごとに文節を作り直す） → sekkai-input の task で、流した長さを足した座標で対応づけることを、模擬の判定器の単体テストで固定する（「反映された判定ごとに数える」「捨てた結果は数えない」「流しの後の再判定も数える」）。これは推論で、まだ実装していない。
  - 句読点の集合に `PERIODS ∪ COMMAS` を流用すると E10 より広くなる → 共有クレートの task の単体テストで、6 文字と「・」「…」と半角 `?` `!` `,` が付かないことを固定する。
  - 句点の流しとの順序がリポジトリでずれる → 「！？」「、。」「、、」のテストを sekkai と tacitype の両方に置く（SC7）。
  - Verify が `git add -A` で始まると削除が index に残り、着地が失敗する → そのような Verify は `git reset -q` で終える（LESSONS 004）。
  - 後の層が消すファイルを brief に backtick のパスで書くと brief lint で落ちる → 消したパスは地の文で書き、brief lint は prepare・activate の前に別のコマンドで走らせる（LESSONS 004）。
  - member の task の契約を activate 後に直すと着地できなくなる → sekkai の task の契約は activate の前に直す（LESSONS 004）。
  - Verify の作業ツリー clean の確認を範囲を絞らずに書く → 生成物のパスに絞る（LESSONS 001）。
  - sekkai の作業用 checkout のローカルの main は 6ceb66e より 7 コミット遅れている → 手順を書いた確認（SC4）と sekkai の task は 6ceb66e 以降を前提にする（evidence-codebase.md § sekkai の作業用 checkout のローカルの main は…）。
  - small のモデルの切り替えで判定器を作り直すときに打鍵を失う → zenz の task で、読み込み中も前のモデルで判定が続くこと、失敗しても落ちないことを確かめる。small の読み込み時間は所見として記録する。

## User rulings

<!-- NEEDS-USER items answered at the synthesis checkpoint. Verbatim-ish. -->
- U1 2026-11-29 — sekkai の変更を tacitype の rev 固定より前に公開する方法 → ユーザーの言葉「A: 途中で 1 回だけ公開を認める」。sekkai の共有クレートの task の着地後、その bound branch を 1 回だけ origin に push し、tacitype がその commit を固定する。固定の後は `crates/rule`・`crates/engine`・`crates/zenz` を変えない。ship の integration が公開済みの bound branch を扱えるかは未確認（Still unknown）

## Still unknown

- Tatoeba 全文で `eng`・`stable:3`・hold 4 の `eng` が `attach` の gold と重なるか — 測定の task で決める。どれも重ならなければ NEEDS-USER（INTENT E5）
- 対応づけ（句読点を除いて比べる）が Tatoeba で厳密な一致と違う数字を出すか — accept risk（samples では同じ。記録に対応づけの規則を書く）
- tacitype の stable:K と IME の「反映された判定」のずれの大きさ — accept risk（近似として明記。M009 で本人のログで測り直す）
- 案 A で公開した bound branch を ship の integration がそのまま publish できるか（同じ ref がすでに origin にある場合） — 公開の裁定のあとで計画が確かめ、ship の前に gap として見る（推論、実測していない）
- bound branch を消した後に、固定した rev を GitHub から取得できるか（main の第 2 親として到達できることに頼る） — accept risk（evidence-stack.md の confidence medium）
- small のモデルの読み込みにかかる時間 — 所見として zenz の task で記録する
- 「、」が次の文節に付くか単独になるかを分ける仕組み — accept risk（句読点の付け方はどちらの形も扱う）
