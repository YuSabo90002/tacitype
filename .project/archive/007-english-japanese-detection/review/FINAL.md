# Final Review — sekkai M007 english-japanese-detection

Reviewed HEAD: 52a18a2bc98f2a4012d48142cfb742c731a98957
Member reviewed HEAD: sekkai 2d0665e7a8045c45026b5b2550da22e1d88c310b
Overall verdict: pass

## Success criteria

### SC1 — 単体テストが、ローマ字として成り立たない英単語が英語として流れること、両方に読める語が保留中の文節になって右の文脈で決まること、明らかな英単語＋空白で左の保留が決定し英単語が猶予なしで流れることを固定して通る。

- **Verdict**: met
- **Check**: I read the recorded project Verify output at coordinator 52a18a2 and member sekkai 2d0665e (/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md, `Gap verdict: pass`, exit 0; `cargo test --workspace --locked --release`, the ignored `english_model` test and the D-Bus harness). I did not re-run it. In the read-only member bound checkout I ran `git rev-parse HEAD` (2d0665e), `git log --oneline 765494c..HEAD` (exactly c716afc T001, c535284 T002, 2c6abce T003, 2d0665e T004) and `git diff --stat 765494c HEAD -- crates/engine crates/zenz` (empty). I read the held-out tests crates/input/tests/english_classify.rs:19-58, english_space.rs:13-155 and english_hold.rs:62-173, and crates/input/src/english.rs:1-81. I took the task-to-row mapping from .project/review/wave-1.cycle1.md and wave-2.cycle1.md (both pass).
- **Observed**: Held-out E1, E2, E5 and E6 each have their PLAN.md `## Held-out checks` test passing in the recorded output. Judgments N3 and N4 hold against their Detail. All 22 sekkai-input test binaries and the sekkai-rule binaries report `test result: ok` with 0 failed. The evidence for each tag follows.
  - Held-out E1 (crates/input/tests/english_classify.rs, `4 passed; 0 failed`): `letters_left_after_romaji_are_english`, `listed_words_read_as_romaji_are_both`, `other_words_are_japanese` and `case_does_not_change_the_class` are ok. These pin (a) test/the/is/of/GitHub → English, (b) made/kite/time/hello → Both, and (c) kyou/hon/ka/no/a/I → Japanese (E13), over case variants.
  - Held-out E2, as rewritten by C4 and C5 (crates/input/tests/english_space.rs, `10 passed; 0 failed`):
    - `english_word_of_a_run` is ok. It pins `kyouhatest` → cut 6/English (きょうは stays Japanese), `kyouhaxyz` → 6/English (the minimum tail fallback), `kokomade`/`dekite` → None, `made` → Both, and `is`/`of`/`it`/`and`/`kak`/`kaky` → whole-run English (C5, two kana or fewer).
    - `word_at_the_start_flushes_with_a_space`, `word_after_a_boundary_flushes_with_a_space` and `word_after_japanese_without_a_space` are ok: the word flushes with U+0020 at once and the preedit is empty.
    - `period_and_enter_flush_the_word_without_a_space` is ok (English before 。 or Enter, no space).
    - The full-width-then-half-width rule for a both-readable word is `english_word_and_space_flush_the_held_word_as_judged` in english_hold.rs (ok): U+0020 only when the word is decided as its spelling, U+3000 after kana.
  - Held-out E5 (english_space.rs `case_is_restored_and_not_used`, ok): `Test`, `GitHub`, `TEST` and `gitHUB` + Space flush exactly as typed. `Kyou`, `KYOU` and `Made` + Space flush nothing and leave U+3000.
  - Held-out E6 (crates/input/tests/english_hold.rs, `6 passed; 0 failed`):
    - `both_words_are_spellings_as_typed` is ok: made/kite/hello reach `judge_spelled` as a spelling over the kana range.
    - `held_word_shows_the_top_and_flushes_as_judged` is ok. With the spelling first or kana first, the word stays Pending and shows the judgment's top, and nothing flushes. When the right context makes the judgment sure, it flushes as `made ` or as 迄.
    - `display_follows_the_judgment_until_the_flush` is ok (E14 on the SC1 side: no rewrite after the flush).
    - `both_word_inside_a_wider_segment` is ok.
    - Real-model shape: `both_readable_words_findings ... ok` with `spelled_in_candidates=true` in all 36 scenes and `finding: english_top=1/36`. Which language wins is a finding, not pass/fail (PLAN Wave 1 fallback).
  - Judgment N3, judged against its Detail (no case or modifier branch in the classification): english.rs:6 states the rule, `read` lowercases the keys (english.rs:24-26) and `english_word` lowercases the run (:61-62). A grep of crates/input/src/english.rs and lib.rs for `is_ascii_uppercase`, `is_uppercase`, `Shift` and `modifier` finds no branch. In `case_is_restored_and_not_used`, `Kyou` and `KYOU` stay Japanese and `Made` stays Both, and `case_does_not_change_the_class` is ok. N3 holds.
  - Judgment N4, judged against its Detail (every typed letter stays as letters or kana in the text or the preedit, for English+Space, 。, Enter and forced flushes):
    - `held_word_is_not_lost` (ok) covers Enter, Approve, 。 and Move, each with spelling-first and kana-first judgments, and the commit equals `made…` or `迄…`.
    - `held_segments_left_of_the_word_flush_first` (ok) shows the left segments flushing before `GitHub `.
    - `word_after_japanese_without_a_space` (ok) shows an unjudged left reading flushing as hiragana.
    - Harness lines: `ok   both ways: the typed letters kept as the spelling or as kana: True` and `ok   English + Space (kyouhatest): the Japanese on the left flushed first, without letters: True`.
    - N4 holds.
  - Criterion edges, all ok:
    - E3: `other_spaces_are_unchanged`.
    - E4: `held_segments_left_of_the_word_flush_first`.
    - E7: english_candidates.rs, 3 passed.
    - E8: english_edit.rs, 3 passed, including `flushed_word_is_not_called_back`.
    - E9: `flushed_word_is_left_context`.
    - E12: keysym.rs, 9 passed, unchanged.
    - E13: `other_words_are_japanese`.
    - E14: `display_follows_the_judgment_until_the_flush`.
    - `space_in_candidate_mode` is also ok, and pending_romaji.rs (3 passed) is rewritten for the C5 Enter result.
  - Must-not-break: every M004–M006 test binary passes, and the harness reports `ALL PASSED`. The tacitype half also passes, including `check-privacy: すべて ok` and `sample-run: ok`.
- **Reference**: /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (sekkai-input test sections and the `english_model` findings); member crates/input/tests/english_classify.rs:19-58, crates/input/tests/english_space.rs:13-155, crates/input/tests/english_hold.rs:62-173, crates/input/src/english.rs:1-81; .project/plan/PLAN.md `## Held-out checks`; .project/intent/INTENT.md Corrections C4, C5; .project/review/wave-1.cycle1.md, .project/review/wave-2.cycle1.md
- **Finding**: none
- **Fix direction**: none

### SC2 — text-input-v3 のアプリで、手順を書いた確認に沿って、日本語の途中に英単語＋空白を打つと英単語がそのまま英語として流れ、その左の保留が決定する。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ）
- **Check**: The author performed the Surface contract walkthrough (docs/walkthrough.md `### text-input-v3（GNOME Text Editor）`) on GNOME Text Editor (GTK4), the E10 app.
  - Build: the member 2d0665e build, store /nix/store/8nj7d5k9690rdw3fsqq7jr43156i8lv9-sekkai-0.1.0 (nix profile tacitype-M007). This is the same store path that the project Verify built and checked (`check-nix-output: ok (/nix/store/8nj7d5k9…-sekkai-0.1.0)`).
  - Load proof: the fcitx5 log shows `sekkai: zenz model loaded from /nix/store/8nj7d5k9…/share/sekkai/zenz-v3.1-xsmall` and `Loaded addon sekkai` (23:11:05).
  - Launch: `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor`.
  - Scenes:
    - `kyouhatest`+Space: 今日は flushes first, then `test ` with U+0020 (E2, E4).
    - `GitHub`+Space: `GitHub ` (E5).
    - `Kyouha`: Japanese (N3).
    - `kyouha`+Space: full-width space, nothing flushed (E3).
    - `kyouhatest.`+`a`: 今日はtest。 with no space.
    - `kyouhatest`+Enter: 今日はtest and a newline.
  - Record (verbatim): /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m007-walkthrough-record.md.
- **Observed**:
  - Author verbatim: 「GNOME Text Editor も ok」. So every listed scene behaved as stated on the text-input-v3 surface:
    - The English word flushed as English with U+0020, in the typed case.
    - The held Japanese on its left (今日は) was decided and flushed first.
    - Nothing stayed to the right of the word.
    - Before 。 or Enter the word flushed without a space.
    - Space after Japanese stayed full-width.
  - E10: the walkthrough was done on the named app, GNOME Text Editor.
  - Judgment N5, judged against its Detail: the SC2 evidence is the author's own observation on GNOME Text Editor. The harness lines are cited only as supporting machine evidence: `ok   English + Space (kyouhatest): the commit ends with 'test ': True`, `ok   English + Space (GitHub): the commit ends with 'GitHub ': True`, `ok   English before a period: the commit ends with 'test。' (no space): True`, `ok   English before Enter: the commit ends with 'test' (no space): True`. They do not replace the record, so N5 holds.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m007-walkthrough-record.md (section 「text-input-v3 — GNOME Text Editor (SC2)」); member docs/walkthrough.md:442-490 (procedure) and :669-672 (record format); .project/plan/PLAN.md `## Surface contract`; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness section)
- **Finding**: none
- **Fix direction**: none

### SC3 — X11 のアプリで、手順を書いた確認に沿って、英語とも日本語とも読める語が保留中の文節（ひらがなと英字のどちらにも確定していない状態）として残り、右の文脈を打つと決まる。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（X11 アプリ）
- **Check**: The author performed the Surface contract walkthrough (docs/walkthrough.md `### IM モジュール（mousepad）`) on mousepad through the fcitx5 IM module. Per E10 and C2 「IM モジュールだけ」, XIM is out of scope.
  - Build and log: the same build and the same log lines as SC2.
  - Launch: `setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad`.
  - Scenes:
    1. `made` + Space, then `arukimasu.` + `a`. `made` is held at Space (the judgment's top surface plus a full-width space) and decided by the right context.
    2. `made` + Space + `with` + Space. `made` flushes first, then `with `.
    3. `Made` held + Ctrl+J. The candidate window lists `Made` and kana candidates, and Esc restores the preedit.
  - Record (verbatim): /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m007-walkthrough-record.md.
- **Observed**:
  - Author verbatim: 「ok」. So the both-readable word `made` stayed in the preedit as a held segment after Space. It was not flushed as either hiragana or letters. Typing the right context then decided it and flushed it (E6, E14). With an English right context, made flushed before `with `. Ctrl+J listed the typed-case spelling `Made` with the kana candidates (E7).
  - The author did not report which notation `made` flushed as, even when asked again. By INTENT E6 and the walkthrough, which language it resolves to is not pass/fail. The criterion is the hold and then the decision by the right context, and the author confirmed both.
  - Supporting harness lines (machine evidence only): `ok   both ways: nothing committed at Space: ''`, `ok   both ways: held in the preedit with the full-width space: True`, `finding: both ways: flushed as the spelling: 'made いきます'` and `ok   both ways: Ctrl+J lists the spelling as typed: True`.
  - N5 (its Detail names SC2 and SC3): the SC3 evidence is the author's own observation on mousepad, not the harness, so it holds.
- **Reference**: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m007-walkthrough-record.md (section 「IM モジュール — mousepad (SC3)」); member docs/walkthrough.md:492-509 (procedure) and :669-672 (record format); .project/plan/PLAN.md `## Surface contract`; .project/intent/INTENT.md E6, E10, E14; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness `both ways` lines)
- **Finding**: none
- **Fix direction**: none

### SC4 — sekkai の秘匿検査が通り、判別の経路から打ち間違いの補正の関数（`correct_with_gain` など）が参照されていない（調べる範囲と合格の条件は E11）。

- **Verdict**: met
- **Check**:
  - Search space (E11): sekkai's tracked files under `crates/input`, `crates/rule` and `crates/fcitx5`.
  - Method (E11): the `scripts/check-privacy.sh` check. Pass condition: that check reports ok.
  - I read the strict-form run recorded in the project Verify (final-gap-1.md, member sekkai 2d0665e) and did not re-run it.
  - As a read-only cross-check over the whole stated space in the member bound checkout, I ran `git ls-files crates/input crates/rule crates/fcitx5 | xargs grep -nE "correct_with_gain|with_history|with_user_dict|note_typed_word|set_english_words\(true|typo"`.
- **Observed**:
  - The recorded strict run reports `check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない`, `check-privacy: ok tree: git status --porcelain は空` and `check-privacy: すべて ok`.
  - The self-test reports `check-privacy-test: ok   crates/input/src に correct_with_gain の行を足す（exit 1、NG code: …）`, the same for `note_typed_word`, and `check-privacy-test: 33 件すべて期待どおり`.
  - My grep over the full E11 space has exactly one hit, crates/input/src/english.rs:4. It is a doc comment: `//! ([`is_known_word`], [`split_words`]): no typo correction and no learning`. That is prose stating the absence, not a reference to any correction function.
  - N1: no correction function is referenced on the detection path.
  - N2 (criterion SC4): the write-API check is part of the same ok line, and `note_typed_word` (cross-input learning) is forbidden and absent.
  - The absence holds over the stated space, and the E11 pass condition (the check reports ok) is met.
- **Reference**: /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (sekkai `check-privacy:` and `check-privacy-test:` lines); member scripts/check-privacy.sh (check 3 `ref_re`), crates/input/src/english.rs:4; .project/intent/INTENT.md E11, N1, N2; .project/review/wave-2.cycle1.md T004/AC6
- **Finding**: none
- **Fix direction**: none
