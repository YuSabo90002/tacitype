# Evidence — stack

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: stack
Questions assigned: エンジン文節と正解文節の区切りがずれる場合に、E1・E2 の数え方を実装する方法（文字位置の対応づけ）と、samples でのずれの頻度。; 新規則での `hold` と `right_context` の関係（新規則では右の文脈が常に `hold` 以上あるため、`right_context` と同音語保留の `right_available < 1` が実質意味を持たなくなる。設定の扱いと文書化の方法）。

調査方法: リポジトリ（HEAD 476a1f6、作業ワークツリー /home/yuta/Documents/tacitype/tacitype-gsd-path）と sweet-ime aff073b のチェックアウトを静的に読んだ。cargo・テスト・コーパスの実行はしていない。外部の事実は使っていない（既存コードの上での実装方法を問う質問のため）。

## Finding: エンジン文節と正解文節は同じ座標（文の読みのバイト位置）を共有しており、E1・E2 の数は追加の対応表なしで計算できる

- **Claim**: `Track.start/end` は文の読み `st.reading` のバイト位置（応答の位置に `st.offset` を足したもの）で、正解文節の終わりは `KeyFeed.ends`（正解の読みを連結した文字列のバイト位置）にある。`KeyFeed::push` は変換済みの読みが正解の読みの先頭と一致しなければ文をエラーにするので、両者は同じ文字列の上の位置である。したがって、いちばん左のエンジン文節 `tr` について「右の入力済み正解文節の数」は、正解文節 j の始まりを `start_j = ends[j-1]`（j=0 は 0）として `#{ j < feed.done() : start_j >= tr.end }` で求まる。`ends` は単調なので `partition_point` 1 回で済む。正解文節の途中で終わるエンジン文節（E2）は、その正解文節の `start_j < tr.end` なので自然に数から外れる。入力中の正解文節（E1）は `j >= feed.done()` なので数えない。
- **Source**: src/sim/mod.rs:193-209（Track の位置は文の位置）、:347（`seg.start + off`）、:580（`st.reading.push_str(added)`）；src/sim/keystroke.rs:33-36, 40-48（`ends`）、:56-72（前方一致の検査と `done` の進め方）、:98-101（`done()`）；正解の区間は src/sim/mod.rs:687-692 でも同じ方法で作り直している
- **Confidence**: high
- **Why it matters here**: SC1・E1・E2 の数え方は、新しいデータ構造なしに既存の位置情報だけで実装できる。移行の手間は小さい。

## Finding: 数える処理のフック位置は judge_and_apply の流しのループで、必要な入力は「正解文節の終わりの位置」と「入りきった正解文節の数」

- **Claim**: M002 の流しは src/sim/mod.rs:448-451 の `while st.tracks.first().is_some_and(|tr| tr.decided.is_some() && clock - tr.since >= hold)` で、条件は時計（`clock - since`）だけで決まる。新規則ではこのループの条件を「右の入力済み正解文節の数 >= hold、かつこの判定の View で margin >= 閾値・agree・保留条件なし」に置き換えれば、左から条件を満たす文節が続く限りまとめて流れ、最初に満たさない文節で止まる（E3）。現在 `judge_and_apply` が受け取るのは全体の時計 `clock`（全文通しの累積、mod.rs:494, 575）だけで、文ごとの `ends` と `feed.done()` は渡っていない。引数を足すか、`SentenceState` に正解文節の終わりの位置を持たせる必要がある（`KeyFeed.ends` は非公開フィールドなので、アクセサを足すか mod.rs:687-692 と同じ方法で `sent.bunsetsu` から作る）。また View（margin・agree など）は判定のループの中でしか持たれず Track に残らない（mod.rs:384-389）ので、流しの記録に margin を載せるには Track か流しの処理に margin を渡す必要がある。
- **Source**: src/sim/mod.rs:303-321（シグネチャ）、:384-389、:393-428、:448-451、:494、:575；src/sim/keystroke.rs:29-37
- **Confidence**: high
- **Why it matters here**: 変更はほぼ src/sim/mod.rs の 1 関数とその呼び出し 2 か所に閉じる。E3 の「まとめて流す・右は流さない」は既存のループ構造をそのまま使える。

## Finding: 文節単位の駆動（`--step bunsetsu`）では「入力中の正解文節」が存在せず、新規則の数え方の定義が要る

- **Claim**: 文節単位の駆動は 1 ステップで正解文節 1 つの読みを丸ごと足す（src/sim/mod.rs:517-538）。そのため、判定の時点で追加済みの正解文節はすべて読みが入りきっている。新規則を `--step bunsetsu` でも使えるようにするなら、数は「追加済みの正解文節のうち、始まりが tr.end 以降のもの」になり、いま足した文節も数に入る。打鍵単位では同じ文節は入りきるまで数えない。INTENT SC1・E1 は打鍵単位を想定した書き方で、文節単位での新規則の扱い（数え方、または組み合わせを許すか）を定めていない。
- **Source**: src/sim/mod.rs:11-12, 517-538；INTENT SC1・SC2・E1
- **Confidence**: high
- **Why it matters here**: 確度はコードの読み取りについてで、扱いは未決。SC2 は `--step bunsetsu --rule m002` の互換だけを求めている。`--step bunsetsu` と新規則の組み合わせをどう定義するか（許す・数え方・拒否）は decide か plan で決める必要がある。

## Finding: `--rule m002` のバイト一致は、`rule` を SimConfig の直下に `#[serde(default)]` で足し、M002 の分岐を手つかずにすれば保てる（`step` に前例がある）

- **Claim**: `step` は SimConfig の直下にあり `#[serde(default)]`（既定 keystroke）で読み、CLI の `--step` で上書きする（src/sim/config.rs:21-31, 64-76；src/cli.rs:64-66；src/sim/mod.rs:788-790）。`metrics.csv` の列は Decision の値（threshold_nats・strong_nats・hold・right_context・comma）から作られ、SimConfig の他のフィールドは出ない（src/eval/metrics.rs:57-60, 193-196）。したがって `rule` を Decision ではなく SimConfig の直下に置けば、`metrics.csv` の列と値は変わらない（`run.json` の `config` には `rule` が増えるが、SC2 の一致対象は `metrics.csv`）。Decision に入れると、`Decision { … }` の構造体リテラル 10 か所（tests と src）が壊れ、掃引の重複判定（`p.decision == cfg.decision`、src/eval/compare.rs:89-91）にも入る。SimConfig のリテラルは tests に 7 か所（tests/sim_rules.rs:196-206 など）あり、どちらにしても `rule` の追加が要る。既存の互換テストは `config/default.toml` を使うので（tests/sim_bunsetsu_compat.rs:79）、default.toml の既定が新規則になれば、このテストに `--rule m002` を渡す変更が要る。
- **Source**: src/sim/config.rs:21-31, 64-76, 89-111；src/eval/metrics.rs:57-60, 193-196；src/eval/compare.rs:89-91；src/cli.rs:64-66, 83-85, 105-107；src/sim/mod.rs:788-790；tests/sim_bunsetsu_compat.rs:1-6, 37-55, 75-80；`grep -rln "SimConfig {" tests src`、`grep -rn "Decision {" tests src`（型定義・impl・戻り値型の行を除く）→ 10、SimConfig は同様に 7
- **Confidence**: high
- **Why it matters here**: SC2・E7・N5（列の定義と M001/M002 の数字の一致）を、M002 の判定と流しのコードを触らずに保つ方法が既にある。M002 の流しを関数ごと分岐させれば、数値の一致はコードの構造で守られる。

## Finding: steps.jsonl の流しの記録は、StepRecord の省略可能フィールドの前例に従えば M002 側の出力を変えずに足せる

- **Claim**: M002 は StepRecord の打鍵用フィールドを `Option` + `skip_serializing_if = "Option::is_none"` で足し、文節単位の出力を M001 と同じに保った（src/sim/mod.rs:160-184）。互換テストはそれらのフィールドが文節単位の行に無いことを検査している（tests/sim_bunsetsu_compat.rs:57-68 の `NEW_STEP_FIELDS`）。SC1 の「流れた文節ごとの右の入力済み正解文節の数・margin・強制かどうか」は、同じ方式で（例: ステップごとの省略可能な流しの一覧として）足せば、`--rule m002` では行に現れない。なお強制の流し（句点類の次の入力、段落末）は `flush_all` で行われ、judge_and_apply の外（mod.rs:522-524, 567-569, 625-637）なので、強制の流しの記録はそこでも作る必要がある。
- **Source**: src/sim/mod.rs:160-184, 239-270, 522-524, 567-569, 625-637；tests/sim_bunsetsu_compat.rs:57-68
- **Confidence**: high
- **Why it matters here**: SC1 の検査（強制でない流しがすべて「数 >= hold・margin >= 閾値」）を steps.jsonl から行えるようにしつつ、SC2 を壊さない書き方が既にある。

## Finding: 新規則で「preedit の表記は流すまで変わる」とすると、M002 の固定（FixedSpan）・検出（detect）・決定ステップ（decided_step）の意味が変わり、learn と hold.csv に波及する

- **Claim**: M002 では決定済みの文節の区切りと表記を FixedSpan で判定器に固定し（src/sim/mod.rs:325-334）、返り値が決定済みの表記を変えればエラーにする（:646-674）。`detect` は決定済みの文節があるときだけ真になり（:335）、`unconstrained_differs` から `detected_in_grace` を作る（:381-383）。新規則で流すまで何も固定しないなら、`fixed` は常に空、`detect` は常に偽で、`detected_in_grace` は常に偽になり、hold.csv の `detected_in_grace`・`undetected_after_grace` 列（src/eval/compare.rs:52-56, 154）は「猶予中の検出」という意味を失う。また learn の即決定語は `decided_step` が付いた文節の回数で作る（src/learn/mod.rs:12-13, 54）ので、新規則で流しの判定の時点を `decided_step` に入れないと即決定語の集合が空になる。`extended`（保留が `hold` 以上続いた）は `appear` から計算でき（:424-426）、新規則でも使える。
- **Source**: src/sim/mod.rs:325-339, 381-383, 417-427, 646-674；src/eval/compare.rs:52-56, 154；src/learn/mod.rs:12-13, 47-60
- **Confidence**: high
- **Why it matters here**: SC1 は `learn` も新規則を既定にすることを求め、E5（即決定語）を held-out にしている。decided_step と detect の扱いを決めないと、learn と hold.csv の数字が黙って変わる。

## Finding: `right_context` はエンジン文節の数で右の読みを切り詰める設定で、正解文節の数ではない。新規則でも判定に使う読みを変える

- **Claim**: エンジンは、未決定の文節 i ごとに「エンジン文節 `min(i + r, n - 1)` の終わり」で読みを切り詰めて判定し直し、その文節の margin・agree・表記を切り詰めた判定から取る（src/engine/logic.rs:244-249 の `cut_points`、src/engine/mod.rs:334-361, 366-386）。切り詰め位置が読みの末尾なら全文の判定を使う（mod.rs:346-348）。したがって新規則でいちばん左の文節を流すとき、右に入力済み正解文節が `hold` 個以上あっても、`r = 3` ならその文節は「右 3 エンジン文節まで」の読みで判定される。エンジン文節は正解文節より細かい（samples の較正: 文末のエンジン文節 561 に対し正解文節 480）ので、右 3 エンジン文節が `hold` 個の正解文節を覆わない場合がある。逆に右のエンジン文節が `r` 個以下なら、判定は入力中（読みが未完）の正解文節の読みまで含む全文で行われる。INTENT の前提「新規則では `right_context` が実質意味を持たない」は、同音語保留については成り立つ（次の所見）が、判定に使う読みについては成り立たない。
- **Source**: src/engine/logic.rs:244-263；src/engine/mod.rs:315-361, 366-400；docs/calibration.md:118-126（エンジン文節 561 ／ 正解文節 480）
- **Confidence**: high
- **Why it matters here**: 設計（C2「流す直前の一番左の preedit は右の 3 文節を推論に活用できる」、C3「今入力中の文節は含まない」）と、`right_context` が実際に作る推論の範囲がずれる。設定の扱いを決めるときの主要な事実。

## Finding: 新規則では固定がなくなるため、判定ごとの切り詰め判定の回数が M002 より増える

- **Claim**: エンジンは固定されていない（決定済みでない）すべての文節に切り詰め位置を作り、位置ごとに `decide` を 1 回（`Zenz::score` 2 回）呼ぶ（src/engine/mod.rs:335-361、docs/sweet-ime-gaps.md:42-43「切り詰め位置ごとにさらに 2 回ずつ呼ぶ」）。M002 では決定済みの文節は判定から外れる（mod.rs:336-337 の `judged = !mask`）。新規則で何も固定しないと、preedit の全エンジン文節が毎回判定対象になり、`r = 3` で n 文節の preedit では最大 `n - 3` 個の異なる切り詰め位置（各 2 回の採点）が生じる。preedit は流すまで最低 `hold + 1` 正解文節を含む。新規則で margin が要るのは左から流せる候補の文節だけだが、Request には「どの文節を判定するか」を指定する項目がなく（src/engine/mod.rs:42-49）、判定対象を絞るにはエンジンの API（Request）と tests/sim_rules.rs の Mock（:76-83, 128-136）の変更が要る。
- **Source**: src/engine/mod.rs:42-49, 330-361；src/engine/logic.rs:244-249；docs/sweet-ime-gaps.md:36-43；tests/sim_rules.rs:76-83, 128-136
- **Confidence**: medium
- **Why it matters here**: 回数の増え方はコードから確かだが、実時間への影響は測っていない（所要時間の見積もりは pitfalls の担当）。INTENT Risks の「再評価時間と主設定の実行時間の悪化」に直接効く。`right_context` の扱い（全文で判定する／切り詰める）が速度の選択にもなる。

## Finding: 新規則では同音語保留の `right_available < 1` は `right_context = 0` のときだけ効き、既定設定では一度も効かない

- **Claim**: 同音語保留の条件は `right_available = min(right_context, n - 1 - i) < 1`（src/sim/mod.rs:404-405）で、文節が preedit の右端にあるか `right_context = 0` のときだけ成り立つ。新規則でいちばん左の文節が流しの候補になるには、`tr.end` 以降に始まる入りきった正解文節が `hold >= 1` 個（config.rs:90-92 で 1..=3 を検査）必要で、その正解文節は空でない（KeyFeed の位置が単調に進む）ので、読みは `tr.end` より先まで続く。応答の文節は読みを隙間なく覆う（mod.rs:646-656 で検査）ので、流しの候補の右には少なくとも 1 つのエンジン文節があり、`n - 1 - i >= 1`。したがって `right_context >= 1` なら流しの候補で同音語保留は決して成り立たない。流しの候補でない文節（右端など）では成り立つが、新規則ではそれらは流れないので結果に影響しない（hold_reasons の記録には残る）。M002 の動作を固定するテスト tests/sim_rules.rs:377-394 は、同音語保留が右の文脈 1 文節を待つことを検査している。
- **Source**: src/sim/mod.rs:404-407, 646-656；src/sim/config.rs:89-95；tests/sim_rules.rs:377-394；docs/calibration.md:114-115（「この条件は右の文脈に 1 文節以上が入るまで決定を待たせるだけなので、r=3 の較正集合では決定を変えない」）
- **Confidence**: high
- **Why it matters here**: INTENT の前提のうち同音語保留の部分は正しい。新規則での同音語保留は「既定では効かない」と文書に書くか、定義を変えるかの選択になる。M001 の較正でも既に実質効いていなかった。

## Finding: `right_context` の検査・掃引・出力列は規則によらず固定で、新規則で意味が変わっても列は残す必要がある

- **Claim**: `validate` は `right_context` を 0..=3 で検査する（src/sim/config.rs:94-96）。eval の掃引は `right_context` 0〜3 を 1 軸として回し（src/eval/compare.rs:33, 115-119）、`right-context.csv`・`right-context.svg` を出す（src/eval/mod.rs:91-92）。掃引の点は Decision が同じなら 1 回で済ませる（compare.rs:89-91）が、新規則で `right_context` を無視しても Decision の値は違うので、4 点は別々に走る（掃引中は採点のメモが有効なので、2 回目以降は大半がメモの当たりになる、compare.rs:7-8）。`metrics.csv` には `right_context` 列があり（metrics.rs:57-60）、SC2・N5 で名前と定義を変えられない。tests/default_config.rs:73-74 は default.toml の `right_context` が 0..=3 であることを検査する。
- **Source**: src/sim/config.rs:89-111；src/eval/compare.rs:1-9, 33, 81-126；src/eval/mod.rs:83-92；src/eval/metrics.rs:57-60；tests/default_config.rs:73-74；tests/eval_outputs.rs:148-169
- **Confidence**: high
- **Why it matters here**: 設定の扱いをどう決めても、`metrics.csv` の `right_context` 列と掃引の出力ファイルは残る。新規則でその値が何を意味するかを文書（README:193, 212, 239 と config/default.toml:9 のコメント）で書き分ける必要がある。

## Finding: 左の文脈は既に「流し済みの表記」で、新規則で変更は要らない。40 文字の切り詰めは sweet-zenz の内部で起きる

- **Claim**: 左の文脈 `left` は流した文節の表記を積み上げ（src/sim/mod.rs:241）、段落末と `context_break` で空にする（:630-636）。これが Request の `left_context` として渡る（:336）。sweet-zenz の `Zenz::prompt` は左の文脈を正規化後の直近 `MAX_CONTEXT_CHARS = 40` 文字に切ってプロンプトに入れる（crates/zenz/src/lib.rs:23-24, 82-95、aff073b）。同音語の差（homophone_gap）は左の文脈なしで採点し、読みごとにメモする（src/engine/mod.rs:269-281）。新規則で流すのは preedit のいちばん左だけなので、左の文脈は「文頭から流し済みの表記」のまま（ただし 40 文字まで）で、SC1 の「流し済みの文字列を左の文脈として渡す」はコードの変更なしに満たされる。
- **Source**: src/sim/mod.rs:239-242, 336, 625-637；~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/zenz/src/lib.rs:23-24, 82-107；src/engine/mod.rs:269-281
- **Confidence**: high
- **Why it matters here**: SC1 の左の文脈の条件と SC4・N4 の文書化（40 文字の制限）の根拠。sweet-ime を変えない制約の下では、長い文で「文頭から」にならないことを文書に書くしかない。

## Finding: samples ではエンジン文節と正解文節の区切りのずれは多数派で、E2 の場面は頻繁に起きる見込み（静的な記録のみ）

- **Claim**: M001 の較正（samples、文末、r=3）では、正解文節がエンジン文節と 1 対 1 で一致したのは 206/480 = 0.429、正解の文内の区切りがエンジンにもあったのは 301/390 = 0.772 で、エンジンは正解より細かく切り（561 対 480）、読点を次の文節の頭に付ける。M002 の samples 調査では「決定の約 6 割が正解の区切りでない位置で終わる」と記録されている。新規則の数え方では、正解文節の途中で終わるいちばん左のエンジン文節は、その正解文節の残りを数えない（E2）ので、ずれが多いほど流しは遅れる方向（悲観側）に動く。
- **Source**: docs/calibration.md:116-126；docs/public-corpus.md:111-112（evidence-pitfalls.md M002 を引用）
- **Confidence**: medium
- **Why it matters here**: 記録は M001・M002 の規則でのもので、新規則の preedit での頻度ではない（新規則での実測は pitfalls の担当）。E2 は例外の扱いではなく主な経路になる見込み。数え方の実装は境界の一致を前提にできない。

## Assigned questions — answers

- エンジン文節と正解文節の区切りがずれる場合に、E1・E2 の数え方を実装する方法（文字位置の対応づけ）と、samples でのずれの頻度。 → 実装方法: エンジン文節（`Track.start/end`）と正解文節（`KeyFeed.ends`）はどちらも文の読みのバイト位置で、KeyFeed が前方一致を保証するので、対応表は要らない。数は `#{ j < feed.done() : start_j >= tr.end }`（`start_j` は前の正解文節の終わり）で、E1（入力中は数えない）と E2（途中で終わる場合はその正解文節を数えない）を両方満たす（src/sim/keystroke.rs:33-72、src/sim/mod.rs:193-209, 347）。フックは src/sim/mod.rs:448-451 の流しのループで、judge_and_apply に文ごとの正解文節の終わりの位置と `feed.done()` を渡し、View の margin を流しの判定と記録に残す必要がある。`--rule m002` のバイト一致は、`rule` を `step` と同じく SimConfig 直下の `#[serde(default)]` に置き、M002 の流しを関数ごと残せば保てる（metrics.csv の列は Decision からだけ作られる）。移行の手間: SimConfig のリテラル 7 か所、CLI の `--rule` 3 か所、互換テストへの `--rule m002`、steps.jsonl の省略可能フィールド、強制の流しの記録（flush_all 側）。未決: `--step bunsetsu` と新規則の組み合わせの数え方、新規則での FixedSpan・detect・decided_step の扱い（learn の即決定語と hold.csv に波及）。頻度（静的な記録のみ）: samples の較正で 1 対 1 一致 0.429、正解の文内区切りがエンジンにある率 0.772、M002 の決定の約 6 割が正解の区切りでない位置で終わる（docs/calibration.md:116-126、docs/public-corpus.md:111-112）。新規則での実測は pitfalls の担当。
- 新規則での `hold` と `right_context` の関係（新規則では右の文脈が常に `hold` 以上あるため、`right_context` と同音語保留の `right_available < 1` が実質意味を持たなくなる。設定の扱いと文書化の方法）。 → 前提の半分は正しく、半分は違う。同音語保留の `right_available < 1` は、新規則の流しの候補では `right_context >= 1` のとき決して成り立たない（src/sim/mod.rs:404-405 と応答の被覆の検査 :646-656 から導ける）。一方 `right_context` は「エンジン文節 r 個ぶん右で読みを切り詰めて判定する」設定で（src/engine/logic.rs:244-249、src/engine/mod.rs:334-361）、新規則でも判定に使う読みと採点の回数を変える。右の文脈は正解文節ではなくエンジン文節で数えられ、`r` が右の文節数以上なら入力中の正解文節の読みまで判定に入る。設定の扱いの選択肢（決定はしない）: A. `right_context` の意味を両規則で同じに保つ（エンジン文節での切り詰め）。コード変更なし、掃引軸もそのまま。文書には「新規則でも右の文脈はエンジン文節 r 個まで、`hold` は正解文節で数える」と書き分ける必要がある。C2 の「右の 3 文節」とは単位が違う。B. 新規則では `right_context` を使わず全文で判定する（Request に十分大きな値を渡す）。切り詰めの採点がなくなり判定ごとの採点が減る。`metrics.csv` の列には設定値がそのまま出るので、README・default.toml のコメント・run.json で「新規則では使わない」と明記するか、新規則の掃引で right-context 軸を省く（省くと出力ファイルの有無が規則で変わる）。入力中の正解文節の読みも判定に入る。C. 新規則では切り詰め位置を「右の `hold` 番目の入りきった正解文節の終わり」にする（C2・C3 に字義どおり合う。入力中の文節を推論から外す）。Request に切り詰め位置を渡す項目を足す必要があり、エンジンと tests/sim_rules.rs の Mock の変更が要る。`right_context` は新規則では使わなくなるので、B と同じ文書化が要る。D. 新規則で `right_context` を既定以外にすると `validate` で拒否する。掃引の right-context 軸が新規則で走らなくなるので、compare.rs の軸の扱いも変える必要がある。同音語保留の選択肢: (a) コードはそのままで「新規則では `right_context = 0` のときしか効かない」と文書に書く、(b) 新規則での定義を変える（たとえば右の入りきった正解文節の数で測る。ただしその数は流しの候補では常に `hold >= 1` なので結果は (a) と同じ）、(c) 新規則の説明から同音語保留を外す。どれでも M002 の動作と tests/sim_rules.rs:377-394 は `--rule m002` 側で残す必要がある。M001 の較正でも、この条件は r=3 で決定を変えていなかった（docs/calibration.md:114-115）。

## Dead ends

- src/align.rs を E1・E2 の数え方に使う案 — `align` は文が流れ終わった後の正誤のまとまりを作る関数で（src/align.rs:28-65）、判定の途中の数え方には使えない。位置の比較だけで足りる。
- `clock`（保留の時計）を数え方に流用する案 — `clock` は全文通しの「入りきった正解文節の累積」で（src/sim/mod.rs:493-494, 575）、エンジン文節の終わりとの位置関係を持たないので E2 を表せない。
- 新規則での区切りのずれの頻度を samples で実測すること — 静的な読み取りに限る制約と担当分けにより実施していない（pitfalls の担当）。
