# Plan — sekkai M007 english-japanese-detection

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh' && cd ../sekkai && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && bash scripts/check-provenance.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && SEKKAI_DICT='$out/share/sekkai/system.dict' SEKKAI_ZENZ='$out/share/sekkai/zenz-v3.1-xsmall' cargo test --locked --release -p sekkai-rule --test english_model -- --ignored --nocapture && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh"`
<!-- coordinator（tacitype）の新しい sidecar のルートで実行する。前半は tacitype の全体（M006 と同じ形）:
     資産の取得（キャッシュ済み）、build、資産が要るテストを含む全テスト（fixture のバイト一致と M003 の
     samples の値。INTENT Current state「Must not break」）、README のサンプル実行、check-docs、秘匿検査の
     厳しい形。M007 は tacitype を何も変えないので、前半は tacitype が固定する sekkai の rev（dfb66bd）の
     ままで何も動いていないことの確認になる。
     後半は `cd ../sekkai` で sidecar の隣のメンバー sekkai の bound tip に移り、Nix の出力と配置の検査、
     出典の検査、ワークスペース全体のテスト（SC1 の状態機械の単体テストと held-out E1 E2 E5 E6、
     `Judge::judge_spelled` の既定の振る舞い、keysym・config.txt・worker のテスト）、実物の辞書とモデルでの
     両方に読める語の所見（T001 の ignored のテスト。合否は形だけで、モデルの選びは finding に出す）、
     私的な fcitx5 での D-Bus の確認（英単語＋Space・大文字小文字・両方に読める語の保留の場面。作者の
     fcitx5 には触れない）、sekkai の秘匿検査の厳しい形（SC4・E11・N1・N2）とその自己テスト。cargo の依存は
     すべてキャッシュ済みで CARGO_NET_OFFLINE=true、Nix は固定した入力だけ。
     SC2・SC3 の手で見る確認（作者の機の実アプリ）はこのコマンドでは見えない。Surface contract を見る。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- 触るのはメンバー sekkai だけ（`.project/MEMBERS.md`、checkout `/home/yuta/Documents/sekkai`、統合済みの main `765494c9120beef9adaf630b7934effac2430854`、全タスク `repo: sekkai`）。coordinator の tacitype のタスクはない（INTENT Scope: out「tacitype の product code の変更と sekkai の rev の固定し直し」。DOCS-AUDIT に取り込む裁定もない）。sekkai の checkout の作業ツリーは古いので、コードは main（765494c）以降を読む。
- sekkai で変えてよいのは `crates/input`・`crates/fcitx5`（Rust・テスト・`crates/fcitx5/tests/dbus_harness.py`）・`docs/walkthrough.md`・README・`scripts/check-privacy.sh` とその自己テスト、そして `crates/rule` の既定を変えない口 1 つ（T001 の `Judge::judge_spelled`。既定の実装は今の `judge` をそのまま呼ぶので、tacitype が rev dfb66bd で固定する `crates/rule` の振る舞いは変わらない。INTENT Scope: in、SYNTHESIS「判定の英語の候補」）。`crates/engine`・`crates/zenz` は変えない（各タスクの Verify が差分に含まれないことを確かめる）。
- 判別は sweet-engine の `english` モジュールの判定関数（`is_known_word` と、英字の並びから末尾の英単語を切り出す `split_words`。`covers_letters` は使ってよいが必須ではない。E2・C4）と、状態機械がすでに使っているローマ字の処理（`sweet_engine::romaji`）だけで行う。`Converter::set_english_words(true, …)`・`Converter::note_typed_word`・`refresh` の英単語処理・打ち間違いの補正（`correct_with_gain` など）・学習は使わない（SYNTHESIS「英日の判別の置き場」、INTENT N1・N2。`note_typed_word` は打った語を入力をまたいで覚えるので N2 に当たる）。
- ホストは NixOS。cargo・rustc は PATH にないので、開発もすべての Verify も `nix develop -c …` で動かし、`CARGO_NET_OFFLINE=true` で crate を取得しない。Nix は固定した入力だけ（ネットワークは固定済みの Nix の取得を除いて使わない）。
- sekkai の Nix flake は Git が追跡しているファイルしか見ないので、`nix build` を使う Verify は `git add -A` で始め、終了の状態を保ったまま必ず `git reset -q` で終える（LESSONS 004）。`nix build` は `--no-link --print-out-paths` で作業ツリーに `result` を作らない。task Verify の作業ツリーの確認は生成物に絞る（`CHECK_PRIVACY_SCOPE=generated`）。全体の clean は Project verify だけ（LESSONS 001）。
- 自動の確認は作者の動いている fcitx5 とデスクトップに触れない。D-Bus の確認は `crates/fcitx5/tests/run-dbus-harness.sh` の私的な D-Bus と私的な fcitx5 だけ（INTENT Constraints）。実物の辞書とモデルは `nix build` の出力（`$out/share/sekkai/system.dict`、`$out/share/sekkai/zenz-v3.1-xsmall`）から読み、作者のデータの置き場を読まない。
- 秘匿: `~/.cache/tacitype/corpus` と入力ログを読まない。コーパス・samples の本文を文書・テスト・ログに引用しない（テストの文は作った中立の文だけ）。sekkai の stderr に打った文字を出さない（既存の約束）。判別の結果や選び直しをディスクに書かず、次の入力に持ち越さない（N2）。
- 出典番号はコード中の注釈で `sekkai M007 SCn`・`sekkai M007 En`・`sekkai M007 Nn` と書く（INTENT Constraints）。src で `unwrap()`/`expect(` を新しく使わない（テストは可）。識別子とコードの注釈は英語、利用者向けの文言・文書は日本語。
- LESSONS: 構造体に項目を足すタスクは、その構造体を項目をすべて書いて作るテストのファイルを `files` に入れる（005。`JudgeTicket` を項目をすべて書いて作るのは `crates/input/src/lib.rs` だけ）。後のタスクが意図して変えるディレクトリの差分のなさを Verify で固定しない（006。各 Verify が差分のなさを確かめるのは、この milestone のどのタスクも変えない場所か、後のタスクが変えない場所だけ）。消すパスは backtick で書かず地の文で書く（004）。速度・所要時間は所見で、止める条件にしない（002）。手順書の起動の行は `setsid -f … nix shell …` の形で、最終レビューの前に作者が 1 回走らせて繋がりの証拠を残す（006）。
- 範囲外（INTENT Scope: out）: 英日の判別の正解率を tacitype で測ること、打ち間違いの補正、履歴の学習、大文字始まりなどで打つ前に言語を宣言する操作、半角/全角による英日の反転、XIM の経路での確認、入力ログ、流れた文節の呼び戻し、流し終わった文節の書き換え、tacitype の product code の変更と sekkai の rev の固定し直し。どのタスクにも入れない。

## Wave 1 — risk burn-down

Goal: INTENT Risks の 2 つを潰し、英単語＋Space の最も細い経路を状態機械に通す。(1) 判定に英語の綴りを候補として入れる口を、`crates/rule` の既定を変えずに作れるか（T001、sekkai `crates/rule`）: `Judge` に既定の実装つきの `judge_spelled` を足し、`Engine` だけが綴りを指定の範囲の候補にして zenz で順位をつける。空の綴りでは `judge` と同じ応答になることを固定する。(2) 実物のモデルが両方に読める語（made・kite・hello）を右の文脈でどう判定するか（T001 の ignored のテスト）: 実物の辞書とモデルで、日本語の右の文脈と英語の右の文脈の場面ごとに、その範囲の 1 番目の表記と綴りが候補に入ったかを `finding:` に出す。(3) 歩く骨格（T002、sekkai `crates/input`、T001 と files が重ならないので並べて走る）: 語の分類（E1・E13）、英単語＋Space で左の保留を決定して流し、英単語（打鍵のとおりの大文字小文字）と半角の空白を猶予なしで流す（E2・E4・E5）、句点・Enter の直前の英単語（E2）、英単語でない Space は M006 のまま（E3）、流した英語は確定ログに入る（E9）、半角/全角と変換のキーは変えない（E12）。
失敗した場合: どの場面でも綴りが範囲の候補（`SegmentView.candidates`）に入らなければ、T001 は NEEDS-ORCHESTRATOR で止まり、両方に読める語の範囲の区切りを状態機械から固定して頼む形（`FixedSpan` の境界）に口を変える計画の直しになる。綴りは候補に入るがモデルがどの場面でも英語を 1 番目にしなければ、それは所見として記録して止めない（予定の後退: 両方に読める語は右の文脈を待って判定どおりに日本語で決まり、英語にするのは候補窓の英語の綴り（E7）で直す。INTENT E12「誤判別の直し方は候補窓」）。
Review depth: full

## Wave 2 — 両方に読める語・候補窓・編集モードと経路ごとの確認

Goal: T003（sekkai `crates/input`、T001・T002 の後）は、両方に読める語に `JudgeTicket.spellings` で綴りを渡して保留し、判定の 1 番目の表記で見せ、流す条件がそろったときの判定で決める（E6・E14）。英語の文節の候補窓に英語の綴りと仮名の候補を並べ（E7）、編集モードの後に同じ分類を当て直す（E8）。T004（sekkai `crates/fcitx5`・文書・秘匿検査、T003 の後の層）は、worker が `judge_spelled` に `ticket.spellings` を渡すように繋ぎ、私的な D-Bus の確認に英単語＋Space・大文字小文字・両方に読める語の保留の場面を足し、手順書に text-input-v3（GNOME Text Editor）と IM モジュール（mousepad）の英日の判別の節と記録欄の書式を書き、README を今の状態に直し、秘匿検査に `note_typed_word` の禁止を足す（SC2・SC3・SC4）。
Review depth: full

## Surface contract

### fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ） — T004

Criteria: SC2
Entry: 作者の機（Hyprland）で、sekkai の bound tip の `nix build` の出力を `docs/walkthrough.md` の「導入」の手順で fcitx5 に入れ、`fcitx5 -rd` を端末で起動し、GNOME Text Editor（GTK4）を `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor` で起動する（入っていれば `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor`）。手順書の節「## 英日の判別」の「### text-input-v3（GNOME Text Editor）」を開く
States: empty — preedit が空のときの Space はアプリに渡り、英単語の判別は起きない（E3）。loading — 英単語＋Space の前の日本語は打鍵の直後はひらがなで、判定が戻ると漢字かな交じりに変わる。判定が戻る前に英単語＋Space を打っても、左の読みはひらがなで流れ、打鍵は失われない（N4）。error — GNOME Text Editor が text-input-v3 で繋がらない、または作者の機にないときは、その旨と観察を記録欄に書き、最終レビューで NEEDS-USER として裁定する（黙って省かない）。英単語が英語として流れない、左の保留が決定されない、大文字小文字が打鍵と違うときは、その場面と見えた文字列を記録欄に ng として書く。success — 日本語の途中に英単語＋Space を打つと、その場で左の保留が決定して流れ、続けて英単語が打鍵のとおりの大文字小文字で、後ろに半角の空白を 1 つ付けて本文に入り、英単語の右の preedit には何も残らない（E2・E4・E5）。句点・Enter の直前の英単語は空白なしで英語として流れる。日本語の後の Space は全角の空白のまま（E3）
Walkthrough:
1. 手順書の「### text-input-v3（GNOME Text Editor）」の起動の行で GNOME Text Editor を開き、繋がった方式（text-input-v3）を手順書の書き方（`fcitx5 -rd` のログ）で確かめて記録欄に書く
2. 手順書の文のとおり、日本語を打って保留が残った状態で、ローマ字にならない英単語（手順書の例: `test`）と Space を打つ。Space を押した時点で左の保留がすべて決定して本文に流れ、続けて `test` と半角の空白が本文に入り、preedit が空になることを見る（E2・E4）
3. 大文字を含む英単語（手順書の例: `GitHub`）＋Space を打ち、本文に打鍵のとおりの `GitHub ` が入ることを見る（E5）。大文字で始まる日本語のローマ字（手順書の例: `Kyou`）は、大文字で始まっても日本語として扱われることを見る（N3）
4. 日本語の後で Space を打ち、preedit に全角の空白が入ること（E3）、英単語を打って句点を打つと英単語が空白なしで英語として流れること、英単語を打って Enter を押すと英単語が英語として流れて改行が入ること（E2）を見る
5. 2〜4 の場面ごとの結果（日付・アプリ名と版・繋がった方式・各場面の ok/ng・本文に入った文字列の英字の部分・気づいた点）を手順書の記録欄の書式「### YYYY-MM-DD 英日の判別 <経路> <アプリ名>」で作者が残す。D-Bus の自動確認の合格はこの記録の代わりにならない（N5）

### fcitx5 の sekkai 入力メソッド（X11 アプリ） — T004

Criteria: SC3
Entry: 作者の機の XWayland の上で、mousepad を fcitx5 の IM モジュールの経路で `setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad` で起動する（入っていれば `setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx mousepad`。XIM の経路は範囲外）。手順書の節「## 英日の判別」の「### IM モジュール（mousepad）」を開く
States: empty — preedit が空のときは何も保留されない。loading — 両方に読める語（手順書の例: `made`）は、判定が戻るまではひらがなで、判定が戻ると判定の 1 番目の表記（英字か仮名か）で出る。右の文脈を打っている間、流す条件がそろうまで保留のまま表示が変わってよい（E14）。error — mousepad が IM モジュールで繋がらない、または作者の機にないときは、その旨と観察を記録欄に書き、最終レビューで NEEDS-USER として裁定する。両方に読める語が Space の時点で英語として流れてしまう、または打鍵が消えるときは ng として書く（N4）。success — 両方に読める語＋Space は流れずに保留中の文節（ひらがなと英字のどちらにも確定していない状態）として preedit に残り、右の文脈を打つと、流す条件がそろったときの判定で英語か日本語に決まって流れる。決まった後は書き換わらない（E6・E14）。候補窓（Ctrl+J）で英語の綴りと仮名の候補が並ぶ（E7）
Walkthrough:
1. 手順書の「### IM モジュール（mousepad）」の起動の行で mousepad を開き、IM モジュールで繋がっていることを手順書の書き方で確かめて記録欄に書く
2. 手順書の文のとおり、両方に読める語（`made`・`kite`・`hello` のどれか）＋Space を打ち、Space の時点では本文に何も流れず、その語が preedit に保留中の文節として残ることを見る（E6）
3. 右の文脈に日本語の続き（手順書の例）を打ち、流す条件がそろったところでその語が流れ、流れた表記（英字か仮名か）を記録する。右の文脈に英単語を続ける場面（手順書の例）でも同じに見る。流れた後に本文の表記が書き換わらないことを見る（E14）
4. 両方に読める語が保留中のときに Ctrl+J を押し、候補窓に英語の綴り（打鍵のとおりの大文字小文字）と仮名の候補が並ぶことを見る（E7）
5. 2〜4 の場面ごとの結果（日付・アプリ名と版・繋がった方式・各場面の ok/ng・保留中に見えた表記・流れた表記・気づいた点）を手順書の記録欄の書式「### YYYY-MM-DD 英日の判別 <経路> <アプリ名>」で作者が残す。D-Bus の自動確認の合格はこの記録の代わりにならない（N5）

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T002 | AC1 |
| SC1 | T002 | AC2 |
| SC1 | T002 | AC3 |
| SC1 | T002 | AC4 |
| SC1 | T002 | AC5 |
| SC1 | T002 | AC6 |
| SC1 | T002 | AC7 |
| SC1 | T003 | AC1 |
| SC1 | T003 | AC2 |
| SC1 | T003 | AC3 |
| SC1 | T003 | AC4 |
| SC2 | T004 | AC3 |
| SC2 | T004 | AC4 |
| SC3 | T004 | AC3 |
| SC3 | T004 | AC5 |
| SC4 | T004 | AC6 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E1 | T002 | crates/input/tests/english_classify.rs |
| E2 | T002 | crates/input/tests/english_space.rs |
| E5 | T002 | crates/input/tests/english_space.rs |
| E6 | T003 | crates/input/tests/english_hold.rs |

## Dependency notes

- T001 と T002 は files が重ならず、何も受け渡さない（T002 は `Judge` の新しい口を使わない。Interface contract はどちらも自分の定義だけ）ので、wave 1 の最初の層で並べて走る。T002 は wave 1 の危険の結果に依らない（英語の語＋Space の流しは判定を待たない）。
- T003 → T001: Interface contract「`Judge::judge_spelled`」。T003 の `support::Mock` がこの既定の実装つきのメソッドを上書きし、テストの駆動が `judge_spelled(&ticket.request(), &ticket.spellings)` を呼ぶ。T001 の着地の後でないとコンパイルできない。
- T003 → T002: ファイルの重なり（`crates/input/src/lib.rs`・`crates/input/src/english.rs`・`crates/input/tests/support/mod.rs`）と Interface contract「`sekkai_input::classify`・`english_word`・`WordClass`」。T003 は T002 の Verify も通して着地する（T003 は `crates/rule`・`crates/engine`・`crates/zenz` を変えないので、T002 の Verify の差分のなさの確認は通る）。
- T004 → T003: Interface contract「`JudgeTicket.spellings`」（worker がこの項目を `judge_spelled` に渡す）と前提の効果: T004 の D-Bus の両方に読める語の場面は、T003 の保留と綴りが着地した addon でしか通らない（レビューで見える証拠: T003 の着地の commit が T004 の層の base の祖先にある）。T004 → T001: Interface contract「`Judge::judge_spelled`」（worker が呼ぶ）。T004 は前のタスクと files を共有しないので、前のタスクの Verify は走らない。
- supersedes は置かない。T002 の Enter の英語の流し（E2）は、M001 E8 の既存のテスト `crates/input/tests/pending_romaji.rs` の Enter の期待値（`kak`・`kaky`）を変えるので、そのファイルを T002 の files に入れて T002 が書き直す（前の milestone のタスクの Verify はこの milestone では走らない）。T003 は T002 のテストが固定する行（英語の語＋Space・句点・Enter・大文字小文字・確定ログ・日本語の Space）を変えない。T002 は両方に読める語について「Space で流れない、Space は全角の空白」だけを固定し、表示と決まり方（T003 の行）は固定しない。

## 計画上の解釈とリスク（レビュー向け）

- 判定の英語の候補（INTENT Scope: in「sekkai の状態機械から使うときだけ有効」）は、`Converter::set_english_words(true, …)` ではなく、状態機械が語ごとに綴りを渡す口 `Judge::judge_spelled` にした。理由: (1) converter の英語の処理（`extras.rs` の語の表の索引と `typed`）は読みに英字があるときしか働かず、語の表の索引はローマ字で読み切れる語を除いている（evidence-codebase「Many common English words compose fully as romaji」）ので、`まで` に `made` を出せない。(2) `set_english_words(true, true)` は外来語のカタカナ（テスト）を先に出し、E7 の「打鍵のとおりの大文字小文字の綴り」と合わない。(3) `note_typed_word` は打った語を入力をまたいで覚えるので N2 に当たる。`Judge` の既定の実装は `judge` をそのまま呼ぶので、`Request` の形も、tacitype（固定 rev dfb66bd）が使う `Engine::judge` の振る舞いも変わらない。
- 英語の文節の範囲（E2・Corrections C4「本来は英単語部分は一つの文節として扱いたいよね」）: E2 の区切り（preedit の先頭・直前の Space・句読点・決定済みの区切り）から続く英字の並びのうち、末尾の英単語だけを英語の文節にし、その前のローマ字で読める部分は日本語の文節のまま残す（`kyouhatest` ＋Space は `kyouha` の日本語を決定して流し、続けて `test ` を流す）。切り出しは `english_word`（T002 が定義、`split_words` などを使う）。「語の表の語」の読み: 英字が残らない並びは、並び全体が語の表の語（`classify` が `Both`）のときだけ両方に読める語の文節にし、並びの途中から始まる語の表の語は切り出さない（`dekite` の `kite`、`kokomade` の `made` を英語の候補にしない。日本語の判定を乱さないため）。末尾の英字の残る語を切り出せないときは、英字の残る最初の位置を含む最小の末尾を英語の文節にする（打鍵を失わない）。「決定済みの区切り」は、反映された判定で決定済み（`decided`）の文節の終わり、承認した文節の終わり、流した位置（preedit の先頭）と読んだ。「句読点」は `is_period_like`（`comma` の設定に従う）と「、」「，」と読んだ。
- 分類（E1）の「ローマ字の変換の後に英字が残る」は、その語の打鍵を小文字にしてローマ字で読み、打ちかけのローマ字を `flush_all` と同じに解いた後（末尾の `n` は「ん」）に ASCII の英字が残ることと読んだ（`hon` は「ほん」で日本語、`ky` は英語）。語の表は 4 文字以上なので、(b) は `is_known_word` が真の語（同梱の綴りを含む）だけ。
- 句点・Enter の直前の英単語（E2）は英語として流す。`commit_all`（フォーカス移動・IME のオフ）・`reset`（クリック）・移動キーの全部の流しは E2 に挙がっていないので M001 E8 のまま（残った英字は読みのとおり）にした（INTENT Current state「Must not break」）。打鍵は失われない（N4）。候補表示中の Space は、M006 C4 のとおり選んだ候補を承認して流した後、普段の入力の Space として扱う（E2・E3 が当たる）。編集モードの Space は M006 のまま全角の空白をカーソルの位置に入れ、英語の流しは起こさない。編集を終えた後は分類を当て直す（E8）が、それだけでは流さない。
- 両方に読める語の保留中の表示（E6）は判定の 1 番目の表記にした。ほかの保留中の文節は M006 のままひらがな。(a) の語（英字が残る語）が preedit に残っている間（Space の前、編集モードの後）も綴りを判定に渡すが、表示は M006 のまま（読み）にした。
- 両方に読める語の直後の Space の幅（INTENT E2・Corrections C4「全角で入れ、英語に決まったら半角にする」）: Space の時点では全角の空白を preedit に入れ、判定でその語が英語の綴りに決まって流れるときだけ、その直後の全角の空白を半角の空白（U+0020）にして流す。仮名に決まったときは全角のまま（T002 は全角で入れるところ、T003 が流すときの幅を受け持つ）。
- 実物のモデルの判定は T001 の ignored のテストの `finding:` と D-Bus の確認の `finding:` に出すだけで、合否はモデルに依らない形（綴りが候補に入る、空の綴りで応答が同じ、Space で流れない、決まった後に書き換わらない）にした。モデルがどの場面でも英語を選ばないことは wave 1 の予定の後退（Goal）で、止める条件ではない。
- SC2・SC3 の手で見る確認は作者の機で人が見る項目で、エージェントの Verify では見えない。Verify が確かめるのは、手順書の節・起動の行・記録欄の書式があること、状態機械の単体テスト、私的な fcitx5 の D-Bus の確認まで。最終レビューでは、作者が `docs/walkthrough.md` の記録欄に残した経路ごとの結果を Surface の証拠として求める（ship で作者に依頼する。N5）。起動の行は M006 で作者が走らせた形をそのまま使う（LESSONS 006）。
