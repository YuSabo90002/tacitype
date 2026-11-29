---
id: T010
title: 手順書に Chromium の text-input-v1 の繋がりの記録欄を足し、XIM の節を fcitx5 の既定 over-the-spot に直し、起動の行と候補窓・変換キー・C4 の記述を直す
wave: 4
deps: []
status: done
agent: build_T010
base: 5ab8c312b74edf7c6b403db8fa2d12b441797e94
member_base: 04861e079a839bae2c81d399df0767644b497a3f
worktree: null
task_branch: null
repo: sekkai
files:
  - docs/walkthrough.md
  - README.md
---

# T010 — 手順書に Chromium の text-input-v1 の繋がりの記録欄を足し、XIM の節を fcitx5 の既定 over-the-spot に直し、起動の行と候補窓・変換キー・C4 の記述を直す

## Context

最終レビューの指摘 P003 と P004（`.project/review/PATCH-FINDINGS.md`、Source `.project/review/FINAL.md`）をそのまま写す。2 つとも直す先が同じ 1 つのファイル（sekkai の `docs/walkthrough.md`）だけなので、1 つのタスクにまとめた（PLAN「Wave 4」の Goal）。

P003（Locator SC3）:
- **Evidence**: NEEDS-USER: E18 — the record does not confirm that Chromium connected over text-input-v1 (the chrome://version or `tiproto` result was not reported). Only the launch flags are recorded, so 「Chromium ok」 cannot be attributed to the v1 path. E10 Henkan was not observed by hand.
- **Fix direction**: In the re-check after the patch, have the author record the chrome://version command line or the `tiproto` / `fcitx5 -rd` evidence of `zwp_text_input_manager_v1` in the walkthrough record, and re-run the shared steps there. Get a user ruling on E10 (Henkan by hand or machine evidence accepted).

P004（Locator SC5）:
- **Evidence**: NEEDS-USER: E20 — the XIM path was observed only in over-the-spot, which is the actual fcitx5 default. The on-the-spot style that E20 names was not exercised, and E20's premise that on-the-spot is fcitx5's default appears to be wrong. Per E20 and the Surface contract error state, this needs a user ruling, which no one has given yet. E10 Henkan was not observed by hand. Walkthrough doc defect: the OnTheSpot launch line yields no IM under the fcitx5 defaults.
- **Fix direction**: Ask the user to rule on one of two options. Either accept over-the-spot (fcitx5 default) as SC5's evidence and correct E20 through `$gsd-path-define` Corrections, or exercise on-the-spot with `UseOnTheSpot=True` in xim.conf and record it. Fix docs/walkthrough.md's XIM section to match: launch line, default-style statement and how to enable on-the-spot. Rule on E10.

裁定は INTENT Corrections C4 に入った: Chromium の text-input-v1 の確かめ —「後で確かめて記録する (recommended)」（再確認で作者が記録する。このタスクは記録の形と手順を直す）。XIM —「over-the-spot を証拠に認める (recommended)」（今の INTENT E20: 「XIM の経路は fcitx5 の既定の preedit の方式（over-the-spot。xim.conf の `UseOnTheSpot` の既定はオフ）で確かめる」）。変換キー —「機械の確認で認める (recommended)」（今の INTENT E10: 「変換キーは、作者の機に日本語キーボードがないため、手で見る確認の代わりに単体テスト（`crates/fcitx5/tests/keysym.rs`）と私的な D-Bus の自動確認（keysym 0xFF23）を証拠として認める」）。E6 —「その候補まで流す」（候補表示中の文字と Space は選んでいる候補を本文に流し、打った文字を preedit の末尾に入れる。コードは T008）。E4 — 候補表示中から入った編集モードの Esc は「候補表示中に戻す」（コードは T007）。

作者の walkthrough record の手順書の不具合（同じファイル）: KWrite の行 `nix run nixpkgs#kdePackages.kwrite` は `flake 'flake:nixpkgs' does not provide attribute … kdePackages.kwrite` で失敗し、`setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE QT_QPA_PLATFORM=wayland nix shell nixpkgs#kdePackages.kate -c kwrite` で動いた。Firefox は作者の機になく、`setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 nix shell nixpkgs#firefox -c firefox --new-instance --profile "$(mktemp -d)" "data:text/html,<textarea …>"` で起動した。端末から `&` で後ろに回した起動は殺されるので、Chromium・mousepad・xterm も `setsid -f … nix shell …` で起動した。XIM は `-xrm 'XTerm*preeditType: OnTheSpot'` の起動で「fcitxが何も聞いてないわ」（IM がまったく効かない）、preeditType なしの `setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12` で動いた（作者の fcitx5 の XIM の設定ファイル（ホームの .config の下の fcitx5/conf/xim.conf）はない）。候補窓の節の「印」がどこか分からなかった（fcitx5 の classicui が選んでいる候補の行につける強調。sekkai は `setGlobalCursorIndex` を渡す、`crates/fcitx5/cpp/engine.cpp`）。README の候補表示中の行は「文字・数字・Space で承認して打ち続ける」と書いている。

## Approach

- 直すのは sekkai の `docs/walkthrough.md` と `README.md` だけ。節の見出し（「## text-input-v3（GTK4・Qt 6・Firefox）」「## text-input-v1（Chromium）」「## IM モジュール」「## XIM」「## 候補窓」）はそのまま残す（T004 の Verify が見る）。古い見出し「## Hyprland（text-input-v3）」「## X11」は戻さない。
- 起動の行: アプリが入っていないときの起動の行は、どれも `setsid -f env … nix shell nixpkgs#<パッケージ> -c <コマンド> …` の形にし、`nix run nixpkgs#…` と末尾の `&` で後ろに回す形をやめる（端末を閉じたり、エージェントの `!` で後ろに回すと殺されるため、と一言書く）。KWrite は `nix shell nixpkgs#kdePackages.kate -c kwrite`（`kdePackages.kwrite` という属性はない）。Firefox の行 `nix shell nixpkgs#firefox -c firefox --new-instance --profile "$(mktemp -d)" …` を足す。Chromium・mousepad・xterm も同じ形にする。
- text-input-v1（P003、E18）: 記録欄に `text-input-v1 の繋がりの証拠` の行を必須として置き、`chrome://version` の「コマンドライン」の行をそのまま貼る欄と、プロトコルの名前の出力（`zwp_text_input_manager_v1` が出たか）をそのまま貼る欄を持たせる。この行が埋まっていない「Chromium ok」は text-input-v1 の経路の証拠にならない、と書く。`tiproto` はシェルの関数なので、`nix shell` の中から Chromium を起動するときにも使える、そのまま写せる起動の形（例: `nix shell nixpkgs#chromium -c sh -c '…'` でプロトコルの名前だけをファイルに書き出す）を書く。打った文字はログにも出力にも出さない（秘匿の約束）。
- XIM（P004、E20、C4）: fcitx5 の XIM の既定の preedit の方式は over-the-spot（xim.conf の `UseOnTheSpot` の既定はオフ）だと書き、確認はその既定で行う（over-the-spot を SC5 の証拠に認める、C4）。主の起動の行から `preeditType`・`OnTheSpot` を外す。on-the-spot を試したいときの手順（作者の fcitx5 の XIM の設定ファイル（ホームの .config の下の fcitx5/conf/xim.conf）に `UseOnTheSpot=True` を書き、fcitx5 を再起動し、xterm を `-xrm 'XTerm*preeditType: OnTheSpot'` で起動する）を任意の手順として書き、既定のまま OnTheSpot だけを求める xterm では IM がまったく効かないことを書く。「既定の on-the-spot」と書いた記述は残さない。区間の書式が描かれないときの扱い（記録欄に書き最終レビューで NEEDS-USER、E20）は残す。記録欄の XIM の「繋がった方式」は over-the-spot を既定として書く。
- 候補窓の節: 「印」は、fcitx5 の classicui が選んでいる候補の行につける強調（反転など。sekkai は選んでいる位置を渡すだけ）だと書く（語句「選んでいる候補の行」を使う）。
- 変換キー（E10、C4）: 「共通の手順」の「変換キーでも同じに動くことを少なくとも 1 回は見ます」と記録欄の変換キーの行を、日本語キーボードがあれば手で見る、なければ機械の確認（`crates/fcitx5/tests/keysym.rs` と D-Bus の確認の Henkan 0xFF23）で認める、という形に直す（語句「機械の確認で認める」を使う）。
- C4 の E6・E4 と P002: 「共通の手順」の候補表示中の数字・Space の行を「選んでいる候補が本文に流れ、数字（Space は全角の空白）が preedit の末尾に入り、候補窓が消える」に直す（「承認されて preedit に残り」は残さない）。編集モードの Esc の行に「候補表示中から BackSpace で入った編集モードの Esc は、BackSpace の直前の候補表示中（選んでいた候補のまま）に戻る」を足す。text-input-v3 の候補表示中の手順に「最初の Ctrl+J で、候補窓が先頭の文節（強調の区間）の下に出る」を見えるはずのものとして書く（T009 の直しを作者が再確認する手順）。README の候補表示中の行を同じ E6・E4 の形に直す。
- N6（judgment）: 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換えない（Must not: 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換える）。変換キーだけは C4 の裁定で機械の確認を認めるので、そう書くのはその行だけにする。
- 秘匿: コーパス・samples の本文を引用しない。打った文字をログに出す手順を書かない。

## Interface contract

- None

## Intent coverage

- SC2
- SC3
- SC5

## Acceptance criteria

1. SC2: `docs/walkthrough.md` の、アプリが入っていないときの起動の行がどれも `setsid -f … nix shell nixpkgs#… -c …` の形で、`nix run nixpkgs#` の行が残っていない。KWrite は `nix shell nixpkgs#kdePackages.kate -c kwrite` で、`kdePackages.kwrite` の語がない。Firefox の行 `nix shell nixpkgs#firefox -c firefox` がある。text-input-v3 の候補表示中の手順に、最初の Ctrl+J で候補窓が先頭の文節の下に出ることが見えるはずのものとして書かれている。「共通の手順」と README の候補表示中の行が、文字・数字・Space で選んでいる候補が本文に流れて打った文字が preedit の末尾に入る（C4 の E6）、候補表示中から入った編集モードの Esc は候補表示中に戻る（C4 の E4）と書き、「承認されて preedit に残り」と「文字・数字・Space で承認して打ち続ける」が残っていない。
2. SC3（E18）: 記録欄に `text-input-v1 の繋がりの証拠` の行があり、`chrome://version` の「コマンドライン」の行と、プロトコルの名前の出力（`zwp_text_input_manager_v1`）をそのまま貼る欄を持ち、この行のない Chromium の結果は text-input-v1 の証拠にならないと書かれている。`nix shell` で起動した Chromium にもそのまま使える、プロトコルの名前だけを出す起動の形が節「## text-input-v1（Chromium）」にある。
3. SC5（E20、C4）: 節「## XIM」が、fcitx5 の既定の方式は over-the-spot（`UseOnTheSpot` の既定はオフ）でその既定で確かめると書き、主の起動の行に `OnTheSpot` がなく、on-the-spot を任意で試す手順（`UseOnTheSpot=True` を xim.conf に書く、fcitx5 の再起動、`preeditType: OnTheSpot` の起動）と、既定のまま OnTheSpot だけを求めると IM が効かないことを書いている。「既定の on-the-spot」の語が手順書に残っていない。
4. 節「## 候補窓」が「印」を fcitx5 の classicui が選んでいる候補の行につける強調だと書き（語句「選んでいる候補の行」）、変換キー（E10）の行が、日本語キーボードがなければ機械の確認で認める（語句「機械の確認で認める」、C4）と書いている。節の見出し 5 つが残り、古い見出しがない。差分は `docs/walkthrough.md` と `README.md` だけ。

## Verify

```bash
test -z "$(git status --porcelain -- crates scripts)" && grep -qF 'nix shell nixpkgs#kdePackages.kate -c kwrite' docs/walkthrough.md && ! grep -qF 'kdePackages.kwrite' docs/walkthrough.md && grep -qF 'nix shell nixpkgs#firefox -c firefox' docs/walkthrough.md && ! grep -qF 'nix run nixpkgs#' docs/walkthrough.md && grep -qF 'setsid -f' docs/walkthrough.md && grep -qF 'text-input-v1 の繋がりの証拠' docs/walkthrough.md && grep -qF 'zwp_text_input_manager_v1' docs/walkthrough.md && grep -qF 'over-the-spot' docs/walkthrough.md && grep -qF 'UseOnTheSpot=True' docs/walkthrough.md && ! grep -qF '既定の on-the-spot' docs/walkthrough.md && grep -qF '選んでいる候補の行' docs/walkthrough.md && grep -qF '機械の確認で認める' docs/walkthrough.md && ! grep -qF '承認されて preedit に残り' docs/walkthrough.md && ! grep -qF '文字・数字・Space で承認して打ち続ける' README.md && ( for h in '## text-input-v3（GTK4・Qt 6・Firefox）' '## text-input-v1（Chromium）' '## IM モジュール' '## XIM' '## 候補窓'; do grep -qxF "$h" docs/walkthrough.md || exit 1; done )
```

Heavy: no

## Log

- 2026-11-29 — created by planner (patch mode, PATCH-FINDINGS P003 and P004, merged: both change only docs/walkthrough.md)
- 2026-11-29 — build_T010: docs/walkthrough.md — all launch lines now `setsid -f env … [nix shell nixpkgs#<pkg> -c] <cmd>` (KWrite via kdePackages.kate, Firefox line added, Chromium/mousepad/xterm converted, `&` and `nix run` removed, reason stated); fcitx5 -rd with FCITX_ADDON_DIRS for nix profile (`Could not locate library sekkai.so`); text-input-v1: required record row `text-input-v1 の繋がりの証拠` (chrome://version command line + protocol-name output), Chromium result without it is not v1 evidence, `nix shell … -c sh -c 'WAYLAND_DEBUG=1 … | grep -oE … > "$1"'` names-only launch form; XIM: fcitx5 default over-the-spot (UseOnTheSpot off) as SC5 evidence (C4), main line without preeditType, optional on-the-spot steps (UseOnTheSpot=True, restart, preeditType OnTheSpot), OnTheSpot-only under defaults gives no IM; 候補窓: 「印」 = classicui highlight on 選んでいる候補の行 (setGlobalCursorIndex); E10 Henkan 機械の確認で認める (keysym.rs + D-Bus 0xFF23) only on that row; E6/E4 per C4 in 共通の手順 and record form; first Ctrl+J popup under head (T009) with ~100 ms empty+re-send note and Firefox watch items; よくある失敗 rows added. README.md candidate-mode and edit-mode lines updated to C4 E6/E4.
- 2026-11-29 — build_T010: Verify (task command, offline) exit 0. `git status --porcelain` shows only README.md and docs/walkthrough.md. Side check `bash scripts/check-privacy.sh` outside devShell: window/candidate rows ok; cargo tree/metadata rows NG only because not run in devShell (environmental, not part of Verify).
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T010): pass, exit 0
- 2026-11-29 — orchestrator regression Verify of T004 (supersedes T002) (isolate gsd-path-task/tacitype-T010): pass, exit 0; output tail:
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
- 2026-11-29 — orchestrator regression Verify of T002 retired: superseded by T004
