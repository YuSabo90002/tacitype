# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect (M008 input-log-privacy).
     Read by define (brownfield mode), researchers, the planner, and reviewers. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Scanned: 2026-11-30
Checks run:
- tacitype sidecar at 1c7e1be64ebfa96032a7e9a418962dc203d346b5 (`git rev-parse HEAD` → 1c7e1be…, `git status --porcelain` → empty before and after).
- `nix develop -c cargo test --locked --offline` (sidecar) → exit 0; 33 test binaries, 166 passed, 0 failed, 38 ignored (the ignored ones need the fetched dictionary/model or the dependency sources, e.g. tests/engine_model.rs 14 ignored, tests/check_privacy.rs 6 ignored).
- `nix develop -c bash scripts/check-privacy.sh` (sidecar) → `check-privacy: すべて ok` (tree, index, code, crates, deps; deps: 10 allowlisted locations match).
- sekkai: static reading only of `git -C /home/yuta/Documents/sekkai show bd24d27:<path>` (main bd24d274713f623d7829196019eecdefc63da3f9). No sekkai command was run; nothing in that checkout was modified.
- fcitx5 5.1.19 headers read from the local Nix store (`/nix/store/001b49s8…-fcitx5-5.1.19/include/Fcitx5`) to check the API names the roadmap cites.
- No corpus, sample sentence, or `~/.cache/tacitype/corpus` content was read.

## Map

- **Stack**: Rust edition 2024, rust-version 1.88 (devShell rustc 1.95 per flake.nix comment), single crate `tacitype` (lib + bin). Deps (Cargo.toml): `sekkai-rule`, `sweet-engine`, `sweet-zenz` as git deps from github.com/YuSabo90002/sekkai pinned at rev `dfb66bd871aa767620ce422e3573b4bc5e11c463`; `sudachi` (git rev 5de0410); clap 4 (derive), serde/serde_json, toml 0.8, unicode-normalization, anyhow, plotters 0.3.7 (svg only); dev: tempfile. Nix flake devShell supplies rustc, cargo, rustfmt, jq.
- **Entry points**: `src/main.rs` dispatches clap subcommands `bench`, `prep`, `sim`, `eval`, `learn` (`src/cli.rs`) to `bench::run_cli`, `corpus::run_cli`, `sim::run_cli`, `eval::run_cli`, `learn::run_cli`. Errors print `エラー: …`; exit codes 1, `bench::EXIT_SLOW`, `sim::EXIT_USAGE`. No `import-log` subcommand exists. Scripts: `scripts/check-privacy.sh`, `check-docs.sh`, `fetch-assets.sh`, `fetch-tatoeba.sh`, `sample-run.sh`.
- **Architecture**: `prep` reads text files → splits sentences → E5 character screen → Sudachi Mode A → gold bunsetsu (surface, hiragana reading, romaji keys) → `corpus.jsonl` + `corpus.summary.json`. `sim`/`eval`/`learn` read that JSONL, run the commit-rule simulator (`src/sim/mod.rs`, 1261 lines) against `sekkai_rule` (re-exported as `tacitype::engine`), and write metrics/CSV/SVG atomically through `src/output.rs`. Assets (system.dict, zenz models) are found via `$TACITYPE_ASSETS`, `./assets`, or `<crate>/assets` (`src/assets.rs`); `assets/` and `out/` are gitignored.
- **Conventions**: Japanese user-facing messages and commit subjects; English rustdoc citing milestone ids (`M002 E11`, `SC3`). `anyhow::Result` with `.with_context(|| format!(…))`. Outputs written via `output::write_atomic*` (temp `.<name>.tmp`, fsync, rename). Excluded data is counted by reason, never dropped silently (`PrepSummary.excluded_by_reason` with every reason present, zero or not). Tests are integration tests in `tests/*.rs`, one file per concern, asset-dependent tests `#[ignore]`d. Commits: `T00N: <Japanese summary>`, `build:`/`plan:`/`ship:`/`integrate:` pipeline subjects.
- **Maturity**: All 5 commands implemented; 166 passing tests without assets; privacy script passes. 7 milestones shipped and integrated (M001–M007).
- **Recent activity**: 162 commits, all dated 2026-11-27..30. Since M005's integration (b1530a0) tacitype's non-`.project` changes are only `docs/public-corpus.md` and `docs/sweet-ime-gaps.md` (3 files, +10/−8): M006 and M007 product work landed in sekkai, not tacitype.

## Finding: tacitype has no log reader, no `import-log`, and no state-dir path helper

- **Claim**: `Command` in src/cli.rs has exactly Bench, Prep, Sim, Eval, Learn; nothing in src/ reads a sekkai log or JSON Lines other than `corpus.jsonl`. sweet-engine's `paths.rs` (shared crate) has `config_dir`, `data_dir`, `config_file`, `zenz_file`, `romaji_table_file` but no `$XDG_STATE_HOME` helper.
- **Source**: src/cli.rs:13-24; src/main.rs:7-12; sekkai bd24d27:crates/engine/src/paths.rs:1-45
- **Confidence**: high
- **Why it matters here**: `import-log`, the log record type, and the `$XDG_STATE_HOME/sekkai/log` path are all greenfield; a `state_dir()` would naturally sit beside `xdg_dir` in sweet-engine's paths.rs (same fallback rule: absolute `$VAR` else `$HOME/<fallback>`).

## Finding: what `prep` accepts as input (the contract `import-log` must produce)

- **Claim**: `tacitype prep <INPUTS>...` takes one or more files or directories (directories recursed, entries sorted by byte name, dot-names skipped). Each file must be UTF-8 (BOM stripped) else the run errors. Every non-blank line is NFC-normalised and is its own paragraph (`paragraph` increments per line; blank lines make nothing). Lines split into sentences after 。？！ (taking following terminators and 」』）). Each sentence passes E5 (hiragana, katakana, kanji, ー, 々, and only 、。？！…「」『』（）・) or is excluded as `disallowed_char`; further exclusions `no_reading`, `unmapped_kana`, `romaji_mismatch`, `surface_mismatch`. A sentence after an excluded one in the same line gets `context_break: true`. Output default `out/prep/corpus.jsonl` plus `out/prep/corpus.summary.json` (`--out`, `--romaji` default `config/romaji.tsv`).
- **Source**: src/cli.rs:43-50; src/corpus/mod.rs:1-6, 103-191, 194-219; src/corpus/text.rs:3-56
- **Confidence**: high
- **Why it matters here**: `import-log` can emit plain text with one line per input-context segment and the existing prep gives paragraph ends = context boundaries for free (sim flushes and clears the left context at paragraph ends, src/sim/mod.rs:59-64, 876-888). Gold bunsetsu are re-derived by Sudachi from the final string; the log's own segment boundaries are not consumed by prep.

## Finding: E5 drops more than "English and digits" — full-width space and common symbols too

- **Claim**: `is_allowed_char` excludes ASCII (letters, digits, U+0020), full-width digits/letters, U+3000 (ideographic space), `，` `．` `〜` `：` and any symbol not in ALLOWED_PUNCT. sekkai's Space key inserts U+3000 (`SPACE: char = '\u{3000}'`) into Japanese text and flushes English words with U+0020.
- **Source**: src/corpus/text.rs:3-4, 31-38; sekkai bd24d27:crates/input/src/lib.rs `pub const SPACE` (≈line 196) and module docs on English words
- **Confidence**: high
- **Why it matters here**: the roadmap asks `import-log` to report how many sentences E5 drops for containing English/digits. Real logs will also lose sentences with a typed full-width space or `，` (sekkai's `comma` setting treats 「，」 as a comma), so the E5 drop count will exceed the "English/digits" count unless the reasons are split.

## Finding: `eval`/`sim` read only prep's JSONL and require its summary file

- **Claim**: `eval --corpus` (default `out/prep/corpus.jsonl`) refuses to run unless `<corpus>.summary.json` exists, then writes `exclusions.csv` from it; `--out` default `out/eval`. sim/learn take the same `--corpus`. All default output paths are under the repo's gitignored `out/`.
- **Source**: src/eval/mod.rs:1-18, 203-218; src/cli.rs:54-141; .gitignore (`/target`, `/assets`, `/out`)
- **Confidence**: high
- **Why it matters here**: SC4's "pass import-log's text to prep and eval" works with no change to prep/eval, but their default outputs land in-repo under `out/` (ignored). If the milestone requires derived data from personal logs to stay outside the repo, the walkthrough must pass `--out` explicitly; `check-privacy.sh` tree check only sees untracked-and-not-ignored paths.

## Finding: tacitype pins sekkai crates at an older rev (dfb66bd) than sekkai main (bd24d27)

- **Claim**: Cargo.toml pins `sekkai-rule`/`sweet-engine`/`sweet-zenz` at dfb66bd (sekkai T001 of tacitype-M005). Between dfb66bd and bd24d27, `crates/rule` changed (engine.rs +73, logic.rs +101, lib.rs +5, tests/english_model.rs +182: `judge_spelled` from M007). tacitype does not depend on `sekkai-input` or `sweet-fcitx5`.
- **Source**: Cargo.toml:18-20; `git -C sekkai diff --stat dfb66bd bd24d27 -- crates/rule crates/engine crates/zenz`; `git merge-base --is-ancestor dfb66bd bd24d27` → true
- **Confidence**: high
- **Why it matters here**: placing the serde log record type in a shared sekkai crate (roadmap: "記録の型（serde）は共有クレートに置き") forces tacitype to bump the git rev, which also pulls M007's rule changes into tacitype's simulator build and re-runs Cargo.lock / check-privacy check 5 (dependency-source allowlist pins crate versions). `sekkai-rule` already depends on serde with derive (sekkai crates/rule/Cargo.toml), so it is the existing crate both sides already share.

## Finding: tacitype check-privacy has no log-path test; its code scan forbids the word `Session` and substring `hyper`

- **Claim**: scripts/check-privacy.sh checks tree/index/code/crates/deps. Index check fails on tracked `*.jsonl`, `*.log`, `out/`, `assets/` (`.project/` skipped). Code check greps src/ and examples/ for `std::net|TcpStream|UdpSocket|reqwest|ureq|hyper|isahc|Command::new` (unanchored substrings, so e.g. an identifier containing `hyper` fails) and `\b(Session|simeji)\b`. Nothing checks where any output is written. tests/check_privacy.rs self-tests checks 2, 3, 5.
- **Source**: scripts/check-privacy.sh:1-60, 84-96, 218-236; tests/check_privacy.rs:1-10
- **Confidence**: high
- **Why it matters here**: SC5's "test pins the log destination outside the repo" is new work in both repos; naming a log type/field `Session` in tacitype src/ would trip check 3.

## Finding: sekkai — config.txt parsing and reload

- **Claim**: `crates/fcitx5/src/config.rs` `parse_config(text) -> (Settings, Vec<String>)` is pure: `key = value`, `#` comments, first `=` splits, later line wins, unknown key → warning, invalid value → that key reset to default + warning; warnings never contain typed text. Keys (`KEYS`): threshold_nats, strong_nats, hold, homophones, reselected, disagreement, unknown_word, punct, comma, stable_k, zenz_model. Booleans parse only `true`/`false`. `Settings { input: InputConfig, zenz_model }` derives `Clone, Copy, PartialEq`. Reload: `SweetContext::reload_config` (crates/fcitx5/src/lib.rs) runs at the start of every `process_key`, per input context, comparing `paths::modified(config_file())` mtime with the last stamp; on change it re-parses, prints warnings and a one-line `summary()` of all KEYS to stderr, calls `machine.set_config` and `select_model`. README: "sekkai は config.txt を読むだけで、書きません".
- **Source**: sekkai bd24d27:crates/fcitx5/src/config.rs (whole file); crates/fcitx5/src/lib.rs `read_settings`, `reload_config`, `process_key`; crates/fcitx5/tests/config_txt.rs; README.md:51
- **Confidence**: high
- **Why it matters here**: `log`, `log_xim`, `log_unknown_apps`, `log_english`, and an exclusion-list key slot into `set`/`reset`/`value`/`KEYS`. Two traps: (1) roadmap values are `on`/`off` while existing flags take `true`/`false` — a deliberate choice; (2) an app exclusion list (strings) breaks `Settings: Copy`. Reload is lazy — `log = off` takes effect at the next key event in each context, not on file save — and the summary line would print the exclusion list (app names, not typed text).

## Finding: sekkai — fcitx5 addon never reads program(), frontend, or capability changes

- **Claim**: crates/fcitx5/cpp/engine.cpp uses `ic->capabilityFlags()` only to test `CapabilityFlag::Preedit` (3 places); it has no `program()`, `frontendName()`, event watcher, or `CapabilityChangedEvent` handling. Engine is `fcitx::InputMethodEngineV2` with `keyEvent`, `activate`, `deactivate`, `reset`, `selectCandidate`. The C ABI (`sweet_ime.h`) has no way to pass context metadata to Rust; `sweet_set_left_context` is a no-op stub (`let _ = (p, text);`). fcitx5 5.1.19 headers do provide `InputContext::program()` (const std::string&, "can be empty depending on the frontend"), `frontendName()`, `CapabilityChangedEvent`, and flags `Password` (1<<3), `Terminal` (1<<32), `Sensitive` (1<<36), `Disable` (1<<40), `PasswordOrSensitive = Password | Sensitive`.
- **Source**: sekkai bd24d27:crates/fcitx5/cpp/engine.cpp:235, 270, 310; crates/fcitx5/cpp/sweet_ime.h; crates/fcitx5/src/ffi.rs:143-145; fcitx5-5.1.19 include/Fcitx5/Core/fcitx/inputcontext.h:62-79, event.h:55,116,677, Utils/fcitx-utils/capabilityflags.h
- **Confidence**: high
- **Why it matters here**: the whole "記録の可否" gate is new C++ + FFI surface. Trap: fcitx `Flags::test(f)` is `(flags & f) == f` (flags.h:112-114), so `test(PasswordOrSensitive)` is true only when *both* bits are set; `testAny` is needed. Capability re-evaluation needs an `instance->watchEvent(EventType::InputContextCapabilityChanged, …)` handler, which the addon has never registered.

## Finding: sekkai — state-machine events and where they could be observed

- **Claim**: In crates/input/src/lib.rs every flushed string goes through one private `emit(&str)` (appends to `out` and the commit log), called from `flush_all` (Enter `english=true`; `commit_all`/moving keys `false`), `flush_prefix` (judgment flush, Ctrl+K, punctuation-only, preedit limit 4000 bytes), `flush_period` (keystroke after a period, English+Space), and `flush_selected` (candidate Ctrl+K/Down/char/Space). Candidate mode: `enter_candidate`, `step`, `resize`, `restore` (Esc), `select_candidate` (click), `approve_and_flush`; candidate item 0 is the judged surface. Edit mode: `enter_edit` (BackSpace on a decided tail or in candidate mode), `end_edit`, `restore_edit` (Esc). `handle_normal` returns false (application gets the key) for BackSpace/Space/Convert/Approve when `!is_active()` (empty preedit) and for moving keys after `commit_all`. In fcitx5 `process_key`, `Input::Pass` (Ctrl/Alt combos, unknown keys with empty preedit) returns before the machine, and when IME is off (`!self.open`) or assets are missing (`worker().is_none()`) keys return 0 without reaching the machine. The commit log is cleared only in `commit_all`. No event/observer API exists; the crate doc says it does no file/network/process I/O.
- **Source**: sekkai bd24d27:crates/input/src/lib.rs:1-180 (module docs), 536-750 (`handle*`), 873-895 (`commit_all`, `reset`, `is_active`), 1184-1215, 1524-1592 (`enforce_limit`, `emit`), 1600-1647; crates/fcitx5/src/keysym.rs:35-73; crates/fcitx5/src/lib.rs `process_key`
- **Confidence**: high (code paths); medium (completeness of the flush-site list — the 1879-line file was read in parts)
- **Why it matters here**: recording "forced or not and its trigger" needs the cause threaded into each flush site (emit has no cause). Pass-through BackSpace is identifiable in Rust as `Key::Backspace` handled with `!is_active()`; IME-off and Ctrl/Alt keys never reach it, matching "IME を通らない打鍵は記録せず". Per-segment keystrokes are not stored per segment: the machine keeps one `keys` string plus a `head` of kana with no keystrokes after a cut row (`drop_reading_prefix`), so "打鍵" per flushed segment needs a clean-cut mapping or will be approximate.

## Finding: focus change with an empty preedit does not reach the Rust machine

- **Claim**: engine.cpp `deactivate` and `reset` call `sweet_commit_all` only `if (sweet_is_active(ctx))`; with an empty preedit nothing is called, so `InputMachine::commit_all` (which clears the commit log) does not run on that focus change.
- **Source**: sekkai bd24d27:crates/fcitx5/cpp/engine.cpp `deactivate`/`reset` (≈lines 117-134); crates/input/src/lib.rs `commit_all`
- **Confidence**: high (code); medium (that fcitx5 calls `deactivate` on every focus-out — inferred from fcitx5 behaviour, not verified here)
- **Why it matters here**: the "入力コンテキストの区切り（フォーカス）" event cannot be logged from the machine alone; the C++ side must report focus changes regardless of preedit. It also means the left context may survive a focus change with an empty preedit — a possible existing divergence from the documented E12 rule that define may want to know about.

## Finding: sekkai check-privacy forbids every file-write API in fcitx5/input/rule crates, with no allow rows

- **Claim**: sekkai scripts/check-privacy.sh check 3 greps crates/fcitx5/src, crates/fcitx5/cpp, crates/input/src, crates/rule/src for `File::create|OpenOptions|fopen|ofstream` and `fs::(write|create_dir|create_dir_all|rename|remove_file|copy|hard_link|set_permissions)`, commented "M005 N4 … 許可の行は置かない". It also forbids `curl`, `simeji`, socket/HTTP names and `Command::new` outside `CODE_COMMAND_ALLOW=()` across crates/, and tracked `*.jsonl`/`*.log`. crates/engine (sweet-engine) is not in the write-API scope (paths.rs already uses `fs::write`, `create_dir_all`, `rename`). `scripts/tests/check-privacy-test.sh` self-tests the script on a temp copy. The script is 521 lines and modelled on tacitype's.
- **Source**: sekkai bd24d27:scripts/check-privacy.sh:1-60, 89, 331-341; scripts/tests/check-privacy-test.sh:1-30; crates/engine/src/paths.rs `save_romaji_rules`
- **Confidence**: high
- **Why it matters here**: the log writer cannot live in the fcitx5/input/rule crates without changing this rule. Options the planner must pick between: a new dedicated writer crate outside the scanned set, an explicit per-file allow mechanism, or narrowing the rule — any of which also needs the self-test updated. The crate doc comments (lib.rs "This crate writes no files (sekkai M001 N4, M005 N4)") and README will also need correcting.

## Finding: sekkai shared crates and their consumers

- **Claim**: sekkai workspace (version 0.8.6): `sweet-engine` (crates/engine; dictionary, romaji, paths, serde_json), `sweet-zenz` (crates/zenz), `sekkai-rule` (crates/rule; depends on engine, zenz, anyhow, serde derive), `sekkai-input` (crates/input; depends on rule, engine), `sweet-fcitx5` (crates/fcitx5; staticlib+rlib; depends on engine, rule, input), plus `dictc` and `cli`. tacitype consumes `sekkai-rule`, `sweet-engine`, `sweet-zenz` only.
- **Source**: sekkai bd24d27:Cargo.toml; crates/{rule,input,fcitx5,engine}/Cargo.toml; tacitype Cargo.toml:18-20
- **Confidence**: high
- **Why it matters here**: a log record type in `sekkai-rule` is reachable from both writer (fcitx5) and reader (tacitype) with no new dependency edge; putting it in `sekkai-input` would add a new git dep to tacitype.

## Finding: the D-Bus harness can already exercise program-name and capability gating

- **Claim**: crates/fcitx5/tests/dbus_harness.py creates its context with `CreateInputContext([("program", "sekkai-harness")])` and calls `SetCapability(...)`; run-dbus-harness.sh runs a private fcitx5 under `dbus-run-session` with temporary XDG_CONFIG_HOME/data dirs and no Wayland/X11 frontends, writing config.txt only under the temp dir.
- **Source**: sekkai bd24d27:crates/fcitx5/tests/dbus_harness.py:112, 239; crates/fcitx5/tests/run-dbus-harness.sh:1-30
- **Confidence**: high
- **Why it matters here**: SC3's automated half (password/sensitive/terminal flags, excluded and empty program names, capability change mid-input) can be driven through this harness without touching the author's fcitx5, provided it also sets a temporary `XDG_STATE_HOME`. XIM and Hyprland input-method-v2 program names cannot be produced by the D-Bus frontend and remain manual.

## Apparent intent

- Inference: the program is closing a loop — sekkai (the real IME) produces personal typing data, tacitype (the offline simulator) consumes it to tune rules in M009 — based on ROADMAP M008/M009 entries and tacitype's pinned dependency on sekkai's shared rule crate.
- Inference: privacy is enforced mechanically, not by convention — both repos carry near-identical 5-check scripts with self-tests, and every milestone extended them — based on both check-privacy.sh headers citing per-milestone ids.

## Open questions for define

- Shared record type location: `sekkai-rule` (already shared, has serde) vs a new crate — and does the user accept the tacitype rev bump past M007's rule changes in the same milestone?
- Where may the log-writing code live given sekkai check-privacy's "no write API, no allow rows" rule for fcitx5/input/rule? (new crate outside the scan, a scoped allowlist, or amend the rule)
- config.txt value spelling for the new keys: `on`/`off` (roadmap) vs the existing `true`/`false` convention — accept both, or one?
- Should the exclusion list for `program()` be printed in the config summary line in fcitx5's log?
- E5 drop reporting: count only "contains ASCII letters/digits", or report all E5 drops including U+3000 and `，`?
- Should `import-log` also default its output outside the repo, and should prep/eval runs on log text be required to pass an out-of-repo `--out`?
- Focus change with an empty preedit currently neither flushes nor clears the commit log in the addon — is that intended, and should the log's context boundary be emitted there anyway?

## Blocked areas

- Hyprland input-method-v2 `InputContext::program()` content — not checkable statically; requires the running desktop, which is out of bounds (do not touch the author's fcitx5/session). Roadmap already makes it the first plan step.
- Whether fcitx5 core itself bypasses the engine for Password fields — not verified (fcitx5 core sources not read).
- sekkai tests/commands were not run (no sekkai sidecar supplied); sekkai findings are static.
- crates/input/src/lib.rs (1879 lines) read in parts; flush-site list is from the module docs plus targeted reads.
