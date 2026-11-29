# Plan — sekkai M006 operation-and-display

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh' && cd ../sekkai && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && bash scripts/check-provenance.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh"`
<!-- coordinator（tacitype）の新しい sidecar のルートで実行する。前半は tacitype の全体（M005 と同じ形）:
     資産の取得（キャッシュ済み）、build、資産が要るテストを含む全テスト（fixture のバイト一致と M003 の
     samples の値。INTENT Current state「Must not break」）、README のサンプル実行、check-docs（SC9）、
     秘匿検査の厳しい形（SC9）。M006 は tacitype の product code を変えないので、前半は文書の修正（T005）が
     何も壊していないことの確認になる。
     後半は `cd ../sekkai` で sidecar の隣のメンバー sekkai の bound tip に移り、Nix の出力と配置の検査、
     出典の検査、ワークスペース全体のテスト（SC1・SC7・SC8 の状態機械の単体テストと held-out E2 E3 E4 E6 E7
     E8 E11、keysym と config.txt のテスト）、私的な fcitx5 での D-Bus の確認（SC6 の候補窓の信号、E14 の
     書式、操作体系の場面。作者の fcitx5 には触れない）、sekkai の秘匿検査の厳しい形（SC8・E13・E15・N2）と
     その自己テスト。cargo の依存はすべてキャッシュ済みで CARGO_NET_OFFLINE=true、Nix は固定した入力だけ。
     SC2〜SC5 の手で見る確認（作者の機の実アプリ）はこのコマンドでは見えない。Surface contract を見る。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- 2 つのリポジトリを触る。coordinator は tacitype（`/home/yuta/Documents/tacitype/tacitype-gsd-path`、`repo:` なし）、メンバーは sekkai（`.project/MEMBERS.md`、checkout `/home/yuta/Documents/sekkai`、統合済みの main `5abb6b6583708e200ab174809c82f4cdd9839094`、`repo: sekkai`）。各タスクはどちらか 1 つだけを変える。sekkai の checkout の作業ツリーは古いので、コードは main（5abb6b6）以降を読む。
- sekkai で変えてよいのは `crates/input`・`crates/fcitx5`（Rust・C++・テスト・`crates/fcitx5/tests/dbus_harness.py`・`crates/fcitx5/tests/run-dbus-harness.sh`）・`docs/`・`scripts/check-privacy.sh` とその自己テスト・sekkai の README だけ。`crates/rule`・`crates/engine`・`crates/zenz` の振る舞いは変えない（INTENT Scope: out、SYNTHESIS「規則のクレートは変えない」。各 sekkai タスクの Verify が差分に含まれないことを確かめる）。tacitype は文書 3 つ（README.md・docs/sweet-ime-gaps.md・docs/public-corpus.md）だけを変え、product code・Cargo.toml・Cargo.lock・scripts/ は変えない。
- ホストは NixOS。cargo・rustc は PATH にないので、開発もすべての Verify も `nix develop -c …` で動かし、`CARGO_NET_OFFLINE=true` で crate を取得しない。Nix は固定した入力だけ（ネットワークは固定済みの Nix の取得を除いて使わない）。
- sekkai の Nix flake は Git が追跡しているファイルしか見ないので、`nix build` を使う Verify は `git add -A` で始め、終了の状態を保ったまま必ず `git reset -q` で終える（LESSONS 004）。`nix build` は `--no-link --print-out-paths` で作業ツリーに `result` を作らない。task Verify の作業ツリーの確認は生成物に絞る（`CHECK_PRIVACY_SCOPE=generated`）。全体の clean は Project verify だけ（LESSONS 001）。
- 自動の確認は作者の動いている fcitx5 とデスクトップに触れない。D-Bus の確認は `crates/fcitx5/tests/run-dbus-harness.sh` の私的な D-Bus と私的な fcitx5 だけ（INTENT Constraints）。GUI の経路（text-input-v3・text-input-v1・IM モジュール・XIM、classicui の候補窓の描画）は作者が手で見る。機械の確認はその代わりにならない（N6）。
- 秘匿: `~/.cache/tacitype/corpus` と入力ログを読まない。コーパス・samples の本文を文書やログに引用しない。sekkai の stderr には設定の key と値・パスだけを出し、打った文字を出さない（既存の約束）。surrounding text を読まず書き換えない（N1、E15）。選び直しや確定の内容をディスクに書かず、次の入力に持ち越さない（N2、E7）。
- 出典番号はコード中の注釈で `sekkai M006 SCn`・`sekkai M006 En`・`sekkai M006 Nn` と書く（INTENT Constraints）。src で `unwrap()`/`expect(` を新しく使わない（テストは可）。識別子とコードの注釈は英語、利用者向けの文言・文書は日本語。
- LESSONS: 構造体に項目を足すタスクは、その構造体を項目をすべて書いて作るテストのファイルを `files` に入れる（005）。後のタスクが意図して変える途中の状態を Verify で固定しない（005）。消すパスは backtick で書かず地の文で書く（004）。速度・所要時間は所見で、止める条件にしない（002）。
- 範囲外（INTENT Scope: out）: 英日の判別と半角/全角による英日の反転（M007）、入力ログ（M008）、カタカナ語・数字・記号・全角半角の扱い、未知語の登録、流れた文節の呼び戻し、流し終わった文節の書き換え、確定キーの追加、従来の確定方式、打つ前の宣言、設定画面、sekkai 独自の候補窓、tacitype の sekkai の rev の固定し直し。どのタスクにも入れない。

## Wave 1 — risk burn-down

Goal: 計画を崩しうる 2 つを、候補表示中の端から端までの最も細い経路で潰す（SYNTHESIS「For the planner」の walking skeleton と同じ）。(1) 区切りの違う候補を混ぜる方法（T001、sekkai `crates/input`）: `InputMachine` に候補表示中を足し、先頭の文節の候補を判定の `SegmentView.candidates`（同じ範囲の別表記と、先頭から始まる区切りの違う候補）から作り、左右の伸縮は `FixedSpan` で境界を固定した判定で作り直す。候補表示中の表の全行（BackSpace を除く）、普段の入力中の Ctrl+J・Ctrl+K・移動キー・Esc、強制確定の場面、確定ログの無効化、選び直しの `reselected` を単体テストで固定する。(2) `dbus_harness.py` で候補窓を観測できるか（T002、sekkai `crates/fcitx5`、T001 の後の層）: keysym 層を表の全キーに広げ、C ABI と C++ で `CommonCandidateList`・`setAuxDown` の範囲・先頭の `HighLight`・カーソルを出し、私的な D-Bus の `UpdateClientSideUI` の信号で候補と範囲を受けて自動確認にする。実物のモデルで、候補を巡回すると範囲（`setAuxDown`）が 2 通り以上になる文を確かめる。あわせて独自の候補窓がないことの検査（E13）を秘匿検査に足す。失敗した場合: 私的な D-Bus で `UpdateClientSideUI` が届かなければ、T002 は NEEDS-ORCHESTRATOR で止まり、候補窓の自動確認を外して手順を書いた確認だけにする計画の直しになる（ROADMAP「使えなければ手順を書いた確認だけにする」）。実物のモデルの n-best に先頭から始まる区切りの違う候補が出なければ、T002 は NEEDS-ORCHESTRATOR で止まり、`FixedSpan` の再判定で区切りの違う候補を列挙する仕組みを足す計画の直しになる（ROADMAP Risks）。
Review depth: full

## Wave 2 — 編集モード・読点の設定・経路ごとの確認・tacitype の文書

Goal: 残りの表と表示を載せ、経路ごとに確かめられる形にする。T003（sekkai `crates/input`）は編集モードの表の全行、普段の入力中と候補表示中の BackSpace（ローマ字に戻して編集モードへ）、Esc の戻し（E4）、preedit の上限 4000 バイト（E11）を状態機械に入れる。T004（sekkai、T003 の後の層）は読点の設定 `comma = attach|period`（E8）を状態機械・config.txt・ログの 1 行まで通し、D-Bus の確認に編集モード・強制確定・読点・長い文の場面と全場面の書式の検査（E14）を足し、手順書を text-input-v3（GTK4・Qt 6・Firefox）・text-input-v1（Chromium）・IM モジュール・XIM の 4 経路に分けて書き直し、README を今の状態に直す。T005（tacitype）は DOCS-AUDIT #25〜#29 の推奨どおりに文書を直す。T003 と T005 はリポジトリが違うので並べて走る。
Review depth: full

## Surface contract

### fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ） — T004

Criteria: SC2
Entry: 作者の機（Hyprland）で、sekkai の bound tip の `nix build` の出力を `docs/walkthrough.md` の「導入」の手順で fcitx5 に入れ、`fcitx5 -rd` を端末で起動し、GTK4（GNOME Text Editor）・Qt 6 のアプリ・Firefox を `GTK_IM_MODULE`・`QT_IM_MODULE` を外して起動する（text-input-v3）。手順書の節「## text-input-v3（GTK4・Qt 6・Firefox）」を開く
States: empty — preedit が空のとき、Ctrl+J・変換・Ctrl+K・Esc・矢印・Home・End・Tab・BackSpace・Enter・Space はアプリの普段の動きをする（E1）。loading — 打鍵の直後はひらがなで、判定が戻ると漢字かな交じりに変わる。入力は止まらない。Ctrl+J の直後に判定が戻っていなければ、候補窓は範囲のひらがなだけで出て、判定が戻ると候補が増える。error — アプリが text-input-v3 で繋がらない、または作者の機にないときは、その旨を記録欄に書き、最終レビューで NEEDS-USER として裁定する（E16。黙って省かない）。preedit の区間の書式（下線・強調）が描かれないときも、その観察を記録欄に書く（範囲は候補窓の `setAuxDown` に必ず出る）。success — 普段の入力・候補表示中・編集モード・強制確定の場面の各キーが表どおりに動き、候補表示中は fcitx5 の候補窓に範囲と候補（区切りの違う候補を含む）が出る。編集モードではカーソルのある文節だけがローマ字になり、印の文字も色もない。句点まで延びる長い文も preedit に出る
Walkthrough:
1. 手順書の節「## text-input-v3（GTK4・Qt 6・Firefox）」を開き、GNOME Text Editor を `env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor` で起動する
2. preedit が空のまま Ctrl+J・変換・Ctrl+K・Esc・左右上下の矢印・Home・End・Tab・BackSpace・Enter を 1 回ずつ押し、どれもアプリの普段の動きになることを見る（E1）
3. 手順書の一文を打ち、Ctrl+J を押して、候補窓に範囲（`setAuxDown`）と候補が出て、preedit の先頭の文節だけが強調されることを見る。Ctrl+J（と変換）で次の候補、上矢印で前の候補、最後と最初で折り返すことを見る（E2）。巡回すると範囲が変わる候補（区切りの違う候補）があることを見る
4. 候補表示中に左右で先頭の文節を縮める・伸ばし、範囲と候補が作り直されること、端では何も変わらないことを見る（E3）。Esc で Ctrl+J の直前の preedit に戻ることを見る（E4）。数字を打つと、選んだ候補が承認されて数字が末尾に入ることを見る（E6）
5. Ctrl+K と下矢印で先頭が本文に流れて次の文節の候補が出ること、普段の入力中の Ctrl+K で先頭がその場で流れること（E9）、候補表示中の Enter で全部が流れて改行が入ることを見る
6. 句点で終わる一文の後で BackSpace を押し、末尾の文節だけがローマ字に戻って編集モードになることを見る。左右でカーソルが動き、文節の端を越えると隣の文節がローマ字になり、抜けた文節が変換し直されることを見る。文字はカーソルの位置に入り、BackSpace はカーソルの左の一打鍵を消す。Enter で普段の入力に戻り本文に何も入らないこと、Esc で BackSpace の直前に戻ること、Ctrl+J で先頭の候補が出ること、先頭を左に越えると全部流れて左矢印がアプリに渡ること、末尾を右に越えると普段の入力に戻ることを見る
7. preedit があるときに矢印・Home・End・Tab・Esc を押すと全部流れてからアプリに渡ること、マウスのクリックとフォーカス移動で全部流れることを見る。そのあと打った文の判定に前の確定文が左の文脈として使われていないことを、手順書の書き方で見る（E12）
8. 保留が句点まで延びる長い文（手順書の文）を打ち、preedit が全部出たままになることを見る（E11 の上限の手前）
9. Qt 6 のアプリと Firefox でも 2〜8 を行う。アプリごとの結果（日付・アプリ名と版・繋がった方式・各行の ok/ng・強調が描かれたか・気づいた点）を手順書の記録欄の書式で作者が残す

### fcitx5 の sekkai 入力メソッド（text-input-v1 アプリ） — T004

Criteria: SC3
Entry: 作者の機（Hyprland）で、導入済みの sekkai を有効にして、Chromium を `--enable-wayland-ime --wayland-text-input-version=1` 相当の起動で開く（E18）。手順書の節「## text-input-v1（Chromium）」を開く
States: empty — preedit が空のとき、表のキーはすべてアプリの普段の動き（E1）。loading — text-input-v3 と同じ（ひらがなから漢字かな交じりへ、入力は止まらない）。error — Chromium が text-input-v1 で繋がらない、または作者の機にないときは、その旨と観察を記録欄に書き、最終レビューで NEEDS-USER として裁定する（E16、E18）。success — text-input-v3 と同じ各キーが表どおりに動き、候補表示中は候補窓に範囲と候補が出る
Walkthrough:
1. 手順書の節「## text-input-v1（Chromium）」の起動の行で Chromium を開き、アプリが text-input-v1 で繋がっていることを手順書の書き方（`fcitx5 -rd` のログ、または Chromium の起動の引数）で確かめて記録欄に書く（E18）
2. ページの入力欄で、text-input-v3 の Walkthrough の 2〜8 と同じ手順を行い、各キーが表どおりに動き、候補窓に範囲と候補が出ることを見る
3. 結果（日付・Chromium の版・繋がった方式・各行の ok/ng・気づいた点）を手順書の記録欄の書式で作者が残す

### fcitx5 の sekkai 入力メソッド（IM モジュールのアプリ） — T004

Criteria: SC4
Entry: 作者の機の XWayland の上で、GTK のアプリを `GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx` で起動する（fcitx5 の IM モジュールの経路）。手順書の節「## IM モジュール」を開く
States: empty — preedit が空のとき、表のキーはアプリの普段の動き（E1）。loading — 打鍵の直後はひらがな、判定が戻ると漢字かな交じり。error — アプリが IM モジュールで繋がらない、または作者の機にないときは、その旨を記録欄に書き、最終レビューで NEEDS-USER として裁定する（E16）。success — 決定済み（漢字かな交じり・下線）と保留中（ひらがな・下線）が表記と区間ごとの下線で区別して見え、色では区別されない（E19）。候補表示中は先頭の文節の区間だけが強調される
Walkthrough:
1. 手順書の節「## IM モジュール」の起動の行で GTK のアプリを開く
2. 手順書の一文を打ち、決定済みの文節が漢字かな交じり、保留中の文節がひらがなで、区間ごとに下線つきで出ること、色や印の文字で区別されていないことを見る（E19、N4）
3. Ctrl+J を押し、先頭の文節の区間だけが強調され、ほかの区間は下線だけであること、候補窓に範囲と候補が出ることを見る。text-input-v3 の Walkthrough の 4〜8 の操作も同じに動くことを見る
4. 結果（日付・アプリ名と版・各行の ok/ng・下線と強調の見え方・気づいた点）を手順書の記録欄の書式で作者が残す

### fcitx5 の sekkai 入力メソッド（XIM のアプリ） — T004

Criteria: SC5
Entry: 作者の機の XWayland の上で、xterm を `XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8` で起動する（fcitx5 の XIM の経路、既定の preedit の方式 on-the-spot、E20）。手順書の節「## XIM」を開く
States: empty — preedit が空のとき、表のキーはアプリの普段の動き（E1）。loading — 打鍵の直後はひらがな、判定が戻ると漢字かな交じり。error — アプリが on-the-spot 以外の方式で繋がり区間の書式が描かれないとき、または作者の機にないときは、その旨と観察を記録欄に書き、最終レビューで NEEDS-USER として裁定する（E16、E20）。success — 各キーが表どおりに動き、区間ごとの下線と先頭の強調が見え、候補窓が出る
Walkthrough:
1. 手順書の節「## XIM」の起動の行で xterm を開き、preedit の方式を手順書の書き方で確かめて記録欄に書く（E20）
2. text-input-v3 の Walkthrough の 2〜8 と同じ手順を行い、各キーが表どおりに動くことを見る
3. 候補表示中に、区間ごとの下線と先頭の文節だけの強調が見え、候補窓が出ることを見る
4. 結果（日付・xterm の版・preedit の方式・各行の ok/ng・気づいた点）を手順書の記録欄の書式で作者が残す

### fcitx5 の候補窓 — T002

Criteria: SC6
Entry: 作者の機で、導入済みの sekkai を有効にして、text-input-v3 のアプリ（GNOME Text Editor）で手順書の一文を打ち、Ctrl+J を押す。手順書の節「## 候補窓」を開く。自動の部分は sekkai の checkout で `out="$(nix build --no-link --print-out-paths .#default)"` のあと `CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"`
States: empty — 普段の入力中は候補窓が出ない。候補表示中の候補が 1 つだけのときは、その 1 つと範囲だけが出て、巡回しても変わらない（E2）。loading — 判定が戻る前の Ctrl+J では、範囲のひらがなだけの候補で出て、判定が戻ると候補が作り直される。error — fcitx5 の classicui が候補窓を描かない環境では、その旨を記録欄に書く（独自の窓に切り替えない、N3）。success — fcitx5 の候補窓（classicui の `CommonCandidateList`）に、候補表示中の範囲（`setAuxDown` に範囲の読み）と、同じ範囲の別表記と区切りの違う候補が縦に並び、選んでいる候補に印がつく。番号のラベルは出ない（数字は文字として打たれる、E6）。sekkai 独自の窓はどこにも出ない
Walkthrough:
1. 自動の部分: 上の Entry のコマンドで私的な fcitx5 の D-Bus の確認を走らせ、候補窓の場面（`UpdateClientSideUI` で候補と範囲が届く、巡回で範囲が 2 通り以上になる、Esc で消える、書式が下線と先頭の強調だけ）がすべて ok で終わることを見る（補助の証拠。手で見る確認の代わりではない）
2. 以下は作者が自分の機で見て確かめる項目。手順書の節「## 候補窓」を開き、GNOME Text Editor で一文を打って Ctrl+J を押す
3. fcitx5 の候補窓が出て、`setAuxDown` の欄に範囲の読みが出ること、候補に同じ範囲の別表記と、範囲の違う候補（巡回すると範囲の欄が変わるもの）が並ぶことを見る
4. 左右で範囲を変えると、範囲の欄と候補が作り直されることを見る。候補をクリックすると、その候補が選ばれる（流れない）ことを見る
5. fcitx5 の候補窓のほかに sekkai の窓が出ていないことを見る。`bash scripts/check-privacy.sh` の出力で、窓を作る API の検査が ok であることを見る（E13）
6. 見た結果（日付・アプリ名・範囲の欄・区切りの違う候補の例の有無・気づいた点）を手順書の記録欄の書式で作者が残す

## Wave 3 — fix wave 1 cycle 1 review findings

Goal: Repair the blocking findings of the wave 1 cycle 1 review without changing source task contracts.
Review depth: full

| Task | Title | Deps | Files |
|------|-------|------|-------|
| T006 | Fix wave 1 cycle 1 review findings in T001 | T001 | crates/input/src/lib.rs, crates/input/tests/candidate.rs, crates/input/tests/forced.rs, crates/input/tests/reselected.rs, crates/input/tests/support/mod.rs |

## Wave 4 — 最終レビューの patch（PATCH-FINDINGS P001〜P004）

Goal: 最終レビュー（`.project/review/FINAL.md`、Reviewed HEAD 46adb0c）の指摘 P001〜P004（`.project/review/PATCH-FINDINGS.md` の順）を、INTENT Corrections C4（E4・E6・E10・E20 と Chromium の記録）のとおりに直す。すべて sekkai（`repo: sekkai`）のタスク。対応: P001 → T007（`crates/input`: 「，」の held-out E8 と C4 の E4）。P002 → T008（`crates/input`: C4 の E6 と、その帰結の E7）と T009（`crates/fcitx5`: 最初の Ctrl+J の候補窓の位置）。P003・P004 → T010（`docs/walkthrough.md` と README）。P002 を 2 つに分けた理由: T003・T006 の Verify は `crates/fcitx5` に差分がないことを確かめるので、`crates/input` と `crates/fcitx5` を同じタスクで変えると、`crates/input/src/lib.rs` を共有する T003・T006 の Verify が着地で必ず落ちる（LESSONS 005 の「途中の状態を固定した Verify」）。分ければ supersedes なしで両方の Verify が通る。P003 と P004 をまとめた理由: どちらも直す先が `docs/walkthrough.md` の 1 つだけで、分けると同じファイルを直す小さなタスク 2 つを直列にすることになる。層: T007・T009・T010 は files が重ならないので最初の層で並べて走り、T008 は `crates/input/src/lib.rs`・`crates/input/tests/support/mod.rs` を T007 と共有するので次の層。
Review depth: full

### Wave 4 の作者の再確認（Surface の証拠）

Surface contract の 5 つの区画（T004・T002）はそのまま使う（基準は区画ごとに 1 つ）。この wave の後の最終レビューは、変わった項目について作者が作者の機で見た記録を SC2・SC3・SC5 の証拠として求める（N6。ship で作者に依頼する）:
1. text-input-v3（SC2）: GNOME Text Editor・KWrite・Firefox で、手順書の「共通の手順」の候補表示中の手順（Surface contract の text-input-v3 の Walkthrough 3・4）をやり直す。最初の Ctrl+J で候補窓が先頭の文節（強調の区間）の下に出ること（T009）、文字・数字・Space で選んだ候補が本文に流れ打った文字が preedit の末尾に入ること（T008、C4 の E6）、候補表示中から BackSpace で入った編集モードの Esc で候補表示中（選んでいた候補のまま）に戻ること（T007、C4 の E4）を見て、記録欄に残す。起動は T010 で直した行を使う。
2. text-input-v1（SC3）: Chromium で、記録欄の `text-input-v1 の繋がりの証拠`（`chrome://version` の「コマンドライン」の行と `zwp_text_input_manager_v1` の出力）を埋め、共通の手順をやり直す（E18、C4「後で確かめて記録する」）。
3. XIM（SC5）: 既定の over-the-spot で既に ok の記録がある（C4「over-the-spot を証拠に認める」）。手順書の直し（T010）だけなので、作者の再確認は候補表示中の手順の変わった行（上の 1 の E6・E4）に限る。
4. 変換キー（E10）は C4「機械の確認で認める」のとおり、`crates/fcitx5/tests/keysym.rs` と D-Bus の確認の Henkan（0xFF23）を証拠にし、手で見る記録は求めない。

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC1 |
| SC1 | T001 | AC2 |
| SC1 | T001 | AC3 |
| SC1 | T001 | AC4 |
| SC1 | T001 | AC5 |
| SC1 | T001 | AC6 |
| SC1 | T001 | AC7 |
| SC1 | T003 | AC1 |
| SC1 | T003 | AC2 |
| SC1 | T003 | AC3 |
| SC1 | T003 | AC6 |
| SC1 | T004 | AC1 |
| SC2 | T004 | AC4 |
| SC3 | T004 | AC5 |
| SC4 | T004 | AC6 |
| SC5 | T004 | AC7 |
| SC6 | T002 | AC2 |
| SC6 | T002 | AC3 |
| SC6 | T002 | AC4 |
| SC6 | T002 | AC6 |
| SC7 | T003 | AC4 |
| SC7 | T003 | AC5 |
| SC7 | T004 | AC3 |
| SC8 | T001 | AC8 |
| SC8 | T002 | AC5 |
| SC9 | T005 | AC1 |
| SC9 | T005 | AC2 |
| SC9 | T005 | AC3 |
| SC9 | T005 | AC4 |
| SC1 | T007 | AC1 |
| SC1 | T007 | AC2 |
| SC1 | T007 | AC3 |
| SC1 | T008 | AC1 |
| SC1 | T008 | AC2 |
| SC1 | T008 | AC3 |
| SC2 | T009 | AC1 |
| SC2 | T009 | AC2 |
| SC2 | T010 | AC1 |
| SC3 | T010 | AC2 |
| SC5 | T010 | AC3 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E2 | T001 | crates/input/tests/candidate.rs |
| E3 | T001 | crates/input/tests/candidate.rs |
| E4 | T003 | crates/input/tests/escape.rs |
| E6 | T001 | crates/input/tests/candidate.rs |
| E7 | T001 | crates/input/tests/reselected.rs |
| E8 | T004 | crates/input/tests/comma.rs |
| E11 | T003 | crates/input/tests/preedit_limit.rs |

## Dependency notes

- T002 → T001: Interface contract「sekkai-input の M006 の口」（`Key` の新しい値、`Mode`、`SpanKind::Selected`、`Preedit.caret` の意味、`Candidates`・`candidates()`・`select_candidate()`、`JudgeTicket.fixed`）。T002 の keysym 層・snapshot・C ABI はこの形に向けて書く。T001 の着地の後でないと sweet-fcitx5 がこの名前でコンパイルできない。同じ wave の次の層。
- T003 → T001: ファイルの重なり（`crates/input/src/lib.rs`・`crates/input/tests/support/mod.rs`）と同じ Interface contract（`Mode::Edit` に入るのは T003 だけ）。T003 は T001 の Verify も通して着地する。
- T004 → T003: ファイルの重なり（`crates/input/src/lib.rs`・`crates/input/tests/support/mod.rs`）。T004 → T002: ファイルの重なり（`crates/fcitx5/tests/dbus_harness.py`・`crates/fcitx5/tests/run-dbus-harness.sh`・`docs/walkthrough.md`）と Interface contract「D-Bus の確認の観測の口」。あわせて前提の効果: T004 の D-Bus の編集モードの場面と手順書の編集モードの手順は、T003 の編集モードが着地した addon でしか通らない（レビューで見える証拠: T003 の着地の commit が T004 の層の base の祖先にある）。T004 は T001・T002・T003 の Verify も通して着地する。
- T005 は何も受け取らず、何も渡さない（coordinator の文書だけ）。sekkai のタスクとリポジトリが違うので、wave 2 の最初の層で T003 と並べて走る。
- Wave 4: T008 → T007: ファイルの重なり（`crates/input/src/lib.rs`・`crates/input/tests/support/mod.rs`）。T008 は T007 の着地の後の層で走り、T007 の Verify も通して着地する。T007・T009・T010 は互いに files が重ならず、何も受け渡さない（Interface contract はどれも None）ので最初の層で並べて走る。T009 は T008 の E6 の変更に依らない（D-Bus の確認の既存の場面は候補表示中に文字を打たない。新しい `first Ctrl+J:` の場面も文字を打たない形にする）。T010 の手順書の E6・E4 の記述は T007・T008 の振る舞いを書くが、受け取るのは INTENT C4 の文言だけでデータの受け渡しはない（レビューは手順書と INTENT E4・E6 の突き合わせで見る）。
- Wave 4 の着地で通す前のタスクの Verify: T007・T008 は `crates/input/src/lib.rs` などを共有する T003・T004・T006 の Verify（T001 の Verify は T004 の supersedes で退いており、T004 の Verify がその代わりに走る）を通す。T003・T006 の Verify の「`crates/fcitx5` に差分がない」は、`crates/fcitx5` を変えない T007・T008 では通る。T009 は T002 のファイル（engine.cpp ほか）と T004 の D-Bus の確認のファイルを共有するので T004 の Verify を通す。T010 は `docs/walkthrough.md`・`README.md` を共有するので T004 の Verify（節の見出し 5 つと古い見出しがないこと、README の `comma`）を通す。新しいタスクの Verify は、後の patch のタスクが変えうる `crates/input`・`crates/fcitx5` の差分のなさを固定しない（LESSONS 005）。どれも前のタスクの Verify が通らなくなる変更ではないので supersedes は置かない（E4・E6 の古い固定のテストは、そのテストのファイルを files に持つ T007・T008 が書き直す）。
- T001 と T002 の Verify が単体テスト・D-Bus の確認で固定するのは、後のタスクが変えない行だけにする（LESSONS 005）。普段の入力中の「末尾が変換結果のときの BackSpace」と候補表示中の BackSpace は T003 の行なので、T001 は固定しない。config.txt の既定値の 1 行（`comma` が入る）は T004 が D-Bus の確認の期待値と一緒に変える。そのため supersedes は置かない。

## 計画上の解釈とリスク（レビュー向け）

- 「末尾が変換結果」は、preedit の最後の区間が `SpanKind::Decided`（決定済みの表記）で、後ろに打ちかけのローマ字がないことと読む。句点の後は句点までがすべて決定済みになる（M001 SC6）ので、句点の直後の BackSpace は末尾の文節（「〜。」）を編集モードにする。既存の `crates/input/tests/period.rs` の `backspace_after_period_undoes_the_forcing`（句点の直後の BackSpace が一打鍵を消す）は、表の行が優先する（INTENT Risks「N7 の例外。表の行が優先する」）ので、T003 が表のとおりに書き直す。
- 移動キー（矢印・Home・End・Tab・Delete・Page Up/Down、普段の入力中の Esc）は、preedit が空でもアプリにそのまま渡したうえで、確定ログ（左の文脈）を無効にする。E1 の「sekkai は何もしない」は、キーを食べず表示も確定もしないことと読み、E12（移動キーで確定ログを無効にする）と両立させた。preedit が空のときに無効にしないと、カーソルを動かした先で前の確定文が左の文脈に使われる。
- 普段の入力中の Ctrl+K は「Ctrl+J で候補を出してすぐ Ctrl+K」と同じに、先頭の文節の判定の 1 番目の表記を流す（保留中でひらがなに見えていた文節も、判定の表記で流れる）。今の読みの判定がまだ戻っていないときは、食べて何も流さない（打鍵は失わない）。
- 候補の並びは計画で決めた: (1) 先頭の文節の判定の表記、(2) 同じ範囲の別表記、(3) 先頭から始まり終わりが違う候補（n-best の順）、(4) 範囲のひらがな（まだなければ）。表記と範囲が同じものは 1 つにする。番号のラベルは付けない（E6 で数字は文字）。候補のクリックは選ぶだけで流さない。
- 候補表示中と編集モード中に反映された判定は、何も流さない（対象が動かないように）。普段の入力に戻ってから反映された判定で、今までどおりに流れる。
- 選び直し（E7）は、候補表示中に判定の 1 番目と違う候補を選んで承認し、その文節が preedit に残っている間だけ、その読みを `hold_reasons` の `reselected` に渡す。その文節が流れた時点で忘れる。ファイルにもログにも書かない。
- `dbus_harness.py` の新しい場面は、実物のモデルの出力に依らない形（食べたか・確定文字列の有無・preedit が前と同じか・書式・カーソルの位置・候補の数が 1 以上か）を合否にし、モデルに依るもの（流れた回数・候補の中身）は `finding:` に出す。例外は wave 1 の危険の確かめで、候補を巡回して範囲が 2 通り以上になる文（T002 が決める）を合否にし、どの文でも出なければ NEEDS-ORCHESTRATOR で止まる。
- SC2〜SC6 の手で見る確認は作者の機で人が見る項目で、エージェントの Verify では見えない。Verify が確かめるのは、手順書の節と記録欄の書式があること、状態機械の単体テスト、私的な fcitx5 の D-Bus の確認まで。最終レビューでは、作者が `docs/walkthrough.md` の記録欄に残した経路ごとの結果を Surface の証拠として求める（ship で作者に依頼する。N6）。
- Alignment queue（DOCS-AUDIT.md User rulings）: #25〜#29（fix-doc、planned: no）は T005 が取り込む（INTENT SC9、Current state「Doc-vs-code rulings」）。DOCS-AUDIT.md の #25〜#29 の行の Planned 列に `T005` を入れるのは計画の承認の段階（plan の phase owner）で、どのタスクも DOCS-AUDIT.md を編集しない。T005 の Verify はその 5 行に `T005` があることも確かめる。#1・#2・#6・#13〜#24 は accept-drift のまま。

## 計画上の解釈とリスク — wave 4（レビュー向け）

- NEEDS-USER（計画の承認で確かめる）: C4 の E6「その候補まで流す」の後は、候補表示中のどの承認（文字・Space・Ctrl+K・下矢印・Enter）もその場で流すので、E7 の「選び直した文節は今の preedit の中でだけ `reselected` に使う。流した時点で忘れる」は、承認の時点で忘れることになり、`reselected` の保留が働く場面がなくなる。T008 は INTENT E7 の文言どおり（流した時点で忘れる）に計画した（推奨: E7 と C4 の文言にそのまま従う。INTENT を変えずに済む）。別の読み（選び直しの読みを、流した後も今の preedit が空になるまで `reselected` に使い続ける）を選ぶなら、E7 の Corrections が要り、T008 の AC2 が変わる。
- 「，」（E8）: ローマ字の表は `,` を「、」にするだけで、`handle` は ASCII でない文字を受け取らないので、今の打鍵の経路では「，」が読みに入らない見込み（コードの読み）。ローマ字の表を変えるのは `crates/engine` の変更で Scope: out なので、T007 は経路がないことを単体テストで固定し、`period_end` の判定を公開の関数で「，」まで固定する形を許した。経路が見つかれば、その経路の打鍵で固定する。
- E4（C4）: 候補表示中から入った編集モードの Esc で戻った候補表示中の Esc は、E4 の候補表示中の行のとおり Ctrl+J の直前に戻る、と読んだ（2 段の Esc で入る前の状態に順に戻る）。
- P002 の候補窓の位置は原因が sekkai の外（fcitx5・GTK4・Hyprland）にある見込みがある。T009 は原因を確かめてから sekkai の側で直し、sekkai の側から直せないと分かれば NEEDS-ORCHESTRATOR で止まる（そのときは作者への NEEDS-USER になる）。D-Bus の確認はアプリの候補窓の位置を見られないので、SC2 の根拠は作者の再確認（「Wave 4 の作者の再確認」）で、`first Ctrl+J:` の場面は補助の証拠。
- 作者の記録の c-3（文字で承認した文節への Ctrl+J で候補が少ない）は、C4 の E6 で承認した文節が流れるので起きなくなる（作者の言葉「その候補を承認されるを流した場合まる2の不具合は無くなる」）。T008 の AC3 がそれを固定する。
