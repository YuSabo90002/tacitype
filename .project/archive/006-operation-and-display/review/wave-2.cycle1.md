# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch (member sekkai, T003 and T004) and coordinator landing objects (T005), read with `git show`/`git diff` only; review base `a20a2a5d1616d0866d41c6e411f03d679a6ec906`. Identities: T003 member landing `59307d200bddea03f975d36c4eee851eeee44414`, `59307d2^` = `6c0ff75149772e00dac2a3e41f883baed8b40871` = task `member_base`; coordinator record `b4538fc` touches only the T003 task file (orchestrator fields and Log), its parent `520ac8e` differs from task `base` `696ba77` only by the T005 landing (README.md, docs, T005 task file), so the T003 contract body is unchanged. T004 member landing `ca7bfb877d5884b20ecffe97c6e6ea07635feb5f`, `ca7bfb8^` = `59307d2` = task `member_base`; coordinator record `6395e80` (parent `1584597` = task `base`) touches only the T004 task file (status, agent, base, member_base, Log); `supersedes: [T001, T002]` and the appended `check-privacy-test.sh` Verify step came in `1584597` by the user ruling recorded in STATE.md Log and the T004 Log ("T004 が T001・T002 を引き継ぐ (recommended)"). T005 landing `520ac8e42608e838878d54ad47fddfbeaf51290a`, `520ac8e^` = `696ba7781fbe5558f4ee2e1712c0a4bdf10eb3b2` = task `base`; it changes README.md, docs/public-corpus.md, docs/sweet-ime-gaps.md and the T005 task file only. `git diff --stat 5abb6b6 ca7bfb8 -- crates/rule crates/engine crates/zenz` is empty (rule, engine and zenz unchanged across all of M006 so far). Verify evidence: orchestrator isolated Verify per task as recorded in `.project/build/verify-ledger.jsonl` and each task Log (`isolate gsd-path-task/tacitype-T003` base 6c0ff75 exit 0, 23 `test result: ok` lines, 0 failed: edit_mode 14, escape 5, preedit_limit 5, period 4, keys 6, candidate 14, forced 6, reselected 5, config_txt 11, keysym 9, worker 9; `isolate gsd-path-task/tacitype-T004` base 59307d2 exit 0, 44 `test result: ok` lines, 0 failed: comma 6, config_txt 14, edit_mode 14, escape 5, preedit_limit 5, candidate 14, reselected 5, D-Bus harness `ALL PASSED` with the final format check `[]`, `check-nix-output: ok`, check-privacy `すべて ok`, check-privacy-test `31 件すべて期待どおり`; `sidecar gsd-path-verify/task-t005-verify` base 696ba77 exit 0, doc tests 5 + 6 + 4 ok, `check-docs: ok`, check-privacy `すべて ok`). No task or project Verify was re-run. Model outputs printed by the harness are not quoted here.

## T003 — sekkai の状態機械に編集モードを足し、BackSpace でローマ字に戻す行・Esc の戻し・preedit の上限 4000 バイトを表どおりに固定する: pass

- ✅ T003/AC1 — `edit_mode.rs` `backspace_on_a_decided_end_opens_edit_mode` (last segment becomes the only `Romaji` span, nothing committed, caret = text length, `Mode::Edit`), `backspace_on_a_reading_or_romaji_removes_a_keystroke` (trailing romaji, a pending last segment, and an unjudged reading each lose one keystroke and stay `Mode::Normal`), `backspace_in_candidate_mode_edits_the_range` (selected range, also a grown range, becomes romaji with the caret at its end); `period.rs` test renamed `backspace_after_period_edits_the_last_segment` asserts edit mode on the last segment with the period keystroke inside it, then BackSpace removes the period and the forcing is gone; recorded edit_mode 14 passed, period 4 passed.
- ✅ T003/AC2 — `keys_go_in_at_the_caret` (char and Space at the caret, BackSpace left of the caret, Left/Right one keystroke, a judgment in edit mode flushes nothing), `backspace_at_the_segment_start` (previous segment's last keystroke; eaten no-op at the preedit start), `moving_across_segments` (crossing re-requests a judgment with `fixed` pinning the other segments; Right past the end gives `Mode::Normal`, nothing flushed), `left_past_the_start_flushes_everything` (returns false, commit arrives, next ticket `left_context` is empty), `enter_returns_to_normal_input` (eaten, nothing flushed), `convert_ends_the_edit_with_candidates` (`Mode::Candidate`, first segment `Selected`), `judgment_in_edit_mode_flushes_nothing` (hold 1 still flushes nothing in edit mode); recorded edit_mode 14 passed.
- ✅ T003/AC3 — `escape.rs` (held-out E4): `candidate_mode_after_cycling_and_resizing` (Convert, cycle, Right, Left, Left, Up, then Escape gives the exact pre-Convert `Preedit` in `Mode::Normal`, nothing flushed), `edit_mode_after_adding_and_removing_keystrokes` (inserts, deletes, moves across segments, then Escape gives the exact pre-BackSpace `Preedit`; also Escape before any judgment), `edit_mode_keeps_held_segments_and_romaji`, `normal_input_escape_flushes_everything` (Escape with a preedit returns false and flushes everything); recorded escape 5 passed.
- ✅ T003/AC4 — `support/mod.rs` `assert_well_formed` now checks that the spans joined equal the text, that kinds are only Decided/Pending/Romaji/Selected, the caret is inside or at an edge of the edited `Romaji` span, at most two `Romaji` spans, and no marker; `assert_mode_well_formed` adds per-mode caret rules; `edit_mode.rs` `check` asserts no ASCII letters outside `Romaji` spans and `e14_every_scene_is_well_formed` runs it before and after every judgment over a 20-key walk, also asserting exactly one `Romaji` span in edit mode; recorded edit_mode 14 passed.
- ✅ T003/AC5 — `preedit_limit.rs` (held-out E11): `the_limit_is_4000_bytes`, `long_input_judged_stays_under_the_limit_and_loses_nothing` and `long_input_unjudged_stays_under_the_limit_and_loses_nothing` (at every keystroke preedit ≤ 4000 bytes and flushed + preedit equals what was typed), `a_long_sentence_up_to_the_period_is_shown_whole` (1300 kana + 。 under the limit, nothing flushes, all shown), `edit_mode_and_the_limit` (edit ends first, then the left flushes, nothing lost); `lib.rs` `PREEDIT_MAX_BYTES: usize = 4000`, `enforce_limit` after every handle/apply, module notes updated for the N3 exception; recorded preedit_limit 5 passed.
- ✅ T003/AC6 — `n5_no_transition_loses_the_reading` replays every prefix of a 20-key path through edit, candidate, Escape, Approve, Down and checks flushed + `commit_all` equals the typed reading, plus a mixed-surface run; existing input tests and T001 tests pass in the same isolate (candidate 14, forced 6, reselected 5, keys 6, punct 5, reload 3, stable_k 5, stale 2); diff touches only `crates/input` (`git show --stat 59307d2`), sweet-fcitx5 config_txt 11, keysym 9, worker 9 passed.
- ✅ T003/IF1 — section header; the items below hold at the landing.
- ✅ T003/IF2, T003/IF3 — `Key` values and `handle` signature unchanged from T001; edit-mode `Left` past the start returns false with the commit in `take_commit` (`left_past_the_start_flushes_everything`).
- ✅ T003/IF4 — `mode()` returns `Mode::Edit` when `self.edit` is set (`lib.rs` `mode`); only T003's BackSpace rows enter it.
- ✅ T003/IF5 — `SpanKind::Selected` still only for the candidate target; edit mode has no `Selected` span (`assert_mode_well_formed`).
- ✅ T003/IF6 — `preedit()` sets the caret to `text.len() + (e.caret - e.ks)` inside the edited `Romaji` span in edit mode, 0 in candidate mode, the end otherwise.
- ✅ T003/IF7, T003/IF8 — `Candidates`/`candidates()`/`select_candidate()` unchanged; `candidates()` is `None` in edit mode (`backspace_in_candidate_mode_edits_the_range`).
- ✅ T003/IF9 — `judge_ticket` passes `edit_fixed(e)` in edit mode and `fixed_spans()` otherwise (`moving_across_segments` asserts the fixed list).
- ✅ T003/IF10 — `commit_all` drops the edited segment's judged segs so it flushes as the kana of its keystrokes, clears `cand` and the log; `reset` calls `commit_all`; edit-mode judgments flush nothing (`judgment_in_edit_mode_flushes_nothing`).
- ✅ T003/IF11 — the diff changes no existing `pub fn` signature of `InputConfig`, `new`, `with_config`, `config`, `set_config`, `judge_ticket`, `apply_judgment`, `preedit`, `take_commit`, `is_active`; no new `unwrap()`/`expect(` lines in `crates/input/src` or `crates/fcitx5/src` across `6c0ff75..ca7bfb8`.

Warnings (non-blocking):
- Coder choice (PLAN Approach leaves the display to the coder): a table row across a segment boundary widens the edited range to the nearest clean keystroke cut, so for `ki|tte` the romaji span holds a keystroke of the previous segment and that segment's rest shows as hiragana (`a_row_across_the_boundary_keeps_every_keystroke`). No keystroke is lost (N5); SC7's "only the segment at the caret" is met in the widened sense only.
- Coder choice: Escape in edit mode entered from candidate mode returns to the pre-Convert state in normal input (`edit_mode_from_candidate_mode`). This is one reasonable reading of E4 ("入る前の状態にそのまま戻す … 普段の入力に戻る"); the candidate chosen before BackSpace is not kept. E4 could be tightened on this path.
- Coder choice per PLAN 「計画上の解釈」: BackSpace right after a period now opens edit mode instead of undoing the forcing; matches the plan reading and the INTENT Risks exception to N7.
- The `joined == text` check in `assert_well_formed` cannot fail because `preedit()` builds text from the spans; the checks that can fail are the kinds, marks and romaji placement.

Contract violations (blocking):
- none

## T004 — 読点の設定 comma = attach|period を状態機械と config.txt に通し、D-Bus の確認に編集モード・強制確定・読点・長い文の場面を足し、手順書を 4 つの経路に分けて書き直す: pass

- ✅ T004/AC1 — held-out E8: `comma.rs` `default_is_attach_and_parse_takes_only_the_two_values`, `period_decides_up_to_the_comma_and_the_next_key_flushes` (with `Punct::Attach` and `Punct::Count`: all spans Decided after 「、」, nothing flushed, next key flushes up to the comma), `period_space_after_the_comma_flushes`, `attach_keeps_the_m005_handling` (attached to the preceding segment, nothing flushed), `count_with_attach_does_not_force_the_comma`, `set_config_switches_the_comma_handling`; `config_txt.rs` `e8_comma_reads_period_and_attach`, `e8_invalid_comma_falls_back_to_attach_with_one_warning` (exactly one warning naming line and key, other keys keep written values), `e8_default_summary_has_comma_right_after_punct`, plus `comma` rows in the E6 invalid-value table; recorded comma 6 passed, config_txt 14 passed.
- ✅ T004/AC2 — `Settings::default().summary()` equals the Approach string (`e8_default_summary_has_comma_right_after_punct`); D-Bus `ok   no config.txt: one line of the defaults` with `punct = attach, comma = attach` in the logged line; the M005 config.txt scenes (`hold = 1`, `stable_k = 50`, unknown key, `hold = 9`, E6, E8 reload, `zenz_model = small`) all `ok`.
- ✅ T004/AC3 — D-Bus output: edit-mode scene (`edit: BackSpace eaten`, `the end of the preedit is ASCII romaji`, `caret at the end`, `Left moves the caret one keystroke`, `Escape goes back to the preedit before BackSpace`, `Enter commits nothing`, `Ctrl+J highlights the first span only`, `left past the start commits everything`), forced commit (`Ctrl+K in normal input: commit arrives`/`preedit remains`, Home/End/Tab/Escape not eaten and everything committed), comma (period/attach/both all `ok`), long sentence (`shown after every key, nothing committed before the period`, `Return commits the whole preedit shown`), and the final `every preedit update: only underline and the leading highlight, no marks: []`, then `ALL PASSED`.
- ✅ T004/AC4 — `docs/walkthrough.md` at `ca7bfb8` has `## text-input-v3（GTK4・Qt 6・Firefox）` with launch lines for GNOME Text Editor, KWrite (Qt 6) and Firefox without `GTK_IM_MODULE`/`QT_IM_MODULE`, the `tiproto` protocol check, the shared steps 1–8 (E1; candidate mode with E2, E3, E4, E6, E9; edit mode; moving keys, click, focus and left context E12; long sentence E11), the E16 handling of missing apps or undrawn formats, and the per-path record table.
- ✅ T004/AC5 — `## text-input-v1（Chromium）` has the Chromium launch line with `--enable-wayland-ime --wayland-text-input-version=1`, the E18 check (`chrome://version` and `zwp_text_input_manager_v1` via `tiproto`), the same shared steps and the record table.
- ✅ T004/AC6 — `## IM モジュール` has the `GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx mousepad` line, telling decided from pending by surface and per-span underline and not by colour (E19, N4), the step that only the first span is highlighted in candidate mode, and the record table (with the E19 row).
- ✅ T004/AC7 — `## XIM` has the xterm line with `XMODIFIERS=@im=fcitx` and `preeditType: OnTheSpot`, the on-the-spot check (`xim.conf` `UseOnTheSpot` and where the preedit is drawn), the shared steps, the underline/highlight/candidate-window step, the E20 NEEDS-USER handling, and the record table; `grep -E '^## (Hyprland（text-input-v3）|X11)$'` finds nothing and `## 候補窓` remains (headings at lines 187, 221, 248, 271, 388).
- ✅ T004/AC8 — README `## 現在の状態` lists candidate mode, edit mode, forced commit, the candidate window and `comma = attach|period`, and the "まだできないもの（後のマイルストーン）" list no longer names candidates, edit mode or forced commit; rule/engine/zenz diff empty; recorded workspace tests 44 ok lines, `check-nix-output: ok`, check-privacy `すべて ok`, check-privacy-test 31 ok.
- ✅ T004/IF1 — section header for the D-Bus observation interface.
- ✅ T004/IF2, T004/IF3, T004/IF4 — used as defined by T002: the new scenes send `CTRL`/`KEYSYMS` keys through `key()`, read `state["cursor"]`, `"spans"`, `"candidates"`, `"aux_down"`, and the single final `format_violations` check covers them (D-Bus output above).
- ✅ T004/IF5 — section header for the keysym table.
- ✅ T004/IF6, T004/IF7, T004/IF8 — `crates/fcitx5/src/keysym.rs` is not in the T004 diff; the harness and walkthrough send Ctrl+J, Ctrl+K, Henkan, Escape, arrows, Home, End and Tab per that table; keysym 9 passed.

Warnings (non-blocking):
- E12 by hand: the walkthrough step 7 says the left context is not shown on screen or in logs and points to the unit tests, so the PLAN walkthrough line "前の確定文が左の文脈として使われていないことを … 見る" is reduced to "nothing lost, earlier text untouched" plus a non-gating observation. SC8 is held by unit tests (wave 1); final review should accept or rule on this.
- The full-width comma 「，」 under `comma = period` is handled in `period_end` but has no test; the tests type `,` which yields 「、」.
- `crates/fcitx5/tests/run-dbus-harness.sh` is in `files` but was not changed (allowed).

Contract violations (blocking):
- none

## T005 — tacitype の文書の古い記述 DOCS-AUDIT: pass

- ✅ T005/AC1 — `git show 520ac8e -- README.md`: both old strings removed; the 「通信について」 paragraph now says the dependency sweet-engine (sekkai `dfb66bd`) has neither `simeji.rs` nor `Session`, noting the source sweet-ime `aff073b` had them (DOCS-AUDIT #25 suggested action), and the check-5 parenthesis is gone (#26).
- ✅ T005/AC2 — docs/sweet-ime-gaps.md: the simeji paragraph now opens 「取り込み元の sweet-ime `aff073b` の観察」 and adds that sekkai (rev `dfb66bd`) sweet-engine has neither `simeji.rs` nor `Session`, so the path does not exist (#27); the 「この `simeji.rs` の `Command::new` 3 箇所も許可リストの 1 行」 parenthesis is removed while the check-5 description stays (#28).
- ✅ T005/AC3 — docs/public-corpus.md: a sentence before the samples table states measurement under `count` (M003) and that the default `attach` gives `preedit` 90 / 2 and `completed` 84 / 2, reproducible with `--punct count`; the diff adds two lines only, the table rows are unchanged (#29).
- ✅ T005/AC4 — recorded sidecar Verify exit 0: counting_doc, public_corpus_doc, right_reading_doc ok, `check-docs: ok`, check-privacy `すべて ok`; DOCS-AUDIT.md User rulings rows 25–29 read `| fix-doc | 推奨どおり：5 件とも fix-doc | T005 |` (lines 279–283); the landing diff is the three docs plus the task file.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none

## Intent coverage

### SC1 — 状態機械の単体テストが、設計メモ「操作体系」の普段の入力中・候補表示中・編集モード中の表と強制確定の場面の表を一行ずつ固定して通る。表の「案」と未決事項の行は、この INTENT のユーザー裁定（Constraints の「キーの裁定」）のとおりに固定する。: pass
- ✅ Wave 2 adds the remaining rows: the normal-input and candidate-mode BackSpace rows and the whole edit-mode table (E5) in `edit_mode.rs` (14 passed), held-out E4 in `escape.rs` (5 passed), held-out E8 in `comma.rs` (6 passed) and `config_txt.rs` (14 passed); wave-1 rows and held-out E2, E3, E6 (`candidate.rs` 14 passed) and E7 (`reselected.rs` 5 passed) keep passing at `ca7bfb8`. E1, E9, E10 rows stay in `forced.rs` (6 passed) and keysym (9 passed). N5 (judgment): `n5_no_transition_loses_the_reading` keeps the reading in preedit or flushed text after every transition prefix, and the E4 tests compare the whole `Preedit` for an exact restore. N7: every pre-existing sekkai-input and fcitx5 test and the existing D-Bus scenes pass; the one rewritten period test is the INTENT Risks exception.

### SC2 — text-input-v3 のアプリで、手順を書いた確認に沿って、普段の入力・候補表示中・編集モード・強制確定の場面の各キーが表どおりに動き、候補表示中は fcitx5 の候補窓に範囲と候補が出る。: pass
- ✅ Wave scope: `docs/walkthrough.md` section 「## text-input-v3（GTK4・Qt 6・Firefox）」 has launch lines for the three E16 apps, the protocol check, the shared steps 1–8 covering every key row and the candidate window, and a per-app record table with ok/ng rows; E16's missing-app rule is written into both the section and the record rules. N6 (judgment): the doc says machine checks do not replace this walkthrough and that the SC evidence is the author's record. The author's on-machine record is left to final review as PLAN states.

### SC3 — text-input-v1 のアプリで、手順を書いた確認に沿って、同じ各キーが表どおりに動き、候補窓に範囲と候補が出る。: pass
- ✅ Wave scope: section 「## text-input-v1（Chromium）」 has the Chromium launch line, the E18 check (`chrome://version` arguments and `zwp_text_input_manager_v1`), the same shared steps 1–8, and the record table; the author's on-machine record is left to final review.

### SC4 — IM モジュールのアプリで、手順を書いた確認に沿って、決定済み（漢字かな交じり・下線）と保留中（ひらがな・下線）が区別して見え、候補表示中は先頭の文節だけが強調される。: pass
- ✅ Wave scope: section 「## IM モジュール」 has the mousepad launch line, the E19 steps (surface and per-span underline, not colour), the first-span highlight step, and the record table with the E19 row; the author's on-machine record is left to final review.

### SC5 — XIM のアプリで、手順を書いた確認に沿って、各キーが表どおりに動き、区間ごとの下線と先頭の強調が見え、候補窓が出る。: pass
- ✅ Wave scope: section 「## XIM」 has the xterm on-the-spot launch line, the E20 check and its NEEDS-USER handling, the shared steps, the underline/highlight/candidate-window step, and the record table; the author's on-machine record is left to final review.

### SC7 — どの経路の確認でも、編集モードではカーソルのある文節だけがローマ字で出て、preedit に印の文字も色も入らない（調べる範囲と合格の条件は E14）。保留が句点まで延びる長い文でも preedit が表示される。: pass
- ✅ E14 over its search space: unit side, `assert_well_formed`/`assert_mode_well_formed` (kinds limited to Decided/Pending/Romaji/Selected, no markers, romaji only in the edited segment) run across the candidate, edit, escape, forced, comma and limit scenes; D-Bus side, every preedit update through all scenes including the new edit, forced, comma and long-sentence ones gives `format_violations` = `[]` (only underline and the leading highlight). Result counted as absent: zero extra characters or formats; met. N4/N10: no marker or colour. Held-out E11: `preedit_limit.rs` 5 passed (≤ 4000 bytes, nothing lost, a long sentence under the limit shown whole); D-Bus long sentence `ok` up to the period. The per-path visual record is left to final review.

### SC9 — tacitype の文書が DOCS-AUDIT #25〜#29 の推奨どおりに直り、tacitype の check-docs と秘匿検査が通る。#25〜#29 の行には、取り込んだ task の id が入っている。: pass
- ✅ T005 landing `520ac8e` applies each Suggested action of DOCS-AUDIT #25–#29 (README.md, docs/sweet-ime-gaps.md, docs/public-corpus.md, values unchanged); recorded `check-docs: ok` and check-privacy `すべて ok`; User rulings rows 25–29 carry `T005`. E17 and N8 are dismissed in INTENT.

## Fixed since last cycle

- none (cycle 1)

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T003 Esc from candidate→edit returns to the pre-Ctrl+J state (one reading of E4); boundary-crossing romaji widens the edited range; the hand walkthrough cannot observe E12's left context (unit tests hold SC8); 「，」 under `comma = period` is untested; SC2–SC5 still need the author's per-path records at final review (N6).
