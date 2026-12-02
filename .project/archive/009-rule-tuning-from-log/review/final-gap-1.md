# Gap Review — 1: project Verify

Reviewed HEAD: 6f5483d3c2937e35e51e379db18c79f8052875e9
Member reviewed HEAD: sekkai 9bc5040f7c110e20cec5e4c5d7df8f2297f20dee
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2

## Checked evidence

- **Check**: `export XDG_STATE_HOME="$(mktemp -d)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh' && cd ../sekkai && git diff --quiet 180aef307957fef3d200f6c97892c091c945b6a1 HEAD -- crates Cargo.toml Cargo.lock && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh'`
- **Observed**: Exit 0; exact stdout and stderr are in the Output section; member heads are not in the ledger key.
- **Reference**: project Verify at 6f5483d3c2937e35e51e379db18c79f8052875e9 with members sekkai 9bc5040f7c110e20cec5e4c5d7df8f2297f20dee

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none

## Output

### stdout

```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
test correctness_uses_the_concatenated_surface ... ok
test empty_inputs_give_no_groups ... ok
test group_extends_until_both_sides_share_an_end ... ok
test identical_segmentation_gives_one_group_per_bunsetsu ... ok
test nfc_equal_surfaces_match ... ok
test shifted_boundaries_make_the_smallest_common_group ... ok
test width_and_case_are_not_folded ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 5 tests
test block_has_only_the_fixed_lines ... ok
test estimate_follows_the_rule ... ok
test intervals_match_the_counts ... ok
test required_statements_are_present ... ok
test verdicts_and_decision_follow_the_rules ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
test above_two_warns ... ok
test below_two_does_not_warn ... ok
test bench_readings_are_distinct_hiragana_and_enough ... ok
test exactly_two_warns ... ok
test p95_nearest_rank ... ok
test ratio_is_measured_mean_over_readme_mean ... ok
test readme_values_and_names ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 9 tests
test added_session_reference_fails_the_code_check ... ok
test allowlist_without_sudachi_loader_fails_the_deps_check ... ok
test changed_count_fails_the_deps_check ... ok
test commented_session_reference_is_not_counted ... ok
test malformed_allowlist_rows_fail_with_line_numbers ... ok
test tracked_log_fails_the_index_check ... ok
test unchanged_copied_tree_passes_the_index_check ... ok
test unchanged_tree_passes_code_and_deps ... ok
test unnamed_tracked_tsv_fails_the_index_check ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.19s


running 5 tests
test input_sha256_lines_are_full_hashes ... ok
test optimism_paragraph_states_denominator_and_treatment ... ok
test rates_and_wilson_intervals_recompute ... ok
test table_has_the_reference_and_the_measured_rows ... ok
test the_sekkai_default_follows_the_e5_order ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 9 tests
test conditions_candidates_and_learn_are_present ... ok
test counting_and_punct_are_written_and_default ... ok
test decision_values_are_in_range ... ok
test model_is_known ... ok
test provenance_points_to_the_calibration_record ... ok
test rule_and_right_reading_default_and_accept_the_alternatives ... ok
test rule_is_m003_and_right_reading_is_known ... ok
test step_defaults_to_keystroke_and_accepts_bunsetsu ... ok
test step_is_keystroke ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 14 tests
test cuts_follow_right_context_and_group ... ok
test decided_mask_and_agree ... ok
test filtering_keeps_only_candidates_with_decided_surface ... ok
test fixed_cut_is_checked ... ok
test fixed_cut_splits_segments_at_c ... ok
test fixed_layout_and_validation ... ok
test homophone_gap_definition ... ok
test insertion_ranks_tie_within_list_position ... ok
test margin_counts_boundary_differences_and_takes_best_rival ... ok
test margin_is_infinite_without_rival ... ok
test margin_never_nan ... ok
test overlapping_and_hiragana_fallback ... ok
test replacement_path_when_nothing_survives ... ok
test tie_goes_to_order_then_surface ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 14 tests
test bad_cut_is_an_error ... ok
test converter_switches_are_off ... ok
test cut_at_the_end_is_the_full_judgment ... ok
test cut_segments_take_the_truncated_judgment ... ok
test decided_span_to_the_right_of_undecided ... ok
test decided_surface_is_kept_even_when_nbest_0_differs ... ok
test detect_fills_unconstrained_differs_outside_elapsed ... ok
test draft_is_unfixed_convert_0 ... ok
test fixed_boundaries_hold ... ok
test memo_answers_repeated_requests ... ok
test paragraph_start_and_single_segment ... ok
test punctuation_and_long_vowels_are_covered ... ok
test same_sequence_same_responses ... ok
test truncated_span_frequency ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.22s


running 4 tests
test a_failed_run_keeps_the_previous_files_and_a_rerun_replaces_them ... ok
test a_run_that_fails_in_the_sweep_leaves_no_metrics_or_run_json ... ok
test metrics_and_run_json_are_written_after_the_sweep_outputs ... ok
test the_sweep_limit_counts_adopted_sentences_from_the_start ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s


running 3 tests
test eval_writes_the_core_outputs_in_input_order_and_repeats_identically ... ok
test sweep_limit_cuts_the_comparisons_to_the_first_sentences ... ok
test sweep_limit_zero_is_refused ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 168.18s


running 10 tests
test both_headers_end_with_the_four_interval_columns ... ok
test csv_interval_columns_are_empty_when_the_denominator_is_0 ... ok
test csv_interval_columns_are_the_unrounded_wilson_values ... ok
test eval_on_samples_takes_the_overrides_and_writes_the_intervals ... ok
test help_lists_the_new_options ... ok
test known_counts_give_the_documented_intervals ... ok
test metrics_json_has_the_twelve_keys_and_nulls ... ok
test out_of_range_threshold_or_hold_exits_2_and_writes_nothing ... ok
test run_json_metrics_are_null_when_nothing_flushed_early ... ok
test run_json_metrics_carry_the_intervals_of_the_main_run ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 26.98s


running 8 tests
test a_partly_flushed_bunsetsu_counts_when_its_rest_flushes ... ok
test bunsetsu_runs_have_no_keystroke_columns ... ok
test empty_denominators_are_blank_in_the_keystroke_columns ... ok
test every_column_matches_a_hand_count_and_old_columns_use_judged_steps_only ... ok
test keystroke_header_keeps_the_m001_columns_first_and_adds_seven ... ok
test period_and_paragraph_end_flushes_are_in_the_distribution_and_the_share ... ok
test the_table_shows_the_wilson_interval_or_a_dash ... ok
test wilson_95_matches_known_intervals ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 9 tests
test a_forced_wrong_bunsetsu_is_not_an_early_misdecision_but_is_listed ... ok
test case_and_width_are_not_folded ... ok
test eval_stops_without_the_summary_and_writes_nothing ... ok
test exclusions_always_appear_in_metrics_and_exclusions_csv ... ok
test forced_flushes_are_never_early ... ok
test p95_is_nearest_rank_and_none_with_memo ... ok
test rates_use_gold_bunsetsu_and_csv_is_unrounded ... ok
test surfaces_match_after_nfc_so_nfd_output_equals_nfc_gold ... ok
test zero_denominators_are_nan_and_blank_in_csv ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 5 tests
test a_point_without_early_flushes_has_empty_misdecision_rates_and_no_graph_point ... ok
test comparison_csvs_count_over_gold_bunsetsu_unrounded ... ok
test draft_boundaries_count_gold_bunsetsu_whose_both_ends_are_draft_boundaries ... ok
test eval_writes_every_comparison_csv_and_graph ... ok
test points_vary_one_knob_in_a_fixed_order_and_dedupe_identical_runs ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 139.75s


running 8 tests
test four_column_row_fails_with_its_row_number ... ok
test lines_limits_to_the_first_rows ... ok
test lines_zero_fails ... ok
test missing_out_fails ... ok
test non_jpn_row_fails_with_its_row_number ... ok
test out_inside_repository_fails_and_writes_nothing ... ok
test sha256_mismatch_fails ... ok
test writes_third_column_in_file_order ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s


running 5 tests
test concurrent_writers_never_tear_lines_and_a_torn_tail_is_skipped ... ok
test e5_count_by_every_reason ... ok
test paragraphs_per_context_boundary_and_english_length ... ok
test proxy_metric_counts_backspaces_right_after_a_flush ... ok
test readme_import_log_section_has_bias_note_and_proxy_definition ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s


running 7 tests
test default_log_dir_and_default_out_follow_the_cache_rule ... ok
test empty_logs_write_nothing_and_fail_with_a_reason ... ok
test help_is_in_japanese_and_names_both_options ... ok
test import_log_then_prep_then_eval ... ok
test out_inside_a_git_repository_is_refused ... ok
test readme_log_example_reads_back ... ok
test readme_procedure_passes_outside_out_to_prep_and_eval ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s


running 2 tests
test learn_on_the_sample_compares_the_second_half ... ok
test time_order_decides_the_split_and_only_the_second_half_is_measured ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 33.90s


running 6 tests
test empty_halves_are_shown_in_sets_json ... ok
test learn_off_starts_empty_and_learn_on_starts_from_the_sets ... ok
test sets_come_from_the_first_half_run ... ok
test split_handles_empty_and_single_sentence_corpora ... ok
test split_is_after_the_sentence_where_the_cumulative_count_reaches_half ... ok
test the_effect_is_measured_on_the_second_half_only ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test bunsetsu_main_row_is_the_same_with_punct_attach ... ok
test bunsetsu_main_row_keeps_the_m003_values ... ok
test keystroke_main_row_keeps_the_m003_values ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 111.93s


running 15 tests
test base_below_the_gate_cannot_decide ... ok
test choice_order_mean_median_p95_table ... ok
test estimate_line ... ok
test measure_log_is_repeatable ... ok
test measure_log_keeps_subcommand_output_off_the_terminal ... ok
test measure_log_passes_the_contract_arguments ... ok
test measure_log_refuses_out_inside_a_repository ... ok
test measure_log_stdout_is_the_table ... ok
test measure_log_stops_when_eval_fails ... ok
test measure_log_with_the_real_tacitype ... ok
test missing_run_json_exits_1 ... ok
test setting_below_1500_is_not_enough ... ok
test table_shape_and_row_format ... ok
test touching_intervals_are_no_difference ... ok
test zero_early_flushes_show_dashes ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.93s


running 10 tests
test dependent_word_attaches_only_after_renyou_or_te ... ok
test kuten_joins_previous_and_open_bracket_joins_next ... ok
test noun_runs_numbers_and_formal_suru_merge ... ok
test o_go_suru_merges_and_prefix_joins_next_word ... ok
test outside_repo_inputs_blank_lines_empty_and_excluded_files_and_order ... ok
test romaji_option_replaces_the_table ... ok
test samples_meet_size_contents_and_round_trip ... ok
test taberu_te_iru_is_one_bunsetsu ... ok
test tonde_itta_is_one_bunsetsu ... ok
test two_runs_are_byte_identical ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s


running 4 tests
test allowed_characters_pass ... ok
test each_disallowed_category_is_rejected ... ok
test excluded_sentence_is_dropped_whole_not_trimmed ... ok
test excluded_sentences_are_counted_and_allowed_ones_kept ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
test e4_examples_with_default_table ... ok
test every_single_kana_of_the_table_round_trips ... ok
test n_before_na_row_and_vowel_uses_nn ... ok
test punctuation_and_long_vowel_round_trip ... ok
test replaced_table_changes_the_keys ... ok
test sokuon_doubles_next_consonant_or_falls_back ... ok
test unmapped_kana_is_an_error ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s


running 6 tests
test columns_name_their_rule_step_and_provenance ... ok
test comparison_notes_are_present ... ok
test counts_are_consistent ... ok
test required_statements_are_present ... ok
test source_matches_the_pinned_snapshot ... ok
test wilson_interval_and_conclusion_follow_the_rules ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 4 tests
test both_readings_use_the_same_subset ... ok
test default_follows_the_u1_rule_everywhere ... ok
test rates_and_wilson_intervals_recompute ... ok
test section_states_its_approximation_and_size ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 1 test
test bunsetsu_eval_matches_m001_except_the_time_column ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.94s


running 1 test
test prep_then_sim_writes_the_four_outputs_with_stable_decided_surfaces ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.65s


running 7 tests
test counting_and_punct_round_trip_as_the_cli_strings ... ok
test e2_a_counting_other_than_gold_with_bunsetsu_or_m002_exits_2_on_the_command_line ... ok
test e2_a_k_that_is_not_an_integer_of_at_least_1_exits_2_and_writes_nothing ... ok
test e2_an_invalid_counting_or_punct_in_the_config_file_is_an_error_with_no_output ... ok
test e3_eval_shows_the_counting_keeps_the_metrics_columns_and_runs_hold_4 ... ok
test e3_sim_shows_the_counting_and_stable_1_equals_eng ... ok
test help_lists_the_values ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 242.10s


running 12 tests
test an_infinite_margin_is_written_as_inf_and_no_value_as_null ... ok
test e1_exactly_hold_complete_bunsetsu_flushes_and_hold_minus_one_does_not ... ok
test e1_the_bunsetsu_driver_counts_the_bunsetsu_appended_at_this_step ... ok
test e2_the_rest_of_a_gold_bunsetsu_the_leftmost_segment_ends_inside_is_not_counted ... ok
test e3_a_held_left_segment_also_stops_the_flush ... ok
test e3_a_left_segment_below_the_threshold_stops_the_flush_until_a_later_judgment ... ok
test e5_an_instant_reading_skips_the_threshold_but_not_the_count ... ok
test e6_surfaces_change_until_the_flush_and_flushed_text_is_only_left_context ... ok
test n2_a_long_preedit_below_the_threshold_flushes_only_by_force ... ok
test rule_and_right_reading_are_cli_options_of_sim_eval_and_learn ... ok
test the_decided_step_is_the_flush_step_and_feeds_the_instant_set ... ok
test the_reading_cut_follows_right_reading_and_m002_passes_none ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 1 test
test default_sim_on_the_samples_flushes_only_by_the_m003_rule_or_by_force ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 56.43s


running 8 tests
test a_pending_segment_extends_by_the_clock ... ok
test a_period_keystroke_decides_everything_and_flushes_at_the_next_keystroke ... ok
test bunsetsu_mode_writes_no_keystroke_fields ... ok
test doubled_consonant_across_a_bunsetsu_boundary_belongs_to_the_previous_bunsetsu ... ok
test keys_that_do_not_spell_the_reading_stop_the_run ... ok
test partial_romaji_is_not_judged_and_never_reaches_the_engine ... ok
test the_hold_clock_counts_completed_gold_bunsetsu_not_keystrokes ... ok
test the_last_keystroke_of_a_sentence_followed_in_the_paragraph_is_a_period ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 1 test
test keystroke_eval_matches_m002_except_the_time_column ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 127.73s


running 7 tests
test a_a_comma_only_segment_is_not_counted_to_the_right ... ok
test a_stable_1_counts_the_same_as_eng ... ok
test attach_takes_effect_on_the_m003_keystroke_path_only ... ok
test b_the_comma_flushes_with_the_preceding_segment_and_never_stays_alone ... ok
test e10_nakaguro_and_ellipsis_stay_segments ... ok
test e9_consecutive_punctuation_all_joins_the_preceding_segment ... ok
test e9_punctuation_with_no_preceding_segment_flushes_at_once ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 22 tests
test a_changed_decided_surface_is_an_error ... ok
test a_pending_segment_never_flushes_by_length ... ok
test a_period_at_the_paragraph_end_flushes_at_once ... ok
test comma_is_plain_or_a_period ... ok
test config_loads_the_default_file_and_every_knob ... ok
test config_rejects_out_of_range_values ... ok
test context_break_flushes_everything_and_clears_the_left_context ... ok
test decided_surfaces_and_boundaries_are_pinned_in_requests ... ok
test decided_surfaces_never_change_in_history ... ok
test disagreement_holds_and_can_be_turned_off ... ok
test every_period_decides_everything_and_flushes_at_the_next_input ... ok
test extended_marks_segments_still_pending_after_hold_inputs ... ok
test hold_n_flushes_on_the_nth_input_after_the_current_surface ... ok
test homophones_wait_for_right_context_and_can_be_turned_off ... ok
test instant_readings_skip_threshold_and_homophones_only ... ok
test paragraph_change_flushes_everything_and_clears_the_left_context ... ok
test reselected_readings_hold_from_the_next_sentence_and_can_be_turned_off ... ok
test right_context_is_passed_to_the_judge ... ok
test risky_readings_start_the_reselected_set ... ok
test segment_and_gold_records_carry_the_log_fields ... ok
test threshold_holds_and_can_be_lowered ... ok
test unknown_word_holds_and_can_be_turned_off ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

入力ファイル: 3
採用した文: 90 （正解文節 480）
除外した文: 5
  disallowed_char: 5
  no_reading: 0
  romaji_mismatch: 0
  surface_mismatch: 0
  unmapped_kana: 0
出力: out/prep/corpus.jsonl
要約: out/prep/corpus.summary.json
sim: model xsmall / 文 90 / ステップ 3773 / エンジン文節 451 / 正解文節 480 → out/sim
eval: model xsmall / 閾値 3 nats / 保留数 3 / 右の文脈 3 / 文 90 → out/eval
  主設定の指標（全 90 文）:
  正解文節数: 480
  早期確定数（強制で流れたものを除く）: 90
  強制で流れた文節数: 390
  早期確定率: 18.75%
  誤確定率（÷ 早期確定数）: 2.22% （2 / 90）
  誤確定率（÷ 全正解文節数）: 0.42%
  rule-of-three の上限（3 / 早期確定数）: 3.33%
  文末の正解率: 93.96% （451 / 480）
  平均 preedit 長（文字）: 12.10
  再評価時間 p95: 23.96 ms
  除外した文: 5
  確定遅れ打鍵数 平均: 16.70
  確定遅れ打鍵数 中央値: 18
  確定遅れ打鍵数 p95: 35
  強制で流れた文節の割合: 81.25%
  平均 preedit 長（かな文字、全打鍵）: 11.46
  平均 preedit 長（打鍵、全打鍵）: 20.53
  誤確定率の 95% 区間（Wilson）: 0.61% – 7.74%
  早期確定率の 95% 区間（Wilson）: 15.51% – 22.48%
  除外した文の内訳:
    disallowed_char: 5
    no_reading: 0
    romaji_mismatch: 0
    surface_mismatch: 0
    unmapped_kana: 0
    合計: 5
  所要時間: 全体 70.7 秒 / 主設定 22.9 秒
掃引: 先頭 90 文（上限 500）
  hold.csv・comma.csv・right-context.csv・tradeoff.csv（とグラフ）と boundary.csv の draft 行はこの 90 文で数えた値で、主設定の指標とは別です
learn: model xsmall / 文 90 → out/learn
  境界: index 44 の文の直後
  前半: 文 45 / 正解文節 242
  後半: 文 45 / 正解文節 238
  危険語 13 / 即決定語 7
  learn_off: 早期確定率 18.91% / 誤確定率 2.22% （1/45） / 最終正解率 94.54%
  learn_on: 早期確定率 18.91% / 誤確定率 2.22% （1/45） / 最終正解率 94.54%
  除外した文: 5
check-privacy-test: ok   手を加えない写し（exit 0）
check-privacy-test: ok   コメントの行にだけ simeji を足す（exit 0）
check-privacy-test: ok   コメントの行にだけ入力ログの語を足す（exit 0）
check-privacy-test: ok   crates/log/src/lib.rs に OpenOptions の行を足す（exit 1、NG code: crates/log/src の crates/log/src/writer.rs の外に）
check-privacy-test: ok   crates/log/src/writer.rs で env::var("TMPDIR") を読む（exit 1、NG code: crates/log/src で環境変数を読む所）
check-privacy-test: ok   crates/fcitx5/src に sekkai_log::parse_line の行を足す（exit 1、NG code: fcitx5 クレート・状態機械・規則のクレートにログの読み戻し）
check-privacy-test: ok   crates/input/src に Writer::at( の行を足す（exit 1、NG code: fcitx5 クレート・状態機械・規則のクレートにログの読み戻し）
check-privacy-test: ok   crates/input/Cargo.toml に sekkai-log の依存を足す（exit 1、NG code: crates/input・crates/rule が sekkai-log に依存）
check-privacy-test: ok   *.dict のファイルを追跡に足す（exit 1、NG index:）
check-privacy-test: ok   名指しにない *.tsv を足す（exit 1、NG index:）
check-privacy-test: ok   crates/input/src に TcpStream の行を足す（exit 1、NG code:）
check-privacy-test: ok   crates/fcitx5/src に ZenzReranker の行を足す（exit 1、NG code:）
check-privacy-test: ok   crates/engine/src/simeji.rs を戻す（exit 1、NG index:）
check-privacy-test: ok   crates/input/src に correct_with_gain の行を足す（exit 1、NG code: fcitx5 クレート・状態機械・規則のクレートに禁止の部分）
check-privacy-test: ok   crates/input/src に note_typed_word の行を足す（exit 1、NG code: fcitx5 クレート・状態機械・規則のクレートに禁止の部分）
check-privacy-test: ok   crates/fcitx5/src に fs::write の行を足す（exit 1、NG code:）
check-privacy-test: ok   crates/input/src に File::create の行を足す（exit 1、NG code:）
check-privacy-test: ok   crates/rule/src に OpenOptions の行を足す（exit 1、NG code:）
check-privacy-test: ok   crates/fcitx5/cpp に fopen の行を足す（exit 1、NG code:）
check-privacy-test: ok   crates/fcitx5/cpp に gtk_window_new の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/fcitx5/cpp に GtkWindow の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/fcitx5/cpp に QWidget の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/fcitx5/cpp に QWindow の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/fcitx5/cpp に QMainWindow の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/input/src に wl_compositor_create_surface の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/fcitx5/cpp に xdg_surface の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/input/src に zwlr_layer_shell の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/fcitx5/cpp に xcb_create_window の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/fcitx5/cpp に XCreateWindow の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/input/src に XCreateSimpleWindow の行を足す（exit 1、NG code: crates/ のソースに窓を作る API）
check-privacy-test: ok   crates/fcitx5/cpp に DisplayOnlyCandidateList の行を足す（exit 1、NG code: crates/fcitx5/cpp に CommonCandidateList 以外）
check-privacy-test: ok   crates/fcitx5/cpp に fcitx::CandidateList を継承する class を足す（exit 1、NG code: crates/fcitx5/cpp に CommonCandidateList 以外）
check-privacy-test: ok   crates/fcitx5/cpp に fcitx::UserInterface を継承する class を足す（exit 1、NG code: crates/fcitx5/cpp に CommonCandidateList 以外）
check-privacy-test: ok   許可リストに 1 行足す（exit 1、NG deps: 依存のソース）
check-privacy-test: ok   許可リストの箇所数を変える（exit 1、NG deps: 依存のソース）
check-privacy-test: ok   許可リストに * の行を足す（exit 1、NG deps: 許可リスト）
check-privacy-test: ok   許可リストにディレクトリの行を足す（exit 1、NG deps: 許可リスト）
check-privacy-test: ok   許可リストに理由の空の行を足す（exit 1、NG deps: 許可リスト）
check-privacy-test: ok   tsv の許可リストに * の行を足す（exit 1、NG index: 許可リスト）
check-privacy-test: 39 件すべて期待どおり
```

### stderr

```
fetch-assets: ok (cached) mozc-1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a/dictionary_oss
fetch-assets: ok (cached) sudachidict-raw-20261015/small_lex.zip
fetch-assets: ok (cached) sudachidict-raw-20261015/core_lex.zip
fetch-assets: ok (cached) sudachidict-raw-20261015/notcore_lex.zip
fetch-assets: ok (cached) sudachidict-raw-20261015/csv
fetch-assets: ok (cached) sweet-dictc-aff073b69154d25b11965e54181141508e1abb9c
fetch-assets: ok (cached) system-dict/mozc-1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a_sudachidict-20261015_sweet-aff073b69154d25b11965e54181141508e1abb9c/system.dict
fetch-assets: ok (cached) sudachi-dictionary-20261015-core.zip
fetch-assets: ok (cached) sudachi-dictionary-20261015-core/system_core.dic
fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/config.json
fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/vocab.json
fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/merges.txt
fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/model.safetensors
fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/config.json
fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/vocab.json
fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/merges.txt
fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/model.safetensors
fetch-assets: assets ready in /home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/project-verify/assets (cache: /home/yuta/.cache/tacitype)
   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling serde_core v1.0.229
   Compiling memchr v2.8.3
   Compiling serde v1.0.229
   Compiling libc v0.2.191
   Compiling crossbeam-utils v0.8.23
   Compiling zmij v1.0.23
   Compiling crossbeam-epoch v0.9.21
   Compiling serde_json v1.0.154
   Compiling itoa v1.0.19
   Compiling crossbeam-deque v0.8.8
   Compiling fst v0.4.7
   Compiling rayon-core v1.13.0
   Compiling either v1.19.0
   Compiling equivalent v1.0.3
   Compiling sweet-engine v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
   Compiling utf8parse v0.2.2
   Compiling autocfg v1.5.1
   Compiling regex-syntax v0.8.12
   Compiling hashbrown v0.17.2
   Compiling anstyle-parse v1.0.0
   Compiling thiserror v1.0.69
   Compiling colorchoice v1.0.5
   Compiling is_terminal_polyfill v1.70.2
   Compiling anstyle v1.0.14
   Compiling anyhow v1.0.105
   Compiling anstyle-query v1.1.5
   Compiling bit-vec v0.6.3
   Compiling plotters-backend v0.3.7
   Compiling anstream v1.0.0
   Compiling winnow v0.7.15
   Compiling num-traits v0.2.19
   Compiling aho-corasick v1.1.5
   Compiling bit-set v0.5.3
   Compiling csv-core v0.1.13
   Compiling strsim v0.11.1
   Compiling heck v0.5.0
   Compiling indexmap v2.14.2
   Compiling cfg-if v1.0.5
   Compiling tinyvec v1.13.3
   Compiling clap_lex v1.1.2
   Compiling ryu v1.0.23
   Compiling minimal-lexical v0.2.1
   Compiling syn v3.0.10
   Compiling syn v2.0.119
   Compiling toml_write v0.1.2
   Compiling nom v7.1.3
   Compiling unicode-normalization v0.1.26
   Compiling memmap2 v0.9.12
   Compiling clap_builder v4.6.10
   Compiling libloading v0.8.9
   Compiling plotters-svg v0.3.7
   Compiling rayon v1.12.0
   Compiling itertools v0.13.0
   Compiling yada v0.5.1
   Compiling bitflags v2.13.2
   Compiling lazy_static v1.5.1
   Compiling regex-automata v0.4.19
   Compiling plotters v0.3.7
   Compiling csv v1.4.0
   Compiling thiserror-impl v1.0.69
   Compiling serde_derive v1.0.229
   Compiling clap_derive v4.6.9
   Compiling sweet-zenz v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
   Compiling fancy-regex v0.13.0
   Compiling regex v1.13.2
   Compiling clap v4.6.10
   Compiling toml_datetime v0.6.11
   Compiling serde_spanned v0.6.9
   Compiling sekkai-rule v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
   Compiling toml_edit v0.22.27
   Compiling sekkai-log v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
   Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
   Compiling toml v0.8.23
   Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/project-verify)
    Finished `release` profile [optimized] target(s) in 12.52s
   Compiling bitflags v2.13.2
   Compiling getrandom v0.4.3
   Compiling rustix v1.1.6
   Compiling linux-raw-sys v0.12.1
   Compiling fastrand v2.5.0
   Compiling once_cell v1.21.4
   Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
   Compiling tempfile v3.27.0
   Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/project-verify)
    Finished `release` profile [optimized] target(s) in 11.09s
     Running unittests src/lib.rs (target/release/deps/tacitype-d460f13660b4404e)
     Running unittests src/main.rs (target/release/deps/tacitype-9316f7491d5f3320)
     Running tests/align.rs (target/release/deps/align-bafd53bc1660d282)
     Running tests/author_log_doc.rs (target/release/deps/author_log_doc-02ac196f16c5ff48)
     Running tests/bench_ratio.rs (target/release/deps/bench_ratio-e3b702bf75cf772f)
     Running tests/check_privacy.rs (target/release/deps/check_privacy-f907b3e1625031d9)
     Running tests/counting_doc.rs (target/release/deps/counting_doc-5c2a6ba2b06ac3b0)
     Running tests/default_config.rs (target/release/deps/default_config-d572acbe978bc85a)
     Running tests/engine_logic.rs (target/release/deps/engine_logic-d263b3adea0cd45d)
     Running tests/engine_model.rs (target/release/deps/engine_model-7886918bd02f3973)
     Running tests/eval_atomic.rs (target/release/deps/eval_atomic-ffec5f09fdf06064)
     Running tests/eval_cli.rs (target/release/deps/eval_cli-278b9d4eaedb0c49)
     Running tests/eval_intervals.rs (target/release/deps/eval_intervals-715666ae39383f33)
     Running tests/eval_keystroke_metrics.rs (target/release/deps/eval_keystroke_metrics-096f5d5dc22c5e60)
     Running tests/eval_metrics.rs (target/release/deps/eval_metrics-a90d4799fd651762)
     Running tests/eval_outputs.rs (target/release/deps/eval_outputs-3cea98e65dc0c128)
     Running tests/fetch_tatoeba.rs (target/release/deps/fetch_tatoeba-32164be72614493a)
     Running tests/import_log.rs (target/release/deps/import_log-d6007c1de096aea7)
     Running tests/import_log_cli.rs (target/release/deps/import_log_cli-749b57c3d3c9d821)
     Running tests/learn_cli.rs (target/release/deps/learn_cli-bfa7bfc1b4040a77)
     Running tests/learn_split.rs (target/release/deps/learn_split-6d6ea466adb60951)
     Running tests/m003_samples_values.rs (target/release/deps/m003_samples_values-fb614569b6c58d7a)
     Running tests/measure_log.rs (target/release/deps/measure_log-d59a3f2824cbe4cf)
     Running tests/prep_cli.rs (target/release/deps/prep_cli-c7399b84ec51ffab)
     Running tests/prep_filter.rs (target/release/deps/prep_filter-d3a5c55dd1e9fa85)
     Running tests/prep_romaji.rs (target/release/deps/prep_romaji-388de141eaa84327)
     Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-05fbb8c639d252ae)
     Running tests/right_reading_doc.rs (target/release/deps/right_reading_doc-d9ccafc676fdd783)
     Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-e8cfe54203ee1844)
     Running tests/sim_cli.rs (target/release/deps/sim_cli-2e14f2c5f2d9431b)
     Running tests/sim_counting.rs (target/release/deps/sim_counting-d8d614d514ef6e25)
     Running tests/sim_flush_rule.rs (target/release/deps/sim_flush_rule-2bb1ca2db2d8145c)
     Running tests/sim_flush_samples.rs (target/release/deps/sim_flush_samples-fc4170f47abccf8f)
     Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-d3fb6e2578874157)
     Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-c5b0142343aada1c)
     Running tests/sim_punct.rs (target/release/deps/sim_punct-6277038c90dca0c2)
     Running tests/sim_rules.rs (target/release/deps/sim_rules-d62b8b2d39890ac4)
   Doc-tests tacitype
sample-run: README のブロックを実行します（CORPUS=samples）
fetch-assets: ok (cached) mozc-1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a/dictionary_oss
fetch-assets: ok (cached) sudachidict-raw-20261015/small_lex.zip
fetch-assets: ok (cached) sudachidict-raw-20261015/core_lex.zip
fetch-assets: ok (cached) sudachidict-raw-20261015/notcore_lex.zip
fetch-assets: ok (cached) sudachidict-raw-20261015/csv
fetch-assets: ok (cached) sweet-dictc-aff073b69154d25b11965e54181141508e1abb9c
fetch-assets: ok (cached) system-dict/mozc-1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a_sudachidict-20261015_sweet-aff073b69154d25b11965e54181141508e1abb9c/system.dict
fetch-assets: ok (cached) sudachi-dictionary-20261015-core.zip
fetch-assets: ok (cached) sudachi-dictionary-20261015-core/system_core.dic
fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/config.json
fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/vocab.json
fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/merges.txt
fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/model.safetensors
fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/config.json
fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/vocab.json
fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/merges.txt
fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/model.safetensors
fetch-assets: assets ready in /home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/project-verify/assets (cache: /home/yuta/.cache/tacitype)
    Finished `release` profile [optimized] target(s) in 0.03s
eval: main 90/90 文
eval: 下書きのみの区切り
eval: hold 1/3
eval: hold 2/3
eval: hold 3/3
eval: comma 1/2
eval: comma 2/2
eval: right-context 1/4
eval: right-context 2/4
eval: right-context 3/4
eval: right-context 4/4
eval: tradeoff 1/17
eval: tradeoff 2/17
eval: tradeoff 3/17
eval: tradeoff 4/17
eval: tradeoff 5/17
eval: tradeoff 6/17
eval: tradeoff 7/17
eval: tradeoff 8/17
eval: tradeoff 9/17
eval: tradeoff 10/17
eval: tradeoff 11/17
eval: tradeoff 12/17
eval: tradeoff 13/17
eval: tradeoff 14/17
eval: tradeoff 15/17
eval: tradeoff 16/17
eval: tradeoff 17/17
sample-run: ok — sim・eval・learn の出力 23 件がそろいました
check-docs: ok
check-privacy: ok git status --porcelain は空
check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
check-privacy: ok src/・examples/ に Session・simeji の参照はない
check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
check-privacy: すべて ok
check-privacy: ok tree: git status --porcelain は空
check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は sekkai-log に依存しない
check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
check-privacy: すべて ok
```
