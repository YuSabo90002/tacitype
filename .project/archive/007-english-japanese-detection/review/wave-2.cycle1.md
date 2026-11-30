# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch (member sekkai, both tasks), read with `git show`/`git diff` only in the member bound checkout; coordinator review base `4e29895b578c5911023ff959dbe8e282b360b4ff`. Identities: T003 member landing `2c6abceded9c8a278ad9cbe249e270d84f4b1efb`, `2c6abce^` = `c53528459411cebf02423bdaa348f6972427d25d` = task `member_base`; coordinator record `eba7e6d` (parent `2739683ee923f8183f1a9bea6b3454d76a7b7255` = task `base`). T004 member landing `2d0665e7a8045c45026b5b2550da22e1d88c310b`, `2d0665e^` = `2c6abce` = task `member_base` (so the T003 landing is an ancestor of the T004 layer base, the PLAN prerequisite effect); coordinator record `ec42408` (parent `51f792356ff0a01f9ae17dc065e0088cbc593fd4` = task `base`). Each record touches only its own task file; its only removed lines are `status`, `agent` and `base` (replaced by orchestrator values plus `member_base`), the rest is appended Log. `git diff --stat c53528 2d0665e -- crates/engine crates/zenz crates/rule crates/fcitx5/src/keysym.rs crates/fcitx5/tests/keysym.rs` is empty. Verify evidence: the orchestrator isolated Verify in each task Log and `.project/build/verify-ledger.jsonl` rows for commits 2c6abce and 2d0665e (both `result: pass`, `exit_code: 0`, location `isolate gsd-path-task/tacitype-T00n`; no `FAILED` line, every `test result: ok` with `0 failed`). No task or project Verify was re-run. Corpus text was not read or quoted.

## T003 — 両方に読める語に英語の綴りを判定の候補として渡して保留し、英語の文節の候補窓に綴りと仮名を並べ、編集モードの後に分類を当て直す: pass

- ✅ T003/AC1 — held-out E6 against the current E6 text: `crates/input/tests/english_hold.rs` `both_words_are_spellings_as_typed` asserts `made`, `kite`, `hello`, `Made`, `HeLLo` are `Both` and reach `judge_spelled` as one `SpanCandidate` over the kana range with the spelling as typed (two words give two ascending spans; Japanese gives empty spellings); `held_word_shows_the_top_and_flushes_as_judged` shows the held word as the mock's top surface (spelling or kanji) with nothing flushed before the right context, then flushes as the spelling (`made `) or as kana/kanji once the margin is sure. lib.rs `render` shows a held segment whose range is exactly a `Both` spelling (`is_both_word`) as `s.surface`. Ledger at 2c6abce: the 6-test binary passed, 0 failed.
- ✅ T003/AC2 — E14 (SC1 side) and E2/C4: `display_follows_the_judgment_until_the_flush` (shown surface moves 迄 → made → 迄 while held, flushes `made `, later kana-first judgments do not touch the flushed text, total `made ですか`); `english_word_and_space_flush_the_held_word_as_judged` (`made test ` / `迄` + U+3000 + `test `); U+0020 after a spelling and U+3000 after kana in `held_word_shows_the_top_and_flushes_as_judged`. lib.rs `text_of`/`flush_prefix`/`flush_selected` turn the U+3000 after a spelled segment into U+0020 only when `is_spelling` matches. Ledger: ok.
- ✅ T003/AC3 — E7: `english_candidates.rs` `english_word_lists_its_spelling` (`Test` listed once with `て`/`てs`, with and without the spelling in the judgment; approving flushes `Test`), `both_word_lists_spelling_and_kana` (`made`/`迄`/`まで` order kept per M006, added when the judgment left it out, `Made` as typed, approve flushes `made`, or `made ` with U+0020 when U+3000 follows), `other_first_segments_are_unchanged` (`kyou`, `kyou made`, `kyoumade` keep `今日`/`京`/`きょう`). lib.rs `items_for`/`head_spelling`. Ledger: the 3-test binary passed.
- ✅ T003/AC4 — E8: `english_edit.rs` `edit_reclassifies_the_reading` (`mado` → `made` via edit gives `spellings == [0..6 "made"]`, back to `mado` empties it, nothing flushed, for Enter and Right), `edit_of_the_case_asks_again` (case-only edit re-asks with `Made`), `flushed_word_is_not_called_back` (empty-preedit BackSpace returns false after `test `, `kyouhaGitHub `, `made`). lib.rs `respell(true)` after `fix_edit` and at the end of edit. Ledger: the 3-test binary passed.
- ✅ T003/AC5 — the member diff touches only `crates/input/src/lib.rs`, `crates/input/tests/english_candidates.rs`, `english_edit.rs`, `english_hold.rs` and `support/mod.rs` (all in `files`); no existing test file except `support/mod.rs` changed. Support changes only route `judge_once`/`type_collect` through `judge_spelled`, and `Mock::judge_spelled` returns the `judge` response unchanged when `spellings` is empty. The T003 ledger row and the regression Verify of T002 in the Log both pass, including `sweet-fcitx5` (worker, keysym, config_txt binaries ok).
- ✅ T003/IF1 — the heading 【`JudgeTicket.spellings`（T003 が定義し、T004 が使う）】 is met: `pub spellings: Vec<SpanCandidate>` on `pub struct JudgeTicket` (lib.rs).
- ✅ T003/IF2 — one span per `English`/`Both` word from `compute_spellings` (`english_tail` = `english_word` at the end of each letter run plus decided boundaries), byte ranges of `reading` checked with `is_char_boundary`, ascending and non-overlapping (`rs >= after`), `surface` = `self.keys[ks..ke]` as typed; empty without a word; `request()` unchanged (the ticket builder only adds the `spellings` field).
- ✅ T003/IF3 — the test drivers call `judge_spelled(&t.request(), &t.spellings)` and pass the result to `apply_judgment` (support/mod.rs); T004 does the same in the worker.
- ✅ T003/IF4 — 【`Judge::judge_spelled`（T001 が定義し、T003・T004 が使う）】 is consumed as defined in wave 1 (crates/rule unchanged in this wave); `Mock` overrides it.
- ✅ T003/IF5 — the default method is unchanged (no `crates/rule` diff in T003 or T004).
- ✅ T003/IF6 — the spans T003 produces meet the `spellings` shape (character boundaries, ascending, non-overlapping, ASCII surface as typed), as asserted in `both_words_are_spellings_as_typed`.
- ✅ T003/IF7 — the `Engine` override is untouched; the D-Bus scene in the T004 ledger shows the real engine putting `Made` in the Ctrl+J candidates.
- ✅ T003/IF8 — 【`sekkai_input::classify`・`english_word`・`WordClass`（T002 が定義し、T003 が使う）】 is used without change (`english.rs` not in the T003 diff).
- ✅ T003/IF9 — `WordClass` is used as defined (`is_both_word` compares `WordClass::Both`).
- ✅ T003/IF10 — `classify` is unchanged and used by the tests as defined.
- ✅ T003/IF11 — `english_word` is unchanged and reached through `english_tail`.

Warnings (non-blocking):
- Two readings of T003's own choices, both judged satisfied: (1) the unresolved romaji at the end is not in `spellings` (the run being typed counts up to it). `spellings` ranges are byte positions of `reading`, where unresolved romaji has no kana yet, and M001 E6 (`pending_romaji.rs`) keeps unfinished romaji from bumping the generation; Approach "末尾の打ちかけの並びを含む" is met for the resolved part, and Ctrl+J still offers the whole typed word through `Item.rest` (`Test` flushes with its `t`). (2) A held segment wider than the `Both` word shows hiragana: Approach limits the judged-top display to a judgment that has the word's range "ちょうど 1 文節", and `both_word_inside_a_wider_segment` keeps the spelling in Ctrl+J and loses no key (N4). Consider tightening E6's wording if the wider case should also show the top.
- The Log tail of the orchestrator Verify shows only `Running` lines (stderr); the ledger row for 2c6abce carries the full stdout.
- N3 (judgment): the hold, display and candidate branches use only `spellings`/`WordClass` and the judgment; case appears only in `surface` (classification stays lowercase in `english.rs`); no new branch on case or modifiers in the lib.rs diff. N4 (judgment): `held_word_is_not_lost` covers Enter, Ctrl+K, period and focus move with spelling-first and kana-first judgments; `both_word_inside_a_wider_segment` and the approve paths keep every key as letters or kana. No new `.unwrap()`/`.expect(` in the added `crates/input/src` lines.

Contract violations (blocking):
- none

## T004 — worker から judge_spelled に綴りを渡し、D-Bus の確認と手順書に英日の判別の場面を足し、秘匿検査で補正と学習の口がないことを確かめる: pass

- ✅ T004/AC1 — `crates/fcitx5/src/worker.rs` now calls `judge.judge_spelled(&job.ticket.request(), &job.ticket.spellings)` inside the same `catch_unwind`; nothing else in the worker changed. `crates/fcitx5/tests/worker.rs` adds `the_ticket_spellings_reach_the_judge_through_judge_spelled` (`Made` arrives as `[0..6 "Made"]`, a Japanese ticket arrives with empty spellings, both through `judge_spelled`); existing worker tests are unchanged. Ledger at 2d0665e: worker binary passed (10).
- ✅ T004/AC2 — README.md: the line `- 英日の判別と、明らかな英単語＋空白での強制決定。` is removed from まだできないもの, and できること has the M007 line covering English word + Space with 半角の空白（U+0020）, case as typed, the held both-readable word, the spelling in Ctrl+J, 半角/全角 as the IME switch, and no typo correction or learning.
- ✅ T004/AC3 — `docs/walkthrough.md` has `## 英日の判別` with `### text-input-v3（GNOME Text Editor）` and `### IM モジュール（mousepad）`; each has both launch lines in the required form (`setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor`, `setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad`), the connection check (`tiproto` / preedit drawn in the body), and the steps with what each Surface contract state shows (empty, loading as hiragana until the judgment, error recorded and ruled NEEDS-USER, success). The sentence table uses fixed made-up key strings only (`kyouhatest`, `GitHub`, `Kyouha`, `made`, `with`, `Made`, …). `## 記録欄` has `### YYYY-MM-DD 英日の判別 <経路> <アプリ名>` with date, app and version, launch line actually used, connection, per-scene ok/ng, held and flushed surfaces, letters committed and notes. N5 is stated in the section and in 機械で確かめる部分. The five M006 headings and `## 記録欄` are unchanged.
- ✅ T004/AC4 — ledger at 2d0665e, private D-Bus harness `ALL PASSED`: English + Space for `kyouha, then test` and `kyouhatest` (commit ends with `test `, Japanese without letters first, preedit empty), `GitHub` + Space ends with `GitHub `, period case ends with `test。`, Enter case ends with `test` with Enter passed on.
- ✅ T004/AC5 — same run: `made` + Space eaten, nothing committed, preedit ends with U+3000; after `ikimasu` and Enter everything flushes with the letters kept; `finding: both ways: flushed as the spelling` (held first as kana, then shown as `made` before the flush). Ctrl+J on `Made` lists `Made`.
- ✅ T004/AC6 — `scripts/check-privacy.sh` check 3 `ref_re` now includes `note_typed_word` next to `correct_with_gain`, with the `sekkai M007 SC4・E11・N1・N2` comment; ledger: `CHECK_PRIVACY_SCOPE=generated` run reports every check ok (`すべて ok`), and `check-privacy-test.sh` reports `33 件すべて期待どおり`, including the new `correct_with_gain` and `note_typed_word` cases in `crates/input/src`.
- ✅ T004/AC7 — the member diff touches only the seven `files` paths; no `crates/input`, `crates/rule`, `crates/engine`, `crates/zenz` or keysym path; the workspace tests and the keysym/worker binaries pass in the ledger.
- ✅ T004/IF1 — 【`JudgeTicket.spellings`（T003 が定義し、T004 が使う）】 is consumed by the worker as defined.
- ✅ T004/IF2 — the worker passes `job.ticket.spellings` unchanged (worker test asserts equality).
- ✅ T004/IF3 — the worker calls `judge_spelled(&ticket.request(), &ticket.spellings)` and the result still goes to `apply_judgment` through the existing notification path.
- ✅ T004/IF4 — 【`Judge::judge_spelled`（T001 が定義し、T003・T004 が使う）】 is called, not redefined.
- ✅ T004/IF5 — the trait default is unchanged (no `crates/rule` diff).
- ✅ T004/IF6 — spellings are passed as produced by T003, in the contract shape.
- ✅ T004/IF7 — the real `Engine` override is reached through the worker in the addon (D-Bus: `Made` in the Ctrl+J candidates, `made` flushed as the spelling).

Warnings (non-blocking):
- The D-Bus scenes do not cover `Kyouha` (N3) or the English-right-context case; both are in the walkthrough table for the author, and the unit tests of T002 cover N3. This matches AC4/AC5 as written.
- N5 (judgment): the walkthrough states that D-Bus and unit tests are supporting evidence and that SC2/SC3 rest on the author's per-path record; no author record exists yet, which PLAN leaves to ship.

Contract violations (blocking):
- none

## Intent coverage

### SC1 — 単体テストが、ローマ字として成り立たない英単語が英語として流れること、両方に読める語が保留中の文節になって右の文脈で決まること、明らかな英単語＋空白で左の保留が決定し英単語が猶予なしで流れることを固定して通る。: pass
- ✅ Wave 2 part of SC1 (T003 AC1–AC4; the wave-1 part T002 AC1–AC7 stays as reviewed in wave-1.cycle1.md, and its regression Verify passed at T003). Held-out E6: `crates/input/tests/english_hold.rs` (6 passed in the ledger at 2c6abce) fixes spellings as typed, the held word shown as the judgment's top, and the flush as judged once the right context meets the flush conditions. E7: `english_candidates.rs` (3 passed) lists the spelling as typed and kana. E8: `english_edit.rs` (3 passed) reclassifies after edit, flushes nothing, calls nothing back. E9: spelled and kana flushes still go through `emit` into the commit log (unchanged path; `flushed_word_is_left_context` of T002 still passes). E14: `display_follows_the_judgment_until_the_flush`. N3 (judgment): no case or modifier branch in the new hold/display/candidate logic. N4 (judgment): `held_word_is_not_lost` and `both_word_inside_a_wider_segment` keep every typed key as letters or kana.

### SC2 — text-input-v3 のアプリで、手順を書いた確認に沿って、日本語の途中に英単語＋空白を打つと英単語がそのまま英語として流れ、その左の保留が決定する。: pass
- ✅ Wave scope (T004 AC3, AC4): the written walkthrough `### text-input-v3（GNOME Text Editor）` with the E10 launch line, connection check, fixed sentences and the record format exists, and the private D-Bus scenes for English + Space pass (ledger at 2d0665e, `ALL PASSED`). Per PLAN Surface contract and N5 (judgment), these are supporting evidence only; the author's record in `## 記録欄` from GNOME Text Editor is required at final review and is not claimed here.

### SC3 — X11 のアプリで、手順を書いた確認に沿って、英語とも日本語とも読める語が保留中の文節（ひらがなと英字のどちらにも確定していない状態）として残り、右の文脈を打つと決まる。: pass
- ✅ Wave scope (T004 AC3, AC5): `### IM モジュール（mousepad）` with the E10 launch line, the IM-module connection check, the `made` hold scenes and the record format exists; the D-Bus `both ways` scene passes (held at Space, decided after the right context, letters kept). E14: the finding shows the held display changing before the flush and nothing rewritten after it. Per N5 (judgment) the author's mousepad record is left to final review and is not claimed here.

### SC4 — sekkai の秘匿検査が通り、判別の経路から打ち間違いの補正の関数（`correct_with_gain` など）が参照されていない（調べる範囲と合格の条件は E11）。: pass
- ✅ E11: the check-privacy check 3 covers `crates/fcitx5/src/`, `crates/fcitx5/cpp/`, `crates/input/src/` and `crates/rule/src/` and forbids `correct_with_gain`, `with_history`, `with_user_dict` and now `note_typed_word` (N1, N2); the generated-scope run in the T004 ledger reports that check ok and `すべて ok`, and the self-test proves the check fails on `correct_with_gain` and `note_typed_word` in `crates/input/src` (33 cases as expected). The full-tree strict run belongs to the project Verify at ship.

## Fixed since last cycle

- none (cycle 1)

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: SC2/SC3 need the author's per-path records (GNOME Text Editor, mousepad) at final review (N5). In the D-Bus run the real model held `made` as kana and then flushed it as the spelling `made` with U+0020. T003 shows the judged top only when a judgment cuts exactly the both-readable word; a wider segment shows hiragana.
