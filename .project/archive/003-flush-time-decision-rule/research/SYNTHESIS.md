# Synthesis

<!-- Written by the decider role. The planner treats Decisions as settled. -->

## Settled

- 言語・環境 — Rust 単一クレート、`nix develop -c …` の devShell で実行（INTENT § Constraints）
- sweet-ime — commit `aff073b`（v0.8.6）固定・フォークしない。変更が要るなら止めて報告（INTENT § Constraints、Scope: out）
- 既定値 — `threshold_nats = 3.0`・`strong_nats = 1.39`・保留条件 4 種・`hold = 3`・`right_context = 3`・`comma = "plain"` は変えない。新規則での閾値・`hold` の掃引は所見として報告するだけ（INTENT § Constraints、M002 SYNTHESIS User rulings R1 の前例）
- 入力済み文節の数え方の単位 — 正解文節で数える。エンジン文節・判定回数・打鍵数で数えるのは次のマイルストーン（INTENT C7、Scope: out）
- 数え方の式 — いちばん左のエンジン文節 `tr` について `#{ j < feed.done() : start_j >= tr.end }`（`start_j` は正解文節 j-1 の終わり、j=0 は 0。文の読みのバイト位置で比較し、`ends` の単調性から `partition_point` 1 回）。入力中は数えず（E1）、途中で終わる正解文節の残りは数えない（E2）。対応表は作らない（INTENT E1・E2、evidence-stack.md § エンジン文節と正解文節は同じ座標（文の読みのバイト位置）を共有しており、E1・E2 の数は追加の対応表なしで計算できる）
- 正誤と評価単位 — NFC 後の完全一致、早期確定・誤確定は正解文節単位のまま（INTENT SC2、Scope: out）
- 強制の流し — 句点類（保留をすべて決定して次の入力で流す）と段落末（全部流して左の文脈を消す）は M002 と同じ。preedit の長さ・文字数・文節数・時間による流しは作らない（INTENT SC1・E4・N2）
- 左の文脈 — 流し済みの表記を文頭から積み、段落の切れ目で消す既存の `left` をそのまま渡す。コード変更は要らない（INTENT SC1・C4、evidence-stack.md § 左の文脈は既に「流し済みの表記」で、新規則で変更は要らない。40 文字の切り詰めは sweet-zenz の内部で起きる）
- 40 文字の制限 — sweet-ime を変えず、`docs/sweet-ime-gaps.md` に `MAX_CONTEXT_CHARS`（crates/zenz/src/lib.rs:25、aff073b）と「長い文で文頭からにならない」ことを書く（INTENT SC4・N4、Scope: out）
- 流し済み文字列 — 以後変えない。左の文脈として渡すだけで変換対象に含めない。preedit 内は判定ごとに変わってよい（INTENT C6・E6、Scope: out）
- 速度の扱い — 再評価時間 p95 50 ms は目安で停止条件にしない。停止条件は「速度実測が README 値の 2 倍以上遅い」だけ（INTENT § Constraints、LESSONS.md 002 行）
- task Verify — 実コーパス規模の eval を入れない（INTENT § Constraints、LESSONS.md 002 行）
- 公開例文の入力 — M002 と同じ Tatoeba 5000 行（sha256 一致）、`scripts/fetch-tatoeba.sh` のまま（INTENT SC3）
- 誤確定率の区間と件数 — Wilson 95 %、上限 0.5 % 未満のときだけ「0.5 % 未満」、早期確定 600 未満は「件数不足」（INTENT E8・E9）
- 掃引 — 新規則の閾値・`hold` 掃引は `--sweep-limit` の部分集合で行い、使った文数を明記（INTENT SC3）
- 既存の列 — `metrics.csv` の既存の列は名前・定義・順を変えない（INTENT SC2・N5）
- 派生物 — 例文本文・前処理 JSONL・ログ・誤確定一覧・`out/` はコミットしない。文書には集計値だけ（INTENT N1・SC6）
- 正解境界の近似の明記 — docs/public-corpus.md と README に「入力済みの文節を正解の文節境界で数える＝IME が知り得ない楽な近似」と書く（INTENT SC4・N3）
- 文書監査 #11 — README の CSV `threads` は `available_parallelism` の値で、sweet-zenz の推論プールの本数とは限らないと書く（DOCS-AUDIT.md User rulings #11 fix-doc、INTENT SC5）
- 文書監査 #12 — README の公開例文の所要時間・メモリの目安を実測（M002 または M003 の記録と負荷の有無）で書き直す（DOCS-AUDIT.md User rulings #12 fix-doc、INTENT SC5）
- 仕様参照の接頭辞 — コード中は `M003 SCn`・`M003 En`（INTENT § Constraints）
- 調査次元 — domain・similar は skip（RESEARCH.md § Dispatch）

## Decisions

### 新規則での判定に使う右の読み（`right_context` の扱い）

- **Decision**: 新規則に設定 `right_reading = "preedit" | "completed"`（CLI `--right-reading`）を足し、両方を実装する。`preedit` は切り詰めずに preedit 全体（入力中の打ちかけの読みを含む）で判定する（stack の案 B）。`completed` は読みを「入りきった最後の正解文節の終わり」（`ends[done-1]`）で切って判定し、入力中の文節を推論に入れない（stack の案 C の変形）。どちらでも流す条件の数え方（右の入力済み正解文節が `hold` 以上、E1・E2）は同じ。既定は wave 1 で Tatoeba の部分集合（`--sweep-limit 500`）を両方で走らせ、誤確定率の低いほうにする。Wilson 区間が重なって差が言えなければ、速い `preedit` を既定にする（User rulings U1）。もう一方は選択肢として残し、docs/public-corpus.md に両方の部分集合の値を載せる。`right_context` は新規則では使わない（`metrics.csv` の列には設定値がそのまま出る。README・default.toml のコメント・docs に「新規則では使わない」と書く。掃引の right-context 軸はファイルの有無を規則で変えないため走らせ、値が同じになることを所見として書く）。`completed` のため、エンジンの `Request` に切り位置の省略可能な項目を足し（`--rule m002` と `preedit` では `None` で従来どおり）、tests/sim_rules.rs の Mock を直す。`completed` では推論の右端も正解境界で切るので、N3 の注記にその旨を加える。
- **Runner-up**: `right_context` をエンジン文節での切り詰めのまま使う（stack の案 A）— 試作で測った唯一の案だが、エンジン文節が正解文節より細かいため右の入力済み 3 文節を覆わないことがあり、入力中の読みが入るかどうかも右の文節数しだいで一定しない。ユーザーは「入れる」「入れない」の 2 案を測って決めることを選んだ（U1）。
- **Evidence**: evidence-stack.md § `right_context` はエンジン文節の数で右の読みを切り詰める設定で、正解文節の数ではない。新規則でも判定に使う読みを変える、§ `right_context` の検査・掃引・出力列は規則によらず固定で、新規則で意味が変わっても列は残す必要がある、§ Assigned questions — answers（選択肢 A〜D）；evidence-pitfalls.md § samples では新規則の試作で誤確定が 7 → 1 件に減ったが、件数が少なく区間推定には足りない、§ 掃引は新規則のほうが速い（採点のメモが規則の設定に依らず当たる）；INTENT C2・C3（C3 は右の 3 文節の数え方への答えで、推論の範囲の制約ではない — U1）
- **Confidence**: medium

### 同音語保留の扱い

- **Decision**: コードはそのまま（`right_available = min(right_context, n - 1 - i) < 1`）で両規則に残し、README と docs に「新規則では、流しの候補の右には必ずエンジン文節があるので、`right_context = 0` のときだけ効き、既定では流しを変えない」と書く。`hold_reasons` の記録はそのまま出す。tests/sim_rules.rs:377-394 は `--rule m002` で走らせて残す。新規則は `right_context` を使わないが（判定に使う右の読みの決定）、この式は設定値で評価したままにし、その旨を同じ箇所に書く。
- **Runner-up**: 新規則での定義を「右の入力済み正解文節の数 < 1」に変える案 — 流しの候補ではその数が常に `hold >= 1` なので結果は同じで、コードだけ増える。新規則の説明から外す案 — SC1 は「有効な保留条件に当たらない」を流しの条件に含めており、4 種の保留条件を変えない既定（INTENT § Constraints）と合わない。
- **Evidence**: evidence-stack.md § 新規則では同音語保留の `right_available < 1` は `right_context = 0` のときだけ効き、既定設定では一度も効かない；evidence-pitfalls.md § 正解文節で数えると、エンジンから見える右の文節が 3 未満のまま流れる場面がある（右のエンジン文節 0 の流しは samples で 0 件）
- **Confidence**: high

### `--step bunsetsu` と新規則の組み合わせ

- **Decision**: 許す。数え方は打鍵単位と同じ式 `#{ j < done : start_j >= tr.end }` で、文節単位では追加済みの正解文節がすべて入りきっているので `done` は追加済みの数（いま足した文節も数に入る）。`--step bunsetsu` の既定の規則も新規則になり、M001 方式の再現は `--step bunsetsu --rule m002` と README・docs に書く。tests/sim_bunsetsu_compat.rs は `--rule m002` を渡す。
- **Runner-up**: `--step bunsetsu` で新規則を拒否する案 — 規則の既定が新規則なので素の `--step bunsetsu` がエラーになり、M002 の使い方を壊す。文節単位だけ別の数え方を作る案 — 同じ式で E1 の「入りきった正解文節」の定義をそのまま満たすので、分ける理由がない。
- **Evidence**: evidence-stack.md § 文節単位の駆動（`--step bunsetsu`）では「入力中の正解文節」が存在せず、新規則の数え方の定義が要る；INTENT SC1・SC2・E1
- **Confidence**: high

### 新規則での固定・暴走検出・決定ステップ・即決定語・hold.csv

- **Decision**: 新規則では流すまで何も固定しない（判定器に渡す `FixedSpan` は常に空、`detect` は偽）。`decided_step` には「流しの条件を同じ判定で満たして流れたときの判定のステップ」を入れる（強制の流しの扱いは M002 と同じ）。learn の即決定語の集合はこの `decided_step` から M002 と同じ数え方で作る。即決定語は閾値と同音語保留を飛ばすが、右の入力済み正解文節 `hold` 個以上の条件は他の文節と同じに課す（E5）。`hold.csv` の `detected_in_grace`・`undetected_after_grace` 列は残し、新規則では猶予中の検出がないので 0 になることを README・docs に書く。`extended` は `appear` から従来どおり計算する。M002 の検査（返り値が決定済み表記を変えたらエラー）は `--rule m002` 側にだけ残す。
- **Runner-up**: 新規則でも「流しの候補になった時点」で表記を固定する案 — C6「流すまで変わって良い」と SC1「流すまでは表記も区切りも変わってよい」に反する。`decided_step` を空のままにする案 — 即決定語の集合が黙って空になり、E5 と SC1 の learn の既定化を満たさない。
- **Evidence**: evidence-stack.md § 新規則で「preedit の表記は流すまで変わる」とすると、M002 の固定（FixedSpan）・検出（detect）・決定ステップ（decided_step）の意味が変わり、learn と hold.csv に波及する；INTENT C6・E5・E6
- **Confidence**: high

### 規則の選択の置き場所と `--rule m002` のバイト一致

- **Decision**: `rule = "m003" | "m002"`（既定 `m003`）を `step` と同じく `SimConfig` の直下に `#[serde(default)]` で置き、CLI `--rule` を sim・eval・learn に足す（`Decision` には入れない）。`judge_and_apply` の M002 の決定・流しの本体は手を付けずに残し、新規則は別の関数（判定 → いちばん左から「数 >= hold かつ margin >= 閾値・一致・保留条件なし」を左から続く限り流し、最初に満たさない文節で止める、E3）にして、規則で呼び分ける。文ごとの正解文節の終わりの位置と `done` は `SentenceState` に持たせる（`KeyFeed.ends` のアクセサか、mod.rs:687-692 と同じ方法で `sent.bunsetsu` から作る）。判定の View の margin・agree は新規則の関数の中で流しの判定と記録に使う。一致の柵として、wave 1 で base `476a1f6` の打鍵単位 samples の `metrics.csv`（時間の列を空に）を `tests/fixtures/` に置き、`--rule m002` の出力と比べる資産要テスト（`#[ignore = "needs assets"]`）を作る。文節単位は既存の M001 fixture と `--step bunsetsu --rule m002` で比べる。
- **Runner-up**: `rule` を `Decision` に入れる案 — 構造体リテラル 10 か所と掃引の重複判定（compare.rs:89-91）に波及し、`metrics.csv` の列を作る値の集まりに入る危険がある。M002 の流しのループの条件を書き換えて両規則を 1 つのループにする案 — 数値の一致をコードの構造で守れなくなる。
- **Evidence**: evidence-stack.md § `--rule m002` のバイト一致は、`rule` を SimConfig の直下に `#[serde(default)]` で足し、M002 の分岐を手つかずにすれば保てる（`step` に前例がある）、§ 数える処理のフック位置は judge_and_apply の流しのループで、必要な入力は「正解文節の終わりの位置」と「入りきった正解文節の数」
- **Confidence**: high

### steps.jsonl の流しの記録

- **Decision**: `StepRecord` に省略可能なフィールド（例 `flushes`: 流れた文節ごとの `right_done`（右の入力済み正解文節の数）・`margin`・`forced`）を `Option` + `skip_serializing_if = "Option::is_none"` で足し、`--rule m002` の行には出さない。強制の流し（`flush_all`、句点類の次の入力・段落末）でも同じ記録を作り、`forced = true`・`margin` はその文節に判定の値があれば載せ、なければ `null`。tests/sim_bunsetsu_compat.rs の `NEW_STEP_FIELDS` に新しいフィールドを加え、`--rule m002` の行に無いことを検査する。
- **Runner-up**: 流しの記録を別ファイル（例 `flushes.jsonl`）に出す案 — SC1 は `steps.jsonl` の流しの記録に載ることを求めている。
- **Evidence**: evidence-stack.md § steps.jsonl の流しの記録は、StepRecord の省略可能フィールドの前例に従えば M002 側の出力を変えずに足せる；INTENT SC1
- **Confidence**: high

### 再評価時間の比較の書き方

- **Decision**: `reeval_p95_ms` の列と定義は変えない。docs/public-corpus.md の比較表では、M002 規則の値は暴走検出（detect）の時間を含まず、新規則には detect がないので、同じ列でも新規則が不利に見えることを表の直下に注記し、規則の重さの比較は壁時計の `main_elapsed_s`（と測定時の負荷の有無）を並べて行う。
- **Runner-up**: detect を含む再評価時間の列を `metrics.csv` に足す案 — `--rule m002` の打鍵単位の `metrics.csv` が M002 base の出力と一致しなくなり SC2 に反する（run.json だけに足すことはできるが、docs の注記と壁時計で足りる）。
- **Evidence**: evidence-pitfalls.md § M002 の再評価時間は暴走検出（detect）の時間を含まず、新規則との比較は記録値で 2 倍・壁時計で約 1.3 倍、§ 新規則では判定 1 回あたりの記録上の再評価時間がほぼ 2 倍になり、p95 は samples で 27 → 50 ms；INTENT SC2・N5
- **Confidence**: high

### 判定対象の絞り込み（速度）

- **Decision**: M003 では行わない（後に回す）。判定器は preedit の全文節を従来どおり判定し、各文節の margin を出す。速度の悪化は所見として記録する。`right_reading = "completed"` のために `Request` に足すのは切り位置だけで、判定する文節を選ぶ項目は足さない。
- **Runner-up**: 数の条件を満たす左からの文節だけを判定する案 — 採点を減らせる余地はあるが、`Request` と Mock の形を変え、SC2 の一致を壊さないための追加の柵が要る。p95 は停止条件ではなく（INTENT § Constraints）、測っていない利得のために範囲を広げない。
- **Evidence**: evidence-pitfalls.md § 新規則の判定では左端以外の文節の margin も毎回計算しており、これが重さの主因になりうる（内訳は未測定）、§ Tatoeba 主設定の新規則での所要時間は M002 の 1.3〜1.9 倍、主設定で約 1.5〜2.2 時間の見積もり；evidence-stack.md § 新規則では固定がなくなるため、判定ごとの切り詰め判定の回数が M002 より増える
- **Confidence**: medium

### 比較表の M002 規則・M001 方式の値の出所

- **Decision**: 比較表の M002 規則（打鍵単位）と M001 方式（文節単位）の行は、M002 で同じ入力（sha256 一致）に対して記録した docs/public-corpus.md の集計値をそのまま使い、出所（M002、base `476a1f6`）と測定時の負荷を書く。Tatoeba で再実行するのは新規則の主設定と新規則の部分集合掃引だけ。`--rule m002` の一致は samples の fixture テストで示す。
- **Runner-up**: 両方を Tatoeba で測り直す案 — 打鍵単位だけで 1 時間超を追加し、`--rule m002` の M002 のコードを触らない作りでは時間の列以外の値は同じになる。時間の列は負荷で変わるので、同じ時間帯の比較が要る場合だけ行う。
- **Evidence**: evidence-codebase.md § 公開例文の主設定（打鍵単位）では誤確定率 7.98 %、M001 方式より悪い、§ 再評価時間 p95 は 119 ms で目安 50 ms を超え、原因は preedit の長さ；evidence-pitfalls.md § Tatoeba 主設定の新規則での所要時間は M002 の 1.3〜1.9 倍、主設定で約 1.5〜2.2 時間の見積もり
- **Confidence**: medium

## For the planner

- **Wave-1 blockers**: (1) 一致の柵 — base `476a1f6` の打鍵単位 samples の `eval` の `metrics.csv`（時間の列を空に）を `tests/fixtures/` に置き、`--rule m002` で比べる資産要テストと、既存の `--step bunsetsu` 互換テストへの `--rule m002` を、規則の分岐の前に立てる。(2) 判定に使う右の読みの 2 案（`right_reading = "preedit"`・`"completed"`）を両方実装し、`Request` の切り位置の項目と Mock の変更を wave 1 に入れる。両案を Tatoeba の部分集合（`--sweep-limit 500`）で走らせ、誤確定率（Wilson 区間）・早期確定率・`reeval_p95_ms`・壁時計を比べて既定を決める（U1: 誤確定率の低いほう、差が言えなければ `preedit`）。samples の値は案 A の試作値（早期確定 74、誤確定 1、p95 49.65 ms、主設定 34.56 s）と並べる。部分集合の実行は task Verify に入れず、測定の task の記録とする。(3) 新規則の samples での強制でない流しが SC1 の条件（`right_done >= hold`、margin >= 閾値）をすべて満たすことを steps.jsonl から確かめる。
- **Walking skeleton**: `rule` 設定と `--rule` → `SentenceState` に正解文節の終わりと `done` → 新規則の流しの関数（数の条件 + 判定条件、左から連続、最初の不成立で止まる）→ `steps.jsonl` の `flushes` → samples で `tacitype eval`（既定 = 新規則）を 1 本通し、`--rule m002` の fixture 一致も同時に通す。文書（README・docs/sweet-ime-gaps.md・#11）は規則のコードとファイルが重ならないので並行してよい。Tatoeba の測定と docs/public-corpus.md・#12 は最後の wave。
- **Pitfalls → tasks**:
  - 数え方の取り違え（終わり位置で比べる・入力中を数える）でずれた文節が早く流れ楽観側に偏る（試作で判定の 9.1 %） → 新規則の流しのタスク。E1・E2 の held-out テストは「いちばん左のエンジン文節が正解文節の途中で終わる」場面と、数がちょうど `hold`／`hold - 1` の場面を必ず含める（手で作った文と合成の判定器）。
  - E3 の「左から続けてまとめて流す」は samples でほぼ起きない（82 回中 1 回） → 新規則の流しのタスク。合成の判定器（tests/sim_rules.rs の Mock 系）で、2 文節が同じ判定で流れる場面と、margin 不足の左の文節が右の文節の流しを止める場面を作る。
  - E5 の即決定語が数の条件まで飛ばす → 新規則の流しのタスク。即決定語でも `right_done < hold` なら流れないことを held-out テストで固定。
  - `decided_step` を入れ忘れて learn の即決定語が黙って空になる → 新規則の流し／learn のタスク。新規則の samples の learn で即決定語が 0 でないこと（または 0 なら理由）を確かめる。
  - 新しいフィールドが `--rule m002` の行や `metrics.csv` に紛れて SC2 が崩れる → 規則の選択と steps.jsonl のタスク。`NEW_STEP_FIELDS` の検査と両 fixture の一致テスト。
  - 互換テストが `config/default.toml` を使うので既定の変更で黙って新規則を測る → 規則の選択のタスク。互換テストに `--rule m002` を明示。
  - `right_context`・同音語保留・hold.csv の検出列が新規則で意味を失う → README・config/default.toml のコメント・docs のタスク。「新規則では…」を書き分ける。
  - 強制の流しの割合が高いまま残るのを規則の失敗と読む（右に 3 文節ある正解文節は samples で 45.0 % が上限） → docs/public-corpus.md のタスク。構造上の上限を説明する。
  - 正解境界で数えると右のエンジン文節 2 のまま流れる楽観分（試作で 7.3 %） → docs/public-corpus.md のタスク。N3 の注記に数字を添える。
  - `reeval_p95_ms` の比較で M002 側が detect を含まない → docs/public-corpus.md のタスク。注記と壁時計の併記。
  - Tatoeba 主設定は約 1.5〜2.3 時間（low） → 測定のタスク。task Verify には入れず（LESSONS.md 002 行）、Verify は docs の数値の整合（tests/public_corpus_doc.rs 系）と samples 規模に限る。p95 や所要時間の目安を停止条件に書かない。停止条件は INTENT の文言どおり「速度実測が README 値の 2 倍以上遅い」だけ。
  - LESSONS.md: task Verify の `git status --porcelain` の空確認は生成物のパスに絞る。全体の空確認は ship の SC6 だけ。
  - LESSONS.md: 資産が要るテストは `#[ignore = "needs assets"]` にし、Verify は `cargo test --release --test 名前 -- --include-ignored --test-threads=1` で走らせる。
  - LESSONS.md: 定義の評価順の矛盾を planning 前に確かめる — 新規則は「判定 → 数の条件と判定条件を同じ判定の View で評価 → 左から流す」の順で、数は判定の直前の `done` で数える（判定の後に入りきった文節は次の判定で数える）。

## User rulings

<!-- NEEDS-USER items answered at the synthesis checkpoint. -->

- U1 2026-11-28 — 新規則で判定に使う右の読み: ユーザーの言葉「右の読みは 2 案を wave 1 で測って決める」。先立つ質問「うちかけの読みを推論に入れた方が精度は高いよね？」を受け、C3「今入力中の文節は含まない」は右の 3 文節の数え方への答えで推論の範囲の制約ではないと訂正した。preedit 全体（打ちかけを含む）と、入力済み正解文節の終わりで切る案の両方を実装し、wave 1 で部分集合を測って誤確定率の低いほうを既定にする（差が言えなければ速い preedit 全体）。

## Still unknown

- 右の読みの 2 案（`preedit`・`completed`）の精度・速度（未測定） — wave-1 spike（Tatoeba の部分集合で比べて既定を決める、U1）
- Tatoeba で早期確定が 600 に届くか（samples の試作では 15.4 % と M002 の 13.3 % より多いが、外挿のみ） — accept risk（届かなければ E9 どおり「件数不足」と書く）
- Tatoeba 主設定の所要時間（約 1.5〜2.3 時間、low）と p95 の悪化 — accept risk（所見として記録、停止条件にしない）
- 新規則での閾値 3.0 nats の適否 — accept risk（部分集合の掃引で所見として報告、既定は変えない）
- 正解境界で数える近似が IME より良い数字を出す量 — accept risk（docs に明記、IME の単位で数えるのは次のマイルストーン）
