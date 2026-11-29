# Intent — sekkai M006 operation-and-display

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ）, fcitx5 の sekkai 入力メソッド（text-input-v1 アプリ）, fcitx5 の sekkai 入力メソッド（IM モジュールのアプリ）, fcitx5 の sekkai 入力メソッド（XIM のアプリ）, fcitx5 の候補窓

## Summary

プログラム sekkai（`.project/CHARTER.md`、`.project/ROADMAP.md` の M006）の 6 番目のマイルストーン。設計メモ「操作体系」の表の全部（普段の入力・候補表示中・編集モード・強制確定の場面）と「表示」の節（決定済みと保留中の区別・候補窓・編集モードのローマ字表示）を sekkai の状態機械に載せ、Wayland・IM モジュール・XIM の各経路で表どおりに動き、表どおりに見えるようにする。あわせて、tacitype の文書の古い記述 5 件（DOCS-AUDIT #25〜#29、ユーザーの裁定 fix-doc）を直す。

設計の出典は設計メモ（`/home/yuta/Documents/tacitype/エンジン主導の暗黙確定型 日本語入力 — 設計メモと検証計画.md`）の「操作体系」「表示」「強制的に決定・切り離す場面」の節。

## Problem

M004・M005 で sekkai は暗黙確定で動き、config.txt で規則を変えられるようになった。しかし操作は文字・Space・Enter・BackSpace の 4 つだけで、候補表示中・編集モードがない（evidence-codebase.md）。Ctrl+J・Ctrl+K はアプリに渡り、矢印・Tab・Home・End・Esc は preedit があるときに黙って捨てられる。候補窓の C++ は残っているが使われていない。preedit は全区間が下線だけで、強調の区間がない。このままでは、誤った変換を直す手段が「戻って打ち直す」しかなく、常用 IME にならない。

## Users

作者本人 1 名（Rust・IME の知識がある技術者）。sekkai を自分の fcitx5（Hyprland の Wayland と XWayland）で日常に使う。

## Success criteria

1. 状態機械の単体テストが、設計メモ「操作体系」の普段の入力中・候補表示中・編集モード中の表と強制確定の場面の表を一行ずつ固定して通る。表の「案」と未決事項の行は、この INTENT のユーザー裁定（Constraints の「キーの裁定」）のとおりに固定する。
2. text-input-v3 のアプリで、手順を書いた確認に沿って、普段の入力・候補表示中・編集モード・強制確定の場面の各キーが表どおりに動き、候補表示中は fcitx5 の候補窓に範囲と候補が出る。
3. text-input-v1 のアプリで、手順を書いた確認に沿って、同じ各キーが表どおりに動き、候補窓に範囲と候補が出る。
4. IM モジュールのアプリで、手順を書いた確認に沿って、決定済み（漢字かな交じり・下線）と保留中（ひらがな・下線）が区別して見え、候補表示中は先頭の文節だけが強調される。
5. XIM のアプリで、手順を書いた確認に沿って、各キーが表どおりに動き、区間ごとの下線と先頭の強調が見え、候補窓が出る。
6. fcitx5 の候補窓に、候補表示中の範囲（`setAuxDown`）と、同じ範囲の別表記と区切りの違う候補が出る。sekkai 独自の候補窓は使われていない（調べる範囲と合格の条件は E13）。
7. どの経路の確認でも、編集モードではカーソルのある文節だけがローマ字で出て、preedit に印の文字も色も入らない（調べる範囲と合格の条件は E14）。保留が句点まで延びる長い文でも preedit が表示される。
8. 移動キー・フォーカス移動・クリックの後、確定ログ（左の文脈）が無効になることを単体テストが固定し、sekkai の秘匿検査が surrounding text の書き換えがないことを示して通る（調べる範囲と合格の条件は E15）。
9. tacitype の文書が DOCS-AUDIT #25〜#29 の推奨どおりに直り、tacitype の check-docs と秘匿検査が通る。#25〜#29 の行には、取り込んだ task の id が入っている。

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | empty | criterion SC1 | preedit が空のとき、Ctrl+J・変換・Ctrl+K・Esc・矢印・Home・End・Tab・BackSpace・Enter はすべてアプリにそのまま渡し、sekkai は何もしない。 |
| E2 | SC1 | boundary | held-out | 候補の巡回は両端で折り返す。最後の候補で Ctrl+J（変換）を押すと最初の候補に、最初の候補で上矢印を押すと最後の候補に戻る。候補が 1 つだけのときは、どちらも変わらない。 |
| E3 | SC1 | boundary | held-out | 左右の伸縮の端。先頭の文節が読み 1 文字のときの左（縮める）と、先頭の文節が preedit の残り全部のときの右（伸ばす）は、何も変えず候補窓もそのまま。伸縮したら、新しい範囲で候補を作り直し、選択は最初の候補に戻す。 |
| E4 | SC1 | idempotency | held-out | Esc はユーザーの裁定「入る前の状態にそのまま戻す」のとおり。候補表示中は Ctrl+J（変換）を押す直前の preedit・区切り・カーソルに、編集モード中は BackSpace で入る直前の状態に戻す。候補表示中から BackSpace で入った編集モードの Esc は、候補表示中（BackSpace の直前に選んでいた候補のまま）に戻す（Corrections C4「候補表示中に戻す」）。普段の入力中で preedit があるときの Esc は、移動キーと同じに扱う（全部流してからアプリに渡す）。 |
| E5 | SC1 | adjacency | criterion SC1 | 編集モードのカーソルの移動（ROADMAP M006 の表のとおり）。文節の端を越えると隣の文節へ移り、抜けた文節を変換し直す。先頭を左に越えたら全部流して左矢印をアプリに渡し、末尾を右に越えたら普段の入力に戻る。 |
| E6 | SC1 | encoding | held-out | 候補表示中の数字キーは、文字として扱う（候補の番号選びには使わない）。候補表示中の文字と Space は、選んでいる候補（先頭の文節）を承認してその場で本文に流し、打った文字（Space は全角の空白）を preedit の末尾に入れる（Corrections C4「その候補まで流す」。Ctrl+K と同じく選んだら流れる）。 |
| E7 | SC1 | ordering | held-out | 選び直しは、ユーザーの裁定「その入力中だけ使う」のとおり。候補表示中に別の候補を選んで承認した文節は、`reselected` の保留理由として今の preedit の中でだけ使う。流した時点で忘れ、ファイルにもログにも残さない。`reselected = false` のときは使わない。 |
| E8 | SC1 | encoding | held-out | 読点の設定は、ユーザーの裁定「comma = attach\|period、既定 attach」のとおり。`comma = period` のとき「、」「，」は句点と同じに、そこまでを強制的に決定して流す。`attach` は M005 の扱い（前の文節に付けて数えない）。値が不正なら既定に戻し、fcitx5 のログに 1 行出す（M005 E6 と同じ）。`punct = count` との組み合わせでは、`comma = period` が優先する。 |
| E9 | SC1 | ordering | criterion SC1 | Ctrl+K は普段の入力中でも、先頭の文節を承認してその場で流す（設計メモ「強制的に決定・切り離す場面」の表）。候補表示中の Ctrl+K と下矢印は、承認して流し、次の文節の候補を出す。 |
| E10 | SC1 | boundary | criterion SC1 | 変換キーは Ctrl+J と同じ役（候補を出す・次の候補・編集を終えて候補を出す）。半角/全角は IME のオン/オフの切り替えのまま、無変換は IME オフのまま（ユーザーの裁定）。候補表示中の上矢印は前の候補（ユーザーの裁定）。変換キーは、作者の機に日本語キーボードがないため、手で見る確認の代わりに単体テスト（`crates/fcitx5/tests/keysym.rs`）と私的な D-Bus の自動確認（keysym 0xFF23）を証拠として認める（Corrections C4「機械の確認で認める」）。 |
| E11 | SC7 | boundary | held-out | preedit の上限 4000 バイト。preedit が上限を超えそうなときは、左の文節から決定して流し、上限の中に収める。打鍵は失わない。保留が句点まで延びる長い文（上限の手前まで）は、そのまま全部表示される。 |
| E12 | SC8 | concurrency | criterion SC8 | 確定ログ（左の文脈）を無効にするのは、移動キー・フォーカス移動・クリック（fcitx5 の reset）・IME のオフ。Enter による改行と句点・Ctrl+K による流しでは無効にしない。 |
| E13 | SC6 | empty | criterion SC6 | 独自の候補窓がないことの調べる範囲は、sekkai の追跡されているファイルのうち `crates/` の下。調べ方は、sekkai の秘匿検査か単体テストに足す検査で、窓を作る API（GTK・Qt・Wayland の surface・xcb の窓の作成）を呼ぶ箇所がないことと、候補が `CommonCandidateList` だけを通ることを確かめる。合格は、その検査が ok で、該当が 0 件のとき。 |
| E14 | SC7 | encoding | criterion SC7 | 印の文字も色もないことの調べる範囲は、状態機械の単体テストと D-Bus の自動確認が通す操作体系の全場面の preedit。調べ方は、preedit の文字列が各区間の表記（決定済み・保留中・編集中のローマ字）をつなげたものと一致し、書式が `Underline` と候補表示中の `HighLight` だけであることを確かめる。合格は、全場面で余分な文字も他の書式もないとき。 |
| E15 | SC8 | empty | criterion SC8 | surrounding text の書き換えがないことの調べる範囲は、sekkai の追跡されているファイルのうち `crates/fcitx5`・`crates/input`・`crates/rule`。調べ方は、sekkai の `scripts/check-privacy.sh` の surrounding text の検査（M004 からある）。合格は、その検査が ok のとき。 |
| E16 | SC2 | empty | criterion SC2 | 手順を書いた確認で使うアプリは、ROADMAP M006 のとおり text-input-v3 は GTK4・Qt 6・Firefox、text-input-v1 は Chromium、ほかに IM モジュールと XIM の経路のアプリ。作者の機にないアプリは、その旨を確認の記録に書き、最終レビューで NEEDS-USER として裁定する（黙って省かない）。 |
| E17 | SC9 | none | dismissed | 文書の記述の置き換えで、データの形を持たない。正しさは check-docs と監査の推奨との突き合わせで見る。 |
| E18 | SC3 | empty | criterion SC3 | text-input-v1 の確認は、SC2 と同じ手順を Chromium（`--enable-wayland-ime --wayland-text-input-version=1` 相当の起動）で行う。アプリが text-input-v1 で繋がっていることを、確認の記録に書く。 |
| E19 | SC4 | encoding | criterion SC4 | IM モジュールの経路では、決定済みと保留中の区別は表記（漢字かな交じりとひらがな）と区間ごとの下線で見る。色では区別しない（N4）。候補表示中の強調は、先頭の文節の区間だけに出る。 |
| E20 | SC5 | boundary | criterion SC5 | XIM の経路は fcitx5 の既定の preedit の方式（over-the-spot。xim.conf の `UseOnTheSpot` の既定はオフ）で確かめる（Corrections C4「over-the-spot を証拠に認める」。当初の「既定は on-the-spot」は誤りだった）。区間の書式が描かれないときは、その旨と観察を確認の記録に書き、最終レビューで NEEDS-USER として裁定する。 |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC8 | surrounding text を読む・書き換える（流し終わった文節を書き換える） | criterion SC8 | 憲章の拒否。E15 の検査で確かめる。 |
| N2 | SC1 | 選び直しや確定の内容をディスクに書く・次の入力に持ち越す（履歴の学習） | criterion SC8 | 憲章の拒否。E7 のとおり今の preedit の中だけで使い、秘匿検査（書き込みの検査）で確かめる。 |
| N3 | SC6 | sekkai 独自の候補窓を作る | criterion SC6 | E13 の検査で確かめる。 |
| N4 | SC7 | preedit に印の文字や色を入れて状態を表す | criterion SC7 | E14 の検査で確かめる。 |
| N5 | SC1 | 状態の切り替え（候補表示中・編集モード・Esc・強制確定）で打鍵や表記を黙って失う | judgment | どの遷移でも、遷移の前の preedit の読みが、遷移の後の preedit か流した文字列のどちらかに残っているかを見る。Esc は E4 の状態に正確に戻るかを見る。 |
| N6 | SC2 | 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換える | judgment | 各経路の SC（SC2〜SC5）の根拠が、その経路のアプリで作者が見た記録を挙げているかを見る。 |
| N7 | SC1 | M004・M005 の動作（暗黙確定、E4〜E8 の扱い、config.txt の再読込、句読点の attach）を壊す | criterion SC1 | 既存の sekkai-input・fcitx5 のテストと D-Bus の自動確認の既存の場面が通り続けることで確かめる。 |
| N8 | SC9 | none | dismissed | 文書の修正で、人に直接影響する価値判断を含まない。 |
| N9 | SC3 | none | dismissed | SC2 と同じ手順を別の経路で行う確認で、N6 が経路ごとの記録を求めている。 |
| N10 | SC4 | 決定済みと保留中を色や印で区別する | criterion SC7 | E14 の検査で確かめる（N4 と同じ）。 |
| N11 | SC5 | none | dismissed | 表示の確認で、人に直接影響する価値判断を含まない。描かれない場合の扱いは E20。 |

## Scope: in

ROADMAP M006 の Scope: in のとおり。加えて次の 2 つ。

- ユーザーの裁定によるキーと設定（Constraints の「キーの裁定」）。読点の設定 `comma = attach|period` を config.txt に足す。
- tacitype の文書の修正 DOCS-AUDIT #25〜#29（ユーザーの裁定 fix-doc、この M006 に入れる）。

## Scope: out (vetoes)

ROADMAP M006 の Scope: out のとおり。主なものは次のとおり。

- 英日の判別と「明らかな英単語＋空白」の強制決定、半角/全角による英日の反転 — M007
- 入力ログ — M008
- カタカナ語・数字・記号・全角半角の扱い、未知語の登録 — ユーザーの裁定「どちらも入れない」（未知語の登録は憲章の拒否「履歴の学習」にも当たる）
- 流れた文節の呼び戻し、流し終わった文節の書き換え（surrounding text の書き換えを含む）、確定キーの追加、従来の確定方式への切り替え、打つ前に区切りや言語を宣言する操作 — 憲章の拒否・設計メモ
- 設定画面 — 憲章の拒否
- tacitype の product code の変更（sekkai の rev の固定し直しを含む）。M006 の sekkai の変更は `crates/input` と `crates/fcitx5` に限り、tacitype が固定する `crates/rule`・`crates/engine`・`crates/zenz` の規則の振る舞いは変えない

## Constraints

- 憲章の制約をすべて引き継ぐ（`.project/CHARTER.md` § Constraints）。主なものは次のとおり。
  - 推論はローカルだけで行う。
  - 入力ログ・辞書・モデル・派生物はコミットしない。
  - Rust と Nix を使う。
  - 速度の目安は所見として扱い、止める条件にしない。
- 決定は program SYNTHESIS（`.project/SYNTHESIS.md`）のとおり。
- キーの裁定（2026-11-29、ユーザーの言葉は Corrections C1〜C2）:
  - 変換キーは Ctrl+J と同じ役。半角/全角は IME のオン/オフの切り替えのまま。無変換は IME オフのまま。
  - 候補表示中の上矢印は前の候補。
  - 普段の入力中の Space は今のまま（全角の空白を preedit に入れる）。
  - Esc は入る前の状態にそのまま戻す（E4）。
  - 選び直しは、その入力中だけ `reselected` に使う（E7）。
  - 読点の設定は `comma = attach|period`、既定 `attach`（E8）。
- 自動の確認は、作者の動いている fcitx5 とデスクトップに触れない（private D-Bus の自動確認だけ）。GUI の経路は作者が手で見る。
- sekkai の秘匿検査と tacitype の秘匿検査の両方を通す。
- 出典番号は `sekkai M006 SCn/En/Nn` と書く。

## Current state (brownfield only)

- **What exists**（evidence-codebase.md、sekkai main 5abb6b6、tacitype b1530a0）:
  - `sekkai_input::Key` は `Char`・`Space`・`Enter`・`Backspace` の 4 つだけ（crates/input/src/lib.rs:72-79）。候補表示中・編集モードの状態はない。Space は全角の空白 U+3000 を読みに入れる。
  - keysym 層は Ctrl・Alt 付きのキーをすべてアプリに渡し（Ctrl+J・Ctrl+K も）、preedit があるときの矢印・Tab・Delete・Home・End・Esc を黙って捨てる（crates/fcitx5/src/keysym.rs:29-49）。この挙動を固定する単体テストがある。
  - 変換（0xff23）は IME オン、無変換（0xff22）は IME オフ、半角/全角は切り替えに割り当てられている。
  - 候補窓の C++（`CommonCandidateList`・`setAuxDown`）は残っているが使われていない。エンジンは区切りの違う候補（`SegmentView.candidates`）と、境界を固定した再変換（`FixedSpan`）を返せるが、`InputMachine` は捨てている。
  - preedit は全区間が下線だけで、カーソルは常に末尾。強調の区間はない。
  - フォーカス移動・reset・IME オフは全部流して左の文脈を消す。クリックや移動キーの扱いは経路ごとに未確認。
  - surrounding text はどこでも使っておらず、秘匿検査が禁じている。
  - D-Bus の自動確認（41 場面すべて ok）は新しいキーを送れるが、候補窓の信号を受け取っていない。手順を書いた確認は GTK4 の text-input-v3 と X11 だけ。
  - `reselected` の保留理由は設定にあるが、何も渡していない。
  - tacitype は sekkai の rev dfb66bd を固定している。M006 の変更は tacitype の固定し直しを要さない。
- **Must not break**: sekkai の M004・M005 の動作（暗黙確定、E4〜E8 の扱い、config.txt の再読込、句読点の attach）と、既存のテストと D-Bus の自動確認の既存の場面、両方のリポジトリの秘匿検査、tacitype の fixture と samples の値。
- **Doc-vs-code rulings**:
  - #25〜#29 は fix-doc、planned: no で、この M006 に入れる（ユーザーの言葉「推奨どおり：5 件とも fix-doc」）。
  - #10 は T006 で直った。#1・#2・#6・#13〜#24 は accept-drift のまま。
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

ROADMAP M006 の Risks のとおり。加えて次の 2 つ。

- keysym 層の既存のテストが「矢印を捨てる」挙動を固定しているので、M006 はそれを意図して書き換える（N7 の例外。表の行が優先する）。
- Ctrl+J・Ctrl+K を IME で受けると、アプリの同じキーの機能が preedit のある間だけ使えなくなる（設計メモの表のとおり。preedit が空なら E1 でアプリに渡る）。

## Open questions

- None

## Corrections

- C1 2026-11-29: "変換=Ctrl+J、半角/全角は切替のまま (recommended)"；"上矢印で前の候補 (recommended)"；"どちらも入れない (recommended)"；"推奨どおり：5 件とも fix-doc (recommended)"
- C2 2026-11-29: "今のまま（全角の空白を preedit に） (recommended)"；"入る前の状態にそのまま戻す (recommended)"；"その入力中だけ使う (recommended)"；"comma = attach|period、既定 attach (recommended)"
- C3 2026-11-29: "承認 / 端と禁止は推奨どおり"
- C4 2026-11-29: （出荷の確認と最終レビューを受けて）候補表示中の Space・文字の承認 — "その候補まで流す"（あわせて "その候補を承認されるを流した場合まる2の不具合は無くなる"）；候補表示中から入った編集モードの Esc — "候補表示中に戻す (recommended)"；変換キー — "機械の確認で認める (recommended)"；Chromium の text-input-v1 の確かめ — "後で確かめて記録する (recommended)"；XIM — "over-the-spot を証拠に認める (recommended)"
- C5 2026-11-29: E7（E6 の訂正の後の reselected）— "承認して build 開始 / reselected は推奨どおり"（E7 はそのまま。候補表示中の承認でその文節はすぐ流れるので、reselected の保留理由は実際には効かなくなることを受け入れる）
