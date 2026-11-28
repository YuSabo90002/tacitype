# Gap Review — 1: project Verify

Reviewed HEAD: 1fb7d994bc5020562e91b22a29ced3a8764c3fd1
Member reviewed HEAD: sekkai 436f7f097c222b4f9b2c112ec75f5f98e65d715a
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2

## Checked evidence

- **Check**: `nix develop -c scripts/check-privacy.sh && cd ../sekkai && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && bash scripts/check-provenance.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && bash scripts/check-privacy.sh"`
- **Observed**: Exit 0; exact stdout and stderr are in the Output section; member heads are not in the ledger key.
- **Reference**: project Verify at 1fb7d994bc5020562e91b22a29ced3a8764c3fd1 with members sekkai 436f7f097c222b4f9b2c112ec75f5f98e65d715a

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none

## Output

### stdout

```
check-nix-output: ok (/nix/store/5h1jmf27ahk5vkg0hw2w7axgc4b1wflz-sekkai-0.1.0)
check-provenance: ok

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 2 tests
test four_segments_do_not_flush ... ok
test five_segments_flush_the_first ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test display_by_character_kind ... ok
test flushes_left_to_right_with_three_to_the_right ... ok
test a_held_leading_segment_blocks_everything ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 6 tests
test char_goes_to_the_end ... ok
test backspace_removes_the_last_keystroke ... ok
test commit_all_flushes_and_clears_the_log ... ok
test space_adds_one_space ... ok
test empty_preedit_passes_keys_through ... ok
test enter_flushes_everything ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test unfinished_romaji_is_flushed_not_lost ... ok
test unfinished_romaji_is_not_judged ... ok
test flushed_plus_rest_equals_typed ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 4 tests
test space_after_period_flushes_too ... ok
test period_forcing_covers_only_up_to_the_period ... ok
test backspace_after_period_undoes_the_forcing ... ok
test period_decides_and_the_next_char_flushes ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test enter_flushes ... ok
test nothing_flushes_by_itself ... ok
test period_then_next_keystroke_flushes ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 2 tests
test old_result_is_dropped ... ok
test old_result_does_not_flush ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 1 test
test segments_cover_the_reading ... ignored, needs assets

test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 14 tests
test decided_mask_and_agree ... ok
test cuts_follow_right_context_and_group ... ok
test fixed_cut_splits_segments_at_c ... ok
test filtering_keeps_only_candidates_with_decided_surface ... ok
test fixed_cut_is_checked ... ok
test fixed_layout_and_validation ... ok
test homophone_gap_definition ... ok
test margin_counts_boundary_differences_and_takes_best_rival ... ok
test insertion_ranks_tie_within_list_position ... ok
test margin_is_infinite_without_rival ... ok
test margin_never_nan ... ok
test overlapping_and_hiragana_fallback ... ok
test replacement_path_when_nothing_survives ... ok
test tie_goes_to_order_then_surface ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 9 tests
test clean_response_has_no_reasons ... ok
test conditions_turned_off_give_no_reason ... ok
test defaults_match_tacitype ... ok
test eng_leaves_out_the_rightmost_segment ... ok
test each_reason_alone ... ok
test engine_is_send ... ok
test instant_skips_threshold_and_homophones_only ... ok
test period_class ... ok
test right_done_comes_from_the_caller ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 1 test
test ajimee::tests::uses_kana_readings_and_unicode_edit_distance ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 2 tests
test sudachi::tests::keeps_japanese_surfaces ... ok
test sudachi::tests::reads_quoted_fields ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 32 tests
test converter::rerank::tests::cached_generate_memoizes_some_and_none_and_invalidates_on_cost_change ... ok
test english::tests::spellings_accept_optional_separators_and_normalize_width ... ok
test learning::tests::forget_recent_keeps_older_entries ... ok
test number::tests::formats_numbers ... ok
test number::tests::parses_kana_numbers ... ok
test romaji::tests::basic ... ok
test romaji::tests::display_romaji_handles_combined_kana_and_preserves_literal_input ... ok
test romaji::tests::katakana ... ok
test romaji::tests::incremental ... ok
test romaji::tests::custom_rules_compose_with_next_input ... ok
test romaji::tests::qu_composes_small_u_incrementally ... ok
test romaji::tests::default_rules_keep_the_builtin_behavior ... ok
test learning::tests::learn_persist_reload ... ok
test romaji::tests::rows_that_push_back_their_own_input_do_not_hang ... ok
test romaji::tests::separators_between_digits ... ok
test special::tests::calculator_reads_kana_operators ... ok
test special::tests::dates_relative_to_today ... ok
test special::tests::emoji_by_reading ... ok
test text_file::tests::decodes_utf8_and_utf16_with_a_bom ... ok
test romaji::tests::rules_round_trip_through_tsv ... ok
test special::tests::ephemeral_candidates_are_detected ... ok
test text_file::tests::rejects_text_that_cannot_be_told_apart_without_a_bom ... ok
test user_dict::tests::pos_labels_map_to_features ... ok
test user_dict::tests::preserves_comment_markers_at_the_start_of_readings ... ok
test user_dict::tests::refuses_to_overwrite_an_unreadable_dictionary ... ok
test english::tests::readings_are_only_for_keys_that_are_not_romaji ... ok
test english::split_tests::letter_runs_join_across_little_kana ... ok
test user_dict::tests::add_save_reload_and_import ... ok
test english::tests::word_list_keeps_only_words_that_are_not_romaji ... ok
test english::split_tests::word_list_lookup_finds_every_word ... ok
test english::split_tests::prebuilt_index_matches_the_word_list ... ok
test converter::rerank::tests::cached_generate_coalesces_concurrent_requests ... ok

test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s


running 1 test
test config_and_data_dirs_are_under_sekkai ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test user_table_applies_to_composers_until_reset ... ok
test saving_a_table_over_the_limit_keeps_the_saved_one ... ok
test reading_a_table_file_distinguishes_missing_empty_and_too_large ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s


running 1 test
test keysym::tests::maps_m001_keys ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 4 tests
test a_result_for_an_older_reading_is_dropped ... ok
test judgment_from_the_worker_updates_the_preedit_and_flushes_by_the_rule ... ok
test a_failed_judgment_is_dropped_and_input_goes_on ... ok
test only_the_latest_request_is_judged ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s


running 13 tests
test model::gguf::tests::loads_minimal_gpt2_gguf_and_packs_to_swz ... ok
test kernels::tests::matmul_matches_naive ... ok
test model::gguf::tests::rejects_output_bias_and_excessive_block_count ... ok
test model::gguf::tests::rejects_oversized_counts_and_deep_nesting ... ok
test model::gguf::tests::reports_big_endian_files ... ok
test model::tests::sigmoid_gelu_matches_tanh_form ... ok
test model::weights::tests::decodes_f16_subnormal_and_minimum_normal ... ok
test model::gguf::tests::uses_untied_output_weight_for_lm_head ... ok
test model::gguf::tests::rejects_invalid_head_count_and_misshaped_tensor ... ok
test tests::prefix_kv_cache_matches_uncached_scores ... ok
test tests::relative_scores_drop_only_the_shared_prefix_probability ... ok
test tests::reranks_different_homophones_and_keeps_intentional_repetition ... ok
test tokenizer::tests::pretokenize ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 2 tests
test matches_reference ... ok
test trie_scoring_matches_independent ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

ok   current input method: 'sekkai'
ok   model loaded from the addon output: True
     log: sekkai: zenz model loaded from /nix/store/5h1jmf27ahk5vkg0hw2w7axgc4b1wflz-sekkai-0.1.0/share/sekkai/zenz-v3.1-xsmall (system.dict: /nix/store/5h1jmf27ahk5vkg0hw2w7axgc4b1wflz-sekkai-0.1.0/share/sekkai/system.dict)
ok   empty preedit: space not eaten: False
ok   empty preedit: Return not eaten: False
ok   empty preedit: BackSpace not eaten: False
ok   empty preedit: nothing committed: ''
ok   short sentence: every key eaten, preedit clean and underlined: True
ok   short sentence: nothing flushed: ''
ok   short sentence: preedit has no letters: True
     short preedit: '今日はあめ'
ok   period: nothing flushed yet: ''
ok   after period: commit ends with 。: True
ok   after period: new preedit remains: True
     committed: '今日は雨。', preedit: 'と'
ok   Return with preedit: commit arrives: True
ok   Return with preedit: not eaten: False
ok   Return with preedit: preedit cleared: ''
ok   focus out after 'n': commit: 'ん'
ok   focus out after 'n': preedit empty: ''
ok   focus out after 'k': commit: 'k'
ok   focus out after 'k': preedit empty: ''
     finding: long sentence flushed 5 time(s) before Enter: ['私は明日の朝は6時に', '起きて', '駅まで', '歩いて', '授業に']
     finding: committed in total '私は明日の朝は6時に起きて駅まで歩いて授業に間に合うものだろうかと思います'
     finding: keystroke -> last preedit update over 102 keys: median 0 ms, p95 12 ms (includes D-Bus)
ALL PASSED
```

### stderr

```
check-privacy: ok git status --porcelain は空
check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
check-privacy: ok src/・examples/ に Session・simeji の参照はない
check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
check-privacy: すべて ok
   Compiling memchr v2.8.3
   Compiling serde_core v1.0.229
   Compiling libc v0.2.191
   Compiling zmij v1.0.23
   Compiling fst v0.4.7
   Compiling serde_json v1.0.154
   Compiling sweet-engine v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/engine)
   Compiling itoa v1.0.19
   Compiling crossbeam-utils v0.8.23
   Compiling crossbeam-epoch v0.9.21
   Compiling crossbeam-deque v0.8.8
   Compiling rayon-core v1.13.0
   Compiling either v1.19.0
   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling anyhow v1.0.104
   Compiling serde v1.0.229
   Compiling regex-syntax v0.8.12
   Compiling aho-corasick v1.1.5
   Compiling syn v3.0.10
   Compiling memmap2 v0.9.12
   Compiling rayon v1.12.0
   Compiling regex-automata v0.4.19
   Compiling serde_derive v1.0.229
warning: struct `CostNode` is never constructed
  --> crates/engine/src/converter/lattice.rs:87:8
   |
87 | struct CostNode {
   |        ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: struct `CostLattice` is never constructed
  --> crates/engine/src/converter/lattice.rs:95:8
   |
95 | struct CostLattice {
   |        ^^^^^^^^^^^

warning: methods `reset` and `push` are never used
   --> crates/engine/src/converter/lattice.rs:104:8
    |
103 | impl CostLattice {
    | ---------------- methods in this implementation
104 |     fn reset(&mut self, len: usize) {
    |        ^^^^^
...
115 |     fn push(&mut self, start: usize, end: usize, lid: u16, rid: u16, wcost: i32) {
    |        ^^^^

warning: methods `build_and_score_cost_lattice`, `suspicious_kana_spans`, `score_typos`, and `append_exact_candidates` are never used
    --> crates/engine/src/converter/lattice.rs:651:8
     |
 357 | impl Converter {
     | -------------- methods in this implementation
...
 651 |     fn build_and_score_cost_lattice(
     |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
 932 |     pub(crate) fn suspicious_kana_spans(&self, text: &str, min_step_cost: i32) -> Vec<(usize, usize)> {
     |                   ^^^^^^^^^^^^^^^^^^^^^
...
 962 |     pub(crate) fn score_typos<T>(
     |                   ^^^^^^^^^^^
...
1151 |     pub(crate) fn append_exact_candidates(&self, reading: &str, candidates: &mut Vec<String>) {
     |                   ^^^^^^^^^^^^^^^^^^^^^^^

warning: method `common_prefix_costs` is never used
   --> crates/engine/src/dict.rs:270:19
    |
140 | impl Dictionary {
    | --------------- method in this implementation
...
270 |     pub(crate) fn common_prefix_costs(
    |                   ^^^^^^^^^^^^^^^^^^^

warning: function `starts_spelling` is never used
  --> crates/engine/src/english.rs:66:15
   |
66 | pub(crate) fn starts_spelling(raw: &str) -> bool {
   |               ^^^^^^^^^^^^^^^

warning: function `has_listed_part` is never used
   --> crates/engine/src/english.rs:110:15
    |
110 | pub(crate) fn has_listed_part(raw: &str, reading: &str) -> bool {
    |               ^^^^^^^^^^^^^^^

warning: function `accepts_spelling_symbol` is never used
   --> crates/engine/src/english.rs:168:15
    |
168 | pub(crate) fn accepts_spelling_symbol(raw: &str, symbol: char) -> bool {
    |               ^^^^^^^^^^^^^^^^^^^^^^^

warning: function `has_bundled_part` is never used
   --> crates/engine/src/english.rs:188:15
    |
188 | pub(crate) fn has_bundled_part(text: &str) -> bool {
    |               ^^^^^^^^^^^^^^^^

warning: function `display_romaji` is never used
   --> crates/engine/src/romaji.rs:382:15
    |
382 | pub(crate) fn display_romaji(reading: &str) -> String {
    |               ^^^^^^^^^^^^^^

warning: function `bracket_candidate` is never used
 --> crates/engine/src/special.rs:5:15
  |
5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
  |               ^^^^^^^^^^^^^^^^^

   Compiling regex v1.13.2
   Compiling sweet-zenz v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/zenz)
   Compiling sekkai-rule v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/rule)
   Compiling sekkai-input v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/input)
warning: `sweet-engine` (lib) generated 11 warnings
   Compiling sweet-dictc v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/dictc)
   Compiling sweet-fcitx5 v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/fcitx5)
warning: `sweet-engine` (lib test) generated 10 warnings (10 duplicates)
   Compiling sweet-cli v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/cli)
    Finished `release` profile [optimized + debuginfo] target(s) in 33.32s
     Running unittests src/lib.rs (target/release/deps/sekkai_input-33d4454034e6cd45)
     Running tests/counting.rs (target/release/deps/counting-532ded6740c6501c)
     Running tests/flush_rule.rs (target/release/deps/flush_rule-16123f828ea9b5bd)
     Running tests/keys.rs (target/release/deps/keys-0872ab2856d75624)
     Running tests/pending_romaji.rs (target/release/deps/pending_romaji-2da9f598f5a99e31)
     Running tests/period.rs (target/release/deps/period-42248d9d9907e83d)
     Running tests/short_sentence.rs (target/release/deps/short_sentence-e262360d5164023d)
     Running tests/stale.rs (target/release/deps/stale-e3daa8cc011e76a2)
     Running unittests src/lib.rs (target/release/deps/sekkai_rule-659057f7648d3771)
     Running tests/engine_model.rs (target/release/deps/engine_model-69538aef4e9f3c70)
     Running tests/logic.rs (target/release/deps/logic-9cb8f7b3b9b41c13)
     Running tests/rule_core.rs (target/release/deps/rule_core-2dde65f4de558045)
     Running unittests src/main.rs (target/release/deps/sweet_cli-c859c95792a63118)
     Running unittests src/main.rs (target/release/deps/sweet_dictc-92304daa05d05eee)
     Running unittests src/lib.rs (target/release/deps/sweet_engine-f0a3a4dbc5e7f9cc)
     Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-15b33c34666b028e)
     Running tests/romaji_table.rs (target/release/deps/romaji_table-2247b64cd21ff6aa)
     Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-22ee83e4d62df899)
     Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
     Running unittests src/lib.rs (target/release/deps/sweet_zenz-d1cb4b0d92585702)
     Running unittests src/bin/sweet-zenz-pack.rs (target/release/deps/sweet_zenz_pack-e56aed490224f104)
     Running tests/tokenizer.rs (target/release/deps/tokenizer-982c5b933cb0be32)
   Doc-tests sekkai_input
   Doc-tests sekkai_rule
   Doc-tests sweet_engine
   Doc-tests sweet_fcitx5
   Doc-tests sweet_zenz
check-privacy: ok tree: git status --porcelain は空
check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
check-privacy: ok code: fcitx5 クレートと状態機械に ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit の参照はない
check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
check-privacy: すべて ok
```
