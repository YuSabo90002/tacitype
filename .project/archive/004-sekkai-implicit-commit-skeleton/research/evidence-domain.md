# Evidence — domain

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: domain
Questions assigned: fcitx5 と Wayland の text-input・input-method で、preedit の下線・一区間の強調・候補窓・surrounding text がどこまで使えるか。; 入力ログの形式と、tacitype の入力形式への変換。パスワード欄など、記録してはいけない場面の検出。

調べた版: fcitx5 `71b4a4c`（2026-11-27、GitHub 浅いクローン）と手元のヘッダー 5.1.19、fcitx5-gtk `ecd4193`、fcitx5-qt `bb7dfb0`、Hyprland `e537b2f`（2026-11-26）、wayland-protocols 1.49（Nix ストア）、GTK main の `gtk/gtkimcontextwayland.c`、sweet-ime `aff073b`。作者の環境は Hyprland の Wayland セッション（`XDG_CURRENT_DESKTOP=Hyprland`）。

## Finding: fcitx5 の preedit 書式は文節ごとに下線・強調などを付けられ、sweet-ime はすでに下線＋先頭の強調を使っている

- **Claim**: fcitx5 の `TextFormatFlag` には `Underline`・`HighLight`・`DontCommit`・`Bold`・`Strike`・`Italic` がある。sweet-ime の `updateUI` は区間ごとに `Underline` を付け、`SWEET_SPAN_FOCUSED` の区間にだけ `HighLight` を足す。クライアントが `CapabilityFlag::Preedit` を持てば `setClientPreedit`、持たなければ `setPreedit`（fcitx5 の窓の中に表示）を使う。
- **Source**: /nix/store/001b49s8mk1954ppvjspxdaa8q6db41l-fcitx5-5.1.19/include/Fcitx5/Utils/fcitx-utils/textformatflags.h:20-28; ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/fcitx5/cpp/engine.cpp:239-296
- **Confidence**: high
- **Why it matters here**: 設計メモ「表示」の下線と強調は、エンジンの書式指定としては sweet-ime の仕組みのまま出せる。ただし実際にどう見えるかは、次の所見のとおりフロントエンドで決まる。

## Finding: input-method-v2 の経路では下線の指定は届かず、強調は「連続した一区間で、カーソルがその先頭にあるとき」だけ届く

- **Claim**: fcitx5 の `WaylandIMInputContextV2::updatePreeditDelegate` は、`HighLight` の区間を探して cursor_begin と cursor_end に変換するだけで、`Underline` などほかの書式は送らない。`HighLight` が二つ以上の離れた区間にあるとき、またはカーソルが強調区間の先頭にないときは、強調は捨てられる。`set_preedit_string` が持つのは文字列とカーソルの始点・終点だけで、4000 バイトの上限がある（fcitx5 は `safeStringLimit = 4000`。超えると preedit を送らない）。
- **Source**: https://github.com/fcitx/fcitx5 src/frontend/waylandim/waylandimserverv2.cpp:658-706（`71b4a4c`）、src/frontend/waylandim/waylandimserverbase.h:60; ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/fcitx5/protocols/input-method-unstable-v2.xml:226-256
- **Confidence**: high
- **Why it matters here**: 作者の Hyprland では、決定済みと保留中を下線の違いでは区別できない。設計メモどおり、漢字かひらがなかの違いで区別するしかない。候補表示中に先頭の文節を強調するには、preedit のカーソルをその文節の先頭に置く必要がある。編集モードでカーソルが文節の途中にあるときは、強調は出せない。

## Finding: text-input-v3 の version 2 には preedit_hint があるが、Hyprland も input-method-v2 もそれを使っていない

- **Claim**: wayland-protocols 1.49 の `zwp_text_input_v3` は version 2 で、`preedit_hint` イベント（whole・selection・prediction・prefix・suffix・spelling_error・compose_error）と `preedit_shown` ヒントが加わった。しかし Hyprland は `zwp_text_input_manager_v3` を version 1、`zwp_input_method_manager_v2` を version 1 で公開している。また input-method-v2 には、IME から書式を渡すリクエストがない。
- **Source**: /nix/store/0vxwsb708k2dav91ixdydwwlbmqw3llw-wayland-protocols-1.49/share/wayland-protocols/unstable/text-input/text-input-unstable-v3.xml:50, 364-388, 538-582; https://github.com/hyprwm/Hyprland src/managers/ProtocolManager.cpp:186-194（`e537b2f`）
- **Confidence**: high
- **Why it matters here**: 区間ごとの装飾は、プロトコルの上では将来使えるようになる可能性がある。ただし今の作者の環境では使えないので、計画は「文字列とカーソル範囲だけ」を前提にすべき。

## Finding: GTK4 のネイティブ Wayland 入力は、書式ヒントがないとき preedit 全体に一本の下線を引き、cursor_end を使わない

- **Claim**: GTK main の `gtkimcontextwayland.c` は、compositor から preedit_hint が来ないとき、preedit 全体に `PANGO_UNDERLINE_SINGLE` を一つだけ付ける。カーソル位置には `cursor_begin` だけを使い、`cursor_end` で範囲を強調する処理はない。パスワードと PIN の欄では、`HIDDEN_TEXT | SENSITIVE_DATA` のヒントと、purpose の `PASSWORD` を送る。
- **Source**: https://gitlab.gnome.org/GNOME/gtk/-/raw/main/gtk/gtkimcontextwayland.c（`convert_style_hints_to_pango`、`gtk_im_context_wayland_get_preedit_string`、hint と purpose の変換、取得日 2026-11-28）
- **Confidence**: medium
- **Why it matters here**: Hyprland 上の GTK4 アプリでは、候補表示中の文節の強調も見えない見込みが高い。対象の範囲は候補窓に出すしかない（設計メモの「強調が効くアプリでは」の条件に当たる）。確信度を medium にしたのは、読んだのが main ブランチで、作者が入れている GTK の版とは違うかもしれないため。

## Finding: Hyprland は text-input-v1 のクライアントに、preedit 全体を一つの HIGHLIGHT として渡す

- **Claim**: Hyprland の `CTextInput` は、input-method-v2 の preedit を text-input-v1 のクライアント（`--wayland-text-input-version=1` の Chromium など）へ渡すとき、`preeditCursor(begin)` を送り、`preeditStyling(0, 全長, ZWP_TEXT_INPUT_V1_PREEDIT_STYLE_HIGHLIGHT)` を一つだけ付ける。v3 のクライアントには文字列と begin・end をそのまま渡す。
- **Source**: https://github.com/hyprwm/Hyprland src/managers/input/TextInput.cpp:258-295（`e537b2f`）
- **Confidence**: high
- **Why it matters here**: 同じ Hyprland でも、アプリが使うプロトコルの版によって preedit の見え方が変わる。表示の確認は、v3 のアプリ（GTK・Qt 6.7 以降・Firefox）と、v1 または fcitx の IM モジュールのアプリで、それぞれ行う必要がある。

## Finding: X11 と IM モジュールの経路では、区間ごとの下線と強調が届く

- **Claim**: fcitx5 の XIM フロントエンドは、`Underline` を `XCB_XIM_UNDERLINE` に、`HighLight` を `XCB_XIM_REVERSE` に一文字ずつ対応させる。この能力は on-the-spot（`XCB_IM_PreeditCallbacks`）の場合だけ。fcitx5-gtk（gtk3）は `Underline` を Pango の下線、`HighLight` をテーマの選択色の前景・背景にする。Hyprland の v1 中継のように、全体をまとめて上書きする処理はない。
- **Source**: https://github.com/fcitx/fcitx5 src/frontend/xim/xim.cpp:270-275, 484-500; https://github.com/fcitx/fcitx5-gtk gtk3/fcitximcontext.cpp:645-710（`ecd4193`）
- **Confidence**: high
- **Why it matters here**: 一区間の強調は、X11 アプリと、`GTK_IM_MODULE=fcitx`・`QT_IM_MODULE=fcitx` で fcitx5 に直接つながるアプリなら効く。成功基準 3 の確認手順は、この経路と input-method-v2 の経路を分けて書くとよい。

## Finding: 候補窓は Wayland でも出せるが、位置を決めるのは compositor と text-input のカーソル矩形

- **Claim**: Hyprland は `zwp_input_popup_surface_v2` を実装している（`CInputMethodPopupV2`）。fcitx5 の classicui はこの役割の窓（`ui/classic/waylandinputwindow.cpp`）を使う。sweet-ime の独自 UI（`sweetui`）は wlr-layer-shell と XCB で候補窓を描く。fcitx 公式 wiki によれば、Wayland の普通のクライアントには全体の座標系がないので、IM の窓を置けるのは text-input を使うクライアントだけ。GTK3 と Qt5 の IM モジュールでは、窓を出し直す工夫のため、ちらつくことがある。
- **Source**: https://github.com/hyprwm/Hyprland src/protocols/InputMethodV2.cpp:83-127; https://github.com/fcitx/fcitx5 src/ui/classic/waylandinputwindow.cpp; ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/fcitx5/cpp/ui.cpp:1-55, 802-940; https://fcitx-im.org/wiki/Using_Fcitx_5_on_Wayland
- **Confidence**: high
- **Why it matters here**: 設計メモの「候補窓に範囲と候補を出す」は、Hyprland でも sweet-ime の仕組みで実現できる。強調が届かないアプリでは、範囲を示せるのは候補窓だけになる。

## Finding: surrounding text は読めるが、任意の機能で、preedit を除いた平文で、長さに上限がある

- **Claim**: input-method-v2 の `surrounding_text` は、preedit を除いたカーソル周りの平文と、カーソル・アンカーのバイト位置を、最大 4000 バイトで渡す。最初の `done` より前に届かなければ、IME は「このクライアントは対応していない」とみなしてよい。fcitx5 の v2 フロントエンドは基本の能力に `SurroundingText` を含め、文字位置に直して `ic->surroundingText()` に入れる。XIM のフロントエンドは surrounding text を出さない。fcitx5-qt は、Password か Sensitive の欄では surrounding text を送らない。sweet-ime の `setLeftContext` は、`SurroundingText` があり `isValid()` のときだけ、カーソルより左の文字列をエンジンの左の文脈に渡す。
- **Source**: ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/fcitx5/protocols/input-method-unstable-v2.xml:111-145; https://github.com/fcitx/fcitx5 src/frontend/waylandim/waylandimserverv2.cpp:44-46, 310-335; src/frontend/xim/xim.cpp:270-275; https://github.com/fcitx/fcitx5-qt qt6/platforminputcontext/qfcitxplatforminputcontext.cpp:440-452; ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/fcitx5/cpp/engine.cpp:196-208
- **Confidence**: high
- **Why it matters here**: 流し済みの文字列を左の文脈にするとき、アプリの surrounding text はあてにできない（X11 にはなく、対応しないアプリもある）。自分で流した文字列を覚えておく方が確実。書き換え（`delete_surrounding_text`）は憲章の veto に当たるので、読むだけにする。

## Finding: fcitx5 はパスワード欄・秘匿欄を CapabilityFlag の Password と Sensitive で IME に伝える

- **Claim**: fcitx5 の v2 フロントエンドは、text-input-v3 の `hidden_text` ヒントを `Password` に、`sensitive_data` ヒントを `Sensitive` に、purpose の `password` を `Password` に、`pin` を `Password | Digit` に、`terminal` を `Terminal` に対応させる。v1 のフロントエンドも同じ対応をする。フラグの列挙には `PasswordOrSensitive = Password | Sensitive` がある。フラグが変わると `CapabilityChangedEvent` が出る。
- **Source**: https://github.com/fcitx/fcitx5 src/frontend/waylandim/waylandimserverv2.cpp:341-413, src/frontend/waylandim/waylandimserver.cpp:293-365, src/lib/fcitx/event.h:757-782; /nix/store/001b49s8mk1954ppvjspxdaa8q6db41l-fcitx5-5.1.19/include/Fcitx5/Utils/fcitx-utils/capabilityflags.h:27, 56, 87; /nix/store/0vxwsb708k2dav91ixdydwwlbmqw3llw-wayland-protocols-1.49/share/wayland-protocols/unstable/text-input/text-input-unstable-v3.xml:209-245
- **Confidence**: high
- **Why it matters here**: 記録してはいけない場面を見分ける基本の判定は、`ic->capabilityFlags()` が `PasswordOrSensitive` を含むかどうか。sweet-ime の `allowCloud` がすでに同じ判定をしているので（engine.cpp:179-183）、ログを止める判定にもそのまま使える。

## Finding: fcitx5 は既定で、パスワード欄では入力メソッドを使わずキーボード配列に切り替える

- **Claim**: `Instance::inputMethod()` は、`Disable` があるとき、または `Password` があり全体設定 `AllowInputMethodForPassword` が偽のとき、`keyboard-<既定の配列>` を返す。そのため、その入力コンテキストでは sekkai のエンジンが動かない。`Sensitive` だけの欄は切り替えの対象にならない。`ShowPreeditForPassword` が偽なら、パスワード欄の preedit は「•」に置き換わる。
- **Source**: https://github.com/fcitx/fcitx5 src/lib/fcitx/instance.cpp:130-139, 1800-1816, 2435-2455（`71b4a4c`）
- **Confidence**: high
- **Why it matters here**: 既定の設定なら、パスワード欄の打鍵はそもそも sekkai に届かない。ただし、`Sensitive` だけの欄と、`AllowInputMethodForPassword` を有効にした場合に備えて、エンジン側でもログを止める判定が必要。

## Finding: IM モジュールとツールキットの経路によって、伝わるフラグが違う。XIM では何も伝わらない

- **Claim**: fcitx5-gtk（gtk3・gtk4）は、`GTK_INPUT_PURPOSE_PASSWORD` を `Password` に、`PIN` を `Password|Digit` に対応させる。gtk3 では、`gtk_entry_get_visibility` が偽の `GtkEntry` にも `Password` を付ける。どちらも、GTK のヒントから `Sensitive` を付ける対応は持たない。fcitx5-qt（qt5・qt6）は、`Qt::ImhHiddenText` を `Password` に、`Qt::ImhSensitiveData` を `Sensitive` に対応させる。XIM のフロントエンドが付ける能力は `ReportKeyRepeat`、`Preedit`、`FormattedPreedit` だけで、パスワード欄を見分ける手段がない。
- **Source**: https://github.com/fcitx/fcitx5-gtk gtk3/fcitximcontext.cpp:1145-1165, 1715-1770, gtk4/fcitximcontext.cpp:1092, 1388-1430（`ecd4193`）; https://github.com/fcitx/fcitx5-qt qt6/platforminputcontext/qfcitxplatforminputcontext.cpp:422-428（`bb7dfb0`）; https://github.com/fcitx/fcitx5 src/frontend/xim/xim.cpp:270-275
- **Confidence**: high
- **Why it matters here**: X11 の XIM アプリ（古いアプリ、XWayland 上の一部の Electron など）では、パスワード欄を確実には見分けられない。アプリ名による除外リストや、ログの既定を「止める」にすることを、ログの設計で考える必要がある。

## Finding: Wayland の input-method-v2 だけでは、どのアプリに入力しているかを知れない

- **Claim**: fcitx 公式 wiki は、zwp_input_method の経路では fcitx が使用中のアプリを見分けられず、wlr-foreign-toplevel-management などで補うと書いている。fcitx5 の waylandim モジュールには、Plasma・wlr・COSMIC 向けのアプリ監視（`wlrappmonitor.cpp` など）があり、v2 の入力コンテキストに結び付けている。Hyprland は `ForeignToplevelWlr` を実装している。
- **Source**: https://fcitx-im.org/wiki/Using_Fcitx_5_on_Wayland; https://github.com/fcitx/fcitx5 src/frontend/waylandim/waylandim.cpp:88-110, waylandimserverv2.cpp:270-280; https://github.com/hyprwm/Hyprland src/managers/ProtocolManager.cpp:14-16, 182
- **Confidence**: medium
- **Why it matters here**: パスワード管理ソフトや端末などをアプリ名で除外するなら、Hyprland では wlr のアプリ監視を通して `ic->program()` が取れる見込みがある。確信度を medium にしたのは、Hyprland 上で実際に名前が入ることを確かめていないため。

## Assigned questions — answers

- fcitx5 と Wayland の text-input・input-method で、preedit の下線・一区間の強調・候補窓・surrounding text がどこまで使えるか。 → 作者の Hyprland（input-method-v2 v1、text-input-v3 v1）では、IME から渡せるのは preedit の文字列とカーソルの始点・終点だけ。fcitx5 は下線の指定を捨て、連続した一区間の HighLight を「カーソルがその先頭にあるときだけ」cursor 範囲として送る。GTK4 のネイティブ Wayland は全体に一本の下線を引き、範囲の強調を描かない見込みが高い。Hyprland の text-input-v1 中継は全体を強調する。区間ごとの下線と強調が効くのは、XIM（UNDERLINE・REVERSE）と fcitx の GTK・Qt IM モジュールの経路。text-input-v3 v2 の preedit_hint は Hyprland と input-method-v2 が未対応。候補窓は Hyprland の input popup surface（classicui）か、sweet-ime の layer-shell・XCB の窓で出せる。surrounding text は v2 で preedit を除いた 4000 バイトまでの平文を読めるが、任意の機能で、XIM にはなく、Qt は秘匿欄では送らない。書き換えは veto なので読むだけ（出典: fcitx5 waylandimserverv2.cpp:658-706、xim.cpp:484-500、text-input-unstable-v3.xml、Hyprland TextInput.cpp:258-295、gtkimcontextwayland.c）
- 入力ログの形式と、tacitype の入力形式への変換。パスワード欄など、記録してはいけない場面の検出。 → （ここで扱うのは検出の外部の事実だけ。形式と変換は pitfalls が扱う）IME が確実に使える判定は `ic->capabilityFlags()` の `PasswordOrSensitive`。Wayland の text-input-v3 の hidden_text・sensitive_data・purpose password/pin、GTK の purpose PASSWORD/PIN と非表示の GtkEntry、Qt の ImhHiddenText・ImhSensitiveData から、fcitx5 がこのフラグを付ける。既定の fcitx5 は、Password の欄ではキーボード配列に切り替えるので、エンジンに打鍵が届かない（AllowInputMethodForPassword が偽のとき）。Sensitive だけの欄にはエンジン側の判定が要る。sweet-ime の `allowCloud` が同じ判定の前例。XIM では欄の種類が伝わらないので見分けられない。GTK の IM モジュールは Sensitive を付けない。アプリ名は Wayland では foreign-toplevel の監視でしか取れず、Hyprland で取れるかは未確認（出典: fcitx5 waylandimserverv2.cpp:341-413、instance.cpp:130-139・1800-1816、fcitx5-gtk gtk3/fcitximcontext.cpp:1145-1165・1715-1770、fcitx5-qt qfcitxplatforminputcontext.cpp:422-428、sweet-ime engine.cpp:179-183）

## Dead ends

- Hyprland wiki の環境変数のページ（https://wiki.hypr.land/Configuring/Environment-variables/） — 404 だった。代わりに Hyprland のソース（ProtocolManager.cpp、TextInput.cpp）で、プロトコルの版と中継の処理を確かめた。
- GTK の `GTK_INPUT_HINT_PRIVATE` から fcitx5 の `Sensitive` への対応 — fcitx5-gtk の gtk3 と gtk4 を検索したが、対応は見つからなかった。GTK の IM モジュール経由では、秘匿の印は Password だけになる。
- 作者の手元の GTK4 の版で、cursor_end が強調に使われるか — main ブランチしか読んでいない。実機での確認が必要。
