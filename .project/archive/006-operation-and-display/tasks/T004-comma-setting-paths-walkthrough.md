---
id: T004
title: 読点の設定 comma = attach|period を状態機械と config.txt に通し、D-Bus の確認に編集モード・強制確定・読点・長い文の場面を足し、手順書を 4 つの経路に分けて書き直す
wave: 2
deps: [T002, T003]
supersedes: [T001, T002]
status: done
agent: build_T004
base: 1584597bf1f3186cea0265c0e7adc6d46787d936
member_base: 59307d200bddea03f975d36c4eee851eeee44414
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/comma.rs
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
  - docs/walkthrough.md
  - README.md
---

# T004 — 読点の設定 comma = attach|period を状態機械と config.txt に通し、D-Bus の確認に編集モード・強制確定・読点・長い文の場面を足し、手順書を 4 つの経路に分けて書き直す

## Context

INTENT SC2〜SC5: text-input-v3・text-input-v1・IM モジュール・XIM の各経路のアプリで、手順を書いた確認に沿って各キーが表どおりに動き、表どおりに見える（作者が手で見る。N6）。SC7: どの経路の確認でも、編集モードではカーソルのある文節だけがローマ字で、preedit に印の文字も色もない。保留が句点まで延びる長い文でも preedit が表示される。E8（強制確定の場面「読点は特別扱いせず設定で句点と同じにできる」）: 読点の設定は `comma = attach|period`、既定 `attach`。今の手順書（`docs/walkthrough.md`）は M001 の振る舞いの「## Hyprland（text-input-v3）」（GNOME Text Editor だけ）と「## X11」（xterm の XIM と mousepad の IM モジュール）の節しかなく、Qt 6・Firefox・Chromium（text-input-v1）と、候補表示中・編集モードの手順がない。README の「M001 の時点でまだできないもの」は候補・編集モード・強制確定を sekkai 内の古い番号「M003」で書いている（evidence-codebase）。config.txt の解析は `crates/fcitx5/src/config.rs`（`parse_config`、`Settings`、key の一覧 `KEYS`、効いている値の 1 行 `summary`）、句点の扱いは `crates/input/src/lib.rs` の `period_end`・`is_period`、句読点の付け方は `Punct`。T002 が D-Bus の確認の観測の口と候補窓の場面、T003 が編集モードを入れている。

## Approach

- 読点の設定（E8）: `sekkai_input` に `pub enum Comma { Attach, Period }`（`#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]`、`Default` は `Attach`）と `pub fn parse_comma(s: &str) -> Result<Comma, String>`（`"attach"`・`"period"` だけ。前後の空白は呼び出し側が除く。エラーは日本語の 1 行）を足し、`InputConfig` に `pub comma: Comma` を足す（`Default` は `Attach`）。`Comma::Period` のとき「、」「，」を句点と同じに扱う（そこまでをすべて決定済みにし、次の打鍵で流す。M001 SC6 と同じ）。`Comma::Attach` は M005 の扱いのまま（`Punct::Attach` なら前の文節に付けて数えない）。`punct = count` と組み合わせたときは `comma = period` が優先する。`crates/rule` は変えない（`is_period` は使うだけ）。`InputConfig` を項目をすべて書いて作る箇所（`crates/input/tests/support/mod.rs` の `config`、`crates/fcitx5/src/config.rs` の `Settings::default`）を直す（LESSONS 005）。
- config.txt（`crates/fcitx5/src/config.rs`）: key `comma` を `KEYS` の `punct` の直後に足し、効いている値の 1 行にも `punct = …` の直後に `comma = …` を出す。値が不正なら、その key だけ既定（`attach`）に戻して警告 1 行（M005 E6 と同じ形、行番号と key を含み打った文字を含まない）。既定値の 1 行は `sekkai: config: threshold_nats = 3.0, strong_nats = 1.39, hold = 3, homophones = true, reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1, zenz_model = xsmall` になる。D-Bus の確認の `DEFAULT_LINE` も同じに直す。
- D-Bus の確認（`crates/fcitx5/tests/dbus_harness.py`）: T002 の観測の口（`state["cursor"]`・`"spans"`・`"candidates"`・`"candidate_index"`・`"aux_down"`、`CTRL`、`KEYSYMS`、`format_violations`）を使って場面を足す。合否は実物のモデルに依らない形にし、モデルに依る中身は `finding:` に出す。足す場面: 編集モード（句点で終わる一文の後の BackSpace で食べられ、preedit の末尾の区間だけが ASCII のローマ字になり、カーソルが末尾。左でカーソルが 1 打鍵分前に動く。Enter で食べられ何も確定しない。Esc で BackSpace の前の preedit に戻る。Ctrl+J で候補が出る。先頭を左に越えると全部確定して食べられない）。強制確定（普段の入力中の Ctrl+K で確定文字列が届き preedit が残る、Home・End・Tab・Esc で全部確定して食べられない）。読点（`comma = period` を書いて、読点の後の次の打鍵で読点までが確定する。`comma = attach` では読点の後の打鍵で読点だけでは確定しない。不正な値でログに 1 行）。長い文（`stable_k = 50` を書いて自動の流れを止め、句点まで延びる長い文の preedit が全部出たまま更新される）。T002 の書式の検査がこれらの場面にも働き、最後に空であること（E14 の D-Bus の側）。既存の場面と T002 の場面はそのまま通す。
- 手順書（`docs/walkthrough.md`）: 経路ごとの節「## text-input-v3（GTK4・Qt 6・Firefox）」「## text-input-v1（Chromium）」「## IM モジュール」「## XIM」を置き、今の「## Hyprland（text-input-v3）」「## X11」の節の中身（起動の行、前提、M001 の手順）をこの 4 節に移す（古い 2 つの見出しは残さない）。各節に、起動の行（text-input-v3 は GNOME Text Editor・Qt 6 のアプリ・Firefox を `GTK_IM_MODULE`・`QT_IM_MODULE` を外して起動、text-input-v1 は Chromium を `--enable-wayland-ime --wayland-text-input-version=1` 相当で起動し text-input-v1 で繋がったことの確かめ方（E18）、IM モジュールは `GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx`、XIM は xterm を `XMODIFIERS=@im=fcitx` で起動し preedit の方式 on-the-spot の確かめ方（E20））と、PLAN Surface contract の各経路の Walkthrough の手順と見えるはずのもの（普段の入力・候補表示中・編集モード・強制確定の場面の各キー、候補窓の範囲と候補、編集モードのローマ字、句点まで延びる長い文、クリックとフォーカス移動、IM モジュールの決定済みと保留中の見分け方（E19）、XIM の区間の下線と先頭の強調）を書く。作者の機にないアプリ・繋がらない経路・描かれない書式は、その旨を記録欄に書き最終レビューで NEEDS-USER として裁定する、と書く（E16、E20。黙って省かない）。記録欄に経路ごとの書式（日付・アプリ名と版・繋がった方式・各行の ok/ng・強調が描かれたか・気づいた点）を足す。config.txt の節に `comma` の行（値・既定・`punct` との組み合わせ）を足す。「機械で確かめる部分」に足した D-Bus の場面を書き、機械の確認は手で見る確認の代わりにならないと書く（N6）。T002 の節「## 候補窓」は残す。
- N6（judgment）: 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換えない（Must not: 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換える）。各経路の SC（SC2〜SC5）の根拠が、その経路のアプリで作者が見た記録を挙げられるように、手順書の各節に記録欄の行を置く。
- README（sekkai の `README.md`）: 「現在の状態」を今の操作（Ctrl+J・変換・Ctrl+K・矢印・Esc・BackSpace の編集モード、候補窓、強制確定、`comma` の設定）に合わせて書き直し、まだできないもの（英日の判別、入力ログなど）は sekkai 内の番号でなく「後のマイルストーン」と書く。設定の節に `comma` を足す。
- `crates/rule`・`crates/engine`・`crates/zenz` は変えない。

## Interface contract

- 【D-Bus の確認の観測の口（T002 が定義し、T004 が使う）】
- `crates/fcitx5/tests/dbus_harness.py` の名前: `CTRL = 1 << 2`。`KEYSYMS` に `"Escape": 0xFF1B`・`"Left": 0xFF51`・`"Up": 0xFF52`・`"Right": 0xFF53`・`"Down": 0xFF54`・`"Home": 0xFF50`・`"End": 0xFF57`・`"Tab": 0xFF09`・`"Henkan": 0xFF23` を足す（1 文字の名前は今までどおり `ord`）。`key(name, mods=0, wait=True) -> bool`（食べられたか）・`check(name, got, want)`・`clear()`・`settle()`・`fresh_focus()`・`write_config(text)`・`log_lines()` は今のシグネチャのまま
- `state` に足す項目: `"cursor"`（最後の `UpdateFormattedPreedit` のカーソル、バイト位置の int）、`"spans"`（最後の preedit の `(文字列, 書式の int)` の list）、`"candidates"`（最後の `UpdateClientSideUI` の候補の文字列の list）、`"candidate_index"`（その選んでいる位置の int、候補がなければ -1）、`"aux_down"`（その auxDown をつないだ文字列）。`clear()` はこれらも空に戻す
- 書式の検査: preedit の更新のたびに、見える書式（`DontCommit` = `1 << 5` を除いたビット）が `UNDERLINE` か `UNDERLINE | HIGHLIGHT` でない区間、HIGHLIGHT が 2 区間以上、候補がないときの HIGHLIGHT、印の文字（`MARKS`）を `format_violations`（list）に足す。最後に `check("every preedit update: only underline and the leading highlight, no marks", format_violations, [])` を 1 回だけ行う。T004 が足す場面もこの検査の対象になる

- 【keysym の対応（T002 が定義する。T004 の D-Bus の場面と手順書はこのキーを送る）】
- `translate(sym, unicode, mods, active) -> Input` は、`mods` が Ctrl だけ（Shift・Alt なし）で `sym` が `j`（0x6a）か `J`（0x4a）なら `Input::Key(Key::Convert)`、`k`（0x6b）か `K`（0x4b）なら `Input::Key(Key::Approve)`。ほかの Ctrl・Alt 付きのキーは今までどおり `Input::Pass`
- 修飾なし（Shift は無視）: 0xff23 Henkan_Mode → `Key::Convert`、0xff1b Escape → `Key::Escape`、0xff51・0xff96 → `Key::Left`、0xff53・0xff98 → `Key::Right`、0xff52・0xff97 → `Key::Up`、0xff54・0xff99 → `Key::Down`、0xff50 Home・0xff57 End・0xff09 Tab・0xfe20 ISO_Left_Tab・0xffff Delete・0xff55 Prior・0xff56 Next とテンキーの Home・End・Prior・Next・Delete（0xff95・0xff9c・0xff9a・0xff9b・0xff9f） → `Key::Move`。これらは `active` に関わらず `Input::Key` を返す（preedit が空なら状態機械が false を返し、アプリがキーを受け取る、E1）
- 変わらないもの: 0xff22 Muhenkan → `Toggle(Some(false))`、0xff21・0xff28・0xff29・0xff2a → `Toggle(None)`、Space・Return・BackSpace・印字できる ASCII → 今までどおり。表にない非印字のキー（修飾キーだけの押下を含む）は `active` なら `Input::Swallow`、そうでなければ `Input::Pass`

## Intent coverage

- SC1
- SC2
- SC3
- SC4
- SC5
- SC7

## Acceptance criteria

1. SC1・E8（held-out）: `crates/input/tests/comma.rs` が、裁定（INTENT E8）「読点の設定は comma = attach|period、既定 attach。`comma = period` のとき「、」「，」は句点と同じに、そこまでを強制的に決定して流す。`attach` は M005 の扱い（前の文節に付けて数えない）。値が不正なら既定に戻し、fcitx5 のログに 1 行出す。`punct = count` との組み合わせでは、`comma = period` が優先する」の状態機械の側を固定し（`comma = period` で読点までが決定済みになり次の打鍵で流れる、`attach` は M005 のまま、`punct = count` と `comma = period` で period が勝つ）、`crates/fcitx5/tests/config_txt.rs` が config.txt の側（`comma = period`・`comma = attach` を読む、`comma = both` などの不正な値はその key だけ `attach` で警告がちょうど 1 件・ほかの key は書いた値のまま、効いている値の 1 行に `comma = …` が `punct = …` の直後に出る）を固定する。
2. 既定値の 1 行が Approach の文字列になり、`sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` の (1b) がその 1 行で ok になる。M005 の config.txt の場面は通り続ける。
3. SC7（E14 の D-Bus の側）: D-Bus の確認が Approach の編集モード・強制確定・読点・長い文の場面を、T002 と既存の場面とあわせてすべて ok で通し、全場面の preedit の更新で `format_violations` が空、長い文の場面で句点まで延びた preedit が全部出たまま更新される。
4. SC2: `docs/walkthrough.md` の節「## text-input-v3（GTK4・Qt 6・Firefox）」に、3 つのアプリの起動の行と、PLAN Surface contract「fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ）」の Walkthrough の手順（E1、候補表示中の E2・E3・E4・E6・E9、編集モード、移動キー・クリック・フォーカス移動と左の文脈 E12、句点まで延びる長い文）と見えるはずのもの、作者の機にないアプリ・描かれない強調の扱い（E16）と記録欄の書式がある。
5. SC3: 同じく節「## text-input-v1（Chromium）」に、Chromium の起動の行と text-input-v1 で繋がったことの確かめ方（E18）、text-input-v3 と同じ手順、記録欄の書式がある。
6. SC4: 同じく節「## IM モジュール」に、起動の行、決定済み（漢字かな交じり・下線）と保留中（ひらがな・下線）を表記と区間ごとの下線で見分ける手順（色で区別しない、E19）、候補表示中は先頭の文節の区間だけが強調されることを見る手順、記録欄の書式がある。
7. SC5: 同じく節「## XIM」に、xterm の起動の行と preedit の方式（on-the-spot）の確かめ方、各キーの手順、区間ごとの下線と先頭の強調と候補窓を見る手順、別の方式で書式が描かれないときの扱い（E20）、記録欄の書式がある。古い見出し「## Hyprland（text-input-v3）」と「## X11」は残っていない。節「## 候補窓」は残っている。
8. README の「現在の状態」が M006 の操作と候補窓・`comma` の設定を書き、候補・編集モード・強制確定を「まだできない」と書いていない。差分に sekkai の `crates/rule`・`crates/engine`・`crates/zenz` が含まれない。ワークスペース全体のテストが通り、`nix build` の出力が `scripts/check-nix-output.sh` を通り、秘匿検査が ok で終わる。

## Verify

```bash
git add -A && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && test -s crates/input/tests/comma.rs && test -s crates/fcitx5/tests/config_txt.rs && ( for h in '## text-input-v3（GTK4・Qt 6・Firefox）' '## text-input-v1（Chromium）' '## IM モジュール' '## XIM' '## 候補窓'; do grep -qxF "$h" docs/walkthrough.md || exit 1; done ) && ! grep -qE '^## (Hyprland（text-input-v3）|X11)$' docs/walkthrough.md && grep -q 'comma' README.md && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && cargo test --locked --release -p sekkai-input --test comma && cargo test --locked --release -p sweet-fcitx5 --test config_txt && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh"; s=$?; git reset -q; test "$s" -eq 0
```

Heavy: yes

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T004: implemented. sekkai_input: `Comma {Attach (default), Period}`, `parse_comma`, `InputConfig.comma`; `period_end` treats 「、」「，」 as period-class when `Comma::Period` (wins over `punct = count`; crates/rule untouched). config.rs: key `comma` after `punct` in KEYS/summary/set/reset, `Settings::default` and tests/support `config` write `comma: Comma::Attach`. Tests: crates/input/tests/comma.rs (6), config_txt.rs (+3 comma tests, ALL_SET gains `comma = period`, line refs 11→12). dbus_harness.py: DEFAULT_LINE with `comma = attach`; scenes (19)–(24) edit mode / forced commit, (25) comma period/attach/invalid, (26) long sentence with `stable_k = 50`; format check covers them. Note: fcitx5's D-Bus frontend merges adjacent same-format spans, so the edit-mode romaji is checked as the ASCII run at the end of the preedit text, not as its own span. docs/walkthrough.md: old 「## Hyprland（text-input-v3）」「## X11」 replaced by 「経路ごとの確認の決まり」 + common steps 1–8 and four path sections (launch lines, tiproto WAYLAND_DEBUG protocol-name check, chrome://version, xim.conf/UseOnTheSpot, E16/E20 NEEDS-USER handling), per-path record format, comma in config.txt section, new D-Bus scenes and N6 statement in 「機械で確かめる部分」; 「## 候補窓」 kept. README 「現在の状態」 rewritten (M006 operations, candidate window, comma; unfinished items as 「後のマイルストーン」), comma in settings. Left context (E12) is not observable by hand (not shown on screen or in logs); the walkthrough says so and points to the unit tests — reviewer may want to judge this.
- 2026-11-29 — build_T004: Verify (task command, offline) exit 0: workspace tests ok (44 result lines ok), comma ok, config_txt ok, D-Bus harness ALL PASSED, check-privacy すべて ok; `git reset -q` run.
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T004): pass, exit 0; output tail:
  ```
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/config_txt.rs (target/release/deps/config_txt-9c5acc0a7cf1a09e)
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-11-29 — orchestrator regression Verify of T001 (isolate gsd-path-task/tacitype-T004): fail, exit 1
- 2026-11-29 — orchestrator regression Verify of T002 (isolate gsd-path-task/tacitype-T004): fail, exit 1
- 2026-11-29 — orchestrator repair (user ruling "T004 が T001・T002 を引き継ぐ (recommended)"): attempt 1 own Verify passed but the regression Verifies of T001 (pins crates/fcitx5 unchanged) and T002 (pins crates/input unchanged) cannot pass by design; added `supersedes: [T001, T002]` and appended `bash scripts/tests/check-privacy-test.sh` (the only check T002 ran that T004 did not) to Verify. The attempt-1 patch is reapplied unchanged.
- 2026-11-29 — orchestrator: attempt-1 patch reapplied unchanged after the supersedes repair (sha256 a387663458449d15).
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T004): pass, exit 0; output tail:
  ```
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/config_txt.rs (target/release/deps/config_txt-9c5acc0a7cf1a09e)
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-11-29 — orchestrator regression Verify of T001 retired: superseded by T004
- 2026-11-29 — orchestrator regression Verify of T002 retired: superseded by T004
