# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: reconstructed product — verify sidecar `gsd-path-verify/wave-1-cycle-1` at review base `d9b51c0b35efbade329c28d94c4f2c3d4c0d461b`; each task judged from `git show <landing>` (`landing^..landing`) against its recorded `base`, plus the orchestrator's isolated Verify output in the task Log and `.project/build/verify-ledger.jsonl` (stdout `test result:` lines read from the ledger). Provenance: `30166d1^` = `7641b91` (T001 base), `c242126^` = `1557829` (T002 base), `aa70802^` = `58aa1fe` (T003 base). No task Verify or project Verify was re-run.

## T001 — M002 打鍵単位の一致の柵を立て、判定要求に右の読みの切り位置 cut を足す: pass

- ✅ T001/AC1 — `tests/fixtures/m002-samples-keystroke-metrics.csv` added in `30166d1` (header equals `METRICS_HEADER_KEYSTROKE`, `reeval_p95_ms` blank, numbers/settings only). `git diff --stat 476a1f6 7641b91 -- . ':!.project'` is empty (base code = M002). Log records the commands, base SHA `7641b91…` and sha256 `66e3379f…08a7`; `sha256sum` at review base matches; fixture unchanged by T002/T003 (`git diff 30166d1 d9b51c0 -- tests/fixtures` empty).
- ✅ T001/AC2 — ledger stdout for T001: `keystroke_eval_matches_m002_except_the_time_column` 1 passed (138.49s) and `bunsetsu_eval_matches_m001_except_the_time_column` 1 passed (69.86s) under `--include-ignored`; `tests/sim_bunsetsu_compat.rs` not modified by `30166d1`.
- ✅ T001/AC3 — `src/engine/mod.rs` adds `pub cut: Option<usize>`; `None` keeps `logic::cut_points(&top.segs, &judged, req.right_context)` unchanged (`match req.cut`); AC2 byte match and engine_model 14 passed in the ledger.
- ✅ T001/AC4 — `logic::check_cut` (0 < c <= len, char boundary) and `logic::cut_points_at` (`end <= c` → c, else full end) in `src/engine/logic.rs`; `tests/engine_logic.rs` `fixed_cut_splits_segments_at_c`, `fixed_cut_is_checked`; `tests/engine_model.rs` `cut_at_the_end_is_the_full_judgment` (same Response and score-call count as the full judgment), `cut_segments_take_the_truncated_judgment`, `bad_cut_is_an_error`; engine_logic 14 and engine_model 14 passed in the ledger.
- ✅ T001/AC5 — `examples/calibrate.rs` three literals get `cut: None`; `src/sim/mod.rs` change is only `cut: None` in the M002 request; full `cargo test --locked --release` ok in the ledger (examples built), exit 0.
- ✅ T001/IF1, T001/IF2, T001/IF3, T001/IF4, T001/IF5 — `Request.cut` field, `None`/`Some(c)` semantics and error cases match the contract (src/engine/mod.rs doc comment and judge path); `Response` shape unchanged.
- ✅ T001/IF6, T001/IF7, T001/IF8 — fixture as specified; `tests/sim_keystroke_compat.rs` centralizes args in `keystroke_eval(dir, corpus, extra)` and compares blanked `metrics.csv` byte for byte.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none — changed paths are the 8 declared files plus the task file (frontmatter `status`/`agent`/`base` and Log appends only).

## T002 — 流す時点で決める規則（rule = "m003"）を既定にし、M002 の規則を rule = "m002" で選べるようにする: pass

- ✅ T002/AC1 — `config/default.toml` adds `rule = "m003"`; `Rule::M003` is `#[default]` (src/sim/config.rs); `judge_step` dispatches to new `judge_and_flush`, which sends `fixed: &[]`, `detect: false`, replaces every track surface with the response surface, and flushes from the left only while `ready[i]` (threshold/agree/hold conditions in this judgment) and `right_done(tr.end) >= hold`; left context is `left` (flushed surfaces, cleared at paragraph end/context break). `check_flushes` in tests/sim_flush_rule.rs asserts `(fixed, detect) == (0, false)` for every mock call.
- ✅ T002/AC2 — `flush_first` records `FlushRecord {start,end,right_done,margin,forced}` when `record` (M003 only); rows get `take_flushes` (period → next input row; `continues` → `carry` to next sentence's first row; paragraph end → last row). `check_flushes` asserts one record per segment on the row of its `flushed_step` with matching `forced`; m002 run asserts `flushes.is_none()` on all rows.
- ✅ T002/AC3 — `tests/sim_flush_samples.rs` `default_sim_on_the_samples_flushes_only_by_the_m003_rule_or_by_force` 1 passed (60.27s) in the ledger: `run.json config.rule == "m003"`, record count == `log.jsonl` rows, non-forced flushes `right_done >= 3` and margin non-null `>= 3.0`; runs default `learn` and prints the instant count. Margin +∞ handled per the Orchestrator answer (a): `margin_json` writes `"inf"`, `null` only for no judgment value; Log: 86 non-forced flushes (1 at +∞), learn instant 8 (non-zero).
- ✅ T002/AC4 — `n2_a_long_preedit_below_the_threshold_flushes_only_by_force` passed (12-bunsetsu preedit below threshold: no flush until paragraph end; keystroke case flushes only at the keystroke after `？`); `judge_and_flush` has no length/size/time flush path; forced flushes only via `pending_flush`/`flush_all` (period, paragraph end, context break).
- ✅ T002/AC5 — E1: `e1_exactly_hold_complete_bunsetsu_flushes_and_hold_minus_one_does_not` passed (step 7 `かきくけ` with `けこ` incomplete → no flush; step 9 → `flush(0,3,3,10.0,false)`); `SentenceState::right_done` = `k - gold_ends[..k].partition_point(|e| e < end)` with `k = gold_done - 1` (src/sim/mod.rs), i.e. `#{ j < done : start_j >= end }`.
- ✅ T002/AC6 — E2: `e2_the_rest_of_a_gold_bunsetsu_the_leftmost_segment_ends_inside_is_not_counted` passed (engine `か` inside gold `かき`: no flush at 7, flush at 9 with `right_done` 3); counting uses start positions, not ends.
- ✅ T002/AC7 — E3: `e3_a_left_segment_below_the_threshold_stops_the_flush_until_a_later_judgment` (no flush steps 0–4, three segments flush together at 5) and `e3_a_held_left_segment_also_stops_the_flush` passed; loop `for ok in ready { … break }` stops at the first failing segment.
- ✅ T002/AC8 — E5: `e5_an_instant_reading_skips_the_threshold_but_not_the_count` passed (instant `か` margin 1.0: no flush at `right_done` 2, flush at 3; non-instant contrast all forced); code skips Threshold/Homophones for `instant` but always applies `right_done >= hold`.
- ✅ T002/AC9 — E6: `e6_surfaces_change_until_the_flush_and_flushed_text_is_only_left_context` passed (`か3` = surface of the flushing judgment, history `か0…か3`, later `Request.reading` never contains `か`, `left_context` = `か3` then `か3き4く4け4こ4`, cleared after paragraph end).
- ✅ T002/AC10 — `tests/sim_keystroke_compat.rs` passes `--rule m002`, asserts `run.json config.rule == "m002"` and no `flushes` key on any row; `tests/sim_bunsetsu_compat.rs` runs `--step bunsetsu --rule m002` and the config-file path (`step = "bunsetsu"`, `rule = "m002"`), `NEW_STEP_FIELDS` gains `flushes`; ledger: keystroke compat 1 passed (141.52s), bunsetsu compat 1 passed (65.62s); fixtures unchanged.
- ✅ T002/AC11 — `rule`/`right_reading` live on `SimConfig`, not `Decision`; `src/eval/metrics.rs` untouched (`git diff 1557829 c242126 -- src/eval/metrics.rs` empty); both compat tests byte-match the header and rows.
- ✅ T002/AC12 — `the_reading_cut_follows_right_reading_and_m002_passes_none` passed: preedit cuts `[3,6,9,12,15,15]`, completed `[3,6,9,9,15,15]`, no complete bunsetsu → whole preedit, m002 all `None`; CLI (`rule_and_right_reading_are_cli_options_of_sim_eval_and_learn`) and config key (`tests/default_config.rs` `rule_and_right_reading_default_and_accept_the_alternatives`) both select it.
- ✅ T002/AC13 — `e1_the_bunsetsu_driver_counts_the_bunsetsu_appended_at_this_step` passed; bunsetsu driver sets `st.gold_done = bi + 1` before `judge_step`.
- ✅ T002/AC14 — `the_decided_step_is_the_flush_step_and_feeds_the_instant_set` passed (`decided_step == Some(flushed_step)` for rule flushes, `build_sets` instant `{か, き}`, `PointSummary.detected_in_grace == 0`); Log: hold.csv `detected_in_grace` 0 for hold 1–3.
- ✅ T002/AC15 — mock-judge tests only add `rule: Rule::M002`, `right_reading: RightReading::Preedit`, `flushes: None` (no expectation changes); ledger: full `cargo test` ok, sim_flush_rule 12/12, sim_cli 1/1, eval_cli 3/3, learn_cli 2/2, default_config 8/8; spec refs use `M003 SCn`/`M003 En`; no `unwrap()`/`expect(` added under src/.
- ✅ T002/IF1, T002/IF2, T002/IF3, T002/IF4, T002/IF5 — consumes `Request.cut` as defined by T001 (`Some(preedit.len())` / `Some(ends[done-1] - offset)`; m002 `cut: None`).
- ✅ T002/IF6, T002/IF7, T002/IF8 — fixture untouched; compat test extended with `--rule m002` and the `flushes` absence check.
- ✅ T002/IF9, T002/IF10, T002/IF11, T002/IF12, T002/IF13 — `Rule {M003 default, M002}` and `RightReading {Preedit default, Completed}` with the specified derives and `rename_all = "lowercase"`; `SimConfig` `#[serde(default)]` fields; `config/default.toml` top-level keys; `--rule`/`--right-reading` `Option<…>` on `SimArgs`/`EvalArgs`/`LearnArgs`, applied in sim/eval/learn `run_cli`.
- ✅ T002/IF14, T002/IF15, T002/IF16 — `FlushRecord` fields as specified (`margin: Option<f64>` with `#[serde(with = "margin_json")]` per the recorded Orchestrator answer (a), round-trip test `an_infinite_margin_is_written_as_inf_and_no_value_as_null` passed); `StepRecord.flushes` `#[serde(default, skip_serializing_if = "Option::is_none")]`, `None` under m002.

Warnings (non-blocking):
- `FlushRecord.margin` JSON adds the string form `"inf"`/`"-inf"` beyond the literal contract shape; this is the orchestrator's recorded ruling (a) in the T002 Log and its documentation is assigned to T004.
- `tests/sim_cli.rs`, `tests/eval_cli.rs`, `tests/learn_cli.rs` are declared but unchanged; they pass under the new default per the ledger.

Contract violations (blocking):
- none — changed paths are within `files` plus the task file (frontmatter and Log appends only); `judge_and_apply` body unchanged except the `margin: None` Track initializer.

## T003 — 右の読みの 2 案を Tatoeba の部分集合で測り、U1 の規則で right_reading の既定を決めて記録する: pass

- ✅ T003/AC1 — Log records `fetch-tatoeba.sh` with `bz2_sha256 2aa65d2d…f373` and `text_sha256 9dc1d2ae…affb` (M002 values), `head -n 500` subset method with `cmp` check and sha256 `9a42c84d…181c`, both `eval --right-reading preedit|completed` commands, key `metrics.csv` values, `main_elapsed_s` 118.75 / 208.30, loadavg readings; subset runs are not in the task Verify.
- ✅ T003/AC2 — `docs/public-corpus.md` gains `## 右の読みの 2 案（部分集合）` with the `| key | preedit | completed |` table (all 12 required keys), percent note line, `既定: preedit`, `先頭 500 文`, samples table beside the prototype values (74, 1, 49.65, 34.56), and the 正解の文節境界 / IME が知り得ない approximation line; diff contains only aggregate numbers, commands and sha256 (no corpus text); existing M002 sections unchanged (diff is addition only).
- ✅ T003/AC3 — intervals 0.64–4.16 % and 0.72–4.64 % overlap (spot-checked Wilson for 4/243 ≈ 0.642–4.155 %), so U1 gives `preedit`; `config/default.toml` `right_reading = "preedit"` and `RightReading` `#[default] Preedit` (comment-only changes); numeric defaults unchanged.
- ✅ T003/AC4 — ledger stdout for T003: right_reading_doc 4 passed (`both_readings_use_the_same_subset`, `rates_and_wilson_intervals_recompute`, `default_follows_the_u1_rule_everywhere`, `section_states_its_approximation_and_size`), public_corpus_doc 4 passed, default_config 8 passed, exit 0.
- ✅ T003/AC5 — ledger: `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` all ok; outputs under `~/.cache/tacitype/corpus/tatoeba` and `out/`; nothing derived committed in `aa70802`.
- ✅ T003/IF1, T003/IF2, T003/IF3, T003/IF4, T003/IF5 — uses T002's `--right-reading`, `RightReading`, and `right_reading` key as defined.
- ✅ T003/IF6, T003/IF7, T003/IF8 — section heading, table, and `既定:` line defined as specified; `tests/right_reading_doc.rs` parses them for T005 to preserve.

Warnings (non-blocking):
- Timing values for the two readings were measured under varying host load (recorded in the Log and the doc); not used for the decision.

Contract violations (blocking):
- none — changed paths are the 4 declared files plus the task file (frontmatter and Log appends only).

## Intent coverage

### SC1 — 新しい規則（流す時点で決める規則）が `sim`・`eval`・`learn` の既定になる。規則の中身は次のとおり。 preedit の各文節は、判定のたびに preedit 全体の変換で表記が決まり直す。流すまでは表記も区切りも変わってよい。 preedit のいちばん左の文節は、2 つの条件を同じ判定で満たしたときだけ流れる。1 つ目は、その文節より右に入力済みの正解文節が `hold` 個（既定 3）以上あること。入力中の文節は数えない。2 つ目は、その判定で確信が閾値以上で、下書きと zenz が一致し、有効な保留条件に当たらないこと。どちらかが欠ければ流れず、その右の文節も流れない。 決定の判定には、流し済みの文字列を左の文脈として渡す。左の文脈は文頭から、段落の切れ目まで。 句点類と段落末の扱いは M002 と同じ。preedit の長さや文節数を理由に、閾値に届かない文節が流れることはない。 `steps.jsonl` の流しの記録には、流れた文節ごとに、その判定での右の入力済み正解文節の数・margin・強制かどうかが載る。samples で実行すると、強制でない流しはすべて「右の入力済み正解文節が `hold` 以上、margin が閾値以上」である。: pass
- ✅ Default `rule = "m003"` / `Rule::M003` for sim, eval and learn (T002/AC1, AC15); `judge_and_flush` re-derives every surface and segmentation per judgment with nothing fixed, flushes the leftmost segment only when `right_done >= hold` and the same judgment's conditions hold, stops at the first failure; left context = flushed surfaces cleared at paragraph end; forced flushes only for period class, paragraph end and context break (T002/AC4); `steps.jsonl` `flushes` carry `right_done`/`margin`/`forced` (T002/AC2); samples run `sim_flush_samples` 1 passed in the T002 ledger with every non-forced flush `right_done >= 3`, margin `>= 3.0` (+∞ as `"inf"`, Orchestrator answer (a)).
- ✅ E1 (held-out) — `e1_exactly_hold_complete_bunsetsu_flushes_and_hold_minus_one_does_not` and `e1_the_bunsetsu_driver_counts_the_bunsetsu_appended_at_this_step`: ok in T002 ledger (sim_flush_rule 12 passed).
- ✅ E2 (held-out) — `e2_the_rest_of_a_gold_bunsetsu_the_leftmost_segment_ends_inside_is_not_counted`: ok in T002 ledger.
- ✅ E3 (held-out) — `e3_a_left_segment_below_the_threshold_stops_the_flush_until_a_later_judgment`, `e3_a_held_left_segment_also_stops_the_flush`: ok in T002 ledger.
- ✅ E4 (criterion SC1) — period class decides all and flushes at the next input, paragraph end/context break flush all and clear `left` (src/sim/mod.rs end-of-sentence block; `e6_…` and `n2_…` tests assert `ForceReason::Period`/`ParagraphEnd` and the cleared left context).
- ✅ E5 (held-out) — `e5_an_instant_reading_skips_the_threshold_but_not_the_count`: ok in T002 ledger.
- ✅ E6 (held-out) — `e6_surfaces_change_until_the_flush_and_flushed_text_is_only_left_context`: ok in T002 ledger.
- ✅ N2 (criterion SC1) — `n2_a_long_preedit_below_the_threshold_flushes_only_by_force`: ok in T002 ledger; no length/size/time flush path in `judge_and_flush`.

### SC2 — M002 の規則が設定 `rule = "m002"`（CLI `--rule m002`）で選べる。`--step bunsetsu --rule m002` の samples の `metrics.csv` は、時間の列を除いて M001 の fixture（tests/fixtures/m001-samples-metrics.csv）と一致する。打鍵単位の `--rule m002` の samples の `metrics.csv` は、時間の列を除いて M002（base 476a1f6）の出力と一致する。`metrics.csv` の既存の列は、名前も定義も変えずに残る。早期確定・誤確定の数え方も、正解側の文節単位のまま変えない。: pass
- ✅ `--rule m002` and `rule = "m002"` select `judge_and_apply` (unchanged M002 body). T002 ledger: `bunsetsu_eval_matches_m001_except_the_time_column` 1 passed (CLI and config-file paths, run.json `rule == "m002"`), `keystroke_eval_matches_m002_except_the_time_column` 1 passed against the T001 fixture made at M002-identical code; both assert no `flushes` key. `src/eval/metrics.rs` untouched; rule fields excluded from `Decision`/CSV (T002/AC10, AC11).
- ✅ E7 (criterion SC2) — byte match except `reeval_p95_ms`, both fixtures unchanged since T001.
- ✅ N5 (criterion SC2) — column names/definitions unchanged (header byte-matched in both compat tests).

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: `FlushRecord.margin` serializes +∞ as `"inf"` per the Orchestrator answer (a) in the T002 Log — T004 must document it in README's `steps.jsonl` description. Constraints checked: no corpus text in diffs/docs/Logs (aggregates and sha256 only); sweet-ime pin unchanged (`git diff 476a1f6 d9b51c0 -- Cargo.toml Cargo.lock flake.nix flake.lock` empty); numeric defaults unchanged; `--rule m002` byte-identical per the compat tests.
