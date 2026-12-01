# Synthesis

<!-- Written by the plan phase in milestone mode. The planner treats Settled as settled. -->
<!-- Scope: milestone M008 input-log-privacy（program sekkai。coordinator tacitype、member sekkai）。program の決定は `.project/SYNTHESIS.md` にあり、ここでは引用だけする。ROADMAP M008 の Open questions は None なので research と decide は走らせていない。 -->

## Settled

- 入力ログの設計 — 置き場 `$XDG_STATE_HOME/sekkai/log/`（ディレクトリ 0700・ファイル 0600）、1 行 1 事象の JSON Lines を日ごとのファイルに書く。既定は記録し、`log = off` で止め、既存のログには触らない。自動削除はせず消し方を README に書く。記録しない場面（`Password`/`Sensitive`・`Terminal`・`Disable` のフラグ、XIM、除外リスト、アプリ名が分からない場面）と記録する事象は program SYNTHESIS「入力ログの設計」のとおり（INTENT SC1〜SC3、E1〜E12、E19）
- 書く場所と型 — 新しいログのクレート（仮名 `sekkai-log`）にログを書くコードと記録の型（serde）を置き、書き込みを許すのはこのクレートだけ。fcitx5・input・rule のクレートの書き込みの禁止（sekkai check-privacy 検査 3）はそのまま（INTENT Scope: in、Corrections C1「新しいクレート」）
- tacitype の依存 — 記録の型をログのクレートから読み、sekkai の固定する rev を M008 の sekkai まで上げる。tacitype の fixture と samples の値が変わらないことを確かめる（INTENT Scope: in、Risks、C1「ログのクレートに置き版を上げる」）
- 設定 — config.txt に `log`・`log_xim`・`log_unknown_apps`・`log_english`・`log_exclude` を足し、真偽は `on`/`off` と `true`/`false` の両方を受け付ける。再読込は更新時刻が変わった後の最初のキー（INTENT E7、E10〜E12、C1「両方を受け付ける」）
- アプリ名 — 作者の機（Hyprland、fcitx5 の input-method-v2 フロントエンド `wayland_v2`）で `program()` にアプリ名が入ることを確かめた（2026-11-30、作者が DebugInfo を手で取得）。値は Wayland の app_id（`firefox`・`org.gnome.TextEditor`・`Alacritty`）で、IM モジュールの経路（フロントエンド `dbus`）では `org.xfce.mousepad`、同じ XWayland のアプリに `wayland_v2` 側でも `Org.xfce.mousepad` のコンテキストができる。アプリ名が空のコンテキストも 1 つあった。よって `log_unknown_apps` の既定は無効のまま（ROADMAP Risks の NEEDS-USER は起きない）。除外リストの既定は app_id の形（例 `org.keepassxc.KeePassXC`・`com.mitchellh.ghostty`・`org.gnome.Console`）と実行ファイル名の形の両方を含め、大文字小文字を区別せずに比べる（INTENT E10、E11）
- 欄の種類 — capability flags の `Password`・`Sensitive` はどちらか 1 つで止める（`testAny`）。`CapabilityChangedEvent` で引き直し、止める側に変わったらまだ書いていない分を捨てる（INTENT E8、E9、N3）
- 区切り — preedit が空のときのフォーカスの移動も区切りとして記録する。流す動きと左の文脈の扱いは変えない（INTENT E5、C1「区切りを記録する」）
- 英語の語 — 既定で文字数だけを残し、表記も打鍵も残さない。打鍵は流すまで手元に貯める（INTENT E12）
- import-log — tacitype の新しいサブコマンド。区切りごとに 1 行のテキストを書き、既存の `prep`・`eval` にそのまま渡す。既定の書き出し先は `~/.cache/tacitype/log/` の下で、git のリポジトリの中を指す `--out` は拒む。代理指標（消された・一部消された）と、E5 で落ちた文の件数を理由ごとに出し、最終文字列を正解にする偏りを書く（INTENT SC4、E13〜E17、C1「既定を外にし、中は拒む」「理由ごとに全部出す」）
- ログ置き場の場所 — `$XDG_STATE_HOME` が絶対パスならその下、そうでなければ `$HOME/.local/state`。祖先に `.git` があれば書かない（INTENT E18、SC5）
- 秘匿検査 — sekkai と tacitype の両方の `scripts/check-privacy.sh` を通す。sekkai ではログのクレートの読む口を fcitx5・input・rule が使わないこと、書き先が `$XDG_STATE_HOME` の下に限られることを確かめる（INTENT SC5、N1、N2、program SYNTHESIS「秘匿検査」）
- 文書の点検の裁定 — tacitype DOCS-AUDIT #1 fix-doc（README の秘匿検査 `index` の説明に `*.log` と許可リスト外の `*.tsv` を書き足す）、#2 fix-code（`scripts/sample-run.sh` に `out/eval/run.json` を足す）、#3〜#7 accept-drift（INTENT Current state、C1）
- 確認 — 単体テストと private D-Bus の自動確認（一時の `XDG_STATE_HOME`・`XDG_CONFIG_HOME`）、作者が手で見る確認（GNOME Text Editor、Firefox のパスワード欄、除外リストの端末、xterm の XIM。起動の行は `setsid -f … nix shell …`）。作者の動いている fcitx5 と本物のログ置き場には自動の確認で触れない（INTENT E20、N8、LESSONS 006）
- 範囲外 — 送信、コミット、ログを読み戻す学習、`sim` への打鍵の再生、規則の既定値の変更、自動削除、流す動きの変更（INTENT Scope: out）
- 速度の目安 — 所見として扱い、止める条件にしない（CHARTER Constraints）
- 成功基準 — ROADMAP M008 の Success criteria 1〜5（INTENT Success criteria）
- 出典番号 — `sekkai M008 SCn/En/Nn`（INTENT Constraints）

## For the planner

- **Walking skeleton**: ログのクレートが一時の `XDG_STATE_HOME` の下に 0700 のディレクトリと 0600 の日ごとの JSON Lines を作り、状態機械の 1 つの流した文節を 1 行書く。tacitype がその行を同じ型で読み戻して 1 行のテキストにする。これを単体テストで確かめる。
- **Wave-1 blockers**: fcitx5 のアドオンから Rust へアプリ名・フロントエンド・欄の種類・フォーカスの切れ目を渡す口（C の口の追加）と、流した文節ごとの打鍵の写し方（打鍵を文節ごとに持っていない、evidence-codebase.md）。
