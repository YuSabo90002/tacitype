# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch (member sekkai, both tasks), read with `git show`/`git diff` only in the member bound checkout; coordinator review base `04724ff6b2c5264e1726215fd4a673f8813bfd09`. Identities: T001 member landing `c716afc7fe4a165908de7bfa6c1ab94cf8810f42`, `c716afc^` = `765494c9120beef9adaf630b7934effac2430854` = task `member_base`; coordinator record `82cb942` (parent `f002d2a`; `git diff --stat 076c36c f002d2a` touches only the T002 task file, so the T001 contract equals task `base` `076c36c`). T002 member landing `c53528459411cebf02423bdaa348f6972427d25d`, `c53528^` = `c716afc` = task `member_base`; coordinator record `1fcdd72` (parent `15ce984` = task `base`). Each record touches only its own task file, and its only removed lines are `status`, `agent` and `base` (replaced by the orchestrator values plus `member_base`); everything else is appended Log. `git diff --stat 765494c c53528 -- crates/engine crates/zenz crates/fcitx5` is empty. Verify evidence: the orchestrator isolated Verify in each task Log and `.project/build/verify-ledger.jsonl` (rows for commits c716afc and c53528, both `result: pass`, `exit_code: 0`, location `isolate gsd-path-task/tacitype-T00n`; no `FAILED` line and no non-zero `failed;` count in either stdout). No task or project Verify was re-run. Corpus text was not read or quoted.

## T001 — sekkai-rule の Judge に既定を変えない judge_spelled を足し、実物のモデルで両方に読める語の判定を所見として記録する: pass

- ✅ T001/AC1 — `crates/rule/src/engine.rs` adds `fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> { let _ = spellings; self.judge(req) }` to `pub trait Judge`, exactly the Interface contract body; `judge` and `draft` are unchanged. The diff does not touch `Request`, `Response`, `SegmentView`, `SpanCandidate`, `FixedSpan` or `Engine::load` (`set_english_words(false, false)` at engine.rs:149-150 is unchanged). `Engine::judge` now calls `judge_with(req, &[])`; with empty spellings `usable_spellings` and `truncate_spellings` return empty and `decide` skips the `if !spellings.is_empty()` block, so the scored candidates, the cut decisions and the response are the same code path as before (tacitype pin dfb66bd default `judge` behaviour unaffected). `english_model.rs` `default_judge_spelled_is_judge` (a `Plain` judge with only `judge`/`draft`) checks equality for empty, valid and malformed spellings; ledger at c716afc: ok. `crates/input/tests/support/mod.rs` and `crates/fcitx5/tests/worker.rs` are not in the diff and the workspace test run passed (worker 9 passed).
- ✅ T001/AC2 — `empty_spellings_match_judge` (ignored, run with `--include-ignored`) compares `judge` and `judge_spelled(req, &[])` without `elapsed` on four made-up readings × no left / a left context / a cut; ledger at c716afc: ok.
- ✅ T001/AC3 — `both_readable_words_findings` judges made, kite and hello in 36 scenes (right {ja, en} × left {none, ja, en} × {full, cut}), asserts `assert_covers` and that the spelling is in the `candidates` of the overlapping segments, and prints one `finding:` line per scene; ledger at c716afc: ok, `spelled_in_candidates=true` in all 36 lines, `finding: english_top=1/36`. English first in only one scene is the PLAN Wave 1 recorded fallback (両方に読める語は判定どおりに決まり、英語にするのは候補窓 E7), not a blocker; the NEEDS-ORCHESTRATOR stop applies only when no scene puts the spelling in the candidates.
- ✅ T001/AC4 — `malformed_spellings_are_errors` checks `Err` for non-boundary start and end, outside the reading, empty span, overlapping, not ascending and empty surface, and `Ok` for a valid span; `logic::check_spellings` runs before `judge_with` in `Engine::judge_spelled`. Ledger: ok.
- ✅ T001/AC5 — the member diff touches only `crates/rule/src/engine.rs`, `crates/rule/src/lib.rs`, `crates/rule/src/logic.rs` and `crates/rule/tests/english_model.rs`; no `crates/engine`/`crates/zenz` change. The added src lines have no `ZenzReranker`, `with_history`, `with_user_dict`, `correct_with_gain`, `note_typed_word`, `set_english_words(true`, `std::fs` or `File::`; recorded check-privacy (generated scope) reports the rule-crate reference check ok and `すべて ok`.
- ✅ T001/IF1 — the Interface contract heading 【`Judge::judge_spelled`（T001 が定義し、T003・T004 が使う）】 is met by the trait method above, public through `sekkai_rule::Judge` (used by the test as `use sekkai_rule::{…, Judge, …}`).
- ✅ T001/IF2 — the default method has exactly the contract signature and body (engine.rs trait `Judge`).
- ✅ T001/IF3 — `spellings` are byte ranges on character boundaries, ascending and non-overlapping, with a non-empty surface: enforced by `logic::check_spellings`; empty means `judge`.
- ✅ T001/IF4 — `Engine` override: empty gives the `judge` response (AC2), non-empty adds spelled candidates (`logic::spelled`, or `splice_spelling` on a conversion with the span ends as boundaries) scored with the same prompt before `pick_top_cands`, so the spelling reaches the overlapping segments' `candidates` (AC3) and is the `surface` when it wins (`made/enright/enleft/full: top=made`); malformed ranges are `Err` (AC4).

Warnings (non-blocking):
- In the kite English-right scenes the top segment covering the spelled span also covers the following English letters (`top=キテ　flying`), so the spelling sits in the candidates of a segment wider than the word. This meets AC3 as written; T003 should expect it when it shows the judgment top of a both-readable word (E6).
- The Log tail of the orchestrator Verify is stderr only; the ledger row for c716afc carries the full stdout used here.

Contract violations (blocking):
- none

## T002 — sekkai の状態機械に語の分類を入れ、英単語＋Space で左の保留を決定して英単語と半角の空白を打鍵のとおりの大文字小文字で流す: pass

- ✅ T002/AC1 — held-out E1 against the current E1 text: `crates/input/tests/english_classify.rs` asserts `test`, `desk`, `the`, `is`, `of`, `GitHub` → `English`; `made`, `kite`, `time`, `hello` → `Both`; `kyou`, `hon`, `ka`, `no`, `a`, `I` → `Japanese` (E13); each over five case variants, plus `case_does_not_change_the_class`. `english.rs` `classify` lowercases, reads with `Composer`, flushes (`n` → ん), then checks leftover ASCII letters and `is_known_word`. Ledger at c53528: english_classify 4 passed, 0 failed.
- ✅ T002/AC2 — held-out E2 against the current E2 text (C4, C5): `english_space.rs` `english_word_of_a_run` fixes `kyouhatest` → 6/English, `test` → 0/English, `made` → 0/Both, `kokomade` → `None`, `dekite` → `None`, `x86-64` → 0/English, `kyouhaxyz` → 6/English (E2 fallback きょうは＋`xyz`), and `is`, `of`, `it`, `and`, `kak`, `kaky` → 0/English (C5 ≤2 kana). `word_at_the_start_flushes_with_a_space`, `word_after_a_boundary_flushes_with_a_space` (after U+3000, after a comma, after a period, after a decided segment, and a short `is` after a decided segment), `word_after_japanese_without_a_space` (`kyouhatest` + Space gives `きょうはtest ` unjudged and `今日はtest ` judged; `test` alone is the English segment) and `period_and_enter_flush_the_word_without_a_space` (`きょうはTest。`, `GitHub。`, Enter for `kyouhatest`, `Test`, `x86-64` with Enter passed on). The C4 full-width Space after a Both word is in `other_spaces_are_unchanged` (made, kite, hello keep U+3000 in the preedit, nothing flushed). `pending_romaji.rs` Enter now expects `kak`/`kaky` per C5 while `commit_all` keeps `かk`/`かky`. Ledger: english_space 10 passed, pending_romaji 3 passed.
- ✅ T002/AC3 — held-out E5: `case_is_restored_and_not_used` flushes `Test `, `GitHub `, `TEST `, `gitHUB ` as typed; `Kyou`, `KYOU`, `Made` + Space flush nothing and leave U+3000 in the preedit. `english_space` writes `self.keys[ks..]` (the typed keys), so case only restores the text. Ledger: ok.
- ✅ T002/AC4 — E4: `held_segments_left_of_the_word_flush_first` (judged-and-held 今日は plus unjudged ね flush before `GitHub `, nothing remains) and `word_after_japanese_without_a_space` (no judgment yet: hiragana; a segment crossing the word start flushes its left part as hiragana). `english_space` emits `prefix_text(rs)` then the word and U+0020 and clears keys, head and segs. N4 is checked with `type_joined` (flushed plus rest equals what was typed). Ledger: ok.
- ✅ T002/AC5 — E3: `other_spaces_are_unchanged` (empty preedit Space returns false; `kyou` + Space gives `きょう` + U+3000; Both words keep U+3000). `crates/input/tests/keys.rs` is not in the diff and `space_adds_one_space` passed in the ledger.
- ✅ T002/AC6 — E9: `flushed_word_is_left_context` asserts `judge_ticket().left_context` ends with `きょうはtest ` and the reading is `か`; the flush goes through `emit`. Ledger: ok.
- ✅ T002/AC7 — E12: the lib.rs diff does not touch `enum Key`; `crates/fcitx5` has no diff and keysym 9 passed (`switching_keys_unchanged`, `henkan_converts_and_no_longer_switches_on`) in the ledger. Only `pending_romaji.rs` among existing tests changed (Enter expectations, C5). The member diff touches only `crates/input` paths in the task `files`. No new `.unwrap()`/`.expect(` in the added `crates/input/src` lines (only `unwrap_or(0)`).
- ✅ T002/IF1 — the Interface contract heading 【`sekkai_input::classify`・`english_word`・`WordClass`（T002 が定義し、T003 が使う）】 is met: lib.rs `pub use english::{WordClass, classify, english_word};`.
- ✅ T002/IF2 — `pub enum WordClass { English, Both, Japanese }` with `#[derive(Clone, Copy, Debug, PartialEq, Eq)]` in `crates/input/src/english.rs`, re-exported at the crate root.
- ✅ T002/IF3 — `pub fn classify(keys: &str) -> WordClass` with the contract rule; case-independent (AC1 tests).
- ✅ T002/IF4 — `pub fn english_word(run: &str) -> Option<(usize, WordClass)>` returns the start byte and `English`/`Both` as specified (`kyouhatest` → `Some((6, English))`, Both only for a whole letter-free Both run, else `None`), with the C5 whole-run rule; `JudgeTicket` is untouched, so T003's `JudgeTicket.spellings` is still free to add.

Warnings (non-blocking):
- The Log tail of the orchestrator Verify shows only `Running` lines (stderr); the ledger row for c53528 carries the full stdout with every `test result: ok`.
- N3 (judgment): the class and the flush decision come from the lowercased spelling (`english.rs` `read`, `english_tail` uses only `is_ascii_alphanumeric`/`-`/punctuation), with no case or modifier branch; `Kyou`/`Made` + Space stay Japanese/Both. N4 (judgment): Space, period, Enter and `commit_all` each emit every typed key either as typed letters or as kana (`english_space`, `flush_period`, `flush_all(true)`, unchanged `flush_all(false)`), shown by `type_joined` checks and `flushed_plus_rest_equals_typed`.

Contract violations (blocking):
- none

## Intent coverage

### SC1 — 単体テストが、ローマ字として成り立たない英単語が英語として流れること、両方に読める語が保留中の文節になって右の文脈で決まること、明らかな英単語＋空白で左の保留が決定し英単語が猶予なしで流れることを固定して通る。: pass
- ✅ Wave scope for SC1 (T002 AC1–AC7; the hold-and-decide part of both-readable words is owned by T003 AC1–AC4 in wave 2 per PLAN Intent coverage). Ledger at c53528, 0 failed: held-out E1 `english_classify.rs` 4 passed; held-out E2 (current text with C4 and C5) and held-out E5 `english_space.rs` 10 passed; `pending_romaji.rs` 3 passed. Criterion edges: E3 `other_spaces_are_unchanged`; E4 `held_segments_left_of_the_word_flush_first`; E9 `flushed_word_is_left_context`; E12 no `Key` change and keysym 9 passed; E13 in `other_words_are_japanese`. T002 fixes only that a Both word + Space does not flush and puts U+3000 in the preedit, the wave-1 part of E2/C4 and E6. T001 supplies the `judge_spelled` path E6 needs: the spelling is a candidate in all 36 real-model scenes, and English is first in 1/36, which is the recorded fallback. N3 (judgment): no case or modifier branch in the class or flush decision (`english.rs` lowercases; `case_is_restored_and_not_used`). N4 (judgment): no typed key is lost on Space, period, Enter or `commit_all` (`type_joined` checks, `flushed_plus_rest_equals_typed`, unchanged `commit_all` expectations). `crates/engine` and `crates/zenz` are unchanged.

## Fixed since last cycle

- none (cycle 1)

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: the real model puts English first for a both-readable word in 1/36 scenes (the PLAN Wave 1 fallback: both-readable words decide by the judgment and are corrected through the E7 candidate window). In kite English-right scenes one segment spans `キテ　flying`, and T003 should account for that when it shows the E6 top.
