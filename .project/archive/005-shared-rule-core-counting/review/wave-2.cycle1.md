# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch. Coordinator sidecar at `461424e52c42572e4f2ce6b57cd0fab76a4ff5af`; member bound checkout at `a8c6b2e95dd483508c17d499f3c8aabb1c0a5d7e` (read-only `git show`/`git diff`). Identities:
- T003 (coordinator): landing `d4259c34d178fb57be64e50a3f3e5ee94671c762`, `d4259c3^` = `d756b11282c0c63f838b481301947fe080ae519f` = task `base`. `git diff --stat d4259c3 461424e` changes only `.project/build/verify-ledger.jsonl`, so every product blob judged in the sidecar equals the landing blob.
- T004 (member): landing `d3b2f2769c892d36f1fa5ce9d6e74c9be5861061`, `d3b2f27^` = `dfb66bd871aa767620ce422e3573b4bc5e11c463` = task `member_base`. The coordinator record `39c165a` changes only the T004 task file.
- T005 (member): landing `a8c6b2e95dd483508c17d499f3c8aabb1c0a5d7e`, `a8c6b2e^` = `d3b2f27` (cherry-picked), not `member_base`. `git diff --name-only dfb66bd d3b2f27` is only `crates/input/**`, which is disjoint from T005's files. So the T005 files at `d3b2f27` equal those at `dfb66bd`, and the patch blobs on `member_base` equal the landing blobs. The coordinator record `b9a8a2b` changes only the T005 task file.

Verify evidence (no Verify was re-run):
- T003: orchestrator isolated Verify, `sidecar gsd-path-verify/task-t003-verify`, base d756b11, exit 0. Ledger row commit d4259c3, evidence `T003/attempt-2/verify.json`: 40 `test result: ok` lines and 0 failed. In the `--include-ignored` set, `sim_counting` 7 passed (214.76 s) and `sim_punct` 7 passed. The output ends with seven `check-privacy: ok` lines and `すべて ok` (check 5: 10 entries).
- T004: orchestrator isolated Verify, `isolate gsd-path-task/tacitype-T004`, base dfb66bd, exit 0. Ledger row commit d3b2f27, evidence `T004/attempt-1/verify.json`: 33 ok lines and 0 failed. The run includes `crates/input` tests `punct.rs`, `reload.rs`, `stable_k.rs` and the 7 existing files, plus `crates/fcitx5/tests/worker.rs`.
- T005: orchestrator isolated Verify, `isolate gsd-path-task/tacitype-T005`, base dfb66bd, exit 0. Evidence `T005/attempt-1/verify.json` and the T005 Log show `check-nix-output: ok (/nix/store/9r6ryjad…-sekkai-0.1.0)`, fcitx5 tests 1 + 9 passed, and the D-Bus harness with every scene `ok` and `ALL PASSED`.

U1 freeze: `git diff --stat dfb66bd a8c6b2e -- crates/rule crates/engine crates/zenz` is empty.

## T003 — 公開した sekkai の rev に 3 クレートを固定し、sim・eval に数え方 gold・eng・stable:K と句読点の扱い attach・count を足す: pass

- ✅ T003/AC1 — The three `Cargo.toml:19-21` lines use the identical URL `https://github.com/YuSabo90002/sekkai` and the same rev `dfb66bd871aa767620ce422e3573b4bc5e11c463`, which is not 6ceb66e. That rev is the T001 landing, published per STATE.md Log「U1 published: … at dfb66bd…」, and the T003 Log records `published sekkai rev: dfb66bd…` from `git ls-remote`. The Cargo.lock diff is exactly the 3 `source` lines of sekkai-rule, sweet-engine and sweet-zenz. The T003 Log records one networked `cargo fetch` (redispatch resolved from cache). Recorded Verify ran with `CARGO_NET_OFFLINE=true` and passed its `! cargo tree --locked -d … grep -qE "^(sweet-|sekkai-)"` and rev-grep checks (exit 0).
- ✅ T003/AC2 — `tests/sim_keystroke_compat.rs` and `tests/sim_bunsetsu_compat.rs` are absent from the landing diff and ran in the recorded `--include-ignored` set (1 passed each). `tests/m003_samples_values.rs` sets `EXTRA_ARGS = ["--punct","count"]` and asserts keystroke 77/1 and bunsetsu 72/1 with run.json `config.counting == "gold"` and `config.punct == "count"`. The new `bunsetsu_main_row_is_the_same_with_punct_attach` asserts 72/1 under `attach`. Recorded run: 3 passed.
- ✅ T003/AC3 — The `--counting` flag (value parser `Counting::parse`, `value_name = "gold|eng|stable:K"`) is on `SimArgs` and `EvalArgs` (`src/cli.rs` diff). The `SimConfig.counting` field is `#[serde(default)]`, default `Gold` (`src/sim/config.rs`), and serializes through `Display` into run.json `config`. `tests/sim_counting.rs` covers this: `e3_sim_shows_the_counting_and_stable_1_equals_eng` checks the default `gold`, `eng` and `stable:3`. `e3_eval_shows_the_counting_keeps_the_metrics_columns_and_runs_hold_4` checks the metrics.csv header equals `METRICS_HEADER_KEYSTROKE` and `counting = "stable:2"` from the file. Both are in the recorded 7 passed.
- ✅ T003/AC4 — Held-out E2, `tests/sim_counting.rs`:
  - `e2_a_k_that_is_not_an_integer_of_at_least_1_exits_2_and_writes_nothing` runs `stable:0`, `-1`, `1.5`, empty, `x`, `+3` and others, on both sim and eval, and gets exit 2 with no output dir.
  - `e2_a_counting_other_than_gold_with_bunsetsu_or_m002_exits_2_on_the_command_line` covers the combinations from the CLI and from the file mixed with the CLI. `load_with_overrides` raises `UsageError`, mapped to `EXIT_USAGE` 2 in `src/main.rs`, before any output; eval now loads the config first.
  - `e2_an_invalid_counting_or_punct_in_the_config_file_is_an_error_with_no_output` covers `stable:0` in the file.
  - `stable:1 == eng`: the samples run compares gold.jsonl, log.jsonl and the steps `flushes`. In `tests/sim_punct.rs`, `a_stable_1_counts_the_same_as_eng` compares the whole untimed log under both mock placements and both punct values.
  - Recorded `--include-ignored` run passed.
- ✅ T003/AC5 — The `--punct` flag uses `PossibleValuesParser` and then `parse_punct`. `SimConfig.punct` is `#[serde(default)]` = `Attach`. `Rules.attach = punct == Attach && step == Keystroke && rule == M003` (`src/sim/mod.rs`). run.json `config.punct` is asserted `"attach"`/`"count"` in sim_counting and m003_samples_values. `attach_takes_effect_on_the_m003_keystroke_path_only` checks that the logs are identical for attach and count on keystroke/m002, bunsetsu/m003 and bunsetsu/m002. This also serves as the Serialize proof that wave 1 asked for (`serde_json::to_value(Punct::Count) == "count"`).
- ✅ T003/AC6 — `tests/sim_punct.rs`, mock judge, covers `gold`, `eng` and `stable:3`:
  - (a) `a_a_comma_only_segment_is_not_counted_to_the_right`: か flushes at 8/8, 8/10 and 10/12 (count/attach). Under count the comma segment exists; under attach no `、` segment exists.
  - (b) `b_the_comma_flushes_with_the_preceding_segment_and_never_stays_alone`: under count, `、く` stays behind き. Under attach no step's kana starts with `、`, and `き、` flushes unforced by the rule.
  - E9 `、、`/`、。` attach. E9 `！？`: `き！` flushes forced `Period`, then `？` flushes forced `Punct` on the same step (flush starts [0,3,9]).
  - The output equals count's. `・` and `…` stay segments.
  - Under `gold` the right count is complete gold bunsetsu, which carry their punctuation, so (a) is pinned as "the comma-only engine segment is no flush unit". This is the briefed, accepted reading. Recorded 7 passed.
- ✅ T003/AC7 — `validate` uses `check_hold` (1..=4). `tests/sim_rules.rs` rejects 0 and 5 and accepts 1..=4. `config/default.toml` has the hold note 1..=4 and the `counting = "gold"` and `punct = "attach"` lines. `tests/default_config.rs` `counting_and_punct_are_written_and_default` also asserts that the default hold stays 3. The hold-4 sim and eval run, with the `hold.csv` column `1,2,3`, is asserted in `e3_eval_…_runs_hold_4`. `src/eval/compare.rs` is untouched.
- ✅ T003/AC8 — The recorded plain `cargo test --locked --release` is all ok. `tests/sim_flush_samples.rs` is unchanged in the diff and passed under `--include-ignored`. `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` ends `すべて ok`, and check 5 matches the allowlist (10 entries) at dfb66bd.
- ✅ T003/IF1, T003/IF2, T003/IF3, T003/IF4, T003/IF5, T003/IF6, T003/IF7, T003/IF8, T003/IF9, T003/IF10, T003/IF11, T003/IF12 — The sekkai-rule M005 additions are consumed from the published rev as contracted: `attach_punct`, `Bound`, `bound`, `carry_survival`, `stable_counts`, `parse_stable_k`, `check_hold`, `Punct`, `parse_punct`, `right_counts`/`Counting::Eng` (`src/sim/mod.rs` imports, `src/sim/config.rs`, `src/cli.rs`). Their definitions were verified in wave 1 and are frozen at dfb66bd (U1).
- ✅ T003/IF13, T003/IF14, T003/IF15 — The rev pin section: 3 lines in the contracted order and one-line form; Cargo.lock sources `git+https://github.com/YuSabo90002/sekkai?rev=dfb66bd…#dfb66bd…`; no sweet-ime source; no duplicates (AC1 evidence).
- ✅ T003/IF16, T003/IF17 — `src/lib.rs` (`pub use sekkai_rule as engine;`) and `src/assets.rs` (`load_engine`) are unchanged by the landing diff and still compile and run in the recorded tests.
- ✅ T003/IF18, T003/IF19, T003/IF20, T003/IF21, T003/IF22 — The sim/eval counting and punct contract:
  - The file keys `counting` and `punct` default to gold and attach (`default_config.rs`).
  - The CLI exit-2 cases leave no output (AC4).
  - run.json carries `config.counting` and `config.punct`, and metrics.csv columns are unchanged (AC3).
  - attach takes effect only on m003 keystroke (AC5).
  - `ForceReason::Punct` serializes as snake_case `"punct"`, as planned.
- Changed paths: 21 product/test paths, all in `files`. `src/sim/keystroke.rs`, `src/eval/compare.rs`, `src/learn/mod.rs` and `tests/sim_flush_samples.rs` are declared but unchanged. The task-file diff in d4259c3 touches only `status`, `agent` and `base` and appends Log entries. `supersedes: [T002]` and the 8 extra test files came from earlier orchestrator commits (d756b11, 30bfa43) under recorded plan-defect repairs and user ruling.

Warnings (non-blocking):
- The `stable:K` survival in tacitype is counted once per kana-extending keystroke and never after a flush. The code notes this as an IME approximation, as SYNTHESIS「区切りの安定 K の仕様」 decides. T006 must state it in the docs.
- The T002 regression Verify was retired by the supersession ruling. Per the reviewer contract it is not evidence; T003's own ACs carry the fixture, M003 value and privacy checks, and they passed.

Contract violations (blocking):
- none

## T004 — 状態機械 sekkai-input に句読点の付け方・反映された判定ごとに数える区切りの安定 K・設定の差し替えを入れる: pass

- ✅ T004/AC1 — Held-out E9, `crates/input/tests/punct.rs`:
  - `consecutive_punctuation_attaches_to_the_preceding_segment`: for k=1 and k=3, the preedit is [今日][は、、] and the flushed pieces are `今日`, `は、、`, `良い天気ですね`. `、。` attaches and flushes up to the period on the next key. With count the segments are [今日][は][、][。].
  - `punctuation_with_nothing_before_it_flushes_at_once`: after `。` the result is `猫。、`, the preedit is empty and there is no ticket. After Enter, `、` flushes alone at once and appears in the next left context.
  - `exclamation_then_question`: `猫！？` in one commit on the `?` keystroke.
  - `run()` asserts after every keystroke that the preedit never starts with 、。？！, and the concatenations equal the typed text.
  - Implementation: `handle` flushes a punctuation-only reading at the keystroke after the period flush, and `apply_judgment` flushes `lead` before the rule flush (`crates/input/src/lib.rs`, d3b2f27). Recorded Verify ran `tests/punct.rs` (0 failed). The brief's "flushes leading 、 on the keystroke itself" is the contracted option「打鍵の時点で読みが句読点だけなら打鍵の時点でもよい」.
- ✅ T004/AC2 — `a_comma_segment_is_not_counted` (k=1 and k=3): with attach nothing flushes and the preedit is [今日][は、][良い][天気] from 5 engine segments. With count `今日` flushes. `a_comma_flushes_with_the_preceding_segment` uses k=1 and k=3 under both the `alone` and `at_head` mocks: the last piece is `は、` and the preedit is `良い天気ですね`. The count/at_head contrast leaves `、` at the head, which is the reported bug.
- ✅ T004/AC3 — `crates/input/tests/stable_k.rs`:
  - `counts_reflected_judgments_only`: stale-reading and non-covering responses are refused 5× each and not counted; 猫 flushes on the 3rd reflected judgment with K=3, hold 1.
  - `k1_is_eng`.
  - `the_rejudgment_after_a_flush_counts`: the keystroke-free re-request after a flush is counted, and the coordinates survive the shorter reading.
  - `an_attached_comma_keeps_the_count`: `が`→`が、` keeps its count.
  - `set_config_keeps_the_count`.
  - Implementation: survival is updated only after the generation, reading and `covers` checks pass, with `bound(self.flushed + start, …)`. `flushed` grows in `flush_prefix`/`flush_all`.
- ✅ T004/AC4 — Held-out E8, `crates/input/tests/reload.rs` `new_values_apply_from_the_next_judgment`:
  - After `set_config` (hold 3→1, right_context 2), `preedit()` is unchanged and the untaken `今日` is still in `take_commit`.
  - The old ticket's result returns false and changes nothing.
  - The new ticket has the same reading, a new generation and right_context 2; applying it flushes `は良い天気` under hold 1.
  - `hold_3_without_the_change` is the contrast case.
  - `the_same_value_does_nothing` keeps the same ticket.
  - Recorded Verify ran `tests/reload.rs` (0 failed).
- ✅ T004/AC5 — `InputConfig` has `Clone, Copy, Debug, PartialEq` and its Default is `RuleConfig::default()`, Attach, `NonZeroU32::MIN`. `with_config`, `config` and `set_config` exist, and `new(RuleConfig)` delegates to `with_config`. `git diff --stat dfb66bd d3b2f27 -- crates/input/tests` shows only the 3 new files and `support/mod.rs`; the 7 existing files are unchanged. The recorded workspace test is exit 0 and includes `crates/fcitx5/tests/worker.rs`.
- ✅ T004/AC6 — `git diff --name-only dfb66bd d3b2f27` lists only `crates/input/**`. `git grep -nE 'std::(fs|net|process)|File::|TcpStream' d3b2f27 -- crates/input/src` finds nothing. The Verify `git status --porcelain -- crates/rule crates/engine crates/zenz` passed.
- ✅ T004/IF1, T004/IF2, T004/IF3, T004/IF4, T004/IF5, T004/IF6, T004/IF7, T004/IF8, T004/IF9, T004/IF10, T004/IF11, T004/IF12 — The sekkai-rule M005 additions are used as contracted: `attach_punct`, `bound`, `carry_survival`, `stable_counts`, `is_punct`, `right_counts`, `flush_count`, `hold_reasons` on a rebuilt `Response { segments, ..resp.clone() }`. They are defined at dfb66bd (wave 1) and unchanged.
- ✅ T004/IF13, T004/IF14 — `pub use sekkai_rule::Punct;` and `InputConfig { rule, punct, stable_k }` with the contracted derive and Default.
- ✅ T004/IF15 — `new(cfg)` equals `with_config(InputConfig { rule: cfg, ..default })`. `with_config`, `config` and `set_config` exist.
- ✅ T004/IF16 — `set_config` bumps the generation only when the value differs and touches no preedit, out, log or survival (`lib.rs` `set_config`). Old-generation results are dropped and not counted (AC3/AC4 tests).
- ✅ T004/IF17 — The signatures of `apply_judgment`, `judge_ticket`, `handle`, `preedit`, `take_commit`, `commit_all`, `reset` and `is_active` are unchanged in the diff.
- Changed paths: 5 paths, all in `files`; `crates/input/Cargo.toml` is declared but unchanged. The task-file record changes only `status`, `agent`, `base` and `member_base` and appends Log entries.

Warnings (non-blocking):
- `flushed` (the stable-coordinate offset) is never reset by `reset`/`commit_all`. It only grows, which keeps bounds unique, so there is no effect on criteria.

Contract violations (blocking):
- none

## T005 — zenz の small を Nix で導入し、判定器のモデルを主ループを止めずに差し替える口を作る: pass

- ✅ T005/AC1 — `nix/package.nix` adds `zenzSmall` (rev `344612e331bf3ba752a9bfef6633c93c6b933ebb`) with 4 hashes identical to tacitype `scripts/fetch-assets.sh:53-58` `ZENZ_SMALL_SHA256`. It installs them to `$out/share/sekkai/zenz-v3.1-small/` with `licenses/zenz-small.txt` (CC BY-SA 4.0). `scripts/check-nix-output.sh` adds the 4 required files, the 4 sha256 checks and the license grep, and keeps the prior checks. Recorded `check-nix-output: ok`. `git ls-files` at a8c6b2e has no `safetensors` or `zenz-v3*` path.
- ✅ T005/AC2 — `ZenzModel { Xsmall, Small }` has the contracted derive and Default Xsmall, plus `dir_name` and `key`. `select_model(ZenzModel)` is public. `worker()` starts `with_key("xsmall", …)`. The start-up log line `sekkai: zenz model loaded from {} (system.dict: {})` is unchanged. `zenz_model_names` pins the names and the `select_model` signature.
- ✅ T005/AC3 — `crates/fcitx5/tests/worker.rs`:
  - `replace_returns_at_once_the_old_judge_serves_until_the_new_one_is_loaded`: a gated loader; `replace` returns in under 1 s before the load is done; the old judge serves at epoch 0; a duplicate request for the loading model is a no-op; after release, epoch 1 and the new judge serve; a request for the model in use is a no-op.
  - `a_failed_or_panicking_load_keeps_the_old_judge_and_the_worker_running`: after `None` and a panic the old judge keeps serving, and a later load still works.
  - `asking_for_the_judge_in_use_while_loading_cancels_the_load`.
  - Recorded 9 passed.
- ✅ T005/AC4 — The recorded D-Bus harness prints `ok model loaded from the addon output: True` and all M004 scenes (empty preedit pass-through, short sentence, period, Return, FocusOut) `ok`, then `ALL PASSED`. `dbus_harness.py` and `run-dbus-harness.sh` are unchanged.
- ✅ T005/AC5 — `README.md` adds the `share/sekkai/zenz-v3.1-small/` line, the HF URL, rev `344612e331bf3ba752a9bfef6633c93c6b933ebb`, and CC BY-SA 4.0 with `licenses/zenz-small.txt`.
- ✅ T005/AC6 — `git diff --name-only d3b2f27 a8c6b2e` has 6 paths, none under `crates/rule`, `engine`, `zenz` or `input`. The Verify porcelain check passed.
- ✅ T005/IF1, T005/IF2 — The public `ZenzModel`, `dir_name` and `key` values match the contract exactly (`crates/fcitx5/src/lib.rs`).
- ✅ T005/IF3 — `select_model`:
  - It returns at once, and `load_model` runs on the `sekkai-load` thread under `catch_unwind`.
  - The worker swaps between jobs and advances `epoch`. `apply_live` drops a result whose recorded epoch differs and re-requests, so every applied post-swap judgment is the new model's.
  - Not found prints one log line naming only the model and path, and the current judge stays.
  - The model in use or the one loading is a no-op, and there is no worker or no DICT when assets are missing.
  - Asking for a third model while one loads supersedes the pending load: `loads` sequence, the stale loader drops its result. Asking for the model in use while another loads cancels that load. Both follow the briefed "latest model request wins" reading, so the effective model is always the last one selected.
- ✅ T005/IF4 — `model_paths(model)` has `SEKKAI_ZENZ` first for every model, then `SEKKAI_DATADIR/dir_name()`, then `paths::data_dir()/dir_name()`.
- ✅ T005/IF5 — The Nix output has the 4 small files at the contracted rev and the same-form license (AC1).
- Changed paths: 6 paths, all in `files`; `dbus_harness.py` and `run-dbus-harness.sh` are declared but unchanged. The task-file record changes only `status`, `agent`, `base` and `member_base` and appends Log entries.

Warnings (non-blocking):
- `.project/build/verify-ledger.jsonl` has no T005 row; the ledger has rows only for T001, T004 and T003. The isolated Verify is recorded in `T005/attempt-1/verify.json` (exit 0, state `landed`) and in the T005 Log. The orchestrator should append the ledger row before the wave gate if the runtime requires it.
- The `apply_live` epoch-mismatch drop and re-request path (`crates/fcitx5/src/lib.rs`) is verified by code reading only; no unit test drives it. The worker-side epoch semantics are tested.
- T005's Verify ran on `dfb66bd` + T005 without T004's `crates/input` changes. The combined member tip `a8c6b2e` has not been tested as a whole. Project Verify (workspace tests and the D-Bus harness at the bound tip) covers it.

Contract violations (blocking):
- none

## Intent coverage

### SC1 — tacitype の依存が、sekkai の共有クレートと `sweet-engine`・`sweet-zenz` を同じ sekkai の rev に固定する。そのうえで、tacitype の sim・eval コマンドについて次の 2 点が成り立つ。 `--rule m002` の fixture がバイト一致する。 M003 の samples の値が切り替え前と一致する。: pass
- ✅ The three crates are pinned to the same published rev dfb66bd with one URL (T003/AC1). The `--rule m002` keystroke and bunsetsu fixtures byte-match, excluding time columns (E1, N5), with sim_keystroke_compat and sim_bunsetsu_compat unchanged and 1 passed each. The M003 samples values are 77/1 and 72/1 with 0.927083 under `punct = count`, and bunsetsu is unchanged under attach (T003/AC2, recorded 3 passed). T002's wave-1 evidence is superseded by T003 per the user ruling.

### SC2 — tacitype の sim・eval コマンドが数え方 `gold`・`eng`・`stable:K` を受け取る。既定は `gold` で、出力にどの数え方で数えたかが出る。: pass
- ✅ sim and eval accept `--counting` and the file key `counting`. The default `gold` appears in run.json `config.counting` (E3), and `"eng"`, `"stable:3"` and `"stable:2"` appear as given (T003/AC3). Held-out E2 is `tests/sim_counting.rs`, recorded 7 passed under `--include-ignored`. It covers exit 2 with no output for K ∉ ℕ≥1 and for non-gold with bunsetsu or m002; config-file `stable:0` as a non-zero error with no output; and `stable:1` == `eng` on samples (gold.jsonl, log.jsonl, flushes) and on the mock (`a_stable_1_counts_the_same_as_eng`). N6 is dismissed.

### SC4 — sekkai の設定ファイル config.txt に、閾値・hold・保留条件・読点の扱い・区切りの安定 K・zenz のモデルを書けば、導入済みの sekkai が再読込し、その値で流れ方が変わる。これを手順を書いた確認で確かめる。書かないときは、測定で決めた既定値で動く。K が主ループに反映された判定の回数で数えられることを、単体テストが固定する。: pass
- ✅ T004's portion passes:
  - The unit test pins K to reflected judgments (`stable_k.rs`, T004/AC3).
  - The state-machine reload port takes effect from the next judgment without flushing or dropping the preedit: held-out E8 is `crates/input/tests/reload.rs` (T004/AC4), recorded pass.
  - T005 provides the non-blocking model switch and the Nix-installed small model, which T007 will call (owns no SC).
- The config.txt parse and mtime reload, E6 (held-out `crates/fcitx5/tests/config_txt.rs`), E7, N4 and the written walkthrough are T007/AC1–AC5 in wave 3 and are not judged here.

### SC7 — sekkai と tacitype の単体テストが、`gold`・`eng`・`stable:K` のそれぞれで次の 2 点を固定して通る。成功基準 3 の測定の記録は、この扱いで数えたことを示す。 「、」だけの文節は、右の入力済み文節の数に入らない。 前の文節が流れたときは「、」も一緒に流れ、preedit に単独で残らない。: pass
- ✅ tacitype `tests/sim_punct.rs` pins (a) and (b) for gold, eng and stable:3 (T003/AC6). Under gold, (a) holds because gold bunsetsu carry their punctuation, and the test pins that the comma-only engine segment is no flush unit. sekkai `crates/input/tests/punct.rs` pins (a) and (b) for stable_k 1 (`eng`) and 3 (T004/AC2). Held-out E9 is in `crates/input/tests/punct.rs` (T004/AC1, recorded pass); tacitype mirrors the same `、、`/`、。`/`！？` ordering in `sim_punct.rs`. Held-out E10 is `crates/rule/tests/punct.rs` (T001, wave 1, recorded 11 passed), and `e10_nakaguro_and_ellipsis_stay_segments` covers it again here. N9 is dismissed. The measurement-record clause is T006/AC3 (wave 3).

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye:
  - `.project/build/verify-ledger.jsonl` lacks a T005 row (evidence exists in `T005/attempt-1/verify.json` and the T005 Log).
  - The `apply_live` epoch-drop and re-request path has no unit test.
  - The combined member tip a8c6b2e (T004 + T005) is tested only by project Verify.
  - tacitype `stable:K` is an IME approximation that T006 must document.
