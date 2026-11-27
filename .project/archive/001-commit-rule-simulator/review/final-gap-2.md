# Gap Review — 2: real corpus end-to-end — prep → sim → eval → learn on a user-authored corpus outside the repository (exclusion-heavy input), then the strict privacy check

Reviewed HEAD: 7d5bf27c9ca8ddd2a7ff2ca70327704b7f6f1d2f
Gap verdict: pass
Risk: real corpus end-to-end — prep → sim → eval → learn on a user-authored corpus outside the repository (exclusion-heavy input), then the strict privacy check
Waves checked: 1, 2, 3

## Checked evidence

- **Check**: These commands ran in the verify sidecar at the reviewed HEAD, inside `nix develop`. The corpus is the single user-authored file outside the repository named in the 2026-11-27 STATE.md ruling (25739 bytes), passed quoted as an absolute path. Commands in order: `scripts/fetch-assets.sh`; `cargo build --locked --release`; `target/release/tacitype prep "<corpus path>"`; `target/release/tacitype sim`; `target/release/tacitype eval`; `target/release/tacitype learn` (default paths, default config, model xsmall); a zero-early-flush probe with a scratchpad copy of config/default.toml that sets line 5 to `threshold_nats = 1000.0`, running `tacitype eval --config <copy> --out <scratchpad>/eval-hi` and `tacitype learn --config <copy> --out <scratchpad>/learn-hi` (outputs outside the repo); `scripts/check-privacy.sh` (strict default); `git status --porcelain`; `git status --porcelain --ignored`; `git ls-files | grep -E '\.jsonl$|^out/|^assets/|corpus|\.dict$|\.safetensors$'`; `git check-ignore -v out assets`; a local Python scan of every tracked file for each corpus line of 20 or more chars. The privacy checks ran before this file was written.
- **Observed**: Privacy: numbers and file names only, no corpus text.
  - **Setup**: fetch-assets rc=0 (all `ok (cached)`); build rc=0.
  - **prep**: rc=0. 1 input file. 50 sentences kept, 322 gold bunsetsu. 264 excluded: disallowed_char 264; no_reading, romaji_mismatch, surface_mismatch and unmapped_kana 0. corpus.jsonl has 50 lines; corpus.summary.json has excluded_total 264.
  - **sim**: rc=0. 50 sentences, 322 steps, 357 engine bunsetsu, 322 gold.
  - **eval**: rc=0, 33 s.
  - **learn**: rc=0.
  - **stderr**: no warning, error, panic or NaN line from any step.
  - **Output files**: all present and non-empty. out/sim: log.jsonl 357 lines, gold.jsonl 322, steps.jsonl 322, run.json. out/eval: metrics.csv; exclusions.csv; misdecisions.csv 35 rows; log, gold and steps .jsonl; run.json; hold.csv 3 rows; comma.csv 2 rows; boundary.csv 2 rows; candidates.csv; extended.csv; extended-words.csv 39 rows; tradeoff.csv 17 rows; tradeoff.svg; right-context.csv 4 rows; right-context.svg. out/learn: compare.csv 2 rows; sets.json.
  - **eval main row** (threshold 3, hold 3, right context 3, plain comma):
    - gold 322; early_flushed 69; forced_flushed 253; early_wrong 1
    - early_commit_rate 0.2143; misdecision_rate 0.01449 (1/69); misdecision_rate_all 0.00311; rule_of_three_upper 0.04348
    - final_accuracy 0.8913 (287/322); mean_preedit_chars 17.97; reeval_p95_ms 33.583
    - excluded_sentences 264; exclusions.csv total 264
  - **eval comparisons**:
    - hold 1/2/3: early 93/83/69, wrong 2/1/1
    - comma plain/period: early 69/59
    - boundary: draft 0.7919, zenz 0.8727
    - candidate_hit_rate 0.7453; extended_rate 0.1304
    - tradeoff: early_flushed from 96 at 0 nats to 7 at 8 nats; no point had zero early flushes
    - right_context 0–3 final_accuracy: 0.8789/0.8975/0.8913/0.8913
  - **learn**:
    - split after sentence index 25. First half: 26 sentences, 165 gold. Second half: 24 sentences, 157 gold.
    - 20 risky words, 8 immediate words
    - learn_off: gold 157, early 36, wrong 0, early_commit_rate 0.2293, final_accuracy 0.9045
    - learn_on: gold 157, early 24, wrong 0, early_commit_rate 0.1529, final_accuracy 0.8981
    - both rows use the second half only
  - **Zero-early-flush probe**: eval and learn both rc=0.
    - eval stdout: early 0, misdecision rate `- （0 / 0）`, rule-of-three `-`
    - metrics.csv: misdecision_rate and rule_of_three_upper empty; misdecision_rate_all 0; forced 322
    - learn: both rows `誤確定率 - （0/0）`; those CSV fields empty
  - **Privacy**:
    - check-privacy rc=0; all 4 checks ok (porcelain empty; no dictionary, model, derivative or output in ls-files; no network means in src/ or examples/; no HTTP crates in the dependency tree)
    - `git status --porcelain` empty; the only ignored entries are assets/, out/ and target/ (.gitignore:2-3)
    - ls-files grep hits are only src/corpus/*.rs, .project/tasks/T002-corpus-prep.md and .project/build/verify-ledger.jsonl (the pipeline ledger, not a corpus derivative)
    - 176 corpus lines of 20 or more chars; 0 found verbatim in the 77 tracked files
- **Reference**:
  - **Outputs** (ignored paths): out/prep/corpus.jsonl, out/prep/corpus.summary.json, out/sim/*, out/eval/metrics.csv, out/eval/exclusions.csv, out/eval/tradeoff.csv, out/eval/hold.csv, out/learn/compare.csv, out/learn/sets.json
  - **Code**: src/eval/metrics.rs:35,95; src/eval/compare.rs:10-16,127,132; src/eval/plot.rs:25-38; src/learn/mod.rs:138
  - **Tests and config**: tests/eval_outputs.rs:171; scripts/check-privacy.sh; .gitignore:2-3; README.md "実コーパスで動かす"

## Finding

- **Found**: The README flow (fetch-assets → build → prep → sim → eval → learn) completes with exit 0 on the exclusion-heavy real corpus outside the repo. 264 of 314 sentences are excluded, all for disallowed_char; the exclusions are counted and carried into the eval and learn outputs. Every documented eval and learn output is present and non-empty. Forced flushes are separated from early commits, and learn compares on the second half only. A forced zero-early-flush run on the same corpus does not crash. It leaves the rates that depend on early flushes blank or `-` with 0/0, never 0 %. The strict privacy check passes, the worktree is clean, and no corpus text or derivative is tracked. Minor observation, not blocking: in metrics.csv and compare.csv, `misdecision_rate_all` prints 0 when early_flushed is 0, but compare.rs leaves it blank. The value is arithmetically true (0 wrong ÷ gold), and early_flushed=0 is in the same row.
- **Fix direction**: none
