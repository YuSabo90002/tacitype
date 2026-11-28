# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 4

Inspection mode: immutable patch. Member `sekkai` objects read with `git show`/`git diff`/`git grep` in the read-only bound checkout `/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/bound/tacitype-M004`; no file judged from the working tree. Coordinator HEAD `e1c715019198eb1800a87b043b0d91db595b76c3`.
Identity: `git rev-parse` of each landing's parent equals the task's `member_base`: 49c05d4^ = e9c02ca (T001), 8238d94^ = 49c05d4 (T002), 0913fa7^ = 8238d94 (T003), db1a5ab^ = 0913fa7 (T004). Verify evidence is the orchestrator's isolated rerun recorded in each task Log and `.project/build/verify-ledger.jsonl` (all four `result: pass`, `exit_code: 0`); no Verify was re-run.
Coordinator record commits 07abb0b, 318a548, 730a558, 7134f3d change only their own task file: orchestrator fields (`status`, `agent`, `base`, `member_base`) and appended Log lines. Contract-body edits to T001/T004 are the plan-defect repairs logged in STATE.md (uninstall.ps1 in `files`; sweet-ime.txt name-scan exemption; `git reset -q` in Verify), not task-commit changes.

## T001 — 範囲外のクレートと設定画面・curl を外し、sekkai の名前で Nix flake から fcitx5 addon と zenz のモデルを作る: pass

- ✅ T001/AC1 — ledger stdout (commit 49c05d4) `check-provenance: ok`; `scripts/check-provenance.sh` checks `git rev-list --max-parents=0 HEAD` == e9c02ca, no parent, the three body lines via `grep -qxF`, tree 37ff47b. Re-read: `git rev-list --max-parents=0 db1a5ab` = e9c02ca only; body has `Source:`/`Commit: aff073b69154…`/`Version: v0.8.6`; tree 37ff47ba54b9…; T001 is a child of e9c02ca (not rewritten).
- ✅ T001/AC2 — LICENSE unchanged from import (`git diff 49c05d4^ 49c05d4 -- LICENSE` empty; keeps `Copyright (c) 2026 Sweet IME contributors` and MIT text). README.md (Japanese) has sekkai description and 出典とライセンス sections for sweet-ime (MIT, URL, full SHA, v0.8.6), Mozc OSS (rev 1527a4cd…, README.txt / IPAdic terms), SudachiDict (Apache-2.0, 20261015), zenz (CC BY-SA 4.0, URL, rev). `check-provenance.sh` section 2/3 sets `fail=1` for each missing LICENSE line or README word.
- ✅ T001/AC3 — `check-provenance.sh` section 4 fails on `git ls-files -- '*.dict' '*.dic' '*.safetensors' '*.swz' '*.gguf'`; `git ls-files` grep at db1a5ab returns nothing; ledger `check-provenance: ok`.
- ✅ T001/AC4 — ledger stdout `check-nix-output: ok (/nix/store/0vf1874a1jfm90kqsn2ri8xw7viv4cvs-sekkai-0.1.0)`; script `required=(…)` lists every Interface contract path including the four licenses.
- ✅ T001/AC5 — `check-nix-output.sh` name scan over `find "$out"` exempts only the exact `share/sekkai/licenses/sweet-ime.txt` (orchestrator answer (a)), fails on `$out/bin`, fails on `/nix/store/…-curl-` in `nix-store -qR`; ledger `check-nix-output: ok`. `crates/engine/tests/paths_sekkai.rs` asserts `config_dir()`/`data_dir()` = `$XDG_*/sekkai` and HOME fallbacks; ledger `test config_and_data_dirs_are_under_sekkai ... ok`. `crates/engine/src/paths.rs` `APP_DIR = "sekkai"`.
- ✅ T001/AC6 — `nix/package.nix` `zenzFiles` = four `fetchurl` with rev a728931c… and sha256 values (model 83d61449…), installed to `$out/share/sekkai/zenz-v3.1-xsmall/`; `check-nix-output.sh` compares `model.safetensors` sha256 to 83d61449…; ledger ok; no model in `git ls-files`.
- ✅ T001/AC7 — workspace members at 49c05d4: engine, dictc, cli, zenz, fcitx5. `git ls-tree -r 49c05d4` has none of the removed paths (crates/tsf…ui, android/, macos/, assets/android/, scripts/*.ps1 incl. uninstall.ps1, package-linux.sh, .github/workflows/*, cpp/ui.cpp, protocols/). `git grep` for `sweet-settings|SWEET_SETTINGS|SWEET_IME_CURL|curl|sweetui|write-fcitx-themes|sweet-zenz-pack` in nix/package.nix and CMakeLists.txt: 0 hits.
- ✅ T001/AC8 — `git grep` at 49c05d4: `load_zenz|with_reranker|ZenzReranker|with_user_data` in crates/fcitx5/src/lib.rs 0 hits; `startProcess|SWEET_SETTINGS_PATH|sweetimeState` in engine.cpp 0 hits (property renamed `sekkaiState`, log category `sekkai`).
- ✅ T001/AC9 — flake.nix `inputs.nixpkgs.url = "github:NixOS/nixpkgs/0dc498bfe49baeb18b0f9891e800b53bb2603193"`; flake.lock added and tracked; the recorded Verify includes `git diff --quiet -- flake.lock` and exited 0.
- ✅ T001/AC10 — AGENTS.md, CONTRIBUTING.md, CONTRIBUTING.ja.md, .coderabbit.yaml, README.ja.md are `D` in 49c05d4 and absent from `git ls-tree -r 49c05d4`.
- ✅ T001/IF1, T001/IF2 — output layout: required list in `check-nix-output.sh` matches; addon conf `Name=sekkai`, `Library=sekkai`, `Category=InputMethod` (`data/sekkai-addon.conf.in`); IM conf `Name=sekkai`, `Addon=sekkai`, `LangCode=ja` (`data/sekkai.conf`); `expect` checks all six; ledger ok.
- ✅ T001/IF3 — CMakeLists.txt passes `SEKKAI_DATADIR=${SEKKAI_DATADIR}` to `cargo build --release --locked -p sweet-fcitx5`; package.nix sets `SEKKAI_DATADIR` to `$out/share/sekkai`; lib.rs reads `option_env!("SEKKAI_DATADIR")`.
- ✅ T001/IF4 — `dictionary_paths()` (lib.rs at 49c05d4 and db1a5ab:50-66): `SEKKAI_DICT`, `$SEKKAI_DATADIR/system.dict`, `paths::data_dir()/system.dict`, `$XDG_DATA_DIRS/*/sekkai/system.dict`.
- ✅ T001/IF5 — implemented by T004 (`model_paths()`, db1a5ab lib.rs:69-81): `SEKKAI_ZENZ`, `$SEKKAI_DATADIR/zenz-v3.1-xsmall`, `paths::data_dir()/zenz-v3.1-xsmall`.
- ✅ T001/IF6 — `bash scripts/check-nix-output.sh "$out"` exit 0 recorded.
- ✅ T001/IF7, T001/IF8 — paths.rs `xdg_dir` returns `$var/sekkai`, falls back to `$HOME/.config|.local/share/sekkai` for unset/relative; no `sweet-ime` directory named; paths_sekkai test passes.

Warnings (non-blocking):
- The zenz files were seeded into the store with `nix-store --add-fixed` (T001 Log); the Hugging Face fixed-output URL fetch itself was not exercised. The pinned sha256 is what the build uses, so the AC holds.
- `crates/engine/src/paths.rs` still carries sweet-ime theme save helpers that write under `config_dir()` (now `sekkai`); no caller from the fcitx5/rule/input crates. Removal is T005/T006 scope.

Contract violations (blocking):
- none. All changed paths (incl. deletions under listed dirs, rename `sweetime-addon.conf.in` to `sekkai-addon.conf.in`, `assets/icon`, `assets/licenses/wayland-protocols.txt`) are in T001 `files`.

## T002 — 共有クレート sekkai-rule に Judge・Engine・logic と規則の中心を移し、右の入力済み文節の数を呼び出し側から受け取る: pass

- ✅ T002/AC1 — `crates/rule` added to workspace members (Cargo.toml at 8238d94); lib.rs re-exports Engine, EngineOptions, EngineStats, FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate, Conditions, Counting, HoldReason, RuleConfig, flush_count, hold_reasons, is_period, right_counts, PERIODS, COMMAS; `pub mod logic`. `crates/rule/src/logic.rs` is byte-identical to tacitype `src/engine/logic.rs` (`diff` empty); tests/logic.rs differs from tacitype `tests/engine_logic.rs` only in the two `use` lines; ledger `14 passed; 0 failed`.
- ✅ T002/AC2 — `flush_count(ready, right_done, hold)` takes the count as an argument (rule.rs); rule_core.rs `right_done_comes_from_the_caller` ([3,2,3]→1, [2,3,3]→0) and `eng_leaves_out_the_rightmost_segment` (eng+1 == engall except last, both 0; 4-segment scene engall flushes 1, eng 0; 5 segments eng flushes 1) pass in ledger.
- ✅ T002/AC3 — rule_core.rs `each_reason_alone`, `instant_skips_threshold_and_homophones_only`, `conditions_turned_off_give_no_reason` pass (ledger 9 passed). `hold_reasons` formulas match tacitype `src/sim/mod.rs` judge_and_flush lines 655-673 (threshold `!(margin >= t)`, `right_available = right_context.min(n-1-i)`, homophone `gap <= strong && right_available < 1`, reselected, `!agree`, `unknown`).
- ✅ T002/AC4 — `const _` `assert_send::<Engine>()` in lib.rs plus test `engine_is_send ... ok`; `git grep ZenzReranker|with_reranker|with_history|with_user_dict` in crates/rule/src: 0 hits.
- ✅ T002/AC5 — engine_model.rs `#[ignore = "needs assets"]`; ledger `segments_cover_the_reading ... ignored, needs assets`.
- ✅ T002/IF1, T002/IF2 — crates/rule/Cargo.toml: package `sekkai-rule`, lib `sekkai_rule`, workspace version/edition/license, deps sweet-engine/sweet-zenz path, anyhow (workspace), serde derive. Cargo.lock gains only the `sekkai-rule` entry.
- ✅ T002/IF3, T002/IF4, T002/IF5 — engine.rs is tacitype `src/engine/mod.rs` with diff limited to the asset lookup and `crate::logic` import (diff output reviewed): same types, derives, `Judge` trait, `EngineOptions`/`EngineStats`.
- ✅ T002/IF6 — `Engine::load(dict: &Path, model: &Path, opts)` calls `Dictionary::open`, `Converter::new`, `configure(false, false)`, `set_english_words(false, false)`, `Zenz::load(model)` (engine.rs:146-151).
- ✅ T002/IF7 — logic.rs identical to tacitype (same names and signatures, incl. `Cand`).
- ✅ T002/IF8, T002/IF9, T002/IF10, T002/IF11 — rule.rs `Conditions` (derive Clone, Copy, Debug, PartialEq, Eq; Default all true), `RuleConfig` (derive Clone, Copy, Debug, PartialEq; Default 3.0/1.39/3/3); `HoldReason` derives incl. Hash, PartialOrd, Ord; `defaults_match_tacitype ... ok`.
- ✅ T002/IF12 — `hold_reasons(resp, cfg, reselected, instant) -> Vec<Vec<HoldReason>>`, same length/order, lookups by `v.reading`.
- ✅ T002/IF13 — `Counting { Eng, EngAll }` derives as specified; `right_counts` Eng = `n.saturating_sub(i + 2)`, EngAll = `n - 1 - i`.
- ✅ T002/IF14 — `flush_count` = `zip(...).take_while(ok && r >= hold).count()`: stops at first failure, shorter length bounds.
- ✅ T002/IF15 — `PERIODS`, `COMMAS` exact sets; `is_period`; `period_class ... ok`.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none (changed paths: Cargo.toml, Cargo.lock, crates/rule/** — all in `files`).

## T003 — 暗黙確定の最小の状態機械 sekkai-input を作り、M001 のキー動作と端の裁定を模擬の判定器で固定する: pass

- ✅ T003/AC1 — keys.rs `char_goes_to_the_end` (ka→か, k tail Romaji span, ky, kyo→きょ) passes (ledger keys 6 passed).
- ✅ T003/AC2 — keys.rs `space_adds_one_space` (text = before + U+3000, nothing committed) and `enter_flushes_everything` (`handle(Enter)` false, `take_commit()` = 猫が居る, preedit empty, spans empty) pass.
- ✅ T003/AC3 — period.rs `period_decides_and_the_next_char_flushes` for `.`/`?`/`!` (all UNSURE words shown Decided with the period, nothing committed, next `k` commits 猫が居る。 and preedit `k`), `backspace_after_period_undoes_the_forcing` (re-judged, all Pending, next key flushes nothing) pass (ledger period 4 passed).
- ✅ T003/AC4 — keys.rs `commit_all_flushes_and_clears_the_log` (left_context 猫が before, empty after) and `backspace_removes_the_last_keystroke` (kak→か→k→empty; flushed 猫 untouched; empty preedit BackSpace returns false) pass.
- ✅ T003/AC5 — flush_rule.rs `display_by_character_kind` (あめ Pending, が/猫 Decided, k Romaji, `assert_well_formed` covers gaps/caret/markers ▽▼[]|「」), `flushes_left_to_right_with_three_to_the_right` (私は flushed, 猫が好きです stays, same per-keystroke), `a_held_leading_segment_blocks_everything` (12 segments, held あめ, nothing flushes) pass; short_sentence.rs `nothing_flushes_by_itself` (2–4 segment sentences all SURE, nothing committed), `period_then_next_keystroke_flushes`, `enter_flushes` pass (ledger flush_rule 3, short_sentence 3).
- ✅ T003/AC6 — counting.rs `four_segments_do_not_flush` (eng 2 vs engall 3, machine commits nothing for 今日/は/良い/天気) and `five_segments_flush_the_first` (commits 今日 only; re-judge with left context 今日) pass.
- ✅ T003/AC7 — pending_romaji.rs `unfinished_romaji_is_not_judged` (k/ky/n: reading か, generation unchanged; lone n resolves on next key) and keys.rs `empty_preedit_passes_keys_through` pass.
- ✅ T003/AC8 — pending_romaji.rs `unfinished_romaji_is_flushed_not_lost` (kan→かん, kak→かk, kaky→かky, n→ん, ky→ky for both `commit_all` and Enter) and `flushed_plus_rest_equals_typed` (five inputs incl. っ and ん cuts) pass (ledger pending_romaji 3).
- ✅ T003/AC9 — stale.rs `old_result_is_dropped` and `old_result_does_not_flush` pass (ledger stale 2); code lib.rs:247 returns false on generation/reading mismatch before any change.
- ✅ T003/AC10 — `git grep -E 'std::fs|std::net|std::process|ZenzReranker|with_reranker|with_history|with_user_dict|correct_with_gain|UndoCommit|Session' 0913fa7 -- crates/input/src`: 0 hits; only `sweet_engine::romaji::Composer` is used from sweet-engine.
- ✅ T003/IF1, T003/IF2, T003/IF3, T003/IF4, T003/IF5, T003/IF6, T003/IF7, T003/IF8, T003/IF9, T003/IF10, T003/IF11, T003/IF12, T003/IF13, T003/IF14, T003/IF15 — consumes the T002 types unchanged (`use sekkai_rule::{Counting, Request, Response, RuleConfig, flush_count, hold_reasons, is_period, right_counts}`); judged against T002 above.
- ✅ T003/IF16, T003/IF17 — crates/input/Cargo.toml: package `sekkai-input`, lib `sekkai_input`, workspace fields, deps `sekkai-rule` and `sweet-engine` only (dev-dependency `anyhow` for the mock, not a runtime dep); Cargo.lock adds only `sekkai-input`.
- ✅ T003/IF18, T003/IF19, T003/IF20 — `Key`, `SpanKind`, `Preedit` with the specified derives (lib.rs:35-59); `preedit()` builds spans left to right without gaps, caret = text.len(), no marker characters; the Space (U+3000) is part of the Pending span.
- ✅ T003/IF21 — `JudgeTicket` fields and `request()` exactly as contracted (lib.rs:61-80); the mock asserts `fixed` empty, `detect` false, `cut == Some(len)`.
- ✅ T003/IF22, T003/IF23 — `InputMachine` is `Send` (const assert lib.rs:115-118); `new(cfg)`.
- ✅ T003/IF24 — `handle`: empty Space/Enter/Backspace false; non-empty Enter flushes all then false; Char/Space/Backspace true.
- ✅ T003/IF25, T003/IF26 — `take_commit` = `mem::take(out)`; `preedit()` as above.
- ✅ T003/IF27, T003/IF28 — `commit_all` flushes with `Composer::flush` (n→ん, letters kept) and clears `log`; `reset` = `commit_all` (logged choice).
- ✅ T003/IF29, T003/IF30 — `is_active` = head or keys non-empty; `judge_ticket` None when reading empty or already judged; generation bumps only when the computed reading changes (`refresh`).
- ✅ T003/IF31 — `apply_judgment`: stale generation false with no change; else sets segments from `hold_reasons`, `flush_count(&met, &right_counts(n, Counting::Eng), hold)`, flushes into `out`, returns true. Coder choices judged inside the contract: (a) no rule flush while the reading contains a period — consistent with AC3 "その時点では流れず" and E4; (b) a response whose segments do not cover the ticket reading returns false — the Judge contract guarantees coverage, so this only rejects out-of-contract input; (c) Space inserts U+3000 into the reading — Approach leaves width and reading membership to the coder.

Warnings (non-blocking):
- IF31 says "同じなら判定を当て…`true`"; the implementation also returns `false` for a malformed (non-covering) response. Out-of-contract input only; tighten the wording if the behaviour should be contractual.

Contract violations (blocking):
- none (changed paths: Cargo.toml, Cargo.lock, crates/input/Cargo.toml, crates/input/src/lib.rs, crates/input/tests/* — all in `files`).

## T004 — SweetContext.session を新しい状態機械に替え、判定を作業スレッドから主ループに戻し、実物の addon の確認と手順書を作る: pass

- ✅ T004/AC1 — ledger stdout (commit db1a5ab): `ok   model loaded from the addon output: True`, log line `sekkai: zenz model loaded from /nix/store/i7kgksx5hz0hyvn4hb9ar6vdqvpmnp0g-sekkai-0.1.0/share/sekkai/zenz-v3.1-xsmall (system.dict: …/share/sekkai/system.dict)`, `ALL PASSED`, exit 0. run-dbus-harness.sh unsets `SEKKAI_DICT SEKKAI_ZENZ` and uses a private `XDG_DATA_HOME`, so the model can only come from `$pkg`.
- ✅ T004/AC2 — docs/walkthrough.md has 導入 (NixOS flake example, `nix profile install`, restart, `fcitx5-configtool`/profile enabling, `snap()` mtime/size listing of `~/.config/sweet-ime ~/.local/share/sweet-ime` before/after with `diff`), 記録欄; README.md links `docs/walkthrough.md` (db1a5ab README diff).
- ✅ T004/AC3 — lib.rs `SweetContext.machine: InputMachine` (RuleConfig::default()); tests/worker.rs `judgment_from_the_worker_updates_the_preedit_and_flushes_by_the_rule`, `a_result_for_an_older_reading_is_dropped`, `only_the_latest_request_is_judged` (superseded reading never judged), `a_failed_judgment_is_dropped_and_input_goes_on` pass (ledger 4 passed). engine.cpp path: `onLiveReady` → `dispatcher_.schedule` → `applyLive` → `sweet_apply_live(ctx)` → `updateUI`.
- ✅ T004/AC4 — harness ledger: `empty preedit: space/Return/BackSpace not eaten: False`, `short sentence: nothing flushed: ''`, preedit `今日はあめ` clean and underlined without HighLight, `after period: commit ends with 。: True` (`今日は雨。`, preedit `と`), `Return with preedit: commit arrives: True`, `not eaten: False`. walkthrough.md Hyprland section names `gnome-text-editor` with `env -u GTK_IM_MODULE`, sentence and romaji, short sentence, long sentence, 4000-byte note, 記録欄.
- ✅ T004/AC5 — harness ledger: `focus out after 'n': commit: 'ん'`, `focus out after 'k': commit: 'k'`, preedit empty both. walkthrough.md X11 section names xterm (`XMODIFIERS=@im=fcitx`) and mousepad (`GDK_BACKEND=x11`), same sentence, focus change with trailing `n`/`k`.
- ✅ T004/AC6 — `git grep` at db1a5ab: `allow_cloud|sweet_ui_load_theme|SweetUiTheme` in crates/fcitx5 0 hits; `allowCloud|surroundingText|setLeftContext|deleteSurroundingText` in engine.cpp 0 hits; `Session|simeji|keymap|LiveConversionWorker|load_options|with_user_data|with_history|with_user_dict|ZenzReranker|with_reranker|correct_with_gain|UndoCommit` in crates/fcitx5/src 0 hits. Header function set before/after differs only by `sweet_ui_load_theme`; `sweet_set_left_context` kept and ignored (ffi.rs) — satisfies "ほかの sweet_ の関数は残る" and SYNTHESIS 左の文脈.
- ✅ T004/AC7 — `git grep std::fs::write|File::create|OpenOptions|create_dir` in crates/fcitx5/src: 0 hits; the only `eprintln!` are lib.rs:87, 95, 98 (asset results, paths only).
- ✅ T004/IF1, T004/IF2, T004/IF3, T004/IF4, T004/IF5, T004/IF6 — consumes the T001 layout: harness and model/dict lookup use `$out/share/sekkai/…`, `sekkai.so`, IM name `sekkai` (`current input method: 'sekkai'` in ledger); `model_paths()` implements the model order.
- ✅ T004/IF7, T004/IF8 — only `paths::data_dir()` is used (lib.rs:58, 77); no writer calls.
- ✅ T004/IF9, T004/IF10, T004/IF11, T004/IF12, T004/IF13, T004/IF14, T004/IF15 — `Engine::load(&dict, &m, EngineOptions::default())`, `JudgeWorker<J: Judge + Send>` over one `Engine` in a `OnceLock`.
- ✅ T004/IF16, T004/IF17, T004/IF18, T004/IF19, T004/IF20, T004/IF21, T004/IF22, T004/IF23, T004/IF24, T004/IF25, T004/IF26, T004/IF27, T004/IF28, T004/IF29, T004/IF30, T004/IF31 — uses `InputMachine::new/handle/take_commit/preedit/commit_all/reset/is_active/judge_ticket/apply_judgment` and `JudgeTicket::request` exactly as T003 defines; `translate` maps printable ASCII to `Key::Char`, Space/KP_Space, Return/KP_Enter, BackSpace; other keys Pass when empty, Swallow when active (`maps_m001_keys ... ok`).

Warnings (non-blocking):
- engine.cpp adds `TextFormatFlag::DontCommit` to every span so fcitx5 does not commit the client preedit itself on focus out (T004 Log: without it `n` arrived as `nん`). Contract says "全区間 Underline、HighLight は使わない"; DontCommit is additive and the harness proves single delivery (`ん`, `k`).
- IME off (Zenkaku_Hankaku/Muhenkan toggle, `sweet_set_open(false)`) calls `commit_all` — a fourth forced-flush trigger beside 句点類・Enter・フォーカス移動. T004 Approach permits keeping the on/off toggle; it flushes on a user action, not on preedit length or segment count, so N3's Must-not is not met by it.
- A failed judgment is re-requested only after the reading changes (`requested` dedupe by generation); a keystroke that only extends unresolved romaji does not re-request. Matches "次の打鍵で依頼し直す" for reading-changing keys.

Contract violations (blocking):
- none (changed paths: Cargo.lock, crates/fcitx5/{Cargo.toml, src/lib.rs, src/ffi.rs, src/keysym.rs, src/worker.rs, cpp/engine.cpp, cpp/sweet_ime.h, tests/worker.rs, tests/dbus_harness.py, tests/run-dbus-harness.sh}, docs/walkthrough.md, README.md — all in `files`).

## Intent coverage

### SC1 — ユーザーの承認の記録の後に作られた public の `YuSabo90002/sekkai` の `main` で、最初のコミットが親を持たない単独のコミットで、その本文に `https://github.com/frost-1256/sweet-ime`・`aff073b` の完全な SHA・v0.8.6 が書かれ、その tree の SHA が上流 `aff073b` の tree の SHA と一致する。sekkai は tacitype の `.project/MEMBERS.md` に Default branch `main`・Integration `direct` で登録されている。: pass
- ✅ E1: `git rev-list --max-parents=0 db1a5ab` = e9c02ca only; body lines `Source: https://github.com/frost-1256/sweet-ime`, `Commit: aff073b69154d25b11965e54181141508e1abb9c`, `Version: v0.8.6`; tree 37ff47ba54b9b2f72735555f460f06c08749ea3c; `check-provenance: ok` in T001 ledger. STATE.md Log "member repository created after user approval (\"sekkai を作成して登録\")" precedes plan approval (N7). Coordinator `.project/MEMBERS.md` `## sekkai`: `Integration: direct`, `Default branch: main`. Public visibility of the GitHub repository is a remote fact not checked here (final review per PLAN 計画上の解釈).

### SC2 — sekkai の LICENSE に sweet-ime の MIT の著作権表示が残り、README に sweet-ime・Mozc OSS 辞書・SudachiDict・zenz の出典とライセンスが書かれている。辞書もモデルも追跡されていない。: pass
- ✅ T001/AC2, T001/AC3 evidence: LICENSE unchanged with the upstream MIT notice (N5); README 出典とライセンス covers all four sources; `git ls-files` has no dict/model files (E2 search space and check: check-provenance section 4, ok). E2's SC8 privacy check is wave 2 (T006).

### SC3 — sekkai の Nix flake から `nix build` で fcitx5 addon ができ、作者の Linux 機に導入して fcitx5 で `sekkai` の入力メソッドを有効にできる。sweet-ime と並べて入れても addon 名・入力メソッド名・設定とデータの置き場が衝突しない。zenz のモデルはコミットされずに、導入済みの addon から読まれる。: pass
- ✅ D-Bus/machine-proven: `nix build` output passes `check-nix-output.sh` (layout, `sekkai` names, no sweet-ime install names, no `$out/bin`, no curl in closure, model sha256); private fcitx5 loads the built addon, `current input method: 'sekkai'`, and logs the model from `$out/share/sekkai/zenz-v3.1-xsmall` with env overrides unset (T004 ledger). E3/N6: `paths_sekkai` fixes `$XDG_CONFIG_HOME/sekkai`, `$XDG_DATA_HOME/sekkai`; addon/IM/property/log names all `sekkai`. Human-observed (final review, walkthrough.md 導入 steps 5–6): installing on the author's machine, enabling `sekkai` beside `Sweet IME`, and the sweet-ime directory `diff` showing unchanged.

### SC4 — Hyprland 上の text-input-v3 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに日本語の一文を打つと、preedit の決定済みは漢字かな交じり・保留中はひらがなで出て、閾値に届き右に入力済み 3 文節がそろった文節から左から流れ、句点で保留が決定し、Enter で全部流れて改行が入る。preedit に印の文字は入らない。: pass
- ✅ Unit (T003 ledger): display by character kind, left-to-right flush with eng hold 3, period forcing, Enter flush, no markers. D-Bus with the real model (T004 ledger): async judgment updates the preedit (`今日はあめ`), all spans underlined without highlight, no marks, short sentence does not flush, `今日は雨。` committed on the key after `.`, Return with preedit commits then passes; finding: long sentence flushed 5 times before Enter. E4 (held-out, `crates/input/tests/short_sentence.rs`): `nothing_flushes_by_itself`, `period_then_next_keystroke_flushes`, `enter_flushes` ok; harness `short sentence: nothing flushed: ''`. N3 (judgment): flush sites in lib.rs are only `apply_judgment` via `flush_count` with `Counting::Eng` (no flush while a period is present), the Char/Space after a period, and `flush_all` from Enter/`commit_all`/`reset`; no length, count, time or keystroke trigger; `a_held_leading_segment_blocks_everything` holds a 12-segment preedit. IME-off toggle also flushes (user action, see T004 warning). N4 (judgment): no `std::fs`/`std::net`/`std::process` in crates/input/src; no file-writing call and no learning/user-dict/report/UndoCommit caller in crates/fcitx5/src; stderr prints asset paths only. N1/N2 are SC8 (wave 2); in wave 1 no network or surrounding-text code exists in fcitx5/rule/input (`git grep` 0 hits). Human-observed (final review): the Hyprland text-input-v3 walkthrough (walkthrough.md Hyprland section) incl. the newline appearing in the app.

### SC5 — X11 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに同じ一文を入れられ、フォーカスを移すと preedit が全部流れる。: pass
- ✅ E8 (held-out, `crates/input/tests/pending_romaji.rs`): `unfinished_romaji_is_flushed_not_lost` and `flushed_plus_rest_equals_typed` ok; D-Bus `FocusOut` after `n` commits `ん`, after `k` commits `k`, preedit empty, each delivered once (DontCommit). N8: nothing typed is dropped on focus change. Human-observed (final review): the X11 walkthrough (xterm/mousepad via XIM) in walkthrough.md.

### SC6 — 状態機械の単体テストが、文字が末尾に入る・Space が空白・Enter が全部流して改行・句点類で保留を全部決定・フォーカス移動で全部流す・BackSpace が末尾の一打鍵を消す、の各動作と、数え方 `eng` がいちばん右の入力中の文節を数えないこと（`engall` との違い）を固定して通る。: pass
- ✅ T003 ledger: keys 6, period 4, counting 2, pending_romaji 3 passed. E5 (held-out, `crates/input/tests/counting.rs`): `four_segments_do_not_flush` (eng 2 = hold−1, engall 3 would flush), `five_segments_flush_the_first` (eng exactly 3) ok. E6 (held-out, `crates/input/tests/pending_romaji.rs`): `unfinished_romaji_is_not_judged` ok (k/ky/n do not change reading or generation). E7 (held-out, `crates/input/tests/keys.rs`): `empty_preedit_passes_keys_through` ok; also harness empty-preedit Space/Return/BackSpace not eaten.

### SC7 — 共有クレートが sekkai のワークスペースにあり、`Judge`・`Engine`・`logic` と規則の中心を含み、「右の入力済み文節の数」を呼び出し側から受け取る口を持つ。旧 `Session` と `engine/tests/session.rs` はリポジトリにない。: pass
- ✅ Wave-1 part (T002/AC1, T002/AC2): `crates/rule` (`sekkai-rule`) is a workspace member with `Judge`, `Engine`, `logic`, `hold_reasons`/`flush_count`/`right_counts`; `flush_count` takes `right_done` from the caller; ledger logic 14 and rule_core 9 passed. The absence of the old `Session` and `engine/tests/session.rs` (E9) is owned by T005/AC1 in wave 2 per PLAN Intent coverage; at db1a5ab they still exist and no wave-1 task claims their removal, and crates/fcitx5/src no longer references `Session` (T005 prerequisite effect).

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: zenz HF fixed-output fetch not exercised (store seeded); DontCommit added to preedit spans; IME-off toggle flushes the preedit; malformed-response rejection in `apply_judgment`. For final review: SC1 public visibility, SC3 install/side-by-side, SC4 Hyprland and SC5 X11 walkthroughs are human-observed and need recorded walkthrough.md 記録欄 entries; SC7 Session absence and SC8 land in wave 2 (T005, T006).
