# Patch Findings

Reviewed HEAD: 46adb0c287b762e9f252110cc13392cff0963b72
State: ship/blocked

## Findings

### P001 — held-out E8 の「，」と E4 の候補表示中からの編集の戻り先

- **Source**: `.project/review/FINAL.md`
- **Locator**: SC1
- **Evidence**: insufficient spec evidence: E8 — the held-out test crates/input/tests/comma.rs does not exercise 「，」 under `comma = period`, so that half of E8 rests on code reading only. Also: E4 on the candidate-to-edit path is fixed by `edit_mode_from_candidate_mode` to a pre-Convert restore, which differs from E4's literal text (the preedit just before BackSpace). This needs a user ruling (NEEDS-USER) or an INTENT correction.
- **Fix direction**: Add a 「，」 case to crates/input/tests/comma.rs (`comma = period` decides up to 「，」 and flushes on the next key; `attach` attaches it). For E4, ask the user whether Esc from an edit mode opened in candidate mode returns to the pre-BackSpace preedit (with the chosen candidate) or to the pre-Convert preedit. Then record the ruling through `$gsd-path-define` Corrections, and align `edit_mode_from_candidate_mode` and lib.rs with it.

### P002 — 最初の Ctrl+J で候補窓が先頭の文節の下に出ない（text-input-v3）

- **Source**: `.project/review/FINAL.md`
- **Locator**: SC2
- **Evidence**: On text-input-v3 (GNOME Text Editor), the first Ctrl+J places the fcitx5 candidate window at the right of the preedit end instead of under the leading (HighLight) segment. Only after a full cycle does it move under 「きょうは」. So the settled display decision (caret at the start of the HighLight span, SYNTHESIS 表示) does not reach the app on entry to candidate mode, and the author recorded walkthrough step 3 as ng. Also unresolved: E10 Henkan was not observed by hand (no Japanese keyboard), so a NEEDS-USER ruling is needed on whether the machine evidence suffices. The user ruling 「その候補まで流す」 changes E6 and is a pending INTENT correction, not yet applied.
- **Fix direction**: Find out why the first candidate-mode update does not move the app's cursor rectangle. Sekkai sends caret 0, but the preedit text is probably unchanged from normal input, so the client or the frontend may not re-send the cursor. Check this through the fcitx5 Wayland frontend and the GTK4 text-input-v3 path, then make the first Ctrl+J update deliver the caret at the span start: for example, ensure a preedit update that the client re-anchors on, or re-send after the caret change. Then re-run walkthrough step 3 on GNOME Text Editor, KWrite and Firefox. Apply the E6 change through `$gsd-path-define` Corrections before patch planning, since it changes the table row and `e6_digit_approves_and_goes_to_the_end`. Ask the user to rule on E10 (Henkan observed later on a JIS keyboard, or machine evidence accepted).

### P003 — Chromium の text-input-v1 の繋がりの記録がない

- **Source**: `.project/review/FINAL.md`
- **Locator**: SC3
- **Evidence**: NEEDS-USER: E18 — the record does not confirm that Chromium connected over text-input-v1 (the chrome://version or `tiproto` result was not reported). Only the launch flags are recorded, so 「Chromium ok」 cannot be attributed to the v1 path. E10 Henkan was not observed by hand.
- **Fix direction**: In the re-check after the patch, have the author record the chrome://version command line or the `tiproto` / `fcitx5 -rd` evidence of `zwp_text_input_manager_v1` in the walkthrough record, and re-run the shared steps there. Get a user ruling on E10 (Henkan by hand or machine evidence accepted).

### P004 — XIM の on-the-spot の前提（E20）と手順書の起動の行

- **Source**: `.project/review/FINAL.md`
- **Locator**: SC5
- **Evidence**: NEEDS-USER: E20 — the XIM path was observed only in over-the-spot, which is the actual fcitx5 default. The on-the-spot style that E20 names was not exercised, and E20's premise that on-the-spot is fcitx5's default appears to be wrong. Per E20 and the Surface contract error state, this needs a user ruling, which no one has given yet. E10 Henkan was not observed by hand. Walkthrough doc defect: the OnTheSpot launch line yields no IM under the fcitx5 defaults.
- **Fix direction**: Ask the user to rule on one of two options. Either accept over-the-spot (fcitx5 default) as SC5's evidence and correct E20 through `$gsd-path-define` Corrections, or exercise on-the-spot with `UseOnTheSpot=True` in xim.conf and record it. Fix docs/walkthrough.md's XIM section to match: launch line, default-style statement and how to enable on-the-spot. Rule on E10.
