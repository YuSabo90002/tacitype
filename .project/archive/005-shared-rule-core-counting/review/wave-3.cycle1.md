# Review — wave 3, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch. Coordinator sidecar at `0bc2e9f6ee7ef494ebe0026cd65c88030c8133d0`. Member bound checkout `gsd-path/tacitype-M005` at `20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a`, inspected read-only with `git show`/`git diff`/`git grep`. I did not re-run any Verify or Tatoeba measurement. The corpus cache was not read.

Identities:
- T006: landing `520a792e8f385b1b3ae0fcd4b9fe5ff4855dc493` has parent `155208ef662b2f9b4f299623ceaa8c423c820898`, which equals the task `base`. Ledger row: commit 520a792, base 155208e, sidecar `task-t006-verify`, exit 0.
- T007: member landing `20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a` has parent `a8c6b2e95dd483508c17d499f3c8aabb1c0a5d7e`, which equals the task `member_base`. Coordinator record `dd07946` has parent `c3c4c02`, which equals the task `base`. Ledger row: commit 20d3ebe, base a8c6b2e, `isolate gsd-path-task/tacitype-T007`, exit 0.
- The wave 3 coordinator range `155208e..0bc2e9f` holds only 520a792 (T006), c3c4c02 (ledger), dd07946 (T007 record) and 0bc2e9f (ledger).

Recorded Verify evidence:
- T006 (`T006/attempt-1/verify.json`): exit 0.
  - `counting_doc` 5 passed, `public_corpus_doc` 6 passed, `right_reading_doc` 4 passed.
  - `check-docs: ok`.
  - `check-privacy` (generated scope): 7 lines ok, then `すべて ok`.
- T007 (`T007/attempt-1/verify.json`): exit 0.
  - `nix build` and `check-nix-output` ran in the `&&` chain.
  - `cargo test --workspace`: every `test result: ok`, 0 failed.
  - `config_txt`: 11 passed.
  - `run-dbus-harness`: `ALL PASSED`.
  - `check-privacy` (generated scope): 5 checks ok.
  - `check-privacy-test`: `17 件すべて期待どおり`.
  - The T005 regression Verify in the same isolate passed with exit 0.

## T006 — Tatoeba 全文の主設定で数え方を測って sekkai の既定を E5 の順で決めて記録し、文書の注記・フォークの記述・DOCS-AUDIT: pass

- ✅ T006/AC1 — `docs/public-corpus.md` @520a792 has a new section `## 数え方の比較（M005）`. Its table has 4 rows:

  | punct | counting | early | wrong | rate | Wilson | final |
  |---|---|---:|---:|---:|---|---:|
  | `count` (M003 reference) | `gold` | 3483 | 194 | 5.57 | 4.86–6.38 | 85.42 |
  | `attach` | `gold` | 4044 | 237 | 5.86 | 5.18–6.63 | 86.44 |
  | `attach` | `eng` | 4247 | 243 | 5.72 | 5.06–6.46 | 86.42 |
  | `attach` | `stable:3` | 3730 | 207 | 5.55 | 4.86–6.33 | 86.47 |

  - The counts and rates match the T006 Log's metrics `main` rows for each run (for example gold `misdecision_rate 0.0586053412462908`, `final_accuracy 0.8643925197904317`).
  - I recomputed every Wilson bound with z=1.959963984540054 (`WILSON_Z` at `src/eval/metrics.rs:70`). Each matches the Log, for example gold 0.05177624–0.06627222.
  - The 3 input sha256 lines (bz2, text, corpus.jsonl) are 64-hex. The corpus.jsonl hash `175023fb…b7a7` matches M002/M003.
  - No example sentence is quoted (N1). The section has only counts, paths outside the repo and hashes.
- ✅ T006/AC2 — The E5 decision text says:
  - "(1) eng 5.06–6.46 は attach の gold 5.18–6.63 と重なる。E5 は (1) で決まり".
  - stable:3 also overlaps but is not used because (1) decided. Hold-4 `eng` was not run.
  - The reason sentence explicitly says the choice was not made by the lowest rate.
  - The decision line is `- sekkai の既定: \`stable_k = 1\`・\`hold = 3\`（E5 の (1)）`.
  - I checked the unrounded overlap: eng [0.050624, 0.064610] and gold [0.051776, 0.066272] share points, so (1) is correct (E4 closed intervals).
  - `tests/counting_doc.rs` `the_sekkai_default_follows_the_e5_order` re-derives this from `wilson_95` on the unrounded counts. It also asserts that a hold-4 row exists only when step (3) decides.
- ✅ T006/AC3 — Each table row names punct, counting and hold. The T006 Log records each run's output dir and run.json values:
  - gold: `counting="gold"`, `punct="attach"`, `hold=3`.
  - eng: `"eng"`, `"attach"`, 3.
  - stable:3: `"stable:3"`, `"attach"`, 3.
  - All 3 measured runs appear in the table (SC7 attach treatment shown).
- ✅ T006/AC4 — The optimism paragraph in "## この数字の位置づけ" states:
  - "samples（数え方 `gold`・句読点の扱い `count`…M004 の調査 evidence-pitfalls.md）".
  - "86 回のうち 64 回（74.4%）" and "86 回のうち 18 回（20.9%）（位置ずれ）".
  - "attach…samples の位置ずれは 85 回のうち 0 回".
  - The 7.3% sentence is removed. check-docs rejects `7.3%`, and counting_doc asserts that it is absent.
- ✅ T006/AC5 (N2) — README and the corpus doc distinguish gold from the IME counts:
  - README `counting` bullet: gold is "正解の文節境界を使う楽な近似で、IME では使えない", and eng/stable:K are "IME の数え方".
  - README: "tacitype の `stable:K` は IME の数え方の近似".
  - README approximation paragraph: "公開例文や samples の数字は実際の IME で実現できる値ではない".
  - The corpus section has the same 3 bullets, including "IME が知り得ない区切りを使った楽な近似で、IME で実現できる数字ではない".
  - The required phrases 「正解の文節境界で数えている」「楽な近似」「IME が知り得ない」 remain. check-docs ok.
  - The IME approximation note explains the difference: IME counts reflected judgments, including the re-judgment after a flush; tacitype counts once per kana-growing keystroke.
- ✅ T006/AC6 (DOCS-AUDIT #10) — README now reads "xsmall の打鍵単位で 1〜2 分" and "文節単位の `--step bunsetsu` なら 15〜40 秒".
  - These targets cover the T006 measurements in the Log: keystroke 63.5 s and bunsetsu 17.9 s, at a 1-minute load near 7.
  - They also cover the audit values 83.7/23.5 s and 125.5/34.1 s.
  - check-docs.sh adds `need` lines for both new phrases and `reject` lines for "1 分前後" and "xsmall で 2〜3 分". check-docs ok.
  - `.project/research/DOCS-AUDIT.md:252` row `| 10 | fix-doc | 文書は推奨どおり | T006 |` carries the task id.
- ✅ T006/AC7 — README and `docs/sweet-ime-gaps.md` replace the no-fork wording:
  - README sweet-ime section: sweet-engine and sweet-zenz come from sekkai, "sweet-ime `aff073b` を取り込んだフォーク", at rev `dfb66bd…`. `sekkai-rule` comes from the same rev. "`sweet-dictc` は今までどおり sweet-ime `aff073b` から作る".
  - The README sources table is split into a sekkai row and a sweet-ime (`sweet-dictc`) row. The `aff073b69154d25b11965e54181141508e1abb9c` requirement remains.
  - gaps.md has the same statements. The old `src/engine` paths are renamed to `sekkai-rule` `logic::constrain`/`logic::replace_decided`/`Engine::load`, and all 3 exist at dfb66bd: `crates/rule/src/logic.rs:107,153` and `engine.rs:146`.
  - check-docs rejects "フォークせず" in README and "フォークしていない" in gaps.md.
  - README documents `--counting gold|eng|stable:K`, `--punct attach|count`, the `counting` and `punct` settings, and "値は 1..=4".
- ✅ T006/AC8 — `tests/counting_doc.rs` (5 tests) covers:
  - the table shape and the reference row;
  - recomputing the rate and Wilson interval;
  - the E5 order against the default line;
  - the sha256 lines;
  - the 74.4/20.9/86/`count`/0-of-85 phrases.

  Recorded Verify: 5, 6 and 4 passed, check-docs ok, check-privacy (generated) ok.
- ✅ T006/IF1, T006/IF2, T006/IF3, T006/IF4, T006/IF5 — The sim/eval counting and punct contract from T003 is used as defined: `--counting gold|eng|stable:3 --punct attach` in the reproduction block, and run.json `config.counting`/`config.punct` recorded per run. README documents the TOML keys, the CLI exit-2 combinations, the unchanged metrics.csv columns, and that attach applies only to m003 with keystroke steps.
- ✅ T006/IF6, T006/IF7, T006/IF8, T006/IF9, T006/IF10, T006/IF11 — The section holds exactly 1 `- sekkai の既定: ` line, in the E5 form with n=1. It maps to `stable_k = 1`・`hold = 3` as the contract requires, and no other defaults are written on that line. counting_doc asserts the count is 1.
- Changed paths: README.md, docs/public-corpus.md, docs/sweet-ime-gaps.md, scripts/check-docs.sh and tests/counting_doc.rs are all in `files`. No src, Cargo or config path changed (`git diff 155208e 520a792 -- src Cargo.toml Cargo.lock config` is empty). The task file diff changes only `status`, `agent` and `base`, plus appended Log lines.

Warnings (non-blocking):
- README "既定値…保留数 `hold` と延長の判定は、打鍵単位でも「読みが入りきった正解文節の数」で数える" is accurate only under the default `counting = "gold"`. The new `hold` bullet just above it qualifies this ("数え方は `counting`").

Contract violations (blocking):
- none

## T007 — sekkai の config.txt を読み、打鍵の入口の mtime の比較で再読込して規則と zenz のモデルを切り替え、既定値を測定の結果にする: pass

- ✅ T007/AC1 — Held-out E6 is fixed in `crates/fcitx5/tests/config_txt.rs`. The recorded Verify shows `config_txt` 11 passed.
  - `e6_unknown_key_is_ignored_with_one_warning`: foo, right_context, Hold and stable-k leave all values unchanged and give exactly 1 warning naming line and key.
  - `e6_invalid_value_resets_only_that_key_with_one_warning` covers every contracted value (`hold = 0`/`5`, `stable_k = 0`/`1.5`, `punct = both`, `threshold_nats = -1`, `homophones = yes`, `zenz_model = large`) and a few extra ones. Each gives exactly 1 warning, that key falls back to its default, and every other key keeps its written value.
  - `e6_line_without_equals_is_skipped_with_one_warning`: the warning does not echo the line text.
  - `the_later_line_wins`, plus the comment, blank-line and CRLF tests.
  - `e6_any_bytes_never_panic`: 20 000 LCG byte strings read lossily, plus invalid UTF-8, a 10 000-char key and huge numbers.
  - Implementation: `crates/fcitx5/src/config.rs` `parse_config` puts every invalid value through `reset(key)` with one warning, and an unknown key through `Ok(false)` with one warning.
  - The harness E6 scene (recorded) shows that IME keeps working: `ok unknown key: one line: 1`, `ok hold = 9: one line: 1`, `ok E6: no other warning: 2`, `ok E6: hold back to 3, stable_k kept`, `ok E6: Return commits what was typed`.
- ✅ T007/AC2 — E7 defaults:
  - `e7_empty_and_comment_only_text_gives_the_defaults`: empty, newlines, comments and CRLF give `Settings::default()` with no warnings.
  - `e7_defaults_are_the_measured_values` reads K=1 and H=3 back from the T006 line string, and asserts 3.0, 1.39, all conditions on, Attach and Xsmall.
  - `config.rs` `DEFAULT_STABLE_K = NonZeroU32::MIN` (1) and `DEFAULT_HOLD = 3` match the coordinator line at the layer base c3c4c02 (`docs/public-corpus.md`, from 520a792).
  - A missing file goes through `read_settings` NotFound and returns the defaults. Harness: `ok no config.txt: one line of the defaults` with `stable_k = 1`, `hold = 3`.
- ✅ T007/AC3 — `crates/fcitx5/src/lib.rs` @20d3ebe: `process_key` first calls `reload_config()`.
  - `reload_config` compares `paths::modified(paths::config_file())`, an `Option<SystemTime>` stored as `config_stamp: Option<Option<SystemTime>>`. The first call always reads.
  - On a change it logs each warning as `sekkai: …` and the `sekkai: config: <summary>` line, calls `machine.set_config(settings.input)`, and calls `select_model` only when `zenz_model` changed.
  - `SweetContext::new` uses `InputMachine::with_config(Settings::default().input)`. `git grep RuleConfig::default 20d3ebe -- crates/fcitx5/src` hits only a doc comment.
- ✅ T007/AC4 — The recorded harness output ends `ALL PASSED`, and every config.txt scene passed:
  - Defaults line: ok.
  - `hold = 1: flushes earlier than the defaults: True`. The builder Log has first flush at key 17 vs 37.
  - `stable_k = 50: flushes later than with stable_k = 1: True`, with first flush `None`.
  - E6 lines: ok.
  - `E8: nothing changes before the next key`, `E8: the reload flushed nothing: ''`, `E8: the preedit kept, the key added: 'わたしはk'`.
  - `small: loaded from the addon output` (`/nix/store/…/share/sekkai/zenz-v3.1-small`), `small: every key eaten while loading and after: True`, `no romaji left`.

  The M004 and T005 scenes are listed ok earlier in the same run.
- ✅ T007/AC5 — `docs/walkthrough.md` adds `## config.txt` with these parts:
  - the syntax;
  - a key/range/default table, with a source sentence citing the tacitype `docs/public-corpus.md` line;
  - the reload trigger ("保存の後の次の打鍵");
  - the log line;
  - E6/E7, E8 and small selection subsections;
  - the 7-step author procedure;
  - a `YYYY-MM-DD config.txt` record template, and the machine-check bullets.

  README.md adds `## 設定（config.txt）` with the keys and the reload trigger.
- ✅ T007/AC6 (N4) — `scripts/check-privacy.sh`:
  - The 5-check structure is unchanged; the recorded run prints 5 groups ok, then `すべて ok`.
  - The check-3 `ref_re` now also rejects `File::create|OpenOptions|fopen|ofstream` and `fs::(write|create_dir|create_dir_all|rename|remove_file|copy|hard_link|set_permissions)`.
  - Its scope now adds `crates/rule/src/` to `crates/fcitx5/src/ crates/fcitx5/cpp/ crates/input/src/`. No allow rows were added.
  - `check-privacy-test.sh` adds 4 NG cases: fs::write in fcitx5/src, File::create in input/src, OpenOptions in rule/src, and fopen in fcitx5/cpp. All of them passed (`17 件すべて期待どおり`).
  - `parse_config(text: &str)` takes a string. The only file I/O in lib.rs is `std::fs::read` of config.txt, which is a read.
- ✅ T007/AC7 — U1:
  - `git diff --stat a8c6b2e 20d3ebe -- crates/rule crates/engine crates/zenz crates/input` is empty.
  - `git diff --stat dfb66bd 20d3ebe -- crates/rule crates/engine crates/zenz` is empty, so the published rev's shared crates stay frozen.
  - dfb66bd is an ancestor of 20d3ebe.
  - The workspace tests and check-nix-output passed in the recorded chain (exit 0).
- ✅ T007/IF1, T007/IF2, T007/IF3, T007/IF4, T007/IF5, T007/IF6, T007/IF7, T007/IF8, T007/IF9, T007/IF10, T007/IF11, T007/IF12 — config.rs uses `check_hold`, `check_nats`, `parse_punct`, `parse_stable_k`, `HOLD_MAX`, `Conditions` and `RuleConfig` from `sekkai_rule`, as defined at dfb66bd (`crates/rule/src/values.rs:10` `check_hold`). The rule crate is unchanged by this task.
- ✅ T007/IF13, T007/IF14, T007/IF15, T007/IF16, T007/IF17, T007/IF18 — The defaults are taken from the coordinator line `stable_k = 1`・`hold = 3`（E5 の (1)）, which is form (1), giving K=1 and H=3. The other defaults are set in the settings layer, and `RuleConfig::default()` is unchanged (asserted in `e7_defaults_are_the_measured_values`).
- ✅ T007/IF19, T007/IF20, T007/IF21, T007/IF22, T007/IF23 — lib.rs uses `InputConfig`, `with_config` and `set_config` from `sekkai_input` without changing `crates/input`. The E8 behaviour is shown by the harness E8 scene.
- ✅ T007/IF24, T007/IF25, T007/IF26, T007/IF27, T007/IF28 — lib.rs uses `ZenzModel` and `select_model`. The harness shows small loaded from `$out/share/sekkai/zenz-v3.1-small` with the T005 path rules, and no keys lost.
- Changed paths: README.md, `crates/fcitx5/src/config.rs`, `crates/fcitx5/src/lib.rs`, `crates/fcitx5/tests/config_txt.rs`, `dbus_harness.py`, `run-dbus-harness.sh`, `docs/walkthrough.md`, `scripts/check-privacy.sh` and `scripts/tests/check-privacy-test.sh` are all in `files`. The coordinator task file diff changes only `status`, `agent`, `base` and `member_base`, plus appended Log lines.

Warnings (non-blocking):
- The example warning text in `docs/walkthrough.md` ("hold は 1 以上 4 以下でなければなりません（9）") is illustrative. The real message comes from `sekkai_rule::check_hold` and may differ in wording.
- The author's hands-on SC4 walkthrough (walkthrough.md steps 1–7 and the record) has not been performed yet. PLAN puts it at ship as surface evidence.

Contract violations (blocking):
- none

## Intent coverage

### SC3 — Tatoeba 全文の主設定で、`eng` と `stable:3`（必要なら hold 4 の `eng`）の誤確定率と Wilson 95 % 区間が、`gold` の 5.57 % と並べて記録されている。決めた既定の数え方とその理由が、手順どおりに記録されている。外れた場合は、NEEDS-USER の裁定が記録されている。: pass
- ✅ The `## 数え方の比較（M005）` table records `eng` and `stable:3`, with rates and Wilson intervals, next to the M003 `gold` 5.57 % (4.86–6.38) and the attach `gold` baseline (T006/AC1, AC3). Wilson values were recomputed and they match.
- ✅ E4 (criterion): overlap is judged on the unrounded values with closed intervals (doc text, plus `overlaps` on `wilson_95` output in counting_doc).
- ✅ E5 (criterion): step (1) decides `eng`, and the decision line and reason sentence are recorded. Hold-4 `eng` was correctly not run. NEEDS-USER is not applicable.
- ✅ N1: no corpus text in the docs or the T006 Log, only aggregates, hashes and out-of-repo paths.
- ✅ N3 (judgment): the decision follows the E5 order. Every measured run is recorded, including `stable:3`, which also overlaps and has the lowest rate. The text explicitly says the rate size was not used to choose.

### SC4 — sekkai の設定ファイル config.txt に、閾値・hold・保留条件・読点の扱い・区切りの安定 K・zenz のモデルを書けば、導入済みの sekkai が再読込し、その値で流れ方が変わる。これを手順を書いた確認で確かめる。書かないときは、測定で決めた既定値で動く。K が主ループに反映された判定の回数で数えられることを、単体テストが固定する。: pass
- ✅ The keys threshold_nats, strong_nats, hold, homophones, reselected, disagreement, unknown_word, punct, stable_k and zenz_model are all parsed (`every_key_sets_its_value`). The mtime reload on `process_key` passes them to `set_config` and `select_model` (T007/AC3). In the recorded harness, `hold = 1` and `stable_k = 50` change when text flushes, and the change to small takes effect (T007/AC4).
- ✅ The written procedure exists in `docs/walkthrough.md` (T007/AC5). Running it is the author's step at ship (warning above).
- ✅ E6 (held-out `crates/fcitx5/tests/config_txt.rs`): recorded 11 passed; harness E6 scene ok (T007/AC1).
- ✅ E7 (criterion): no file or an empty file gives the measured defaults `stable_k = 1`, `hold = 3` (T007/AC2, harness defaults line).
- ✅ E8 (held-out `crates/input/tests/reload.rs`, T004 in wave 2): it is still in the recorded T007 `cargo test --workspace`, which had 0 failed. The live harness confirms it: 'わたしはk', nothing flushed.
- ✅ K counted per reflected main-loop judgment: `crates/input/tests/stable_k.rs` (T004, wave 2) is still in the recorded workspace run, with 0 failed.
- ✅ N4 is covered by SC6 (T007/AC6).

### SC5 — tacitype の文書について、次の 3 点が成り立つ。DOCS-AUDIT #10 の行には、取り込んだ task の id が入っている。 楽観分を 74.4 %・位置ずれ 20.9 % と書いている。 近似であることを明記している。 README の samples の eval 所要時間が実測に合っている（文節単位と打鍵単位の両方）。: pass
- ✅ DOCS-AUDIT.md:252 row #10 has the task id `T006`.
- ✅ 74.4 % and 20.9 % are stated with the denominator 86, the `count` treatment and the source (T006/AC4).
- ✅ The approximation is stated explicitly, including that tacitype's `stable:K` approximates the IME count (T006/AC5).
- ✅ README gives 1〜2 分 for the keystroke eval and 15〜40 秒 for the bunsetsu eval. Both match the measured 63.5 s and 17.9 s and the earlier audit values (T006/AC6).
- ✅ E11 is dismissed, so there is no data edge. check-docs ok.

### SC6 — tacitype の秘匿検査と sekkai の秘匿検査が、両方通る。tacitype の検査は、`*.log`・`*.tsv` を足した検査 2 と、更新した検査 5 を含む。: pass
- ✅ tacitype: the recorded T006 Verify `check-privacy` (generated scope) passes all checks. That includes `git ls-files に…出力・ログのファイルはない`, `追跡している *.tsv は名指しした同梱データと許可リストだけ`, and `Session・simeji の参照はない`. The check 2 and check 5 updates themselves were settled in wave 1 (T002).
- ✅ sekkai: the recorded T007 Verify `check-privacy` passes 5 checks ok, now including the write-API rule (N4). `check-privacy-test` shows 17/17 as expected.
- ✅ E12: the strict whole-tree form of both checks is in the PLAN project Verify, which runs at ship.
- ✅ N8 (judgment): T007 added no allow rows to `check-privacy.sh` (diff reviewed). The recorded deps check still matches the allowlist (7 entries).

### SC7 — sekkai と tacitype の単体テストが、`gold`・`eng`・`stable:K` のそれぞれで次の 2 点を固定して通る。成功基準 3 の測定の記録は、この扱いで数えたことを示す。 「、」だけの文節は、右の入力済み文節の数に入らない。 前の文節が流れたときは「、」も一緒に流れ、preedit に単独で残らない。: pass
- ✅ This wave owns the SC7 measurement-record part (T006/AC3). Every measured row in the table, and every run.json recorded in the Log, has `config.punct = "attach"`, with `counting` gold, eng and stable:3.
- ✅ The unit-test parts were settled in waves 1 and 2. The member tests are still green in the recorded T007 workspace run: `crates/rule/tests/punct.rs` (E10) and `crates/input/tests/punct.rs` (E9) are included, with 0 failed.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye:
  - The SC4 author walkthrough on the installed sekkai (`docs/walkthrough.md` config.txt procedure and record) is still pending and needed as ship surface evidence.
  - The walkthrough's example warning wording is illustrative.
