# Evidence — codebase

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Scanned: 2026-12-02 (tacitype Audited HEAD 3c8381131c5c7abc085390cebd88b0e264a6831d; member sekkai read-only at main 180aef307957fef3d200f6c97892c091c945b6a1 via `git -C /home/yuta/Documents/sekkai show 180aef3:<path>`)
Checks run: in the verify sidecar only — `TACITYPE_ASSETS=<primary>/assets nix develop --offline -c cargo test --offline --locked` → cargo 1.95.0; 32 test binaries, 177 passed, 0 failed, 39 ignored (every ignored test is `#[ignore = "needs assets"]`-style model/real-run tests; `--include-ignored` was not run). `git status --short` in the sidecar → clean before and after (only ignored `target/`). No eval/prep/import-log run; no author log, corpus or cache contents read.

## Map

- **Stack**: Rust edition 2024, rust-version 1.88 (Cargo.toml:4-5); single crate `tacitype` (lib + bin). Deps: `sekkai-rule`, `sweet-engine`, `sweet-zenz`, `sekkai-log` all git-pinned to sekkai rev `e7243092453fb2824968caac47c256c3d3b61d1e` (Cargo.toml:19-22); `sudachi` git rev `5de0410b…`; `plotters =0.3.7` (svg only), `clap 4`, `serde`, `serde_json`, `toml 0.8`, `unicode-normalization`, `anyhow`; dev `tempfile`. Toolchain via `flake.nix` devShell (nixpkgs pinned, rustc 1.95, clippy, rustfmt, curl, jq, bzip2); no CI config in repo.
- **Entry points**: `src/main.rs` dispatches six clap subcommands (`src/cli.rs:12-26`): `bench`, `prep`, `sim`, `eval`, `learn`, `import-log`. Exit codes: 1 generic, 2 `sim::UsageError` (`EXIT_USAGE`), `bench::EXIT_SLOW` for `--fail-on-slow`. Also `examples/calibrate.rs` (docs/calibration.md reproduction) and shell scripts `scripts/{fetch-assets,fetch-tatoeba,check-privacy,check-docs,sample-run}.sh`.
- **Architecture**: `import-log` (`src/import_log.rs`) turns sekkai JSONL logs into `log.txt` + `import-summary.json` outside any git repo → `prep` (`src/corpus/`) splits text into sentences, E5-screens, runs Sudachi Mode A to build gold bunsetsu (surface, hiragana reading, romaji keys from `config/romaji.tsv`) into `corpus.jsonl` + `corpus.summary.json` → `sim` (`src/sim/mod.rs`, 1261 lines) replays each sentence keystroke-by-keystroke (or bunsetsu-by-bunsetsu) through `sekkai_rule` (re-exported as `crate::engine`, `src/lib.rs`) with the zenz judge, producing `log.jsonl`/`gold.jsonl`/`steps.jsonl` → `eval` (`src/eval/`) computes the metric table on the full corpus, then fixed one-knob sweeps on the first `--sweep-limit` sentences, plus SVG plots. Configuration is `config/default.toml` parsed into `SimConfig` (`src/sim/config.rs`) with CLI overrides. All outputs are written atomically (`src/output.rs`).
- **Conventions**: Japanese user-facing messages and doc comments citing milestone/criterion ids (e.g. "sekkai M005 E2", "SC11"); English rustdoc otherwise. `anyhow` errors with Japanese context; typed `UsageError` for exit 2. CSV values unrounded (`{}`), NaN → empty field; rounding only in stdout tables and plots. Integration tests only (no unit tests in `src/`): one file per feature under `tests/`, model-dependent tests `#[ignore = "needs assets"]`, plus "doc tests" that pin numbers in docs (`tests/public_corpus_doc.rs`, `counting_doc.rs`, `right_reading_doc.rs`). Commit style: GSD pipeline subjects (`T00N: <Japanese summary>`, `build: …`, `ship: M00N — <slug>`, `integrate: M00N — merge gsd-path/M00N into main`).
- **Maturity**: all six commands implemented; 177 non-model tests pass offline; 39 model/real-run tests are ignored without assets. Measurements recorded on samples (docs/calibration.md) and Tatoeba (docs/public-corpus.md). No measurement on the author's own corpus exists yet ("本人の文章での測定は未了", docs/public-corpus.md:13).
- **Recent activity**: 179 commits total; last 40 span 2026-11-29..2026-12-02. M007 (english-japanese-detection) and M008 (input-log-privacy) dominate; M008 added `sekkai-log` dependency and `import-log` (c214639 T005), rev-pinned sekkai bump. HEAD is the M008 integration merge 3c83811.

## Finding: eval reports misdecision/early-flush/lag but the Wilson interval is stdout-only

- **Claim**: `metrics::compute` counts over gold bunsetsu: `early_flushed` (not forced), `early_wrong`, `forced_flushed`, `misdecision_rate = early_wrong/early_flushed` (headline), `misdecision_rate_all = early_wrong/gold`, `early_commit_rate`, `rule_of_three_upper = 3/early_flushed`, `final_accuracy`; keystroke runs add `lag_keys_mean/median/p95` (確定遅れ打鍵数 = `chars_flushed_step - complete_step`, forced included) and `forced_flush_share`. The Wilson 95 % interval (`wilson_95`, z = 1.959963984540054) is computed only for `misdecision_rate` and printed only in the stdout table (`wilson_line`); `metrics.csv`, `run.json` and the sweep CSVs carry no interval columns.
- **Source**: src/eval/metrics.rs:23-39, 57-60, 70-85, 102-148, 291, 299-306; README.md:222-260
- **Confidence**: high
- **Why it matters here**: M009 SC1 needs intervals per waiting-side setting; today they must be recomputed from `early_wrong`/`early_flushed` (docs/public-corpus.md § 数え方の比較 did exactly that by hand). There is no metric named "late flush"; the closest are `lag_keys_*` and `forced_flush_share`.

## Finding: the built-in sweep is fixed and does not cover the waiting side fully

- **Claim**: `eval` sweeps exactly one knob at a time from the loaded config on the first `--sweep-limit` (default 500) sentences: hold `[1,2,3]`, comma `plain|period`, right_context `0..=3`, threshold 0–8 nats step 0.5 (17 points). Hold 4 (allowed by `check_hold`, `HOLD_MAX = 4`) is never swept; `counting`/stable K and `punct` are never swept. Sweep CSVs (`hold.csv`, `comma.csv`, `right-context.csv`, `tradeoff.csv`) are on the subset, not the full corpus, and carry no intervals. `threshold_nats`, `strong_nats`, `hold`, `right_context`, `comma` have no CLI flag — only `--model --step --rule --right-reading --counting --punct` override the TOML.
- **Source**: src/eval/compare.rs:26-33, 83-127; src/cli.rs:86-118; src/sim/config.rs:142-154, 226-252; sekkai crates/rule/src/values.rs:7 (`HOLD_MAX = 4`)
- **Confidence**: high
- **Why it matters here**: a waiting-side grid (threshold > 3, hold 4, stable:K > 1) on the full author corpus needs either one TOML file per point plus separate `eval` runs (each re-running the whole sweep, ~30 min per run on 5144 Tatoeba sentences per docs/public-corpus.md) or new CLI flags / a new sweep axis. A planner reading only the README would assume hold 4 and stable K are in the sweep.

## Finding: tacitype's default config does not mirror sekkai's shipped defaults

- **Claim**: tacitype `config/default.toml` uses `counting = "gold"` and `comma = "plain"`, while sekkai's `config.txt` defaults (in `Settings::default`) are `stable_k = 1` (= counting `eng`), `hold = 3`, threshold 3.0, strong 1.39, all four conditions on, `punct = attach`, `comma = attach`, `zenz_model = xsmall`; `right_context = 3` is fixed (not a config.txt key). Shared values: threshold 3.0, strong 1.39, hold 3, right_context 3, punct attach, xsmall. tacitype `Comma` is `Plain|Period`, sekkai `Comma` is `Attach|Period` (with punct attach, sekkai `attach` corresponds to tacitype `plain` + `punct = attach` — inference from both docs). The defaults live in the fcitx5 layer: sekkai `crates/fcitx5/src/config.rs` (`DEFAULT_STABLE_K`, `DEFAULT_HOLD`, `Settings::default`), with `sekkai_rule::RuleConfig::default()` (crates/rule/src/rule.rs:54-57) and `sekkai_input::InputConfig::default()` (crates/input/src/lib.rs:347-350) holding the same numbers; config.txt is `$XDG_CONFIG_HOME/sekkai/config.txt`, parsed by pure `parse_config`, tested in crates/fcitx5/tests/config_txt.rs.
- **Source**: config/default.toml:5,14; src/sim/config.rs:17-28, 95-103; sekkai 180aef3 crates/fcitx5/src/config.rs:1-58, 155-176, 224-260; crates/input/src/lib.rs:313-350
- **Confidence**: high
- **Why it matters here**: an M009 `eval` with tacitype defaults measures the gold-boundary approximation, not what sekkai runs. Measuring "sekkai's setting" requires `--counting eng` (or `stable:1`) plus `--punct attach`; changing a sekkai default means editing `config.rs` (and its `config_txt.rs` tests, module doc citing docs/public-corpus.md) — not RuleConfig/InputConfig, which the doc says are "left as is".

## Finding: tacitype stable:K only approximates sekkai's stable_k

- **Claim**: tacitype counts one judgment per keystroke that adds kana and does not re-judge after a flush; sekkai counts every reflected judgment, including the keystroke-less re-judgment after a flush. Both docs say tacitype's `stable:K` is an approximation; `stable:1` equals `eng`.
- **Source**: README.md:349-355; sekkai crates/input/src/lib.rs:51-60; src/sim/config.rs:14-29
- **Confidence**: high
- **Why it matters here**: K-sweep numbers from tacitype for K > 1 are not exactly sekkai's behaviour; M009 records must carry that caveat alongside the gold-boundary caveat.

## Finding: import-log output feeds prep as plain text; the replay ignores the logged keys and readings

- **Claim**: `import-log` writes `log.txt` (one paragraph per line, paragraphs closed by `boundary`, length-only English flush, or newline; pass-through BackSpace deletes the last char) and `import-summary.json` with keys `files, lines, skipped_lines, paragraphs, flushes, erased, partly_erased, erased_rate, partly_erased_rate, english_length_only, e5_sentences, e5_dropped, e5_by_reason, bias_note`. `prep` then re-derives gold bunsetsu, readings and romaji keys from the final text with Sudachi Mode A and `config/romaji.tsv`; the logged `reading`, `keys`, `forced`, `trigger` fields and the `Reselect`/`Edit` events are not used by import-log or prep (Reselect/Edit are matched and dropped). Default out `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log`; an `--out` inside a git repo is exit 2.
- **Source**: src/import_log.rs:1-26, 45-62, 146-184, 272-287, 291-341; src/corpus/mod.rs:1-6; sekkai e7243092 crates/log/src/lib.rs:42-71
- **Confidence**: high
- **Why it matters here**: the author-log eval replays Sudachi-segmented, table-romanized keystrokes of the final text, with gold = final text (bias stated in `BIAS_NOTE`) — not the author's real key sequence or sekkai's real flushes. The only log-native signal is the proxy `erased_rate`/`partly_erased_rate` (BackSpace right after a flush; denominator all flushes, English length-only included; plain ratio, no interval). Reselect counts, which would be a second log-native misdecision proxy, are currently not summarized.

## Finding: left context is cut twice — 200 chars in sekkai-input, 40 chars in sweet-zenz

- **Claim**: `sweet_zenz::MAX_CONTEXT_CHARS = 40` is a `pub const` used only inside `Zenz::prompt` (crates/zenz/src/lib.rs:25, 83-96); no config key or runtime parameter changes it. sekkai's state machine additionally truncates its commit log to `LEFT_CONTEXT_CHARS = 200` (crates/input/src/lib.rs:216, 963) before the ticket. tacitype's sim passes the whole flushed paragraph as left context (src/sim/mod.rs:482, 638, 872) and relies on the zenz cut.
- **Source**: sekkai 180aef3 crates/zenz/src/lib.rs:25,83-96; crates/input/src/lib.rs:216,962-964; tacitype src/sim/mod.rs:482,638,872; docs/sweet-ime-gaps.md:67-72
- **Confidence**: high
- **Why it matters here**: a length sweep cannot be done from tacitype config; it needs a sekkai code change (const → parameter or new value), a published sekkai commit, then bumping all four git `rev =` lines in tacitype Cargo.toml (they must move together) and `Cargo.lock`. A new rev needs a network fetch for cargo (M008 did this via "build: publish sekkai bound branch for T005", 1df3969). Lengths > 200 would also hit sekkai-input's 200-char cut in the IME but not in tacitype. calibration.md's model choice (xsmall, small p95 70.3 ms "with 40-char left context") depends on this value.

## Finding: tacitype's sekkai pin is the pre-merge tip of current sekkai main

- **Claim**: pin `e7243092` is sekkai's M008 T004 commit; sekkai main `180aef3` is the integration merge directly on top, and `git diff --stat e7243092 180aef3` is empty (identical trees). Several docs still cite older sekkai rev `dfb66bd` as measurement provenance (docs/public-corpus.md § 数え方の比較, docs/sweet-ime-gaps.md:11, 75).
- **Source**: `git -C /home/yuta/Documents/sekkai log --oneline -12 180aef3`; `git -C … diff --stat e7243092 180aef3` (no output); Cargo.toml:19-22
- **Confidence**: high
- **Why it matters here**: M009 starts with no pin drift; any sekkai default or context change creates a new rev that tacitype must re-pin before "tacitype でも同じ設定で測る".

## Finding: measurement docs are pinned by tests

- **Claim**: docs/public-corpus.md (366 lines; sections 要約の表, 新規則の掃引, 右の読みの 2 案, 数え方の比較（M005）, 所見) and docs/calibration.md (161 lines; 既定値 table) are the existing measurement records; `tests/public_corpus_doc.rs`, `tests/counting_doc.rs`, `tests/right_reading_doc.rs`, `tests/default_config.rs` assert on their contents/defaults, and `scripts/check-docs.sh` exists. The established record pattern: commands with out-of-repo `--out`, input sha256s, aggregate counts only, Wilson bounds computed from counts with the eval formula, an explicit decision rule (e.g. E5: overlap of closed intervals on unrounded values), and the "正解の文節境界で数える近似" caveat.
- **Source**: docs/public-corpus.md:9-33, 46-67, 299-343; docs/calibration.md:152-161; tests/*.rs listing; `cargo test` results above
- **Confidence**: high (existence/structure); medium (exact assertions not read line by line)
- **Why it matters here**: M009 records extending these docs must keep pinned values intact or update the doc tests in the same task; the existing decision procedure (interval overlap) is the natural template for SC2's "変えたか変えなかったか".

## Finding: privacy tooling already covers log derivatives

- **Claim**: `.gitignore` ignores `/target /assets /out`; `scripts/check-privacy.sh` checks tree/index/code/crates/deps with allowlists (`privacy-allowlist.tsv`, `privacy-tsv-allowlist.tsv`) and a `CHECK_PRIVACY_SCOPE=generated` mode; import-log refuses in-repo `--out` and prints counts only.
- **Source**: .gitignore; scripts/check-privacy.sh:10-58; src/import_log.rs:298-304, 326-340; tests/check_privacy.rs (3 pass, 6 ignored)
- **Confidence**: medium
- **Why it matters here**: SC4 is checked by these existing scripts in both repos; M009 records must only quote aggregates.

## Apparent intent

- M009 is a measurement-and-decision milestone, not a code milestone: the pipeline import-log → prep → eval already exists; likely new code is limited to making the waiting-side grid runnable on the full corpus with intervals (CLI flags or sweep axes for hold 4 / stable K / threshold, interval columns) — inference from the sweep gaps above.
- The project treats interval overlap as the decision rule for defaults (U1, E5) — based on docs/public-corpus.md:285-290, 330-341.

## Open questions for define

- Should M009 measure with tacitype's own defaults (`counting = gold`) or align tacitype's `config/default.toml` to sekkai's shipped defaults (`counting = eng`/`stable:1`, punct attach) as the baseline row?
- Which waiting-side grid counts as "待つ側に振った設定": threshold values (> 3.0?), hold 4, stable K values (2, 3, …)? One-knob-at-a-time from sekkai defaults, or combinations?
- What misdecision level counts as "多い" (target or decision rule — e.g. interval overlap against the current default, as in E5)?
- Is the proxy `erased_rate` (and possibly a new reselect count) part of the decision, or only reported?
- For the 40-char context: what length values to sweep, and is a sekkai code change acceptable just to measure (it requires publishing a sekkai rev and re-pinning tacitype)?
- Does SC1's "確定遅れ" mean `lag_keys_*` (and `forced_flush_share`), or a new late-flush metric?

## Blocked areas

- Author input log, personal corpus, `~/.cache/tacitype/corpus`, `~/.cache/tacitype/log`, `~/.local/state/sekkai` — not read by binding constraint; log volume (and so achievable interval width) is unknown.
- Model-dependent tests (39 ignored) and any `eval`/`import-log` run — not executed (would take tens of minutes and need corpus input); behaviour inferred statically.
- sekkai tests/build — not run (read-only member, no sekkai sidecar supplied).
