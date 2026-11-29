# Final Review — sekkai M006 operation-and-display

Reviewed HEAD: 46adb0c287b762e9f252110cc13392cff0963b72
Member reviewed HEAD: sekkai ca7bfb877d5884b20ecffe97c6e6ea07635feb5f
Overall verdict: blocked

## Success criteria

### SC1 — 状態機械の単体テストが、設計メモ「操作体系」の普段の入力中・候補表示中・編集モード中の表と強制確定の場面の表を一行ずつ固定して通る。表の「案」と未決事項の行は、この INTENT のユーザー裁定（Constraints の「キーの裁定」）のとおりに固定する。

- **Verdict**: unverifiable
- **Check**: I read the recorded project Verify output at the reviewed heads (/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md, `cargo test --workspace --locked --release` in member sekkai ca7bfb8) and did not re-run it. I read the held-out test files at member ca7bfb8 (crates/input/tests/candidate.rs, escape.rs, comma.rs, reselected.rs, edit_mode.rs, forced.rs) and crates/input/src/lib.rs. I also read wave-1.cycle2.md and wave-2.cycle1.md for the row-by-row table mapping.
- **Observed**: Every crates/input and crates/fcitx5 test binary reports `test result: ok`, with 0 failed. The results are candidate 14, comma 6, edit_mode 14, escape 5, forced 6, keys 6, period 4, preedit_limit 5, punct 5, reload 3, reselected 5, stable_k 5, stale 2, keysym 9 and config_txt 14. Evidence for each tag:
  - Held-out E2: `e2_cycling_wraps_at_both_ends` ok.
  - Held-out E3: `e3_resize_ends_change_nothing` and `e3_resize_rebuilds_the_list` ok.
  - Held-out E4: escape.rs reports 5 ok, including `candidate_mode_after_cycling_and_resizing`, `edit_mode_after_adding_and_removing_keystrokes` and `normal_input_escape_flushes_everything`.
  - Held-out E6: `e6_digit_approves_and_goes_to_the_end` ok.
  - Held-out E7: `e7_reselected_reading_holds_while_the_segment_is_in_the_preedit`, `e7_forgotten_once_flushed`, `e7_forgotten_after_commit_all`, `e7_reselected_off_does_not_hold` and `e7_judged_candidate_is_not_a_reselection` ok.
  - Held-out E8: comma.rs reports 6 ok (`period_decides_up_to_the_comma_and_the_next_key_flushes`, `attach_keeps_the_m005_handling`, `count_with_attach_does_not_force_the_comma` and others). config_txt.rs `e8_invalid_comma_falls_back_to_attach_with_one_warning` ok. The harness reports `ok   comma = both: one line: 1`.
  - Criterion edges: E1 `e1_empty_preedit_passes_every_key`, E5 `moving_across_segments` and `left_past_the_start_flushes_everything`, E9 `e9_approve_flushes_the_first_segment`, E10 keysym `henkan_converts_and_no_longer_switches_on`. All ok.
  - Judgment N5: judged against its Detail. `n5_nothing_is_lost` and `n5_no_transition_loses_the_reading` keep the reading in the preedit or in the flushed text after every transition prefix. The E4 tests compare the whole `Preedit`.
  - N7: every M004/M005 test and the existing D-Bus scenes pass.

  Two gaps remain. (1) E8's Detail says that under `comma = period`, 「、」 **and 「，」** behave as a period. comma.rs exercises only 「、」: its mock and its assertions contain no 「，」. The 「，」 arm exists only in code (crates/input/src/lib.rs:1462, `matches!(c, '、' | '，')`), and the wave-2 review records 「，」 as untested. (2) E4 says that from edit mode, Esc returns to 「BackSpace で入る直前の preedit」. When edit mode is entered from candidate mode, escape.rs `edit_mode_from_candidate_mode` (lines 90–104) fixes a different result: Convert, Convert, BackSpace, Esc goes back to the state before the first Convert, so the second candidate chosen before BackSpace is dropped. The wave-2 review flagged this as "one reasonable reading of E4". INTENT does not rule on this path.
- **Reference**: /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; member crates/input/tests/comma.rs:1-60, crates/input/tests/escape.rs:90-104, crates/input/src/lib.rs:1456-1462; .project/plan/PLAN.md `## Held-out checks`; .project/review/wave-2.cycle1.md (T003 and Summary warnings)
- **Finding**: insufficient spec evidence: E8 — the held-out test crates/input/tests/comma.rs does not exercise 「，」 under `comma = period`, so that half of E8 rests on code reading only. Also: E4 on the candidate-to-edit path is fixed by `edit_mode_from_candidate_mode` to a pre-Convert restore, which differs from E4's literal text (the preedit just before BackSpace). This needs a user ruling (NEEDS-USER) or an INTENT correction.
- **Fix direction**: Add a 「，」 case to crates/input/tests/comma.rs (`comma = period` decides up to 「，」 and flushes on the next key; `attach` attaches it). For E4, ask the user whether Esc from an edit mode opened in candidate mode returns to the pre-BackSpace preedit (with the chosen candidate) or to the pre-Convert preedit. Then record the ruling through `$gsd-path-define` Corrections, and align `edit_mode_from_candidate_mode` and lib.rs with it.

### SC2 — text-input-v3 のアプリで、手順を書いた確認に沿って、普段の入力・候補表示中・編集モード・強制確定の場面の各キーが表どおりに動き、候補表示中は fcitx5 の候補窓に範囲と候補が出る。

- **Verdict**: not-met
- **Surface**: fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ）
- **Check**: The author performed the Surface contract walkthrough steps 1–9 on the installed build: member ca7bfb8, /nix/store/z7r8i4g2560cnrr68plc3r296wxyl4yp-sekkai-0.1.0, run under `fcitx5 -rd`. The apps were GNOME Text Editor (GTK4), KWrite kate-26.04.3 (Qt 6) and Firefox, each launched with `env -u GTK_IM_MODULE -u QT_IM_MODULE`. The author's verbatim record is in /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md. For the caret, I read member crates/fcitx5/cpp/engine.cpp:195-253 and crates/input/src/lib.rs:729-753, and I read the recorded harness lines in final-gap-1.md.
- **Observed**: In GNOME Text Editor, the author reports verbatim 「手順２でaはOK。bはOK。cは 1.最初のCtrl-Jを押すと候補窓がpreedit末尾の右の位置に出てしまう。一周すると[きょうは]の下に出る。2.[その候補で承認される。]というのがpreeditから流すことを示すのか、変換が決定したことを示すのか。スペースや数字を押しても今は流れない。流れる方が一貫性は感じる。3.上記3を実施したあとに、もういっかいCtrl-Jを押すと[きょうは]に再変換がかかるが、候補が少ない。dはOK。eはOK。fはOK。gはOK。hはOK。」. Step c (candidate mode, walkthrough step 3) is therefore ng.
  - On the first Ctrl+J, the candidate window is anchored at the right of the preedit end, not under the leading segment. It moves under 「きょうは」 only after one full cycle.
  - SYNTHESIS 表示 settles that the target is one HighLight span with the caret at its start, because that is the only condition under which the highlight reaches the app over input-method-v2. The window position follows the text-input cursor rectangle. Sekkai's side sets the caret to 0: the harness reports `ok   Ctrl+J: caret at 0: 0`, and engine.cpp:225 calls `text.setCursor(sweet_preedit_caret(ctx))`. On the real text-input-v3 app, however, the caret is not at the span start on the first Ctrl+J.
  - KWrite: 「KWriteOK」. Firefox: 「Firefox ok」. The candidate-mode items were not re-reported for either app.
  - N6 (judgment): the evidence for this criterion is the author's own per-app record above, not the harness or the unit tests. N6 is satisfied.
  - E16: all three apps (GTK4, Qt 6, Firefox) were exercised.
  - E10: the Henkan key was not observed by hand on any app. The author reports 「家に日本語キーボードが無いので変換キーは確認できないわ」. The walkthrough (docs/walkthrough.md:150) asks for Henkan to be seen at least once. The only evidence is machine evidence (keysym `henkan_converts_and_no_longer_switches_on`, harness `ok   empty preedit: Henkan not eaten: False`).
  - Observation c-2 is the user ruling 「その候補まで流す」 on approval by Space or a character. It contradicts INTENT E6 (approve and keep in the preedit), and it is a pending INTENT correction. This verdict is graded against the current E6, and the current behaviour matches E6 (`e6_digit_approves_and_goes_to_the_end`).
  - Observation c-3: after an approval, Ctrl+J again re-converts with few candidates. The author notes it disappears under the c-2 ruling.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (sections text-input-v3 GNOME Text Editor, KWrite, Firefox, 候補窓); .project/research/SYNTHESIS.md Settled 「表示」; .project/SYNTHESIS.md 「表示（Hyprland の input-method-v2 の制約の下で）」; .project/plan/PLAN.md `## Surface contract` text-input-v3 step 3; member crates/fcitx5/cpp/engine.cpp:225, crates/input/src/lib.rs:729-753; final-gap-1.md harness lines `Ctrl+J: caret at 0` and `exactly one highlighted span, the first: [0]`
- **Finding**: On text-input-v3 (GNOME Text Editor), the first Ctrl+J places the fcitx5 candidate window at the right of the preedit end instead of under the leading (HighLight) segment. Only after a full cycle does it move under 「きょうは」. So the settled display decision (caret at the start of the HighLight span, SYNTHESIS 表示) does not reach the app on entry to candidate mode, and the author recorded walkthrough step 3 as ng. Also unresolved: E10 Henkan was not observed by hand (no Japanese keyboard), so a NEEDS-USER ruling is needed on whether the machine evidence suffices. The user ruling 「その候補まで流す」 changes E6 and is a pending INTENT correction, not yet applied.
- **Fix direction**: Find out why the first candidate-mode update does not move the app's cursor rectangle. Sekkai sends caret 0, but the preedit text is probably unchanged from normal input, so the client or the frontend may not re-send the cursor. Check this through the fcitx5 Wayland frontend and the GTK4 text-input-v3 path, then make the first Ctrl+J update deliver the caret at the span start: for example, ensure a preedit update that the client re-anchors on, or re-send after the caret change. Then re-run walkthrough step 3 on GNOME Text Editor, KWrite and Firefox. Apply the E6 change through `$gsd-path-define` Corrections before patch planning, since it changes the table row and `e6_digit_approves_and_goes_to_the_end`. Ask the user to rule on E10 (Henkan observed later on a JIS keyboard, or machine evidence accepted).

### SC3 — text-input-v1 のアプリで、手順を書いた確認に沿って、同じ各キーが表どおりに動き、候補窓に範囲と候補が出る。

- **Verdict**: unverifiable
- **Surface**: fcitx5 の sekkai 入力メソッド（text-input-v1 アプリ）
- **Check**: The author performed the Surface contract walkthrough on Chromium. It was launched with `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#chromium -c chromium --ozone-platform=wayland --enable-wayland-ime --wayland-text-input-version=1 --user-data-dir="$(mktemp -d)" "data:text/html,<textarea …>"`, and the author was asked to confirm the flags in chrome://version first. The record is /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md.
- **Observed**: The author reports verbatim 「Chromium ok」 for the shared steps. The record notes 「the connection check result was not reported separately」. So the chrome://version or `tiproto` confirmation that E18 and walkthrough step 1 require ("アプリが text-input-v1 で繋がっていることを、確認の記録に書く") is missing; only the launch arguments are recorded. The Henkan key (E10) was not observed by hand (no Japanese keyboard). N6: the per-path evidence is the author's own observation.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (text-input-v1 — Chromium); .project/plan/PLAN.md `## Surface contract` text-input-v1 step 1; INTENT E18, E10; member docs/walkthrough.md:221-246, 503
- **Finding**: NEEDS-USER: E18 — the record does not confirm that Chromium connected over text-input-v1 (the chrome://version or `tiproto` result was not reported). Only the launch flags are recorded, so 「Chromium ok」 cannot be attributed to the v1 path. E10 Henkan was not observed by hand.
- **Fix direction**: In the re-check after the patch, have the author record the chrome://version command line or the `tiproto` / `fcitx5 -rd` evidence of `zwp_text_input_manager_v1` in the walkthrough record, and re-run the shared steps there. Get a user ruling on E10 (Henkan by hand or machine evidence accepted).

### SC4 — IM モジュールのアプリで、手順を書いた確認に沿って、決定済み（漢字かな交じり・下線）と保留中（ひらがな・下線）が区別して見え、候補表示中は先頭の文節だけが強調される。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（IM モジュールのアプリ）
- **Check**: The author performed the Surface contract walkthrough steps 1–4 on mousepad (GTK3, XWayland). It was launched with `setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad`, and the orchestrator confirmed the mousepad process. The record is /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md.
- **Observed**: The author reports verbatim 「mousepad ok」 for items 1–5:
  - The preedit is drawn inside the text.
  - Decided and pending segments are distinguished by notation only (kanji-kana and hiragana), with per-span underline and no colour or marks (E19, N4, N10).
  - In candidate mode only the leading segment is highlighted.
  - The shared steps 1 and 3–8 behave as in the table.

  The automated format check reports `ok   every preedit update: only underline and the leading highlight, no marks: []` and `ok   Ctrl+J: exactly one highlighted span, the first: [0]` (supporting evidence only, N6).
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (IM モジュール — mousepad); .project/plan/PLAN.md `## Surface contract` IM モジュール; member docs/walkthrough.md:248-270; final-gap-1.md harness
- **Finding**: none
- **Fix direction**: none

### SC5 — XIM のアプリで、手順を書いた確認に沿って、各キーが表どおりに動き、区間ごとの下線と先頭の強調が見え、候補窓が出る。

- **Verdict**: unverifiable
- **Surface**: fcitx5 の sekkai 入力メソッド（XIM のアプリ）
- **Check**: The author performed the Surface contract walkthrough on xterm 410 (XWayland), with `~/.config/fcitx5/conf/xim.conf` absent (fcitx5 XIM defaults). The first launch used the walkthrough line with `-xrm 'XTerm*preeditType: OnTheSpot'`. The relaunch omitted preeditType: `setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12`. The record is /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md.
- **Observed**: With OnTheSpot only, the author reports verbatim 「fcitxが何も聞いてないわ。sekkaiだけじゃなくてなにも効いてない」: no IM at all. The orchestrator's diagnosis, which is unverified, is that fcitx5's XIM `UseOnTheSpot` defaults to off. If so, INTENT E20's premise (「fcitx5 の既定の preedit の方式（on-the-spot）」) and the walkthrough's launch line (docs/walkthrough.md:275-279) are wrong. With the fcitx5 default style (over-the-spot), the author reports verbatim 「OK」 for steps 1–5: fcitx5 works, shared steps 1–8, underline and highlight, candidate window, and focus-out n/k. On-the-spot with `UseOnTheSpot=True` was not exercised. E20 requires on-the-spot and a NEEDS-USER ruling at final review when the app connects by another style. Henkan (E10) was not observed by hand.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (XIM — xterm 410); INTENT E20; .project/plan/PLAN.md `## Surface contract` XIM step 1 and error state; member docs/walkthrough.md:271-298
- **Finding**: NEEDS-USER: E20 — the XIM path was observed only in over-the-spot, which is the actual fcitx5 default. The on-the-spot style that E20 names was not exercised, and E20's premise that on-the-spot is fcitx5's default appears to be wrong. Per E20 and the Surface contract error state, this needs a user ruling, which no one has given yet. E10 Henkan was not observed by hand. Walkthrough doc defect: the OnTheSpot launch line yields no IM under the fcitx5 defaults.
- **Fix direction**: Ask the user to rule on one of two options. Either accept over-the-spot (fcitx5 default) as SC5's evidence and correct E20 through `$gsd-path-define` Corrections, or exercise on-the-spot with `UseOnTheSpot=True` in xim.conf and record it. Fix docs/walkthrough.md's XIM section to match: launch line, default-style statement and how to enable on-the-spot. Rule on E10.

### SC6 — fcitx5 の候補窓に、候補表示中の範囲（`setAuxDown`）と、同じ範囲の別表記と区切りの違う候補が出る。sekkai 独自の候補窓は使われていない（調べる範囲と合格の条件は E13）。

- **Verdict**: met
- **Surface**: fcitx5 の候補窓
- **Check**: Walkthrough step 1 (automated) is the recorded `sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` run in project Verify at member ca7bfb8 (final-gap-1.md); I did not re-run it. The author performed steps 2–6 on GNOME Text Editor (text-input-v3) on the installed build; the record is /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md. For E13, I cite the recorded sekkai `scripts/check-privacy.sh` output and its self-test in final-gap-1.md.
- **Observed**:
  - Harness: `ok   Ctrl+J: UpdateClientSideUI arrives: True`, `ok   Ctrl+J: one or more candidates: True`, `ok   Ctrl+J: auxDown not empty: True`, `ok   candidate cycle: two or more ranges in auxDown for one sentence: True` (`finding: cycle sentence 2: 8 step(s) back to the first, 2 range(s)`), `ok   Escape: the candidates gone: []`, `ok   empty preedit: no candidate window: []`, `ALL PASSED`.
  - Author (verbatim): 「「候補窓」の節の 2.〜6. はOK。家に日本語キーボードが無いので変換キーは確認できないわ」. This covers four things: the fcitx5 window shows the range in the aux line, it shows same-range alternatives and other-boundary candidates, the range changes while cycling, and resizing rebuilds the list. It also covers click-to-select without flushing and the absence of any sekkai window. The selected-row 「印」 is classicui's highlight (`setGlobalCursorIndex`, engine.cpp:247); the doc wording is to be clarified.
  - E13 (absence over tracked `crates/`): `check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない` and `check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない`, with 0 hits. The self-test fails on each injected API (gtk_window_new, QWidget, xdg_surface, xcb_create_window, XCreateWindow, DisplayOnlyCandidateList, a CandidateList or UserInterface subclass, and others). N3: no own window.
  - The first-Ctrl+J window position is graded under SC2. Henkan is not part of this criterion.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (候補窓); /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness, check-privacy, check-privacy-test); member crates/fcitx5/cpp/engine.cpp:231-251; .project/plan/PLAN.md `## Surface contract` fcitx5 の候補窓
- **Finding**: none
- **Fix direction**: none

### SC7 — どの経路の確認でも、編集モードではカーソルのある文節だけがローマ字で出て、preedit に印の文字も色も入らない（調べる範囲と合格の条件は E14）。保留が句点まで延びる長い文でも preedit が表示される。

- **Verdict**: met
- **Check**: I read the recorded project Verify output (final-gap-1.md) for the unit and D-Bus side of E14 and for the E11 held-out test. For the per-path hand observation of the edit-mode and long-sentence steps (shared steps 6 and 8), I read the author walkthrough record /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md.
- **Observed**: The search space for E14 is the unit-test scenes and the D-Bus scenes.
  - Unit tests: `e14_every_scene_is_well_formed` ok. The `assert_well_formed` and `assert_mode_well_formed` checks allow only Decided/Pending/Romaji/Selected spans and no markers; in edit mode, exactly one Romaji span.
  - D-Bus: `ok   every preedit update: only underline and the leading highlight, no marks: []`, plus `ok   edit: the end of the preedit is ASCII romaji: True`, `ok   edit: no letters before the romaji: True`, `ok   edit: no highlight, no candidates: ([], [])`. No extra character or format was found, so E14 is satisfied.
  - Held-out E11 (preedit_limit.rs, 5 ok): `the_limit_is_4000_bytes`, `long_input_judged_stays_under_the_limit_and_loses_nothing`, `long_input_unjudged_stays_under_the_limit_and_loses_nothing`, `a_long_sentence_up_to_the_period_is_shown_whole`, `edit_mode_and_the_limit`. The harness adds `ok   long sentence: shown after every key, nothing committed before the period: True`.
  - N4 and N10: no marks or colour. This is the E14 result, and the IM-module observation (E19) agrees.
  - Hand observations: GNOME Text Editor f (edit mode) and h (long sentence) 「OK」, 「KWriteOK」, 「Firefox ok」, 「Chromium ok」, 「mousepad ok」 (shared steps 3–8), and xterm over-the-spot 「OK」 (shared steps 1–8).
  - Wave-2 warning: a romaji row across a segment boundary widens the edited romaji span by one keystroke (`a_row_across_the_boundary_keeps_every_keystroke`). It is still a single edited span, and nothing is lost.
- **Reference**: /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; member crates/input/tests/preedit_limit.rs, crates/input/tests/edit_mode.rs, crates/input/tests/support/mod.rs; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md; .project/plan/PLAN.md `## Held-out checks` E11
- **Finding**: none
- **Fix direction**: none

### SC8 — 移動キー・フォーカス移動・クリックの後、確定ログ（左の文脈）が無効になることを単体テストが固定し、sekkai の秘匿検査が surrounding text の書き換えがないことを示して通る（調べる範囲と合格の条件は E15）。

- **Verdict**: met
- **Check**: I read the recorded project Verify output in /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md: forced.rs results and the sekkai `scripts/check-privacy.sh` plus `scripts/tests/check-privacy-test.sh` output at member ca7bfb8.
- **Observed**:
  - E12: forced.rs (6 ok) includes `e12_moving_keys_focus_and_reset_clear_the_log` (moving keys, focus change and reset/click clear the log) and `e12_enter_period_approve_and_judgment_keep_the_log` (Enter, period and Ctrl+K keep it). The edit-mode left-past-start check `left_past_the_start_flushes_everything` (next ticket's `left_context` empty) is ok.
  - E15 (search space `crates/fcitx5`, `crates/input`, `crates/rule`): `check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない` and `check-privacy: すべて ok`. The result is ok, so E15 is satisfied.
  - N1: the same check.
  - N2: `check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに … ファイルへの書き込みの API の参照はない`. The self-test fails on injected `fs::write`, `File::create`, `OpenOptions` and `fopen`. E7's `e7_forgotten_once_flushed` and `e7_forgotten_after_commit_all` are ok.
- **Reference**: /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; member crates/input/tests/forced.rs, crates/input/tests/reselected.rs, scripts/check-privacy.sh
- **Finding**: none
- **Fix direction**: none

### SC9 — tacitype の文書が DOCS-AUDIT #25〜#29 の推奨どおりに直り、tacitype の check-docs と秘匿検査が通る。#25〜#29 の行には、取り込んだ task の id が入っている。

- **Verdict**: met
- **Check**: I read the sidecar at 46adb0c (`git rev-parse HEAD`). I ran `grep -n "Command::new\` 3 箇所" README.md docs/sweet-ime-gaps.md` (no output), `grep -n simeji README.md docs/sweet-ime-gaps.md`, `grep -n "count\`" docs/public-corpus.md` and `grep -n "^| 2[5-9] " .project/research/DOCS-AUDIT.md`. I also read the recorded tacitype check-docs and check-privacy output in final-gap-1.md.
- **Observed**:
  - #25: README.md:358 says 「依存の sweet-engine（sekkai `dfb66bd`）には `simeji.rs`（…）も」 … no Session.
  - #26 and #28: the 「`simeji.rs` の `Command::new` 3 箇所」 parentheses are gone from README.md and docs/sweet-ime-gaps.md (grep empty).
  - #27: docs/sweet-ime-gaps.md:73-75 opens 「取り込み元の sweet-ime `aff073b` の観察」 and adds that sekkai's sweet-engine has neither `simeji.rs` nor `Session`.
  - #29: docs/public-corpus.md:283-284 states 「測った条件は句読点の扱い `count`（M003 の値。既定の `attach` では … `preedit` 90 / 2・`completed` 84 / 2）で、表の値は `--punct count` で再現する」, with the values unchanged.
  - DOCS-AUDIT.md User rulings rows 25–29 read `| fix-doc | 推奨どおり：5 件とも fix-doc | T005 |` (lines 279–283).
  - Recorded checks: `check-docs: ok` and `check-privacy: すべて ok`.
- **Reference**: sidecar README.md:358, docs/sweet-ime-gaps.md:73-77, docs/public-corpus.md:283-284, .project/research/DOCS-AUDIT.md:279-283, 313-317; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none
