# Final Review — sekkai M006 operation-and-display

Reviewed HEAD: a1b8fe96434634f4700879c4cd366d28812738dc
Member reviewed HEAD: sekkai 512a2dcc02d398b5532ac60180664083cf42a2cb
Overall verdict: pass

## Success criteria

### SC1 — 状態機械の単体テストが、設計メモ「操作体系」の普段の入力中・候補表示中・編集モード中の表と強制確定の場面の表を一行ずつ固定して通る。表の「案」と未決事項の行は、この INTENT のユーザー裁定（Constraints の「キーの裁定」）のとおりに固定する。

- **Verdict**: met
- **Check**: I read the recorded project Verify output at coordinator a1b8fe9 and member sekkai 512a2dc (/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md, `cargo test --workspace --locked --release` plus the D-Bus harness). I did not re-run it. In the read-only member bound checkout I ran `git rev-parse HEAD` (512a2dc) and `git diff --stat 5abb6b6 512a2dc -- crates/rule crates/engine crates/zenz` (empty). I also read the held-out tests crates/input/tests/escape.rs:99-151, candidate.rs:223-251, comma.rs:129-165 and reselected.rs:1-60, plus crates/input/src/lib.rs:266-268 and :1413-1418. For the row mapping I read wave-1.cycle2.md, wave-2.cycle1.md and wave-4.cycle1.md.
- **Observed**: Held-out E2, E3, E4, E6, E7 and E8 each have their PLAN.md held-out test passing, and judgment N5 holds against its Detail; the per-tag evidence is in the bullets below. Every sekkai-input and sweet-fcitx5 binary reports `test result: ok` with 0 failed. The counts are candidate 15, comma 8, edit_mode 14, escape 6, forced 7, reselected 3, preedit_limit 5, period 4, punct 5, keysym 9 and config_txt 14. Evidence for each tag follows.
  - Held-out E2: `e2_cycling_wraps_at_both_ends ... ok`.
  - Held-out E3: `e3_resize_ends_change_nothing ... ok` and `e3_resize_rebuilds_the_list ... ok`.
  - Held-out E4, as changed by C4: `e4_edit_from_candidate_returns_to_candidate ... ok` and `e4_edit_from_candidate_escape_at_once ... ok`. These cover BackSpace from candidate mode and edits in edit mode. Esc then returns `Mode::Candidate` with the same `candidates()` (cursor 1, the candidate chosen before BackSpace) and an equal `Preedit`, with no commit and no new ticket. A second Esc returns to the preedit before Convert. Also ok: `candidate_mode_after_cycling_and_resizing`, `edit_mode_after_adding_and_removing_keystrokes`, `normal_input_escape_flushes_everything` (normal input with a preedit flushes all and passes Esc on), and the harness line `ok   edit: Escape goes back to the preedit before BackSpace`.
  - Held-out E6, as changed by C4: `e6_character_flushes_the_selected_candidate ... ok`. For `Key::Char('1')`, `Key::Char('k')` and `Key::Space`, `take_commit()` is exactly the selected 牡蠣, the mode is Normal, and the preedit is the rest plus the typed character (U+3000 for Space). The digit is treated as a character. `e6_convert_after_the_flush_targets_the_rest ... ok`.
  - Held-out E7, with C5 accepting that it is inert: `e7_reselected_segment_flushes_at_the_approval_and_holds_nothing`, `e7_judged_candidate_is_not_a_reselection` and `e7_forgotten_after_commit_all` are all ok. With `reselected` true and false, the reselected segment flushes at the approval, and a later 「かき」 flushes the same way under both settings. Nothing carries over after `commit_all` or `reset`.
  - Held-out E8, comma:
    - 「、」: `period_decides_up_to_the_comma_and_the_next_key_flushes`, `attach_keeps_the_m005_handling`, `count_with_attach_does_not_force_the_comma` and `set_config_switches_the_comma_handling` are ok.
    - 「，」: `fullwidth_comma_is_period_like_only_with_period` is ok. It shows that `is_period_like` is true for both 「、」 and 「，」 under `Comma::Period` and false under `Attach`. `period_end` (lib.rs:1415-1417) calls that same predicate. `fullwidth_comma_key_does_not_enter_the_reading` is also ok. No keystroke can put 「，」 in the reading: the romaji table maps `,` only to 「、」, no user table is loaded in crates/input or crates/fcitx5 (grep), and `handle` rejects the key. So the predicate is the only place 「，」 can be decided, and it is pinned there.
    - Invalid value: `e8_invalid_comma_falls_back_to_attach_with_one_warning` is ok, and the harness reports `ok   comma = both: one line: 1` and `ok   comma = both: back to attach`.
    - Precedence over `punct = count`: `count_with_attach_does_not_force_the_comma` and `period_space_after_the_comma_flushes` are ok.
  - Criterion edges:
    - E1: `e1_empty_preedit_passes_every_key`, plus the harness `empty preedit: … not eaten: False` lines for Ctrl+J, Henkan, Ctrl+K, Escape, the arrows, Home, End and Tab.
    - E5: `moving_across_segments` and `left_past_the_start_flushes_everything`.
    - E9: `e9_approve_flushes_the_first_segment` and `approve_and_down_flush_and_go_on`.
    - E10, accepted on machine evidence per C4: keysym `henkan_converts_and_no_longer_switches_on`, plus the harness lines `ok   empty preedit: Henkan not eaten: False` and `ok   first Ctrl+J: Henkan: eaten and candidates shown: True`.
    - Every test named here is ok.
  - Judgment N5, judged against its Detail: `n5_nothing_is_lost` (now with the flushed order) and `n5_no_transition_loses_the_reading` are ok. In every transition the reading survives in the preedit or in the flushed text. The E4 tests compare the whole `Preedit` and the whole `candidates()`, so Esc returns to the exact state.
  - N7: every M004/M005 test and the existing D-Bus scenes pass (`ALL PASSED`).
  - The PATCH-FINDINGS P001 gaps are closed: the 「，」 half of E8 is pinned, and the E4 candidate-to-edit path now follows the C4 ruling.
- **Reference**: /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (lines 451-600, 795-805 and the harness section); member crates/input/tests/escape.rs:99-151, crates/input/tests/candidate.rs:223-263, crates/input/tests/comma.rs:129-165, crates/input/tests/reselected.rs:1-60, crates/input/src/lib.rs:266-268 and 1413-1418; .project/plan/PLAN.md `## Held-out checks`; .project/intent/INTENT.md Corrections C4 and C5; .project/review/wave-4.cycle1.md
- **Finding**: none
- **Fix direction**: none

### SC2 — text-input-v3 のアプリで、手順を書いた確認に沿って、普段の入力・候補表示中・編集モード・強制確定の場面の各キーが表どおりに動き、候補表示中は fcitx5 の候補窓に範囲と候補が出る。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ）
- **Check**: The author performed the Surface contract walkthrough on GNOME Text Editor (GTK4), KWrite kate-26.04.3 (Qt 6) and Firefox, each launched with `env -u GTK_IM_MODULE -u QT_IM_MODULE`. Steps 1–9 were done on the first-pass build (member ca7bfb8). After patch wave 4 the author re-checked the changed candidate-mode steps on the installed member 512a2dc build (/nix/store/1qfpi0m487i654b5wsmc8wkhqg8a5b33-sekkai-0.1.0, `Loaded addon sekkai` 20:20:00). This follows PLAN 「Wave 4 の作者の再確認」 1:
  1. The first Ctrl+J places the window under the leading segment.
  2. Space or a character flushes the selected candidate, and the typed character stays at the preedit end (E6, C4).
  3. Ctrl+J, then BackSpace, then Esc returns to candidate mode with the same candidate, and a second Esc returns to the state before Ctrl+J (E4, C4).
  4. Firefox shows no flicker and no lost or doubled characters.

  The record, quoted verbatim, is /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md.
- **Observed**: Every walkthrough step was ok on all three apps after the patch, and judgment N6 holds because the evidence is the author's own record on each app; details below.
  - First pass, verbatim: 「手順２でaはOK。bはOK。… dはOK。eはOK。fはOK。gはOK。hはOK。」 This covers E1, normal input, Ctrl+K/Down and Enter, edit mode, moving keys and click/focus, and the long sentence. 「KWriteOK」 and 「Firefox ok」.
  - Step c (candidate mode) was ng on the first pass for three reasons:
    - c-1: the window was anchored at the preedit end.
    - c-2: the approval semantics, which became the C4 ruling.
    - c-3: few candidates on re-convert, which disappears under C4.

    The author reported no ng for cycling, wrap-around or resizing.
  - Post-patch re-check on GNOME Text Editor, KWrite and Firefox, verbatim: 「手順1から4までOK。」 So the first Ctrl+J window now sits under the leading segment, which resolves P002 and c-1. The E6 flush and the two-step E4 Esc behave per C4, and Firefox shows no flicker.
  - Supporting harness lines (machine evidence only): `ok   first Ctrl+J: normal input: shown again after an empty update, caret 0, head highlighted: True`, `ok   first Ctrl+J: the next candidate is not repeated: []`, `ok   Ctrl+J: caret at 0: 0` and `ok   candidate cycle: two or more ranges in auxDown for one sentence: True`.
  - E16: all three named apps (GTK4, Qt 6, Firefox) were exercised.
  - E10: per C4 「機械の確認で認める」, Henkan rests on keysym `henkan_converts_and_no_longer_switches_on` and the harness Henkan lines. No hand record is required (PLAN Wave 4 item 4).
  - Judgment N6: the evidence for SC2 is the author's own per-app observation on text-input-v3 apps. The harness lines are cited as supporting evidence only, so N6 is satisfied.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (text-input-v3 GNOME Text Editor, KWrite, Firefox; 「Re-check after patch wave 4」); .project/plan/PLAN.md `## Surface contract` text-input-v3 and 「Wave 4 の作者の再確認」 1 and 4; .project/review/wave-4.cycle1.md T009; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness `first Ctrl+J:` lines)
- **Finding**: none
- **Fix direction**: none

### SC3 — text-input-v1 のアプリで、手順を書いた確認に沿って、同じ各キーが表どおりに動き、候補窓に範囲と候補が出る。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（text-input-v1 アプリ）
- **Check**: The author ran the Surface contract text-input-v1 walkthrough on Chromium 158.0.8127.36 at member 512a2dc, launched with the walkthrough line (`--ozone-platform=wayland --enable-wayland-ime --wayland-text-input-version=1 --user-data-dir=…`). The author pasted the chrome://version command line into the record (walkthrough step 1, E18). In that window the author performed re-check steps 1–3, plus optionally shared steps 1 and 5–8. Shared steps 2–8 had also been run on the first-pass build.
- **Observed**:
  - The pasted chrome://version line, verbatim: `… chromium --ozone-platform-hint=auto --enable-features=WaylandWindowDecorations --enable-wayland-ime=true --ozone-platform=wayland --enable-wayland-ime --wayland-text-input-version=1 --user-data-dir=/tmp/tmp.HQnthZcBYb … data:text/html,<textarea cols=80 rows=10></textarea>`. The E18 flags are present.
  - The author's result in that window, verbatim: 「ok」. The first-pass result was 「Chromium ok」.
  - An earlier re-check Chromium instance lacked `--wayland-text-input-version=1`. The record says so, and I do not count that instance as v1 evidence.
  - E18 is satisfied through the Surface contract's 「Chromium の起動の引数」 option. Under that flag Chromium binds text-input-v1, so the working IME in that window is on the v1 path. This is an inference from the flag. The `zwp_text_input_manager_v1` protocol output that docs/walkthrough.md also offers was not pasted.
  - E10 is accepted on machine evidence per C4.
  - Judgment N6: the evidence is the author's observation in the v1 Chromium window. P003 is resolved.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (text-input-v1 — Chromium; 「Re-check after patch wave 4」 last three bullets); .project/plan/PLAN.md `## Surface contract` text-input-v1 step 1 and 「Wave 4 の作者の再確認」 2; INTENT E18, C4
- **Finding**: none
- **Fix direction**: none

### SC4 — IM モジュールのアプリで、手順を書いた確認に沿って、決定済み（漢字かな交じり・下線）と保留中（ひらがな・下線）が区別して見え、候補表示中は先頭の文節だけが強調される。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（IM モジュールのアプリ）
- **Check**: The author performed the Surface contract IM-module walkthrough steps 1–4 on mousepad (GTK3, XWayland), launched with `setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad`. The orchestrator confirmed the mousepad process. The record is /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md.
- **Observed**:
  - The author's result, verbatim: 「mousepad ok」 (items 1–5). The preedit is drawn in the text. Decided and pending segments differ by notation only (kanji-kana and hiragana), with per-span underline and no colour or marks (E19, N4, N10). In candidate mode only the leading segment is highlighted.
  - This criterion is about display. The PLAN wave-4 re-check does not list SC4. At 512a2dc the format scenes still pass: `ok   every preedit update: only underline and the leading highlight, no marks: []`, `ok   Ctrl+J: exactly one highlighted span, the first: [0]` and `ok   first Ctrl+J: normal input: the preedit kept: True`. These are supporting evidence only. T009's re-anchor ends on the same preedit and formats.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (IM モジュール — mousepad); .project/plan/PLAN.md `## Surface contract` IM モジュール; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none

### SC5 — XIM のアプリで、手順を書いた確認に沿って、各キーが表どおりに動き、区間ごとの下線と先頭の強調が見え、候補窓が出る。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（XIM のアプリ）
- **Check**: The author performed the Surface contract XIM walkthrough on xterm 410 (XWayland) with the fcitx5 default style, over-the-spot (`xim.conf` absent), launched with `setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12`. Steps 1–4 were done on the first-pass build (member ca7bfb8). After patch wave 4 the author re-checked, on the installed 512a2dc build, the changed candidate-mode rows that PLAN 「Wave 4 の作者の再確認」 3 asks for: re-check step 2 (Space or a character flushes the selected candidate and the typed character stays at the preedit end, E6 per C4) and step 3 (Ctrl+J, then BackSpace, then Esc returns to candidate mode with the same candidate, and a second Esc returns to the state before Ctrl+J, E4 per C4). The record, quoted verbatim, is /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md.
- **Observed**: On the first pass the author reports verbatim 「OK」 for items 1–5: fcitx5 works, shared steps 1–8, per-span underline with the leading highlight, the candidate window, and focus-out with n and k. On the 512a2dc build the author reports verbatim 「ok」 for re-check steps 2 and 3 on xterm over-the-spot. So the changed E6 and E4 rows now have an observation on the XIM path too, and the steps not changed by wave 4 stand from the first pass. E20, as corrected by C4 「over-the-spot を証拠に認める」, accepts the over-the-spot style as the evidence; the segment formats were drawn, so E20's NEEDS-USER branch does not apply. docs/walkthrough.md 「## XIM」 names over-the-spot as the default (T010, wave-4.cycle1.md). E10 (Henkan) is accepted on machine evidence per C4. N6: the evidence is the author's own observation on the XIM app, not test output. P004 is resolved.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (XIM — xterm 410; 「Re-check after patch wave 4」 last bullet); .project/plan/PLAN.md `## Surface contract` XIM and 「Wave 4 の作者の再確認」 3; INTENT E20, C4; .project/review/wave-4.cycle1.md T010
- **Finding**: none
- **Fix direction**: none

### SC6 — fcitx5 の候補窓に、候補表示中の範囲（`setAuxDown`）と、同じ範囲の別表記と区切りの違う候補が出る。sekkai 独自の候補窓は使われていない（調べる範囲と合格の条件は E13）。

- **Verdict**: met
- **Surface**: fcitx5 の候補窓
- **Check**: Walkthrough step 1, the automated part, is the recorded `sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` run inside project Verify at member 512a2dc (final-gap-1.md). I did not re-run it. The author performed steps 2–6 on GNOME Text Editor (text-input-v3), and after patch wave 4 re-checked the first-Ctrl+J window position at 512a2dc. The record is /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md. For E13, I read the recorded sekkai `scripts/check-privacy.sh` output and its self-test.
- **Observed**:
  - Harness at 512a2dc: `ok   Ctrl+J: UpdateClientSideUI arrives: True`, `ok   Ctrl+J: one or more candidates: True`, `ok   Ctrl+J: auxDown not empty: True`, `ok   candidate cycle: two or more ranges in auxDown for one sentence: True` (`finding: cycle sentence 2: 8 step(s) back to the first, 2 range(s)`), `ok   Escape: the candidates gone: []`, `ok   empty preedit: no candidate window: []` and `ALL PASSED`.
  - The author's first-pass result, verbatim: 「「候補窓」の節の 2.〜6. はOK」. This covers the range in the aux line and same-range plus other-boundary candidates. It also covers the range changing while cycling, resize rebuilding the list, a click selecting without flushing, and the absence of any sekkai window.
  - Post-patch: 「手順1から4までOK。」 The window now appears under the leading segment on the first Ctrl+J.
  - E13, absence over tracked `crates/`: `check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない` and `check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない`. Both are ok with 0 hits. The self-test catches each injected window API: gtk_window_new, GtkWindow, QWidget, QWindow, QMainWindow, wl_compositor_create_surface, xdg_surface, zwlr_layer_shell, xcb_create_window, XCreateWindow, XCreateSimpleWindow, DisplayOnlyCandidateList, and CandidateList or UserInterface subclasses. The result is `check-privacy-test: 31 件すべて期待どおり`.
  - N3: sekkai has no window of its own.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (候補窓; 「Re-check after patch wave 4」); /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness, check-privacy lines 1442-1453, check-privacy-test); .project/plan/PLAN.md `## Surface contract` fcitx5 の候補窓
- **Finding**: none
- **Fix direction**: none

### SC7 — どの経路の確認でも、編集モードではカーソルのある文節だけがローマ字で出て、preedit に印の文字も色も入らない（調べる範囲と合格の条件は E14）。保留が句点まで延びる長い文でも preedit が表示される。

- **Verdict**: met
- **Check**: For the unit and D-Bus side of E14 and for the held-out E11 test, I read the recorded project Verify output at member 512a2dc (final-gap-1.md). For the per-path hand observation of edit mode and the long sentence (shared steps 6 and 8), I read the author walkthrough record /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md.
- **Observed**:
  - E14, over the unit-test and D-Bus scenes: `e14_every_scene_is_well_formed ... ok`. The harness reports `ok   every preedit update: only underline and the leading highlight, no marks: []`, `ok   edit: the end of the preedit is ASCII romaji: True`, `ok   edit: no letters before the romaji: True` and `ok   edit: no highlight, no candidates: ([], [])`. In every scene there are no extra characters and no other formats.
  - Held-out E11 (preedit_limit.rs, 5 ok): `the_limit_is_4000_bytes`, `long_input_judged_stays_under_the_limit_and_loses_nothing`, `long_input_unjudged_stays_under_the_limit_and_loses_nothing`, `a_long_sentence_up_to_the_period_is_shown_whole` and `edit_mode_and_the_limit`. The harness adds `ok   long sentence: shown after every key, nothing committed before the period: True`.
  - N4 and N10: E14's result shows no marks and no colour.
  - Hand observations of edit mode (step f) and the long sentence (step h): GNOME Text Editor 「fはOK。…hはOK。」, 「KWriteOK」, 「Firefox ok」, 「Chromium ok」, 「mousepad ok」 and xterm 「OK」. The post-patch re-check of the edit mode entered from candidate mode reports 「手順1から4までOK。」 and the v1 Chromium 「ok」. Patch wave 4 did not change how edit mode displays romaji.
- **Reference**: /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; member crates/input/tests/preedit_limit.rs, crates/input/tests/edit_mode.rs; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md; .project/plan/PLAN.md `## Held-out checks` E11
- **Finding**: none
- **Fix direction**: none

### SC8 — 移動キー・フォーカス移動・クリックの後、確定ログ（左の文脈）が無効になることを単体テストが固定し、sekkai の秘匿検査が surrounding text の書き換えがないことを示して通る（調べる範囲と合格の条件は E15）。

- **Verdict**: met
- **Check**: I read the recorded project Verify output at member 512a2dc in /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md: the forced.rs and reselected.rs results, and the sekkai `scripts/check-privacy.sh` and `scripts/tests/check-privacy-test.sh` output.
- **Observed**:
  - E12: forced.rs reports 7 ok. `e12_moving_keys_focus_and_reset_clear_the_log` shows that moving keys, a focus change and reset or a click clear the log. `e12_enter_period_approve_and_judgment_keep_the_log` and the new `e12_character_and_space_flush_in_candidate_mode_keep_the_log` show that Enter, a period, Ctrl+K and the C4 candidate-mode flush keep it. `left_past_the_start_flushes_everything` is ok.
  - E15, over `crates/fcitx5`, `crates/input` and `crates/rule`: `check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない`, then `check-privacy: すべて ok`. N1 is covered by the same check.
  - N2: `check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに … ファイルへの書き込みの API の参照はない`. The self-test catches injected `fs::write`, `File::create`, `OpenOptions` and `fopen`. `e7_forgotten_after_commit_all` is ok.
- **Reference**: /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (lines 529-538, 596-600, 1442-1453); member crates/input/tests/forced.rs, crates/input/tests/reselected.rs, scripts/check-privacy.sh
- **Finding**: none
- **Fix direction**: none

### SC9 — tacitype の文書が DOCS-AUDIT #25〜#29 の推奨どおりに直り、tacitype の check-docs と秘匿検査が通る。#25〜#29 の行には、取り込んだ task の id が入っている。

- **Verdict**: met
- **Check**: In the sidecar I ran these commands:
  - `git rev-parse HEAD` returned a1b8fe9.
  - `git diff --stat 46adb0c a1b8fe9 -- . ':!.project'` was empty, so there is no product or doc change since the first final review.
  - `grep -c 'Command::new` 3 箇所' README.md docs/sweet-ime-gaps.md` returned 0 and 0.
  - I also grepped README.md for `simeji`, read docs/sweet-ime-gaps.md:73-76, grepped docs/public-corpus.md for `--punct count`, and ran `grep -n '^| 2[5-9] ' .project/research/DOCS-AUDIT.md`.

  I read the recorded tacitype check-docs and check-privacy output in final-gap-1.md.
- **Observed**:
  - #25: README.md:358 reads 「依存の sweet-engine（sekkai `dfb66bd`）には `simeji.rs`（…経路）も」 and states there is no `Session`.
  - #26 and #28: the 「`simeji.rs` の `Command::new` 3 箇所」 parentheses are gone (0 hits in each file).
  - #27: docs/sweet-ime-gaps.md:73-75 opens with 「取り込み元の sweet-ime `aff073b` の観察」 and says that sekkai's sweet-engine has neither `simeji.rs` nor `Session`.
  - #29: docs/public-corpus.md:284 reads 「…で、表の値は `--punct count` で再現する」. The values are unchanged.
  - DOCS-AUDIT.md lines 279-283 read `| fix-doc | 推奨どおり：5 件とも fix-doc | T005 |`.
  - Recorded checks: `check-docs: ok` and `check-privacy: すべて ok` (final-gap-1.md:1268-1276).
- **Reference**: sidecar README.md:358, docs/sweet-ime-gaps.md:73-76, docs/public-corpus.md:283-284, .project/research/DOCS-AUDIT.md:279-283 and 313-317; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none
