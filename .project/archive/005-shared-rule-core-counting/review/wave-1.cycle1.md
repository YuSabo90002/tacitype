# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch. T001 (member sekkai): landing `dfb66bd871aa767620ce422e3573b4bc5e11c463`, `dfb66bd^` = `6ceb66e16c875178c8189be62b54217a8368b363` = task `member_base`; inspected with `git show dfb66bd` in the member bound checkout (HEAD = dfb66bd); coordinator record `86217c0` touches only `.project/`. T002 (coordinator): landing `48ce64876cb8e41f0d0dc0b1be64834d7b138f63`, `48ce648^` = `ae5a816`; `git diff --stat 5705fa8 ae5a816` changes only `.project/build/verify-ledger.jsonl` and the T001 task file, so the product blobs at `ae5a816` equal those at task `base` `5705fa899d1b3189b98d164c45194a9aa9f2697d`; the supplied sidecar is at `48ce648` (judged files are the landing blobs). Verify evidence: T001 orchestrator isolated Verify (`isolate gsd-path-task/tacitype-T001`, base 6ceb66e, exit 0, `.project/build/verify-ledger.jsonl`; its `verify.json` has 30 `test result: ok` lines and 0 failed, including an `11 passed` binary matching the 11 tests of `crates/rule/tests/punct.rs`); T002 orchestrator isolated Verify (`sidecar gsd-path-verify/task-t002-verify`, base 5705fa8, exit 0, `verify.json`: the `--include-ignored` run shows check_privacy 9 passed, engine_model 14 passed, m003_samples_values 2 passed, sim_bunsetsu_compat / sim_flush_samples / sim_keystroke_compat 1 passed each, and the seven `check-privacy: ok` lines ending `すべて ok`). No Verify was re-run.

## T001 — 共有クレート sekkai-rule に E10 の句読点・句読点を前の文節に付ける関数・区切りの安定 K・値の検査を足す: pass

- ✅ T001/AC1 — `crates/rule/tests/punct.rs` `punct_is_exactly_the_six_characters` asserts `PUNCT == ['、','。','，','．','？','！']`, `is_punct` true on the six and false on `・ … ‥ ? ! , .` (plus others); `other_symbols_stay_segments` asserts `attach_punct` returns the input unchanged for [きょうは][・], [きょうは][…], [きょうは][・てんき], [きょうは][…そう], half-width `?` `!` `,` `.と`, and [・][それは]. Recorded Verify exit 0 with punct.rs run (held-out E10).
- ✅ T001/AC2 — punct.rs covers [きょうは][、]→[きょうは、] (`comma_only_segment_merges_into_previous`), [わたしは][、がっこうへ][いきます]→[わたしは、][がっこうへ][いきます], [しかし][、][それは]→[しかし、][それは], [きょうは][、][、] and [きょうは][、。] (and [、][。てんき]) all attached, leading [、][それは] and [、てんき] → `lead` = 3 bytes, punctuation-only readings 。 ？ 、、 、。 → `lead` = whole, empty segments, receiver values kept (`receiving_segment_keeps_its_values`), surface not starting with the run unmoved, `check_invariants` on reading/surface/coordinates, and `comma_segment_is_not_counted_to_the_right` (raw `right_counts` 2 vs attached 1). Implementation `crates/rule/src/punct.rs:74-108`.
- ✅ T001/AC3 — `crates/rule/tests/stable.rs`: `bound_drops_trailing_punct` (きょうは == きょうは、, `・` not dropped), `carry_survival_counts_same_bounds` (+1 / 0, surface ignored, attached comma keeps count), `stable_counts_skip_candidate_and_rightmost` (k=3 counts survival ≥ 2, candidate and rightmost excluded), `stable_one_equals_eng` (exhaustive {0,1,2}^n for n ≤ 6, fixed tuples for 7..=8, against `right_counts(n, Counting::Eng)`). `crates/rule/src/stable.rs:23-46` matches `right_counts` Eng = `n.saturating_sub(i+2)` (`crates/rule/src/rule.rs:131`).
- ✅ T001/AC4 — `crates/rule/tests/values.rs`: `check_hold` 0/5 err, 1..=4 ok, `HOLD_MAX == 4`; `parse_stable_k` errors on "0" "-1" "+3" "1.5" "" "x" "3x" (and " 3", "3 ", "00", overflow), ok on "1" "3" "10"; `parse_punct` only "attach"/"count"; `check_nats` NaN ±∞ negative err, 0 and 3.0 ok; `Punct::default() == Attach`; serde names via `StrDeserializer` ("attach"/"count" ok, "Attach"/"Count" err).
- ✅ T001/AC5 — `git diff --stat 6ceb66e dfb66bd -- crates/rule/src/rule.rs crates/rule/src/engine.rs crates/rule/src/logic.rs crates/rule/tests/rule_core.rs crates/rule/tests/logic.rs crates/rule/Cargo.toml Cargo.lock crates/engine crates/zenz` is empty; `RuleConfig::default()` unchanged (`rule.rs:57`); changed paths are 7 files under `crates/rule`; recorded workspace `cargo test --workspace --locked --release` exit 0, 0 failed.
- ✅ T001/AC6 — `git grep -nE 'std::(fs|net|process)|File' dfb66bd -- crates/rule/src/punct.rs crates/rule/src/stable.rs crates/rule/src/values.rs` returns nothing.
- ✅ T001/IF1 — section header; the names below are defined and re-exported from the crate root (`crates/rule/src/lib.rs:31-42`).
- ✅ T001/IF2 — existing `pub use engine::…` and `pub use rule::{…}` lines unchanged in the diff; no change to rule.rs/engine.rs/logic.rs.
- ✅ T001/IF3 — `pub const PUNCT: &[char] = &['、', '。', '，', '．', '？', '！'];` and `pub fn is_punct(c: char) -> bool` (`punct.rs:15-20`).
- ✅ T001/IF4 — `Punct` with the exact derive list, `#[serde(rename_all = "lowercase")]`, `#[default] Attach`; `parse_punct(&str) -> Result<Punct, String>` accepts only the two strings (`punct.rs:22-39`).
- ✅ T001/IF5 — `Attached { pub lead: usize, pub segments: Vec<SegmentView> }` with `Clone, Debug, PartialEq`; `attach_punct(&[SegmentView]) -> Attached` implements rules (1)–(6) and the reading/surface invariants (checked by tests). See warning on the degenerate leading case.
- ✅ T001/IF6 — `Bound { pub start, pub core_end }` with `Clone, Copy, Debug, PartialEq, Eq, Hash`; `bound(start, end, reading)` subtracts the trailing PUNCT run bytes (`stable.rs:12-25`).
- ✅ T001/IF7 — `carry_survival(&[(Bound, u32)], &[Bound]) -> Vec<u32>` (`stable.rs:30-34`).
- ✅ T001/IF8 — `stable_counts(&[u32], NonZeroU32) -> Vec<usize>` counts j with i < j < n-1 and `survival[j] >= k-1` (`stable.rs:40-46`).
- ✅ T001/IF9 — `parse_stable_k(&str) -> Result<NonZeroU32, String>` requires all ASCII digits, non-empty, nonzero (`values.rs:21-27`).
- ✅ T001/IF10 — `pub const HOLD_MAX: usize = 4;`, `check_hold(usize) -> Result<usize, String>` (`values.rs:7-16`).
- ✅ T001/IF11 — `check_nats(f64) -> Result<f64, String>` finite and ≥ 0 (`values.rs:31-37`).
- ✅ T001/IF12 — error strings are one-line Japanese (`values.rs:14,22,35`, `punct.rs:37`; `stable_k_parse` asserts no newline); no I/O in the new modules (AC6 evidence).
- Consumer check (U1): T003, T004 and T007 task text names `attach_punct`, `Attached`, `Bound`, `bound`, `carry_survival`, `stable_counts`, `parse_stable_k`, `check_hold`, `check_nats`, `HOLD_MAX`, `Punct`, `parse_punct`, `is_punct`, `PUNCT`, `right_counts`/`Counting::Eng`, `RuleConfig::default()` — all exist with the contracted signatures. T004's `InputConfig` derive `Clone, Copy, Debug, PartialEq` is satisfiable (`RuleConfig` is `Clone, Copy, Debug, PartialEq`, `rule.rs:41`; `Punct` is Copy/PartialEq). T004's need to call `hold_reasons(&Response, …)` on attached segments is satisfiable (`Response` fields all `pub`, `engine.rs:71-78`). `flush_count` has no hold upper bound, so hold 4 works. Nothing found missing from `crates/rule` for the later tasks.

Warnings (non-blocking):
- `attach_punct` leaves a leading punctuation-only segment whose surface is longer than its reading (same prefix) unmoved (`punct.rs:97-99`), so for that input a PUNCT-only segment remains in the output and counts to the right; the contract's rule (4) and its surface invariant cannot both hold there, the coder chose the invariant, and no test pins this case. T003/T004 should be aware.
- `Punct`'s serde names are pinned only through `Deserialize`; `Serialize` relies on the same `rename_all` attribute (`punct.rs:24-25`). T003's run.json `config.punct` output test will be the serialization proof.
- The orchestrator Log tail shows only `Running` lines; per-binary counts were read from the recorded `verify.json`.

Contract violations (blocking):
- none

## T002 — 互換の柵 — 依存を sekkai 6ceb66e に切り替え、規則の中心を共有クレートに替えて fixture と M003 の samples の値を固定し、秘匿検査の検査 2・5 を直す: pass

- ✅ T002/AC1 — Cargo.toml has the three lines with identical URL `https://github.com/YuSabo90002/sekkai` and rev `6ceb66e16c875178c8189be62b54217a8368b363` (diff `Cargo.toml:19-21`); Cargo.lock: three sources `git+https://github.com/YuSabo90002/sekkai?rev=6ceb66e…#6ceb66e…`, no `frost-1256/sweet-ime`; Verify's `grep -cF … = 3`, `! grep -q frost-1256/sweet-ime` and `! cargo tree --locked -d -e normal | grep -qE "^(sweet-|sekkai-)"` passed (exit 0).
- ✅ T002/AC2 — `src/engine/mod.rs` and `src/engine/logic.rs` deleted, `test ! -e src/engine` passed; `src/lib.rs:7` `pub use sekkai_rule as engine;`; the only tests change is the load call in `tests/engine_model.rs:9` (its `use tacitype::engine::…` line unchanged); `git grep Engine::load` finds only `src/assets.rs:93` inside `Assets::load_engine`.
- ✅ T002/AC3 — `judge_and_flush` builds `RuleConfig` and calls `hold_reasons(&resp, &rule_cfg, reselected, &r.learned.instant)` and `flush_count(&ready, &right_done, rule_cfg.hold)` (`src/sim/mod.rs` diff hunks at 654-683 and 704-711); the five `if` conditions and the manual flush loop are removed; tacitype `HoldReason` enum/serde/`order()` unchanged (diff only adds `From<RuleHoldReason>` in the same order); `add_reason` and `clock - tr.appear >= hold` → `extended` kept; no hunk touches `judge_and_apply` (`src/sim/mod.rs:429`).
- ✅ T002/AC4 — recorded `--include-ignored` run: sim_keystroke_compat 1 passed, sim_bunsetsu_compat 1 passed (M005 E1, N5).
- ✅ T002/AC5 — `tests/m003_samples_values.rs` asserts keystroke `main` 77/1/rate 1/77/final_accuracy 0.927083 (±1e-6) and bunsetsu 72/1/1/72/0.927083, with `run.json config.rule == "m003"`, one `EXTRA_ARGS` insertion point for T003; recorded run 2 passed (85 s); sim_flush_samples 1 passed, file unchanged in the diff.
- ✅ T002/AC6 — the simeji row is removed from `scripts/privacy-allowlist.tsv` (10 data rows remain); recorded `check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）`; the two rewritten tests use `SUDACHI_ROW` (`tests/check_privacy.rs:99-148`, one renamed to `allowlist_without_sudachi_loader_fails_the_deps_check`); check_privacy 9 passed under `--include-ignored`.
- ✅ T002/AC7 — check 2 (`scripts/check-privacy.sh:129-212`) fails tracked `*.log` unconditionally and any tracked `*.tsv` not named in `scripts/privacy-tsv-allowlist.tsv` (plus named-but-untracked rows); `read_tsv_allowlist` rejects non-2-column rows, wildcard/directory/absolute/`..` paths and empty reasons; the allowlist has 2 rows, each a concrete file path with a non-empty reason; self-tests `unchanged_copied_tree_passes_the_index_check`, `unnamed_tracked_tsv_fails_the_index_check`, `tracked_log_fails_the_index_check` (`tests/check_privacy.rs:223-255`) are in the 9 passed; recorded `check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ`.
- ✅ T002/AC8 — recorded plain `cargo test --locked --release` all `test result: ok` with 0 failed, and `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` ended `check-privacy: すべて ok`.
- ✅ T002/IF1 — section header; contract realized below.
- ✅ T002/IF2 — the three Cargo.toml lines in the contracted order and one-line form, identical URL and rev (AC1 evidence).
- ✅ T002/IF3 — Cargo.lock sources for the three packages are `git+https://github.com/YuSabo90002/sekkai?rev=REV#REV`, no sweet-ime source, no `sweet-`/`sekkai-` duplicates (AC1 evidence).
- ✅ T002/IF4 — `pub use sekkai_rule as engine;` and no judgment-layer copy in tacitype (AC2 evidence; the 11 tests files using `tacitype::engine::…` compile and pass).
- ✅ T002/IF5 — `impl Assets { pub fn load_engine(&self, model: Model, opts: EngineOptions) -> anyhow::Result<Engine> }` passes `system_dict()` and `zenz_dir(model)` (`src/assets.rs:90-94`); all six call sites use it.
- Changed paths: the landing diff touches only the 16 declared `files` plus the T002 task file, whose diff is orchestrator fields (`status`, `agent`, `base`) and appended Log entries only. The coder's staged `git rm --cached src/engine` slip was undone before landing; the landed deletion of `src/engine/*` is the intended AC2 change.

Warnings (non-blocking):
- The landing commit's parent is `ae5a816`, not the task `base`; the intervening commits change only `.project/` (identity proven above).
- `struct View` (`src/sim/mod.rs:310`) remains for the m002 path; no effect on criteria.

Contract violations (blocking):
- none

## Intent coverage

### SC1 — tacitype の依存が、sekkai の共有クレートと `sweet-engine`・`sweet-zenz` を同じ sekkai の rev に固定する。そのうえで、tacitype の sim・eval コマンドについて次の 2 点が成り立つ。 `--rule m002` の fixture がバイト一致する。 M003 の samples の値が切り替え前と一致する。: pass
- ✅ T002 pins `sekkai-rule`, `sweet-engine`, `sweet-zenz` to the same rev 6ceb66e with one URL (T002/AC1); `--rule m002` keystroke and bunsetsu fixtures byte-match excluding time columns (T002/AC4, E1, N5 — recorded 1 passed each); M003 samples values 77/1 and 72/1 with 92.71 % (T002/AC5, recorded 2 passed). Re-pinning to the published rev and the explicit `punct = count` comparison remain T003/AC1–AC2 in wave 2.

### SC6 — tacitype の秘匿検査と sekkai の秘匿検査が、両方通る。tacitype の検査は、`*.log`・`*.tsv` を足した検査 2 と、更新した検査 5 を含む。: pass
- ✅ tacitype side owned by this wave: check 2 with `*.log`/`*.tsv` and updated check 5 (10 rows) pass, with failing self-tests for each (T002/AC6, AC7; recorded `check-privacy: すべて ok` under `CHECK_PRIVACY_SCOPE=generated`). N8 (judgment): `scripts/privacy-allowlist.tsv` rows each name a concrete crate, version, file, pattern, count and reason; `scripts/privacy-tsv-allowlist.tsv` rows each name one concrete file with a reason; no wildcard or directory rows, and the script rejects them. E12's strict tree form and the sekkai 5-check run are not part of this wave's owned ACs (sekkai side: T007/AC6 and project Verify); T001's new modules contain no I/O (T001/AC6).

### SC7 — sekkai と tacitype の単体テストが、`gold`・`eng`・`stable:K` のそれぞれで次の 2 点を固定して通る。成功基準 3 の測定の記録は、この扱いで数えたことを示す。 「、」だけの文節は、右の入力済み文節の数に入らない。 前の文節が流れたときは「、」も一緒に流れ、preedit に単独で残らない。: pass
- ✅ Shared-crate portion owned by T001: `attach_punct` merges comma-only segments into the preceding one and the attached output gives one fewer right count than the raw input (T001/AC2, `comma_segment_is_not_counted_to_the_right`); `stable_counts` with k=1 equals `eng` and the bound ignores an attached trailing comma (T001/AC3). Held-out E10: `crates/rule/tests/punct.rs` fixes the six-character set and that `・`/`…`/half-width symbols stay segments (T001/AC1), recorded Verify exit 0 with the punct binary passing. Per-counting tests in tacitype and the IME state machine and the measurement record remain T003/AC6, T004/AC1–AC2, T006/AC3.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T001 `attach_punct` keeps a leading punctuation-only segment with surface longer than its reading as a segment (`crates/rule/src/punct.rs:97-99`), untested; `Punct` Serialize names unpinned until T003. `crates/rule` is frozen after publication (U1), so these cannot be changed later without a second publication.
