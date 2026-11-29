# Plan — sekkai M005 shared-rule-core-counting

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh' && cd ../sekkai && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && bash scripts/check-provenance.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && bash scripts/check-privacy.sh"`
<!-- coordinator（tacitype）の新しい sidecar のルートで実行する。前半は tacitype の全体: 資産の取得
     （キャッシュ済み。sweet-dictc の install もキャッシュから）、build、資産が要るテストを含む全テスト
     （SC1 の fixture のバイト一致と M003 の samples の値、SC2・SC7 のテスト、SC3・SC5 の文書のテスト、
     SC6 の秘匿検査の自己テスト）、README のサンプル実行、check-docs、秘匿検査の厳しい形（検査 1 は
     git status --porcelain が空、SC6・E12）。sample-run の出力 out/ は .gitignore の対象。
     後半は `cd ../sekkai` で sidecar の隣のメンバー sekkai の bound tip に移り、Nix の出力（xsmall と small）と
     配置の検査、出典の検査、ワークスペース全体のテスト（SC4・SC7 の単体テスト、E6・E8・E9・E10）、
     私的な fcitx5 での D-Bus の確認（config.txt の再読込を含む、SC4 の自動で確かめられる部分）、
     sekkai の秘匿検査の厳しい形（5 検査、SC6・E12・N4）。cargo の依存はすべてキャッシュ済み
     （sekkai の rev は T003 の 1 回の cargo fetch で ~/.cargo/git/db に入る）なので CARGO_NET_OFFLINE=true。
     Nix の固定出力（small のモデルを含む）は T005 の実装中の nix build でストアに入る。
     Tatoeba 全文の測定は入れない（LESSONS 002、INTENT Constraints）。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- 2 つのリポジトリを触る。coordinator は tacitype（`/home/yuta/Documents/tacitype/tacitype-gsd-path`、`repo:` なし）、メンバーは sekkai（`.project/MEMBERS.md`、checkout `/home/yuta/Documents/sekkai`、origin/main `6ceb66e16c875178c8189be62b54217a8368b363`、bound branch `gsd-path/tacitype-M005`、`repo: sekkai`）。各タスクはどちらか 1 つだけを変える。sekkai の checkout のローカルの main は origin/main より 7 コミット遅れているので、sekkai のコードは origin/main（6ceb66e）以降を読む。
- ホストは NixOS。cargo・rustc は PATH にないので、開発もすべての Verify も `nix develop -c …` で動かし、Verify は `CARGO_NET_OFFLINE=true` で crate を取得しない。ネットワークでの cargo の取得は T002（6ceb66e がキャッシュにないときだけ）と T003（公開した rev）の実装中に 1 回ずつだけ行い、Verify には入れない（SYNTHESIS「ネットワークでの依存の取得の段階」、CHARTER の依存の取得の但し書き）。
- sekkai の Nix flake は Git が追跡しているファイルしか見ないので、`nix build` を使う Verify は `git add -A` で始め、`git reset -q` で終える（LESSONS 004）。`nix build` は `--no-link --print-out-paths` で作業ツリーに `result` を作らない。
- U1（SYNTHESIS User rulings「A: 途中で 1 回だけ公開を認める」）: sekkai の共有クレート `crates/rule` を変えるのは T001 だけ。wave 1 の後に sekkai の bound branch を 1 回だけ origin に公開し（Dependency notes）、T003 がその commit に 3 クレートを固定する。公開の後のタスク（T004・T005・T007）は sekkai の `crates/rule`・`crates/engine`・`crates/zenz` を変えない（各 Verify が確かめる）。
- tacitype の互換の柵: `--rule m002` の fixture（文節単位・打鍵単位、時間の列を除く）のバイト一致と、M003 の samples の値（打鍵単位 77・1・1/77・92.71 %、文節単位 72・1・1/72・92.71 %、句読点の扱い `count`）を、tacitype のコードを変えるすべてのタスクの受け入れ条件に残す（E1、N5）。
- LESSONS: task Verify の作業ツリー clean の確認は生成物のパスに絞る（tacitype は `CHECK_PRIVACY_SCOPE=generated`、sekkai は `CHECK_PRIVACY_SCOPE=generated`）。全体の clean は Project verify だけ。`git grep` の禁止語の確認はコメントだけの行を数えず、タスクの `files` の外を見ない。後のタスクが消すパス・前のタスクが消したパスは brief に backtick で書かない（地の文で書く）。Tatoeba・コーパス規模の実行は Verify に入れない。速度・所要時間の「目安」は所見で、止める条件にしない（LESSONS 002）。
- 出典番号は `sekkai M005 SCn`・`sekkai M005 En`・`sekkai M005 Nn`（コード中の注釈）と書く。`M005 En` と略してもよい。src で `unwrap()`/`expect(` を新しく使わない（テストは可）。識別子とコードの注釈は英語、利用者向けの文言・文書は日本語。
- 公開例文（Tatoeba）の本文とその派生物はリポジトリに入れず、文書に引用しない。文書に載せるのは集計値と sha256 だけ（N1）。`~/.cache/tacitype/corpus` を読むのは測定のタスク T006 だけ。
- 範囲外（INTENT Scope: out）: 入力ログと `import-log`（M008）、英日の判別の測定、sweet-zenz の左の文脈 40 文字の制限の変更（M009）、設定画面、候補表示中・編集モード・候補窓など操作体系と表示（M006）、`ZenzReranker`・打ち間違いの補正・履歴の学習・流れた文節の呼び戻し・流し終わった文節の書き換え。どのタスクにも入れない。既定値（閾値 3.0・strong 1.39・hold 3）は、測定で sekkai の既定の数え方を決める以外は変えない。tacitype の既定の数え方は `gold` のまま。

## Wave 1 — risk burn-down

Goal: 計画を崩しうる 2 つを先に潰す。(1) 互換の柵（T002、tacitype）: 依存を公開済みの sekkai `6ceb66e` に切り替え、`tacitype::engine` を `sekkai_rule` の再公開にし、`judge_and_flush` の判定条件と流しを共有クレートの `hold_reasons`・`flush_count` に差し替えたうえで、M001・M002 の fixture のバイト一致と M003 の samples の値を実物の資産で固定する。あわせて秘匿検査の検査 5（simeji の行が消える）と検査 2（`*.log`・`*.tsv`）を直す。(2) 共有クレートの M005 の追加（T001、sekkai）: E10 の句読点の定数、句読点を前の文節に付ける純粋関数、区切りの安定 K の対応づけと数え方、値の検査（hold 1..=4・K ≥ 1・punct・nats）を `sekkai-rule` に入れる。U1 により公開の後は `crates/rule` を変えられないので、後のタスクが要る値の検査もすべてここに入れる。2 つはリポジトリが違うので並べて走る。失敗した場合: fixture か samples の値が崩れたら、原因が依存の切り替えか規則の中心の差し替えかを T002 の Log に書いて止める（NEEDS-ORCHESTRATOR）。共有クレートの形が T003・T004・T007 の Interface contract で足りなければ、公開の前に wave 1 の中で直す。
Review depth: full

## Wave 2 — walking skeleton

Goal: wave 1 の review が通った後、sekkai の bound branch `gsd-path/tacitype-M005` を 1 回だけ origin に公開し（オーケストレーターかユーザーの作業。Dependency notes）、その上で端から端まで通す。T003（tacitype）は公開した rev に 3 クレートを固定し（`cargo fetch` 1 回）、`sim`・`eval` が `--counting gold|eng|stable:K` と `--punct attach|count` を受け取り、run.json に `config.counting`・`config.punct` を出し、hold 1..=4 を受け付ける。T004（sekkai）は状態機械 `sekkai-input` に句読点の付け方（E9 と句点の流しの順序）、反映された判定ごとに数える区切りの安定 K、設定の差し替え（E8）を入れる。T005（sekkai）は zenz の small を Nix で導入し、判定器のモデルを主ループを止めずに差し替える口を作る。3 つはファイルが重ならず並べて走る。
Review depth: full

## Wave 3 — 測定、既定の決定、config.txt

Goal: wave 2 の review が通った製品のコードで、T006（tacitype）が Tatoeba 全文の主設定を `attach` の `gold`・`eng`・`stable:3`（E5 の (3) に進んだときだけ hold 4 の `eng`）で 1 本ずつ測り、E5 の順で sekkai の既定を決めて docs/public-corpus.md に記録し、文書の注記（74.4 %・20.9 %、近似の明記、フォークの記述、DOCS-AUDIT #10 の所要時間）を直す。その記録の後に T007（sekkai、T006 に依存して同じ wave の次の層）が config.txt の解析・mtime の再読込・zenz のモデルの切り替え・測定で決めた既定値・手順書・秘匿検査の書き込みの検査を入れる。測定を wave 2 から分けたのは、wave 2 の review の修正で製品のコードが変わると 1 本約 31 分の測定をやり直すことになるため。E5 で決まらなければ T006 は NEEDS-ORCHESTRATOR で止まり、ユーザーの裁定を待つ（T007 も待つ）。
Review depth: full

## Surface contract

### tacitype の sim・eval コマンド — T003

Criteria: SC1, SC2
Entry: tacitype の checkout で `nix develop -c cargo run --release -- sim --corpus out/prep/corpus.jsonl --counting stable:3 --punct attach --out out/sim-stable3`、同じく `eval`（`--counting gold|eng|stable:K`、`--punct attach|count`、設定ファイルの `counting`・`punct`）。コーパスは `tacitype prep samples` で作る
States: empty — `--counting` も設定の `counting` もないとき、`gold` で数え、run.json の `config.counting` は `"gold"`、`config.punct` は `"attach"`（E3）。loading — 文ごとの進み具合が今までどおり stderr に出る（打鍵単位の samples の `eval` は約 2 分）。error — `--counting stable:0`・`stable:-1`・`stable:1.5`・`stable:x` は終了コード 2 で、出力先に何も書かない（E2）。`--counting eng` を `--step bunsetsu` または `--rule m002` と組み合わせても終了コード 2。success — 出力一式が書かれ、run.json の `config.counting` が指定どおりの文字列（`"stable:3"`）、`config.punct` が `"attach"` か `"count"` になり、metrics.csv の列と並びは今までと同じ。`--rule m002` の fixture は時間の列を除いてバイト一致し、`--punct count` の samples の値は M003 と同じ
Walkthrough:
1. `nix develop -c cargo run --release -- prep samples --out "$D/corpus.jsonl"` で samples のコーパスを作る（`D` はリポジトリの外の一時ディレクトリ）
2. `nix develop -c cargo run --release -- sim --help` と `eval --help` を開き、`--counting` と `--punct` が値の一覧（`gold|eng|stable:K`、`attach|count`）つきで出ることを見る
3. `sim --corpus "$D/corpus.jsonl" --out "$D/sim-default"` を `--counting` なしで走らせ、`"$D/sim-default/run.json"` の `config.counting` が `"gold"`、`config.punct` が `"attach"` であることを見る
4. `sim --corpus "$D/corpus.jsonl" --counting stable:3 --out "$D/sim-st3"` を走らせ、run.json の `config.counting` が `"stable:3"` であることを見る。`--counting eng` でも同じく `"eng"` を見る
5. `sim --corpus "$D/corpus.jsonl" --counting stable:0 --out "$D/sim-bad"` を走らせ、終了コードが 2 で `"$D/sim-bad"` が作られないことを見る。`--counting eng --step bunsetsu` と `--counting eng --rule m002` も終了コード 2 になることを見る
6. `eval --corpus "$D/corpus.jsonl" --punct count --out "$D/eval-count"` を走らせ、metrics.csv の `main` 行が早期確定 77・誤確定 1・`misdecision_rate` 0.012987…・`final_accuracy` 0.927083… であること、`--step bunsetsu` を足すと 72・1 であることを見る
7. `nix develop -c cargo test --locked --release --test sim_keystroke_compat --test sim_bunsetsu_compat -- --include-ignored --test-threads=1` を走らせ、`--rule m002` の fixture が時間の列を除いてバイト一致することを見る

### sekkai の設定ファイル config.txt — T007

Criteria: SC4
Entry: 作者の機で、sekkai の bound tip の `nix build` の出力を `docs/walkthrough.md` の「導入」の手順で fcitx5 に入れ、`fcitx5 -rd` を端末で起動したうえで、`$XDG_CONFIG_HOME/sekkai/config.txt`（既定は `~/.config/sekkai/config.txt`）を編集して保存し、text-input-v3 のアプリで手順書の一文を打つ
States: empty — config.txt がない、または空のときは、測定で決めた既定値（T006 の記録の `stable_k`・`hold`、ほかは閾値 3.0・strong 1.39・保留条件すべて有効・`punct = attach`・`zenz_model = xsmall`）で動き、読み込みのたびに効いている値の 1 行がログに出る（E7）。loading — 保存の後の次の打鍵で読み直す。`zenz_model` を変えたときは、新しいモデルを読み込む間も前のモデルで判定が続き、読み込みが終わるとログに 1 行出る。error — 知らない key は無視され、ログに 1 行出る。値が不正な key はその key だけ既定値に戻り、ログに 1 行出る。small が見つからなければログに 1 行出て前のモデルのまま。どの場合も IME は落ちず、打った文字は失われない（E6）。success — 書いた値で流れ方が変わる（例: `hold = 1` で右に 1 文節そろえば流れる、`stable_k = 3` で区切りが落ち着くまで流れない、`punct = count` で「、」が前の文節に付かなくなる）。preedit が空でないときに書き換えても、いまの preedit は流れも消えもせず、次の判定から新しい値が効く（E8）
Walkthrough:
1. 自動の部分: sekkai の checkout で `out="$(nix build --no-link --print-out-paths .#default)"` のあと `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` を走らせ、config.txt の再読込の場面（hold・stable_k・punct・知らない key・不正な値・zenz_model = small）がすべて ok で終わることを見る
2. 以下は作者が自分の機で見て確かめる項目（人が見る。エージェントの Verify では見えない）。`docs/walkthrough.md` の「config.txt」の節を開き、key の一覧・値の範囲・既定値が書かれていることを見る
3. config.txt を消した状態で fcitx5 を起動し、`fcitx5 -rd` のログに、効いている値（測定で決めた `stable_k`・`hold` を含む）の 1 行が出ることを見る
4. 手順書の一文を打ち、流れ方を手順書の記録欄に残す。次に config.txt に `hold = 1` を書いて保存し、同じ一文を打って、前より早く左から流れることを見る
5. `stable_k = 3` を書いて保存し、同じ一文で流れが遅くなる（区切りが 3 回の判定を生き延びるまで流れない）ことを見る。`punct = count` と `punct = attach` を切り替え、「今日は、」のあとで「、」が preedit に単独で残るか、前の文節と一緒に流れるかが変わることを見る
6. 文を打っている途中（preedit が空でない）で config.txt を書き換えて保存し、いまの preedit が流れも消えもしないこと、次の打鍵から新しい値で流れることを見る
7. `zenz_model = small` を書いて保存し、打ち続けている間も入力が止まらず、ログに small を読み込んだ 1 行（パスが導入済みの出力の `share/sekkai/zenz-v3.1-small`）が出ることを見る。`foo = 1`（知らない key）と `hold = 9`（不正な値）を書き、ログにそれぞれ 1 行出て、IME が動き続けることを見る
8. 見た結果（日付・アプリ名・書いた値・流れ方の違い・気づいた点）を手順書の記録欄の書式で作者が残す

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T002 | AC1 |
| SC1 | T002 | AC2 |
| SC1 | T002 | AC3 |
| SC1 | T002 | AC4 |
| SC1 | T002 | AC5 |
| SC1 | T003 | AC1 |
| SC1 | T003 | AC2 |
| SC2 | T003 | AC3 |
| SC2 | T003 | AC4 |
| SC2 | T003 | AC5 |
| SC3 | T006 | AC1 |
| SC3 | T006 | AC2 |
| SC3 | T006 | AC3 |
| SC4 | T004 | AC3 |
| SC4 | T004 | AC4 |
| SC4 | T007 | AC1 |
| SC4 | T007 | AC2 |
| SC4 | T007 | AC3 |
| SC4 | T007 | AC4 |
| SC4 | T007 | AC5 |
| SC5 | T006 | AC4 |
| SC5 | T006 | AC5 |
| SC5 | T006 | AC6 |
| SC5 | T006 | AC7 |
| SC6 | T002 | AC6 |
| SC6 | T002 | AC7 |
| SC6 | T007 | AC6 |
| SC7 | T001 | AC1 |
| SC7 | T001 | AC2 |
| SC7 | T001 | AC3 |
| SC7 | T003 | AC6 |
| SC7 | T004 | AC1 |
| SC7 | T004 | AC2 |
| SC7 | T006 | AC3 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E2 | T003 | tests/sim_counting.rs |
| E6 | T007 | crates/fcitx5/tests/config_txt.rs |
| E8 | T004 | crates/input/tests/reload.rs |
| E9 | T004 | crates/input/tests/punct.rs |
| E10 | T001 | crates/rule/tests/punct.rs |

## Dependency notes

- 公開の段階（U1、T003 → T001 の前提の効果）: wave 1 の review が通り、T001 とその修正がすべて sekkai の bound branch `gsd-path/tacitype-M005` に着地した後、wave 2 を始める前に、オーケストレーターがその bound branch を 1 回だけ origin（`https://github.com/YuSabo90002/sekkai`）に push する。ユーザーの裁定 U1 による 1 回だけの例外で、コーダーは push しない。member の pre-push hook が入っていて拒まれるときは、ユーザー自身が push するか、hook が許す手順をユーザーに指示してもらう（SYNTHESIS「sekkai の変更を…公開する方法」の帰結 (3)）。公開した commit は `$gsd-path-undo` で戻せなくなる。レビューで見える証拠: `git ls-remote https://github.com/YuSabo90002/sekkai refs/heads/gsd-path/tacitype-M005` がその 40 桁の commit を返し、その commit が T001 の着地の commit を祖先に持つ。オーケストレーターは STATE.md の Log と T003 の Log（dispatch の前、`published sekkai rev: …` の 1 行）にその rev を書く。この後、sekkai の `crates/rule`・`crates/engine`・`crates/zenz` を変えるタスクは置かない（T004・T005・T007 の Verify が確かめる。変える必要が出たら 2 回目の公開と固定し直しになるので、止めてユーザーに聞く）。ship の direct の integration は bound branch の tip を main に `--no-ff` で merge するので、固定した rev は main の第 2 親の祖先として到達できる。すでに origin にある bound branch を ship の integration がそのまま publish できるかは未確認（SYNTHESIS Still unknown）で、ship の前に gap として見る。
- T003 → T001: Interface contract「sekkai-rule の M005 の追加」の `attach_punct`・`Bound`・`bound`・`carry_survival`・`stable_counts`・`parse_stable_k`・`check_hold`・`Punct` を、公開した rev の `sekkai_rule` から使う（上の公開の段階も要る）。T003 → T002: ファイルの重なり（Cargo.toml・Cargo.lock・src/sim/mod.rs・src/eval/mod.rs・tests/m003_samples_values.rs ほか）と Interface contract「tacitype の sekkai への rev 固定」。T002 の着地後でないと、6ceb66e から公開した rev への付け替えが Cargo.toml・Cargo.lock の差し替えだけにならない。T003 は T002 の Verify も通して着地する。
- T004 → T001: Interface contract「sekkai-rule の M005 の追加」（同じリポジトリの path 依存なので公開は要らない）。T004 が使う関数は T001 の着地後にだけ `crates/rule` にある。
- T006 → T003: Interface contract「sim・eval の数え方と句読点の扱い」（`--counting`・`--punct`・`config.counting`・`config.punct`・hold 4 を受け付ける設定）。測定は wave 2 の review が通った後のコードで行う。
- T007 → T006: 前提の効果。T006 の着地後、docs/public-corpus.md の節「数え方の比較（M005）」に Interface contract「sekkai の既定の記録」の 1 行（`stable_k`・`hold`）がある。T007 はこれを `reads:`（coordinator の docs/public-corpus.md）で読み、config.txt の既定値にする。T006 が NEEDS-USER で既定を決めずに終わった場合は、ユーザーの裁定で既定が決まるまで T007 を始めない。T007 → T004: Interface contract「sekkai-input の設定の口」（`InputConfig`・`with_config`・`set_config`）。T007 → T005: Interface contract「zenz のモデルの選択」（`ZenzModel`・`select_model`）とファイルの重なり（crates/fcitx5/src/lib.rs・crates/fcitx5/tests/dbus_harness.py・crates/fcitx5/tests/run-dbus-harness.sh・README.md）。T007 は T005 の Verify も通して着地する。
- T001 と T002、T003 と T004 と T005 は、リポジトリかファイルが違うので依存を置かない。T005 は何も受け取らないが、zenz の small の導入は wave 1 の計画を崩す危険ではないので wave 2 に置いた。
- 速度の扱い（INTENT Constraints、LESSONS 002）: Tatoeba の 1 本約 31 分、samples の eval の所要時間、small の読み込み時間は所見として各タスクの Log に書くだけで、止める条件にしない。

## 計画上の解釈とリスク（レビュー向け）

- SC3 の「Tatoeba 全文の主設定」は、M003 と同じ「`scripts/fetch-tatoeba.sh` の既定 5000 行から `prep` が採用した全文での `eval` の主設定（m003・打鍵単位・xsmall・hold 3・閾値 3.0・preedit）」と読む（docs/public-corpus.md の「全文の主設定（5.57%）」と同じ言い方）。比べる基準は SYNTHESIS「SC3 の比べる基準」どおり `attach` で測り直した `gold`。M003 の 5.57 %（`count`）は参考の行として並べる。
- E5 の (3)（hold 4 の `eng`）は、(1)・(2) で決まらないときだけ走らせる。`eng` と `stable:3` は E5 の結果に関係なく両方測る（ROADMAP「`eng` と `stable:3` を 1 本ずつ」）。
- tacitype の `stable:K` は「かなが増えた打鍵ごとの判定」で数え、流しの後の再判定をしない。IME（T004）は「主ループで反映された判定」で数え、流しの後の再判定も反映されれば数える。この差は文書（T006）で「tacitype の stable:K は IME の近似」と書く（SYNTHESIS「区切りの安定 K の仕様」）。
- tacitype で句読点の付け方が効くのは `rule = "m003"` かつ `step = "keystroke"` だけ（SYNTHESIS「文節単位と `--rule m002` での…」の「文節単位の経路には触れない」）。そのため M003 の文節単位の samples の値（72・1）は `punct` に関係なく変わらない。`eng`・`stable:K` と `--step bunsetsu`・`--rule m002` の組み合わせはエラー。
- tacitype で前の文節がない句読点（E9）をすぐ流すときは、強制の流しとして記録し（早期確定に数えない）、`force_reason` に新しい値 `"punct"` を使う。samples では一度も起きない（evidence-pitfalls）。これは計画で決めた形。
- sekkai の config.txt の key の名前は計画で決めた: `threshold_nats`・`strong_nats`・`hold`・`homophones`・`reselected`・`disagreement`・`unknown_word`・`punct`・`stable_k`・`zenz_model`（tacitype の設定の名前に合わせた）。`right_context` は SC4 の項目にないので key にしない（知らない key として扱う）。
- SC4 の手順を書いた確認（導入済みの sekkai での再読込と流れ方の違い）は作者の機で人が見る項目で、エージェントの Verify では見えない。Verify が実物で確かめるのは、解析の純粋関数の単体テスト、状態機械の単体テスト（反映された判定ごとの K、E8）、作った addon を私的な fcitx5 に読み込ませた D-Bus の確認（config.txt を書いて流れ方が変わること、small への切り替え）まで。最終レビューでは、作者が `docs/walkthrough.md` の記録欄に残した結果を Surface の証拠として求める（ship で作者に依頼する）。
- Alignment queue（DOCS-AUDIT.md User rulings）: #10（fix-doc、planned: no）は T006 が取り込む（INTENT SC5、Current state「Doc-vs-code rulings」）。DOCS-AUDIT.md の #10 の行の Planned 列に `T006` を入れるのは計画の承認の段階（plan の phase owner）で、どのタスクも DOCS-AUDIT.md を編集しない。#1・#2・#6・#13〜#24 は accept-drift のまま。
- 6ceb66e が `~/.cargo/git/db` にない場合、T002 は実装中に 1 回だけネットワークありの `nix develop -c cargo fetch` を行う（research の使い捨てのクローンで取得済みの見込み）。
