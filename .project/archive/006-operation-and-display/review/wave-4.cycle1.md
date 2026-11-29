# Review — wave 4, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 4

Inspection mode: immutable patch (member sekkai, all four tasks), read with `git show`/`git diff` only in the member bound checkout; coordinator review base `b650999a2c84fdf22ad3979ae273159064ad0b59`. Identities: T007 member landing `73aecdfdb97ad0bb02502f1ec66764524a9dab5d`, `73aecdf^` = `ca7bfb877d5884b20ecffe97c6e6ea07635feb5f` = task `member_base`; coordinator record `2c48f12` (parent `36663f7` = task `base`). T008 member landing `f228a7b6e7faa94023aea6f312af5cf33d16ada0`, `f228a7b^` = `73aecdf` = task `member_base`; record `b0df7dd` (parent `8f46965` = task `base`). T009 member landing `04861e079a839bae2c81d399df0767644b497a3f`, `04861e0^` = `f228a7b` = task `member_base`; record `83a8c92` (parent `c819eb8` = task `base`). T010 member landing `512a2dcc02d398b5532ac60180664083cf42a2cb`, `512a2dc^` = `04861e0` = task `member_base`; record `64c4f15` (parent `5ab8c31` = task `base`). Each coordinator record touches only its task file, and its only removed lines are `status`, `agent` and `base` (replaced by the orchestrator values plus `member_base`); everything else is appended Log. `git diff --stat 5abb6b6 512a2dc -- crates/rule crates/engine crates/zenz` is empty. Verify evidence: the orchestrator isolated Verify per task in each task Log and `.project/build/verify-ledger.jsonl` (ledger rows for commits 73aecdf, f228a7b, 04861e0 and 512a2dc, all `result: pass`, `exit_code: 0`, location `isolate gsd-path-task/tacitype-T00n`), plus the recorded regression Verify of T003 and T004 at T007/T008 and of T004 at T009/T010, all pass. No task or project Verify was re-run. Model outputs printed by the harness are not quoted here.

## T007 — 読点の「，」を held-out E8 の単体テストに足し、候補表示中から入った編集モードの Esc を候補表示中に戻す（Corrections C4）: pass

- ✅ T007/AC1 — `crates/input/tests/comma.rs` adds `fullwidth_comma_is_period_like_only_with_period` (「、」「，」 true under `Comma::Period`, false under `Comma::Attach`) and `fullwidth_comma_key_does_not_enter_the_reading` (`Key::Char('，')` returns false under both comma × both punct settings, empty and non-empty preedit, preedit, commit and `Mode::Normal` unchanged, also after settling). `crates/input/src/lib.rs` adds `pub fn is_period_like(c, comma)` and `period_end` now calls it. The Log records why the no-path form (b) was chosen: the romaji table maps `,` to 「、」 only and `handle` rejects non-ASCII `Key::Char`. Ledger at 73aecdf: comma 8 passed, 0 failed.
- ✅ T007/AC2 — `escape.rs` `e4_edit_from_candidate_returns_to_candidate` (with and without resize, 2nd candidate, add/remove keystrokes and reflected judgments in edit mode, then Escape gives `Mode::Candidate`, equal `candidates()` and `preedit()` with caret 0, no commit, no new judge ticket; the next Escape gives the pre-Convert preedit via `assert_back`). `e4_edit_from_candidate_escape_at_once` is added too. `fn edit_mode_from_candidate_mode` is removed. `edit_mode_after_adding_and_removing_keystrokes` is unchanged. Code: `EditSaved.cand: Option<Box<Cand>>` is stored on candidate-mode BackSpace and restored in `restore_edit`. Ledger: escape 6 passed.
- ✅ T007/AC3 — `edit_mode.rs` `n5_no_transition_loses_the_reading` ok, edit_mode 14 passed. All sekkai-input and sweet-fcitx5 binaries report `test result: ok`, 0 failed, in the ledger at 73aecdf. The member diff touches only `crates/input/src/lib.rs`, `crates/input/tests/comma.rs` and `crates/input/tests/escape.rs`. Regression Verify of T003 and T004 passed (check-privacy `すべて ok`).

Warnings (non-blocking):
- E8 「，」 is pinned on the predicate and on the key path, not on a keystroke that yields 「，」. AC1 allows this because no such path exists without changing `crates/engine` (Scope: out).

Contract violations (blocking):
- none

## T008 — 候補表示中の文字・数字・Space で選んでいる候補を本文に流し、打った文字を preedit の末尾に入れる（Corrections C4 の E6）: pass

- ✅ T008/AC1 — `candidate.rs` `e6_character_flushes_the_selected_candidate` checks `Key::Char('1')`, `Key::Char('k')` and `Key::Space` after selecting 牡蠣. Each key is eaten, `take_commit()` equals the selected candidate, the mode is `Mode::Normal` with `candidates()` `None`, the preedit is the rest of the reading plus the typed character (U+3000 for Space) and passes `assert_well_formed`, and the judge's `fixed` stays empty with no request starting with the flushed reading. `e6_digit_approves_and_goes_to_the_end` is removed. Code: `handle_candidate` Char/Space calls `flush_selected()` and then `type_key(..)`. Ledger at f228a7b: candidate 15 passed.
- ✅ T008/AC2 — `reselected.rs` is rewritten. `e7_reselected_segment_flushes_at_the_approval_and_holds_nothing` checks that the reselected 牡蠣 flushes at the approval and that the later 「かき」 flushes identically with `reselected` true and false. `e7_judged_candidate_is_not_a_reselection` covers the same for the judged pick, and `e7_forgotten_after_commit_all` shows nothing carries over after `commit_all` and `reset`. The `reselected` set passed to `hold_reasons` is now always empty, per INTENT C5. Ledger: reselected 3 passed.
- ✅ T008/AC3 — `forced.rs` `e12_character_and_space_flush_in_candidate_mode_keep_the_log` checks that `left_context` keeps the earlier log plus the flushed candidate for `k`, `1` and Space. `candidate.rs` `e6_convert_after_the_flush_targets_the_rest` checks two things. First, Convert after the flush targets 「を」, not the flushed segment. Second, when the whole preedit was selected, Space leaves only U+3000, Enter commits it, and Convert then passes to the app. `n5_nothing_is_lost` now expects the flushed order. Ledger: forced 7 passed, candidate 15 passed.
- ✅ T008/AC4 — all sekkai-input and sweet-fcitx5 binaries `test result: ok`, 0 failed, in the ledger at f228a7b. The member diff touches only `crates/input/src/lib.rs`, `tests/candidate.rs`, `tests/forced.rs` and `tests/reselected.rs`. The removed `Approved` type was private, so the public interface is unchanged and sweet-fcitx5 compiles. Regression Verify of T003 and T004 passed.

Warnings (non-blocking):
- The task Log's `orchestrator Verify (isolate gsd-path-task/tacitype-T008)` tail is empty. The ledger row for f228a7b carries the full stdout, which is the evidence used here.

Contract violations (blocking):
- none

## T009 — 最初の Ctrl+J で fcitx5 の候補窓が先頭の文節の下に出るように、候補表示中に入った更新でカーソルを強調の区間の先頭へ届ける: pass

- ✅ T009/AC1 — The Log gives the root cause with file:line. GTK 4.22.5 `gtkimcontextwayland.c:834-848` only stores the cursor rect. It is sent only from `notify_im_change` (:143-160) on a `done` whose preedit text differs (:296-320, :309-311), and it lags the idle relayout (`gtktextview.c:3174-3190`). Hyprland `InputMethodPopup.cpp:80-125` places the popup from the text-input cursor box. fcitx5 `waylandimserverv2.cpp:658-706` sends the caret correctly. The Log also has the author-side manual check steps (`WAYLAND_DEBUG=1 … grep -oE` names-only). Accepted as recorded evidence per the brief.
- ✅ T009/AC2 — `engine.cpp` `updateUI` flags the first candidate-mode update: candidates shown now and not before, or shown together with a commit (Ctrl+K/Down). For contexts with the `Preedit` capability it arms a per-context 100 ms one-shot `reanchor` timer, which sends the shown client preedit once empty, then unchanged, then updates the input panel. The covered paths are normal-input Ctrl+J, Henkan, edit-mode Ctrl+J, and Ctrl+K/Down to the next segment. `dbus_harness.py` scene (27) adds the `first Ctrl+J: …` checks. The ledger at 04861e0 shows all of them `ok`, including `shown again after an empty update, caret 0, head highlighted` for every path and `the next candidate is not repeated`, with no FAILED line and `every preedit update: only underline and the leading highlight, no marks: []`. The pre-fix failure is in the Log (5 FAILED on the pre-fix build). It also follows from the diff: `reanchored()` requires an empty update after the head update, and only the new `reanchor` emits one.
- ✅ T009/AC3 — the member diff touches only `crates/fcitx5/cpp/engine.cpp` and `crates/fcitx5/tests/dbus_harness.py`, with no `crates/input`, rule, engine or zenz paths. The ledger at 04861e0 shows the Verify passed: check-nix-output, sweet-fcitx5 tests (config_txt 14, keysym 9, worker 9), harness, and check-privacy (generated) `すべて ok`, including the window-API and `CommonCandidateList`-only checks. Regression Verify of T004 passed.

Warnings (non-blocking):
- The D-Bus scene checks the order of updates only, not where the window appears. SC2's proof is the author's re-check on GNOME Text Editor, KWrite and Firefox, which is left to final review (N6). The Log flags Firefox's reaction to the empty-then-restored preedit as a watch item.

Contract violations (blocking):
- none

## T010 — 手順書に Chromium の text-input-v1 の繋がりの記録欄を足し、XIM の節を fcitx5 の既定 over-the-spot に直し、起動の行と候補窓・変換キー・C4 の記述を直す: pass

- ✅ T010/AC1 — I read `docs/walkthrough.md` at 512a2dc. Every not-installed launch line has the form `setsid -f env … nix shell nixpkgs#… -c …` (lines 204, 206, 208, 243, 252, 273, 296, 315). The doc has no `nix run nixpkgs#` and no `kdePackages.kwrite`. It has `nix shell nixpkgs#kdePackages.kate -c kwrite`, the Firefox line (:208), and the first-Ctrl+J window step (:165, :230). The shared steps (:171, :172, :182) and README follow C4 E6 (the selected candidate flows into the text and the typed character goes to the preedit end) and C4 E4 (Escape returns to candidate mode). Neither 「承認されて preedit に残り」 nor 「文字・数字・Space で承認して打ち続ける」 remains. Orchestrator Verify (isolate) passed, exit 0.
- ✅ T010/AC2 — the record has a required row `text-input-v1 の繋がりの証拠` (:537) with paste slots for the `chrome://version` command line and the `zwp_text_input_manager_v1` protocol output. It states that a Chromium result without this row is not v1 evidence (:246, :537). The section 「## text-input-v1（Chromium）」 gives a names-only launch form that works under `nix shell` (`sh -c 'WAYLAND_DEBUG=1 … | grep -oE …'`, :252).
- ✅ T010/AC3 — 「## XIM」 (:292) states that the fcitx5 default is over-the-spot (`UseOnTheSpot` off) and accepts it as SC5 evidence (C4). The main launch line (:295-296) has no `OnTheSpot`. The optional on-the-spot steps (:309-318) cover `UseOnTheSpot=True`, the fcitx5 restart and the `preeditType: OnTheSpot` launch. The doc warns that OnTheSpot alone gives no IM (:299, :498) and no longer says 「既定の on-the-spot」.
- ✅ T010/AC4 — 「## 候補窓」 (:431) defines 「印」 as the classicui highlight on 選んでいる候補の行. The Henkan rows (:157, :549) use 機械の確認で認める (C4) and limit it to that row. The five section headings are present (:196, :235, :265, :288, :417) and the old ones are gone. The member diff touches only `README.md` and `docs/walkthrough.md`. Regression Verify of T004 passed.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none

## Intent coverage

### SC1 — 状態機械の単体テストが、設計メモ「操作体系」の普段の入力中・候補表示中・編集モード中の表と強制確定の場面の表を一行ずつ固定して通る。表の「案」と未決事項の行は、この INTENT のユーザー裁定（Constraints の「キーの裁定」）のとおりに固定する。: pass
- ✅ The wave 4 rows follow INTENT C4 and C5, and every held-out result is in the ledger at f228a7b (0 failed). Held-out E4 (C4): `escape.rs` 6 passed, including `e4_edit_from_candidate_returns_to_candidate` and `e4_edit_from_candidate_escape_at_once`, with whole-`Preedit` and `candidates()` equality. Held-out E6 (C4): `candidate.rs` `e6_character_flushes_the_selected_candidate` ok. Held-out E7 (C5): `reselected.rs` 3 passed. Held-out E8: `comma.rs` 8 passed, including both 「，」 tests; `config_txt.rs` `e8_invalid_comma_falls_back_to_attach_with_one_warning` ok; harness `comma = both: one line: 1` ok. Held-out E2 and E3 still pass: `e2_cycling_wraps_at_both_ends`, `e3_resize_ends_change_nothing`. E10 (C4): keysym `henkan_converts_and_no_longer_switches_on` ok and harness `empty preedit: Henkan not eaten` ok. E12: `e12_character_and_space_flush_in_candidate_mode_keep_the_log` ok. N5 (judgment) is checked against its Detail: `n5_nothing_is_lost` (flushed order) and `n5_no_transition_loses_the_reading` are ok. In T008's whole-preedit Space case, the candidate flushes and U+3000 stays in the preedit, then Enter commits it (`e6_convert_after_the_flush_targets_the_rest`). E1 does not apply, because the preedit was not empty when Space arrived, and E6 puts the Space in the preedit. T009's empty client preedit is sent and restored inside one `reanchor` call, so no key is handled in between. The machine state, caret and formats are untouched, and harness `the preedit kept` is ok, so E1's empty-preedit row is never triggered and nothing is lost. N7: every existing sekkai-input and fcitx5 test and the existing D-Bus scenes pass. rule, engine and zenz are unchanged since 5abb6b6.

### SC2 — text-input-v3 のアプリで、手順を書いた確認に沿って、普段の入力・候補表示中・編集モード・強制確定の場面の各キーが表どおりに動き、候補表示中は fcitx5 の候補窓に範囲と候補が出る。: pass
- ✅ Wave scope for P002: T009 resends the client preedit on the first candidate-mode update so that a GTK text-input-v3 client resends its cursor rectangle at the head. The harness `first Ctrl+J:` checks are ok on every entry path, and the format check is `[]`. T010 adds walkthrough step 3 「最初の Ctrl+J の候補窓の位置」 (:230), the record row (:542), and corrected KWrite and Firefox launch lines. E16: all three apps are listed. N6 (judgment): the harness is supporting evidence only. The doc keeps the hand walkthrough as the proof, and the author's re-check on GNOME Text Editor, KWrite and Firefox is left to final review (PLAN 「Wave 4 の作者の再確認」 1).

### SC3 — text-input-v1 のアプリで、手順を書いた確認に沿って、同じ各キーが表どおりに動き、候補窓に範囲と候補が出る。: pass
- ✅ Wave scope for P003 (E18, C4 「後で確かめて記録する」): T010 adds the required `text-input-v1 の繋がりの証拠` record row and the names-only Chromium launch under `nix shell`, and states that a Chromium result without the row is not v1 evidence. N6: the author's Chromium record is left to final review.

### SC5 — XIM のアプリで、手順を書いた確認に沿って、各キーが表どおりに動き、区間ごとの下線と先頭の強調が見え、候補窓が出る。: pass
- ✅ Wave scope for P004 (E20, C4 「over-the-spot を証拠に認める」): 「## XIM」 now names over-the-spot as the fcitx5 default and as the SC5 evidence. The main launch line no longer uses OnTheSpot, on-the-spot is an optional procedure, and the NEEDS-USER handling for undrawn formats is kept. N6: the author's re-check of the changed candidate-mode rows is left to final review.

## Fixed since last cycle

- none (cycle 1)

## Summary for orchestrator

- blocked findings: none. P001 (T007), P002 (T008 for E6, T009 for the window anchor, E10 by C4 plus T010), P003 (T010) and P004 (T010) are each addressed along their Fix direction at member 512a2dc.
- repeat offenders: none
- warnings worth a human eye: SC2, SC3 and SC5 still need the author's on-machine re-check at final review (N6). Watch Firefox's reaction to T009's 100 ms empty-then-restored preedit and note any flicker. The 「，」 half of E8 is pinned on `is_period_like` and on the key path, because no keystroke yields 「，」.
