# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Scanned: 2026-11-29 (coordinator tacitype at b1530a0afee683b7fdb50ab35c8cab45698081f0; member sekkai read-only at 5abb6b6583708e200ab174809c82f4cdd9839094 via `git -C /home/yuta/Documents/sekkai show|grep|ls-tree 5abb6b6`)
Checks run: all sekkai commands in a disposable `git clone --no-local` of /home/yuta/Documents/sekkai checked out at 5abb6b6 under the session scratchpad (`m006-inspect-sekkai`); no tacitype project command was run (M006 scope is sekkai-only; tacitype facts are static). (1) `CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --offline -p sekkai-input` → 36/36 pass (11 test binaries: counting 2, flush_rule 3, keys 6, pending_romaji 3, period 4, punct 5, reload 3, short_sentence 3, stable_k 5, stale 2, lib 0). (2) `CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --offline --manifest-path crates/fcitx5/Cargo.toml --lib --test config_txt` → 12/12 pass (keysym::tests::maps_m001_keys 1, config_txt 11); `tests/worker.rs` not run. (3) `nix build --no-link --print-out-paths .#default` → /nix/store/p4gb392jblvrm349mdn06r8cj2syd34q-sekkai-0.1.0 (already in store, no fetch). (4) `CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh <that out>` (private dbus-run-session fcitx5 with wayland/waylandim/xim/kimpanel/notificationitem/classicui disabled; author's desktop fcitx5 untouched) → exit 0, 41 `ok`, 0 `FAIL`, "ALL PASSED"; finding line: keystroke→last preedit update median 0 ms, p95 54 ms over 367 keys. Output file sha256 d6c729e2f4ef88080664beac07d6f6eabd82113e094c91b2d4e48c88832e95d1, deleted after counting (contained committed sample text; not quoted). No corpus, input log, or ~/.cache/tacitype was read.

## Map

- **Stack**: Coordinator tacitype: Rust edition 2024, rust-version 1.88, single crate `tacitype` (lib + bin), depends on `sekkai-rule`, `sweet-engine`, `sweet-zenz` pinned by git rev `dfb66bd871aa767620ce422e3573b4bc5e11c463` of YuSabo90002/sekkai, plus sudachi.rs rev 5de0410, plotters =0.3.7, clap 4, serde/serde_json, toml 0.8 (Cargo.toml:18-28); Nix flake devShell (flake.nix). Member sekkai at 5abb6b6: Rust workspace with crates `cli`, `dictc`, `engine` (package sweet-engine), `fcitx5` (package sweet-fcitx5, Rust staticlib + C++ addon via CMake), `input` (sekkai-input), `rule` (sekkai-rule), `zenz` (sweet-zenz); Nix flake builds the fcitx5 addon plus zenz-v3.1-xsmall and -small (`git ls-tree 5abb6b6`, crates/fcitx5/CMakeLists.txt, nix/package.nix).
- **Entry points**: sekkai runtime = fcitx5 addon `sekkai.so`: C++ `SweetEngine::keyEvent` (crates/fcitx5/cpp/engine.cpp:74-112) → C ABI `sweet_process_key` (crates/fcitx5/src/ffi.rs:64) → `SweetContext::process_key` (crates/fcitx5/src/lib.rs:281-307) → `keysym::translate` (crates/fcitx5/src/keysym.rs:29-49) → `InputMachine::handle` (crates/input/src/lib.rs:211-250). Judgments come back on the worker thread → `onLiveReady` → EventDispatcher → `sweet_apply_live` → `InputMachine::apply_judgment` (engine.cpp:151-169, lib.rs:333-351, input/src/lib.rs:336-399). tacitype entry = `tacitype` CLI (src/main.rs, src/cli.rs; subcommands sim/eval/prep/learn per tests/*_cli.rs).
- **Architecture**: sekkai-input `InputMachine` holds keystrokes (`keys`) as the source of truth, recomputes kana reading via `sweet_engine::romaji::Composer`, keeps judged `segs` (start,end,reading,surface,decided) for a prefix of the reading, and flushes left-to-right only on (a) a reflected judgment meeting `hold_reasons`+`flush_count`, (b) the keystroke after a period, (c) Enter/commit_all/reset (input/src/lib.rs:9-19). It never calls the judge: `judge_ticket` → worker → `apply_judgment`, stale generations dropped (lib.rs:322-341). The fcitx5 crate snapshots commit/preedit/spans/candidates into C strings (lib.rs:372-386); the C++ side renders preedit as `fcitx::Text` and an (always empty) `CommonCandidateList` (engine.cpp:195-256). sekkai-rule `Engine::judge` produces `Response.segments: Vec<SegmentView>` each with `candidates: Vec<SpanCandidate>` (overlapping spans from all n-best, boundaries may differ) and accepts `Request.fixed: &[FixedSpan]` for boundary/surface pinning (crates/rule/src/engine.rs:28-68, 320-420; crates/rule/src/logic.rs:58-77, 313-324).
- **Conventions**: Doc comments cite milestone/criterion ids of the sekkai-local numbering (`sekkai M001 SC4`, `sekkai M005 E8`), not tacitype program ids; tests are integration tests per behaviour file in `crates/input/tests/*.rs` with a shared mock judge (`tests/support/mod.rs`) and names stating the behaviour (`backspace_removes_the_last_keystroke`); errors in the C ABI are swallowed through `guard(..)` (ffi.rs); stderr prints only paths/settings, never typed text (lib.rs:29-32); commit subjects `T###: <Japanese summary>` on member, `build:/ship:/integrate:` on coordinator (git log); privacy check `scripts/check-privacy.sh` (5 checks) is binding and forbids `surroundingText`/`deleteSurroundingText`, file-write APIs and `with_user_dict`/`correct_with_gain`/`ZenzReranker` in crates/fcitx5, crates/input, crates/rule (check-privacy.sh:24-35).
- **Maturity**: The implicit-commit skeleton runs end-to-end through a private fcitx5 D-Bus (harness 41/41). State machine covers only 4 keys (Char, Space, Enter, Backspace). Candidate-list plumbing in C++/C ABI is inherited from sweet-ime and is dead: snapshot always clears it, `sweet_select_candidate` is a no-op. No edit mode, no candidate mode, no Ctrl/arrow/Esc semantics. Human walkthrough (docs/walkthrough.md) covers Hyprland text-input-v3 (GNOME Text Editor) and X11 (xterm XIM / mousepad IM module) for M001-level behaviour only.
- **Recent activity**: tacitype last 25 commits (2026-11-29) are all M005 (shared rule crate pin, counting gold/eng/stable:K, punct, config.txt, ship/integrate). sekkai history is 13 commits: e9c02ca import of sweet-ime v0.8.6 → M004 T001-T006 (skeleton, input machine, privacy check) → M005 T001/T004/T005/T007 (punct attach, stable K, small model, config.txt reload) → 5abb6b6 integrate.

## Finding: The input machine knows only four keys; every M006 operation-table key beyond them is absent

- **Claim**: `sekkai_input::Key` is `Char(char) | Space | Enter | Backspace` (crates/input/src/lib.rs:72-79); there is no candidate state, edit-mode state, cursor inside the preedit, Esc, arrows, Home/End/Tab, Ctrl+J/Ctrl+K or Henkan in the machine. Existing vs table: 普段の入力中 — 文字=末尾 exists (lib.rs:215-231, tests keys.rs `char_goes_to_the_end`); Enter=全部流して改行 exists (lib.rs:233-238 returns false so app gets Return; keys.rs:50-64); BackSpace with empty preedit → app exists (lib.rs:239-241; keys.rs:116-128); BackSpace on a reading = one keystroke exists (lib.rs:243-247); BackSpace when tail is a conversion result → romaji + edit mode ABSENT (it always pops one keystroke, even under a decided kanji segment); Ctrl+J/変換 → candidates ABSENT; 矢印/Home/End/Tab → flush then pass ABSENT (swallowed, see next finding). 候補表示中 table: entirely ABSENT. 編集モード中 table: entirely ABSENT.
- **Source**: crates/input/src/lib.rs:72-79, 211-250; crates/input/tests/keys.rs:30-128; `cargo test -p sekkai-input` 36/36.
- **Confidence**: high
- **Why it matters here**: M006 SC1 needs a new key model and two new states in InputMachine; nothing exists to extend except the 4-key `handle`. Plan sizing should assume new state, not tweaks.

## Finding: Space inserts a full-width space U+3000 into the reading rather than sending a blank

- **Claim**: With a non-empty preedit, Space pushes `SPACE = '\u{3000}'` into the keystrokes, it becomes part of the reading the judge sees, stays in the preedit and flushes later with segments (input/src/lib.rs:64-66, 221-224; keys.rs:32-46 `space_adds_one_space` asserts nothing committed). With an empty preedit Space passes to the app (lib.rs:214).
- **Source**: crates/input/src/lib.rs:64-66, 214, 221-224; crates/input/tests/keys.rs:32-46.
- **Confidence**: high
- **Why it matters here**: Memo/ROADMAP say 「Space は空白」. Whether the M006 row means "insert a (full-width) space in the preedit" (current) or "commit a half-width blank" is a definitional ruling; M007's 「英単語＋空白」 also depends on it.

## Finding: The keysym layer swallows arrows/Tab/Delete/Home/End/Esc while the preedit is non-empty and passes every Ctrl/Alt chord

- **Claim**: `translate` returns `Pass` for any key with Ctrl or Alt (keysym.rs:30-31), so Ctrl+J and Ctrl+K go straight to the application even while a preedit is shown, with no flush (C++ only commits if the machine produced commit text, engine.cpp:98-104). Non-printable keys other than Space/Return/BackSpace/toggles are `Swallow` (do nothing) when active and `Pass` when empty (keysym.rs:48), pinned by the unit test for 0xff51 Left, 0xff09 Tab, 0xffff Delete, 0xff50 Home, 0xff57 End (keysym.rs:68-73). Esc (0xff1b), Up/Down/Right, Page keys fall into the same Swallow branch.
- **Source**: crates/fcitx5/src/keysym.rs:29-49, 68-73; crates/fcitx5/cpp/engine.cpp:95-104; `cargo test ... --lib` maps_m001_keys ok.
- **Confidence**: high
- **Why it matters here**: Table rows 「矢印、Home、End、Tab など → 全部流してからアプリに渡す」 and all Ctrl+J/Ctrl+K rows require rewriting `translate` and its test (the existing test asserts the opposite of the M006 table). A Ctrl chord arriving at an app while a preedit is visible is current behaviour, not a regression.

## Finding: The 変換 key and 半角/全角 are already bound to IME on/off, colliding with the memo's table

- **Claim**: keysym.rs maps Kanji/Zenkaku/Hankaku/Zenkaku_Hankaku (0xff21, 0xff28, 0xff29, 0xff2a) to `Toggle(None)`, Henkan_Mode 0xff23 (the X keysym of the 変換 key) to `Toggle(Some(true))` and Muhenkan 0xff22 to `Toggle(Some(false))`; turning off calls `commit_all` (keysym.rs:25-37; lib.rs:288-297). The memo assigns 変換 = 「先頭の文節の候補を出す / 次の候補」 and 半角/全角 = 「直近の語の英語と日本語を反転（案）」.
- **Source**: crates/fcitx5/src/keysym.rs:25-37; crates/fcitx5/src/lib.rs:288-297; design memo 「普段の入力中」「候補表示中」 tables.
- **Confidence**: high
- **Why it matters here**: M006 must take 0xff23 away from "IME on" and decide what 半角/全角 does; this removes the current only way to switch the IME on/off with a single key besides fcitx5's own trigger. Needs a user ruling (see open questions).

## Finding: Candidate window plumbing exists in C++ but is dead; the engine already produces the candidates M006 needs

- **Claim**: engine.cpp builds a `fcitx::CommonCandidateList` (vertical, labels, cursor, `setAuxDown` footer "i / total") and `SweetCandidateWord::select` → `sweet_select_candidate` (engine.cpp:143-149, 183-193, 229-253). But `SweetContext::snapshot` always clears candidates and sets cursor -1/total 0 ("No candidate list in M001", lib.rs:380-385) and `sweet_select_candidate` ignores its arguments and returns false (ffi.rs:85-94). Meanwhile each `SegmentView` from `Engine::judge` carries `candidates: Vec<SpanCandidate>` = every distinct (start,end,surface) span overlapping the segment across all n-best candidates (rule/src/logic.rs:313-324, engine.rs:381-412), i.e. same-span alternatives AND different-boundary alternatives; `Request.fixed: &[FixedSpan]` pins boundaries/surfaces for re-conversion (engine.rs:34-45, logic.rs:58-77). `InputMachine` discards them: `Seg` has no candidates field (input/src/lib.rs:136-146) and `JudgeTicket::request` always sends `fixed: &[]` (lib.rs:107-116). The C++ also has a sweet-ime "suggestion" kind (`sweet_candidate_kind == 1`, "Tab で選択") that sekkai never sets (engine.cpp:231, 248-249; lib.rs:385).
- **Source**: crates/fcitx5/cpp/engine.cpp:143-253; crates/fcitx5/src/lib.rs:206-217, 372-386; crates/fcitx5/src/ffi.rs:85-94, 199-251; crates/rule/src/engine.rs:28-68, 320-420; crates/rule/src/logic.rs:58-77, 313-324; crates/input/src/lib.rs:107-116, 136-146.
- **Confidence**: high (code paths); medium on whether the n-best (EngineOptions default nbest 10, segment_k 5, engine.rs:87-99) yields enough different-boundary candidates for the leading segment — not measured.
- **Why it matters here**: ROADMAP risk 「区切りの違う候補を混ぜる方法が resize の境界固定の再変換で足りるか」: the engine already returns mixed-boundary span candidates and supports FixedSpan, so the work is mostly in InputMachine/C ABI, plus deciding whether candidates come from the last judgment or a dedicated re-judge with `fixed`. `setAuxDown` already exists but shows "i / total", not the range (reading) the ROADMAP display section asks for. The sweet-ime suggestion branch is dead code to remove or ignore.

## Finding: Preedit display is underline-only with caret always at the end; no HighLight span and no attribute is passed through

- **Claim**: `Preedit.spans` kinds are Decided/Pending/Romaji (input/src/lib.rs:81-96, 273-303) but the fcitx5 crate maps every span to `SPAN_INPUT = 0` (lib.rs:61-63, 379), and C++ ignores `attr` and formats every span `Underline | DontCommit` (engine.cpp:212-221). Caret = `text.len()` always (input/src/lib.rs:301). Client preedit is used when the IC has `CapabilityFlag::Preedit`, else `panel.setPreedit` (engine.cpp:223-227). The harness asserts every span is UNDERLINE and none HIGHLIGHT (dbus_harness.py:41-42, 197).
- **Source**: crates/input/src/lib.rs:81-96, 273-303; crates/fcitx5/src/lib.rs:61-63, 379; crates/fcitx5/cpp/engine.cpp:203-227; crates/fcitx5/tests/dbus_harness.py:41-42, 197.
- **Confidence**: high
- **Why it matters here**: Display row 「候補表示中の対象だけを一つの連続した HighLight 区間にしてカーソルをその先頭に置く」 needs a new span kind through the C ABI and a caret ≠ end; the existing harness check (3) will flip from "never HIGHLIGHT" to conditional. Decided vs pending distinction by characters (kanji vs hiragana) already exists and is pinned by flush_rule.rs `display_by_character_kind`. Edit-mode romaji display for one segment is absent (only trailing unresolved romaji is shown as romaji, lib.rs:299-300).

## Finding: Focus-out, reset and IME-off flush everything and clear the left-context log; click/move keys do not

- **Claim**: `deactivate` (focus out / IM switch) and `reset` both call `sweet_commit_all` when active (engine.cpp:119-137) → `InputMachine::commit_all` flushes and `log.clear()` (input/src/lib.rs:305-316), pinned by keys.rs:66-85 `commit_all_flushes_and_clears_the_log` and harness (6) FocusOut checks (dbus_harness.py:220-229). Toggle-off also commit_all (lib.rs:290-292). Movement keys are swallowed (previous finding) so they neither flush nor clear the log. Click: the addon has no click handler; it relies on the frontend calling `reset` (fcitx5 behaviour for cursor-change/click varies by frontend — not verified here, no GUI run). The `reset` path does clear the log via commit_all, so whenever fcitx5 delivers reset on click, the log is invalidated.
- **Source**: crates/fcitx5/cpp/engine.cpp:114-137; crates/input/src/lib.rs:305-316; crates/input/tests/keys.rs:66-85; dbus_harness.py:220-229; harness run (6) ok.
- **Confidence**: high for focus-out/reset; low for which frontends emit reset on mouse click (unverifiable without GUI).
- **Why it matters here**: M006 SC8 (log invalidated after move key / focus / click) is already true for focus/reset at unit level; the gap is move keys, and click delivery must be checked per path in the manual walkthrough.

## Finding: Surrounding text is not used anywhere and the privacy check already enforces that

- **Claim**: No read or write of surrounding text: engine.cpp:7 and lib.rs:29-30 state it; `sweet_set_left_context` is kept in the C ABI but ignores its input (ffi.rs:137-144); check-privacy.sh check 3 fails on `deleteSurroundingText`/`delete_surrounding_text`/`surroundingText` in crates/ sources (check-privacy.sh:24-26). `git grep -i surround 5abb6b6 -- crates/fcitx5 crates/input` returns only those comments.
- **Source**: crates/fcitx5/cpp/engine.cpp:7; crates/fcitx5/src/lib.rs:29-30; crates/fcitx5/src/ffi.rs:137-144; scripts/check-privacy.sh:24-26; `git grep` above.
- **Confidence**: high
- **Why it matters here**: SC8's privacy half is satisfied by the existing check; M006 must not add a surrounding-text read even for the 「先頭を左に越えたら全部流してアプリに渡す」 row (pure key pass-through suffices).

## Finding: The D-Bus harness can drive new keys but does not observe the candidate window yet

- **Claim**: The harness creates an IC on a private bus with `PREEDIT | FORMATTED_PREEDIT | CLIENT_SIDE_INPUT_PANEL` capability (dbus_harness.py:37-39, 148), sends `ProcessKeyEvent(sym, 0, mods, ...)` with arbitrary modifier bits (dbus_harness.py:119-126), but its `KEYSYMS` table has only space/Return/BackSpace (46-51) and it listens only to `CommitString` and `UpdateFormattedPreedit` (90-91), ignoring the cursor argument (84-87). It does not subscribe to the client-side panel signal that would carry candidates and aux text; fcitx5 is started with `classicui` (and wayland, waylandim, xim, kimpanel) disabled (run-dbus-harness.sh:52). All 41 current checks pass.
- **Source**: crates/fcitx5/tests/dbus_harness.py:37-51, 84-91, 119-126, 148; crates/fcitx5/tests/run-dbus-harness.sh:42-52; harness run exit 0.
- **Confidence**: high for what it does; medium (inference, not tried) that adding keysyms (Ctrl mask bit `1<<2`, Left 0xff51, Esc 0xff1b, Henkan 0xff23) and a handler for fcitx5's D-Bus client-side UI update signal is enough to check candidates/aux/HighLight/caret automatically.
- **Why it matters here**: ROADMAP 「dbus_harness.py を流用できるか確かめる」: it is extensible for keys and preedit formats/caret with small changes; candidate-window checks need a new signal handler. It cannot check text-input-v1/v3, IM module, XIM or classicui rendering — those stay manual walkthrough items.

## Finding: The manual walkthrough covers only text-input-v3 (GNOME Text Editor) and X11 for M001 behaviour

- **Claim**: docs/walkthrough.md has Hyprland text-input-v3 (GTK4 GNOME Text Editor only, lines 138-165) and X11 (xterm XIM, mousepad via GTK IM module, lines 167-195) sections plus config.txt; no Qt 6, Firefox, Chromium/text-input-v1 path, no candidate/edit-mode steps. It already documents the preedit 4000-byte risk for long sentences (walkthrough.md:162-164). README "M001 の時点でまだできないもの" lists candidates/edit mode/forced commit as "M003" (sekkai-local numbering) (README.md:21-24).
- **Source**: docs/walkthrough.md:138-195, 282-311 (at 5abb6b6); README.md:14-24.
- **Confidence**: high
- **Why it matters here**: M006 SC2-SC5,7 need four separate walkthrough sections (v3: GTK4/Qt 6/Firefox; v1: Chromium; IM module; XIM); README wording with sekkai-local milestone ids will drift again.

## Finding: Periods force decision; comma handling is configurable already

- **Claim**: Period-class chars force all segments up to the last period to Decided in the preedit and flush on the next Char/Space (input/src/lib.rs:216-220, 275-297, 376-388; tests period.rs 4/4). Comma: `punct = attach` default attaches 、 to the preceding segment; `Punct::Count` keeps engine segments (lib.rs:22-34, 345-351), set via config.txt `punct` key (config_txt.rs tests; harness default line shows `punct = attach`). There is no setting that makes 読点 behave like 句点 (force decision).
- **Source**: crates/input/src/lib.rs:22-34, 216-231, 275-297, 345-351, 376-388; crates/input/tests/period.rs, punct.rs; dbus_harness.py:179-181.
- **Confidence**: high
- **Why it matters here**: ROADMAP M006 forced-commit row 「読点は特別扱いせず設定で句点と同じにできる」 — the "same as period" option is absent; `punct=attach|count` is a different axis (counting), so a new config value is needed.

## Finding: tacitype pins sekkai at dfb66bd, not at the integrated 5abb6b6

- **Claim**: tacitype Cargo.toml pins sekkai-rule/sweet-engine/sweet-zenz at rev dfb66bd (sekkai M005 T001), while sekkai main is 5abb6b6 (adds input/fcitx5/zenz-small/config.txt commits after dfb66bd).
- **Source**: Cargo.toml:18-20; `git -C /home/yuta/Documents/sekkai log --oneline -15 5abb6b6`.
- **Confidence**: high
- **Why it matters here**: M006 changes sekkai-input and the fcitx5 crate; tacitype only needs a re-pin if M006 changes sekkai-rule (e.g. candidate enumeration). Otherwise tacitype is untouched and its sim numbers stay valid.

## Finding: A `reselected` hold reason exists in config but is never fed

- **Claim**: `hold_reasons(&judged, &self.cfg.rule, &none, &none)` passes empty sets for the "reselected"/related inputs (input/src/lib.rs:353-354) while config default prints `reselected = true` (dbus_harness.py:179-181). Candidate selection in M006 is the first place a reselection could be observed.
- **Source**: crates/input/src/lib.rs:353-354; dbus_harness.py:179-181; CHARTER.md:23 (veto: 履歴の学習).
- **Confidence**: medium (parameter meaning inferred from name and config key; rule crate signature not fully traced)
- **Why it matters here**: Feeding in-session reselections is plausibly "history learning", which the charter vetoes; define should rule whether M006 candidate choices may feed `reselected` at all (even within one session).

## Apparent intent

- sekkai is becoming the author's daily fcitx5 IME with the memo's full operation table, built incrementally on the M004/M005 skeleton; the sweet-ime candidate-list C++ was deliberately kept to be revived — based on dead-but-present `CommonCandidateList` code and the "No candidate list in M001 (sekkai M003)" comment (lib.rs:380; engine.cpp:229-253). (inference)
- Candidate mixing of different boundaries is meant to reuse the judge's n-best (`SegmentView.candidates` overlaps) rather than a new enumerator — based on rule/src/logic.rs:313-324 already collecting different-boundary overlaps. (inference)
- Automated checking is intended to stay on the private D-Bus harness, GUI paths manual — based on run-dbus-harness.sh disabling every GUI frontend and walkthrough.md:309-310. (inference)

## Open questions for define

- 半角/全角 (Zenkaku_Hankaku 0xff2a, currently IME on/off toggle): keep as IME toggle, or adopt the memo's 「直近の語の英語と日本語を反転（案）」 in M006 (or defer to M007)? If the toggle moves, which key switches the IME on/off?
- 変換 key (Henkan_Mode 0xff23, currently "IME on") and 無変換 (0xff22, currently "IME off"): may M006 repurpose 変換 as Ctrl+J's equivalent per the memo, and what does 無変換 do?
- Key to return to the previous candidate (memo 未決事項): Shift+Ctrl+J, Up arrow, none? Note Down arrow = approve per memo.
- Katakana / numbers / symbols / full-width vs half-width handling (memo 未決事項): in M006 scope or not? Current behaviour: digits and ASCII symbols go through the romaji table (`-`→ー, `,`→、, `.`→。, `[`→「 etc., crates/engine/src/romaji.rs:62, 264-274); katakana only appears if the engine proposes it; `to_katakana`/width helpers exist in sweet-engine but are unused by sekkai-input.
- Unknown-word registration (memo 未決事項): in scope? `crates/engine/src/user_dict.rs` exists but check-privacy.sh forbids `with_user_dict` in fcitx5/input/rule crates, and the charter vetoes history learning and settings UI.
- Space: keep the current full-width U+3000 inserted into the preedit/reading, or commit a blank (and which width)?
- Esc in 候補表示中 「選択を取り消す」 and in 編集モード 「編集を取り消す」: revert to the state before Ctrl+J / before BackSpace entered edit mode (exact snapshot), or something else?
- May in-session candidate choices feed the `reselected` hold reason, given the charter veto on history learning?
- 読点 「設定で句点と同じにできる」: new config key/value name and default (current `punct = attach|count` is a different axis).
- Ctrl+K in 普段の入力中 (memo forced-commit table: 「Ctrl+Kで先頭を承認 → その場で流す」) — does it apply outside 候補表示中 too?

## Blocked areas

- GUI paths (text-input-v3 GTK4/Qt 6/Firefox, text-input-v1 Chromium, IM module, XIM, classicui candidate rendering) — not run: requires the author's desktop session, which the constraints forbid touching; static evidence only.
- `crates/fcitx5/tests/worker.rs` — not run (model-dependent tests; not needed for M006 mapping).
- Which fcitx5 frontends deliver `reset` on mouse click — not verifiable without GUI; recorded as low confidence above.
- tacitype project commands (cargo test, sim/eval) — not run; M006 does not change tacitype and the brief's sidecar run was not needed for this mapping.
