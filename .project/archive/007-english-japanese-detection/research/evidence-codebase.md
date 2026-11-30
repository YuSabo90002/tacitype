# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Scanned: 2026-11-29
Checks run: coordinator tacitype at f2cf8d22bd381bef465b0f354d59865ff75802c9 (sidecar, static reads + `git log`); member sekkai at 765494c9120beef9adaf630b7934effac2430854 read with `git -C /home/yuta/Documents/sekkai show|grep|ls-tree 765494c` (checkout untouched); disposable clone `git clone --no-local` → `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m007-inspect-sekkai` at 765494c: `CARGO_NET_OFFLINE=true nix develop -c cargo test -q -p sweet-engine --lib english` → 6 passed 0 failed; `CARGO_NET_OFFLINE=true nix develop -c cargo test -q -p sekkai-input` → 94 passed 0 failed across 20 test binaries; two throwaway probe tests (`crates/input/tests/zz_probe*.rs`, deleted after, clone `git status` clean) calling `romaji::to_hiragana`, `english::is_known_word`, `covers_letters`, `split_words` on 21 neutral dictionary words and aggregating over the bundled word list → results quoted below (aggregates only). No corpus, input log, running fcitx5, or network touched. Judge/zenz behavior on letter readings not run (needs dictionary + model assets) — see Blocked areas.

## Map

- **Stack**: Coordinator tacitype: Rust 2024 crate (Cargo.toml) pinning sekkai crates `sekkai-rule`, `sweet-engine`, `sweet-zenz` by git rev dfb66bd (Cargo.toml:19-21; dfb66bd is an ancestor of 765494c). Member sekkai: Rust workspace v0.8.6, edition 2024, members engine, dictc, cli, zenz, fcitx5, rule, input (sekkai Cargo.toml); fcitx5 addon in C++ (crates/fcitx5/cpp/engine.cpp) + CMake; Nix flake devShell with dbus-python for the harness (flake.nix:32-38).
- **Entry points**: fcitx5 addon `sekkai.so` → `crates/fcitx5/src/lib.rs` `process_key` (lib.rs:284) → `keysym::translate` (keysym.rs:35) → `sekkai_input::InputMachine::handle` (input/src/lib.rs:476); judgments run on the worker thread via `JudgeTicket` / `apply_judgment` (input lib.rs:810, 828) against `sekkai_rule::Engine` (rule/src/engine.rs:146).
- **Architecture**: InputMachine holds typed keystrokes `keys` as truth (lib.rs:371), recomputes `reading` = `head` + `Composer::kana` (lib.rs:1420-1438), asks the judge for segments, and applies `hold_reasons` + `flush_count` to flush leftmost decided segments (lib.rs:850-940). Three modes Normal/Candidate/Edit (lib.rs:182-186) dispatch in `handle` (lib.rs:476-486). The judge Engine wraps sweet-engine `Converter` configured `configure(false,false)` and `set_english_words(false,false)` (engine.rs:149-150) plus zenz scoring. The state machine does no I/O (lib.rs:26).
- **Conventions**: Each behavior cites its milestone row id in doc comments (`sekkai M006 E6`, `INTENT Corrections C4`); tests per table row in `crates/input/tests/<topic>.rs` with a no-dictionary mock judge `support::Mock` (tests/support/mod.rs:1-50) using `SURE`/`UNSURE` margins; commit subjects `T###: <Japanese summary>` on sekkai, `build:`/`ship:`/`integrate:` on tacitype; privacy script `scripts/check-privacy.sh` is the forbidden-reference gate.
- **Maturity**: Operating table of M006 shipped and tested (94 input tests pass). English detection: data and pure functions exist in engine; no caller in the IME path. D-Bus harness drives a private fcitx5 with the built package (crates/fcitx5/tests/run-dbus-harness.sh).
- **Recent activity**: sekkai last 10 commits are M006 T001–T010 (candidate mode, edit mode, comma config, candidate window, walkthrough) then `integrate: tacitype M006` (765494c). tacitype last 15 commits are M006 build/ship/integrate bookkeeping (f2cf8d2). `english.rs` / `english_words.txt` unchanged since import of sweet-ime v0.8.6 (e9c02ca).

## Finding: The English detection functions exist but nothing in the IME calls them

- **Claim**: `covers_letters`, `is_known_word`, `split_words` are `pub` in `sweet_engine::english` (english.rs:58, 293, 517) and have zero callers outside english.rs at 765494c; `sekkai-input` already depends on `sweet-engine` (crates/input/Cargo.toml) so they are reachable without a new dependency.
- **Source**: `git grep -n 'covers_letters\|split_words\|is_known_word' 765494c | grep -v english.rs` → no hits; crates/engine/src/lib.rs `pub mod english`.
- **Confidence**: high
- **Why it matters here**: M007 is new state-machine code calling existing functions, not a port; no existing English path to preserve or break.

## Finding: The `refresh` English path and `correct_with_gain` no longer exist in sekkai

- **Claim**: The sweet-ime `Session` whose live refresh mixed `covers_letters`/`split_words` with `typo::correct_with_gain` (old session/live.rs:123-153, session.rs:792-842 `end_shift_word`) and `typo.rs` were deleted in M004 T005 (commit b2ecf9a). `InputMachine::refresh` (input lib.rs:1426) is sekkai's own reading recompute with no English logic. `correct_with_gain` appears at 765494c only as a forbidden word in scripts/check-privacy.sh:30,332, which already scans crates/fcitx5/src, crates/fcitx5/cpp, crates/input/src, crates/rule/src.
- **Source**: `git log -S correct_with_gain 765494c -- crates` → b2ecf9a, e9c02ca; `git grep -n 'covers_letters…' b2ecf9a^`; check-privacy.sh:332-338.
- **Confidence**: high
- **Why it matters here**: ROADMAP M007 SC4 ("判別の経路から correct_with_gain が参照されていない") is already enforced by the existing privacy check and passes vacuously; "do not reuse refresh's English path" means "do not resurrect deleted Session code", which also includes the deleted Shift-word logic (`shift_one_word`) — relevant to the uppercase question.

## Finding: The word list holds only 4+-letter words, so short English words are never "known"

- **Claim**: english_words.txt header says "SCOWL / ESDB size 35, US, lowercase, 4+ letters"; 38135 words, min length 4. `is_known_word` = bundled spelling (english.tsv 287 rows + tech_terms + vrchat) or word list (english.rs:58-60). Probe: `the`, `is`, `of` → known=false; their readings `tへ`, `いs`, `おf` keep letters (romaji fails) but `covers_letters(...,true)` is false.
- **Source**: `git show 765494c:crates/engine/src/english_words.txt | head`; probe test (Checks run).
- **Confidence**: high
- **Why it matters here**: "明らかな英単語＋空白" with these functions excludes every 1–3-letter word (the, is, of, a, I, to, in…). A sentence like "this is a pen" would not be judged English word by word; define must decide whether failing-romaji-but-unknown letters (`いs`) count as English.

## Finding: Many common English words compose fully as romaji, including through l-small-kana rows

- **Claim**: Of the 38135 listed words, 1700 compose to hiragana with no letters left (ambiguous by the charter definition); 429 of those contain `l` and produce small kana (probe: `hello` → `へっぉ`, `make` → `まけ`, `time` → `ちめ`, `made` → `まで`, `kite` → `きて`). Words whose letters survive (`test` → `てst`, `desk` → `でsk`, `word` → `をrd`, `apple` → `あっpぇ`) have `covers_letters(r,true)=true`. The word index excludes all fully-romaji words (english.rs:177-184, 348-351; index has 58489 reading entries, max 38 bytes).
- **Source**: probe tests in disposable clone; english.rs doc comments.
- **Confidence**: high
- **Why it matters here**: "romaji fails" ≠ "is English": `hello` falls in the hold-for-right-context class, not the flush-as-English class. The ambiguous class is identified by `is_known_word(keys) && reading has no ASCII letters`; no existing function returns it directly.

## Finding: Letters that fail romaji stay in the reading as lowercase ASCII; case lives only in `keys`

- **Claim**: `Composer::push_with` lowercases every keystroke (romaji.rs:261); an unmatched character is emitted literally into kana (romaji.rs:330-332), so the reading mixes kana and ASCII (`てst`). InputMachine keeps original-case keystrokes in `keys` (lib.rs:370-371) and keysym passes Shift+letter as `Key::Char('T')` (keysym.rs:36-46, 68-71). `flush_all` resolves pending romaji and leaves leftover letters "as typed" from the reading (lib.rs:1449-1478), i.e. lowercase.
- **Source**: romaji.rs:256-335; input lib.rs:1420-1478; keysym.rs:35-74.
- **Confidence**: high
- **Why it matters here**: An English surface with its typed case (Test, GitHub) must be rebuilt from `keys`, mapping a reading span back to keystrokes (cf. `english::keys_for`, private, english.rs:341; `drop_reading_prefix` lib.rs:1523). Uppercase is otherwise silently lost.

## Finding: Space inserts U+3000 into keys and reading; nothing distinguishes "word + Space"

- **Claim**: `SPACE = '\u{3000}'` (lib.rs:150-152); normal Space → `type_key(SPACE)` (lib.rs:496-499); candidate mode Space flushes selected then types U+3000 (lib.rs:624-630); edit mode inserts U+3000 (lib.rs:642-644). Composer passes it through (probe: `test　` → kana `てst　`). M006 INTENT C2 ruled "今のまま（全角の空白を preedit に）". Space with an empty preedit goes to the app (lib.rs:491).
- **Source**: input lib.rs lines above; archive/006 INTENT.md:107,148.
- **Confidence**: high
- **Why it matters here**: "English word + Space" is detected at `type_key(SPACE)` time, and the flushed English would currently carry a full-width space — a define decision.

## Finding: Existing hooks for forced decision: `instant` set and `flush_prefix`

- **Claim**: `hold_reasons(resp, cfg, reselected, instant)` skips the threshold and homophone conditions for readings in `instant` (rule.rs:76-95); InputMachine passes an empty set for both (input lib.rs:845-851). Forced flush paths are `flush_prefix(end)` (lib.rs:1482), period handling via `period_end` (lib.rs:1415) where render forces Decided up to the period (lib.rs:760-784), and `type_key` flushes up to a period on the next keystroke (lib.rs:560-573).
- **Source**: rule.rs:76-109; input lib.rs:560-573, 760-784, 845-851, 1415-1497.
- **Confidence**: high
- **Why it matters here**: "左の保留を決定、英単語は猶予なしで流す" can be modeled like the period path (force Decided up to the English start, flush through the English+space) without touching sekkai-rule; changing sekkai-rule would also affect tacitype's pinned dependency (tacitype Cargo.toml:19).

## Finding: The judge disables English candidates, so an English segment gets kana-only candidates

- **Claim**: Engine sets `set_english_words(false, false)` (rule/src/engine.rs:149-150), which gates the converter's English extras (converter/extras.rs:539, 610, 769). Candidate lists come only from judged segments (`items_for`, input lib.rs:956-985) plus the range as hiragana.
- **Source**: engine.rs:5-6,149-150; extras.rs line refs via `git grep english_words_enabled`.
- **Confidence**: medium (static; judge output on `てst` not run)
- **Why it matters here**: Ctrl+J on a reading containing an English word will not offer `test`/`Test` unless M007 adds it; how candidate mode treats an English segment is undefined today.

## Finding: 半角/全角 is wired as IME on/off toggle

- **Claim**: keysyms 0xff21/0xff28/0xff29/0xff2a → `Input::Toggle(None)`, Muhenkan → `Toggle(Some(false))` (keysym.rs:48-50); toggling off calls `commit_all` (fcitx5 lib.rs:291-299). M006 user ruling C1: "半角/全角は切替のまま"; M006 INTENT scope-out listed "半角/全角による英日の反転 — M007" (archive/006 INTENT.md:50,89,147).
- **Source**: keysym.rs:48-50; crates/fcitx5/src/lib.rs:291-299; tests/keysym.rs:101-104.
- **Confidence**: high
- **Why it matters here**: Adding an EN/JA flip on 半角/全角 would reverse a recorded M006 ruling and break keysym tests; define must rule explicitly.

## Finding: The D-Bus harness can type English scenes, but needs the built package with assets

- **Claim**: `dbus_harness.py` `key(name)` sends `ord(ch)` as keysym for single characters (dbus_harness.py:190-197) and `type_text` loops them (328-332), so ASCII words and Space can be scripted; `run-dbus-harness.sh` starts a private `dbus-run-session` fcitx5 with only the built addon from `./result` (run-dbus-harness.sh:1-60), never the desktop instance.
- **Source**: crates/fcitx5/tests/run-dbus-harness.sh, dbus_harness.py (794 lines; scenes per M005/M006 rows).
- **Confidence**: medium (not executed in this inspection)
- **Why it matters here**: English scenes (hold `made`, flush `test␣`) can be machine-checked like M006 E10; real judge behavior requires the pinned Nix build of dictionary + zenz model.

## Finding: ROADMAP M007 names an "X11 アプリ" surface that M006 split into IM module and XIM

- **Claim**: M007 Surfaces: text-input-v3 and "X11 アプリ" (ROADMAP.md:227-233); M006 surfaces and docs/walkthrough.md sections are text-input-v3, text-input-v1, IM モジュール, XIM (walkthrough.md:196, 235, 265, 288).
- **Source**: .project/ROADMAP.md:184-233; sekkai docs/walkthrough.md headings.
- **Confidence**: high
- **Why it matters here**: The walkthrough for SC3 needs a concrete path (IM module vs XIM); LESSONS 006 says launch lines must be run once by the author before final review.

## Apparent intent

- M007 adds an English classifier inside `sekkai_input` (keys-level, using engine predicates) with three outcomes — flush as English, hold as ambiguous, or Japanese — and a forced-decision trigger on Space after a clear English word — based on CHARTER.md:15, SYNTHESIS.md:105, ROADMAP M007 scope, and the absence of any current caller (inference).
- The milestone touches sekkai only (input, possibly fcitx5 harness/walkthrough), not sekkai-rule or tacitype measurement — based on SYNTHESIS.md:105-106 and ROADMAP scope-out (inference).

## Open questions for define

- Does 半角/全角 flip the last word EN/JA in M007 (memo 「案」, memo:146,295), or stay the IME on/off toggle as M006 ruled (C1)?
- What does Space after an English word insert: a half-width space U+0020, or the current U+3000? Is the space flushed with the word or left at the start of the new preedit?
- Uppercase and digits inside an English word: is case restored from keystrokes on flush (Test, GitHub), does a leading capital mean anything (memo defers language declaration), and do words with digits (e.g. bundled `M.2`-style spellings) count?
- 1–3-letter words (the, is, of, a, I) are never `is_known_word`: are failing-romaji letter runs that are not known words English, Japanese typo, or held?
- Words that compose fully as romaji via small-kana rows (hello → へっぉ): held as ambiguous like made/kite, accepted?
- How does the candidate window treat an English segment: offer the English spelling (and katakana loanword) as candidates, show it as non-convertible, or skip it as the head target?
- In edit mode and candidate mode, does English detection apply (e.g. BackSpace into an English word, Space typed inside edit mode)?
- Which X11 path is the SC3 surface: IM module, XIM, or both?
- Should English flushed text participate in the commit log / left context for zenz?

## Blocked areas

- Judge (Engine + zenz) output on readings containing ASCII letters (`てst`, `いs`) — not run; requires the dictionary and zenz model assets from the Nix build, outside a read-only inspection budget.
- D-Bus harness — not run (needs `nix build` of the addon package); reuse assessed statically.
