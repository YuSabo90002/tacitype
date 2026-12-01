# Gap Review — 1: project Verify

Reviewed HEAD: 11bd90d38d37d43f25bdf1b1413de88ce63c013e
Member reviewed HEAD: sekkai e7243092453fb2824968caac47c256c3d3b61d1e
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2

## Checked evidence

- **Check**: `export XDG_STATE_HOME="$(mktemp -d)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh' && cd ../sekkai && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && bash scripts/check-provenance.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh"`
- **Observed**: Exit 0; exact stdout and stderr are in the Output section; member heads are not in the ledger key.
- **Reference**: project Verify at 11bd90d38d37d43f25bdf1b1413de88ce63c013e with members sekkai e7243092453fb2824968caac47c256c3d3b61d1e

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

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.18s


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

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.10s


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

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 162.57s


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

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 136.99s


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

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.58s


running 2 tests
test learn_on_the_sample_compares_the_second_half ... ok
test time_order_decides_the_split_and_only_the_second_half_is_measured ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.99s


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

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 109.97s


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

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 59.29s


running 1 test
test prep_then_sim_writes_the_four_outputs_with_stable_decided_surfaces ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.13s


running 7 tests
test counting_and_punct_round_trip_as_the_cli_strings ... ok
test e2_a_counting_other_than_gold_with_bunsetsu_or_m002_exits_2_on_the_command_line ... ok
test e2_a_k_that_is_not_an_integer_of_at_least_1_exits_2_and_writes_nothing ... ok
test e2_an_invalid_counting_or_punct_in_the_config_file_is_an_error_with_no_output ... ok
test e3_eval_shows_the_counting_keeps_the_metrics_columns_and_runs_hold_4 ... ok
test e3_sim_shows_the_counting_and_stable_1_equals_eng ... ok
test help_lists_the_values ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 240.19s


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

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 54.59s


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

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 127.38s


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
  再評価時間 p95: 22.32 ms
  除外した文: 5
  確定遅れ打鍵数 平均: 16.70
  確定遅れ打鍵数 中央値: 18
  確定遅れ打鍵数 p95: 35
  強制で流れた文節の割合: 81.25%
  平均 preedit 長（かな文字、全打鍵）: 11.46
  平均 preedit 長（打鍵、全打鍵）: 20.53
  誤確定率の 95% 区間（Wilson）: 0.61% – 7.74%
  除外した文の内訳:
    disallowed_char: 5
    no_reading: 0
    romaji_mismatch: 0
    surface_mismatch: 0
    unmapped_kana: 0
    合計: 5
  所要時間: 全体 67.9 秒 / 主設定 21.8 秒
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
check-nix-output: ok (/nix/store/6mnl2a5y9jkibf6g0yszrh5n98z36lp9-sekkai-0.1.0)
check-provenance: ok

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 15 tests
test judgment_in_candidate_mode_flushes_nothing ... ok
test e3_resize_ends_change_nothing ... ok
test candidate_list_order ... ok
test convert_selects_the_first_segment ... ok
test other_boundary_moves_the_range ... ok
test e2_cycling_wraps_at_both_ends ... ok
test approve_and_down_flush_and_go_on ... ok
test select_candidate_needs_candidate_mode ... ok
test e3_resize_rebuilds_the_list ... ok
test e6_convert_after_the_flush_targets_the_rest ... ok
test escape_restores_the_preedit ... ok
test n5_nothing_is_lost ... ok
test approve_other_boundary ... ok
test enter_flushes_everything_with_the_selection ... ok
test e6_character_flushes_the_selected_candidate ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 8 tests
test default_is_attach_and_parse_takes_only_the_two_values ... ok
test fullwidth_comma_is_period_like_only_with_period ... ok
test period_space_after_the_comma_flushes ... ok
test set_config_switches_the_comma_handling ... ok
test count_with_attach_does_not_force_the_comma ... ok
test period_decides_up_to_the_comma_and_the_next_key_flushes ... ok
test fullwidth_comma_key_does_not_enter_the_reading ... ok
test attach_keeps_the_m005_handling ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 2 tests
test four_segments_do_not_flush ... ok
test five_segments_flush_the_first ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 14 tests
test a_row_across_the_boundary_keeps_every_keystroke ... ok
test left_past_the_start_flushes_everything ... ok
test backspace_on_a_decided_end_opens_edit_mode ... ok
test enter_returns_to_normal_input ... ok
test moving_across_segments ... ok
test judgment_in_edit_mode_flushes_nothing ... ok
test convert_ends_the_edit_with_candidates ... ok
test backspace_in_candidate_mode_edits_the_range ... ok
test keys_go_in_at_the_caret ... ok
test backspace_at_the_segment_start ... ok
test backspace_on_a_reading_or_romaji_removes_a_keystroke ... ok
test e14_every_scene_is_well_formed ... ok
test other_keys_end_the_edit ... ok
test n5_no_transition_loses_the_reading ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 3 tests
test english_word_lists_its_spelling ... ok
test both_word_lists_spelling_and_kana ... ok
test other_first_segments_are_unchanged ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 4 tests
test letters_left_after_romaji_are_english ... ok
test listed_words_read_as_romaji_are_both ... ok
test case_does_not_change_the_class ... ok
test other_words_are_japanese ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test edit_of_the_case_asks_again ... ok
test edit_reclassifies_the_reading ... ok
test flushed_word_is_not_called_back ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 6 tests
test display_follows_the_judgment_until_the_flush ... ok
test both_word_inside_a_wider_segment ... ok
test english_word_and_space_flush_the_held_word_as_judged ... ok
test both_words_are_spellings_as_typed ... ok
test held_word_is_not_lost ... ok
test held_word_shows_the_top_and_flushes_as_judged ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 10 tests
test english_word_of_a_run ... ok
test other_spaces_are_unchanged ... ok
test flushed_word_is_left_context ... ok
test space_in_candidate_mode ... ok
test case_is_restored_and_not_used ... ok
test held_segments_left_of_the_word_flush_first ... ok
test word_at_the_start_flushes_with_a_space ... ok
test word_after_a_boundary_flushes_with_a_space ... ok
test period_and_enter_flush_the_word_without_a_space ... ok
test word_after_japanese_without_a_space ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 6 tests
test edit_mode_keeps_held_segments_and_romaji ... ok
test normal_input_escape_flushes_everything ... ok
test e4_edit_from_candidate_escape_at_once ... ok
test candidate_mode_after_cycling_and_resizing ... ok
test edit_mode_after_adding_and_removing_keystrokes ... ok
test e4_edit_from_candidate_returns_to_candidate ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test display_by_character_kind ... ok
test flushes_left_to_right_with_three_to_the_right ... ok
test a_held_leading_segment_blocks_everything ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
test e1_empty_preedit_passes_every_key ... ok
test convert_and_existing_keys ... ok
test e9_approve_flushes_the_first_segment ... ok
test e12_character_and_space_flush_in_candidate_mode_keep_the_log ... ok
test e12_enter_period_approve_and_judgment_keep_the_log ... ok
test moving_keys_flush_everything ... ok
test e12_moving_keys_focus_and_reset_clear_the_log ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 6 tests
test empty_preedit_passes_keys_through ... ok
test char_goes_to_the_end ... ok
test backspace_removes_the_last_keystroke ... ok
test commit_all_flushes_and_clears_the_log ... ok
test space_adds_one_space ... ok
test enter_flushes_everything ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 17 tests
test take_log_events_drains ... ok
test pass_backspace_counts_only ... ok
test events_are_in_order ... ok
test removed_keystrokes_are_not_logged ... ok
test carried_romaji_may_overlap_the_next_piece ... ok
test english_spelling_in_candidate_mode ... ok
test a_table_row_across_segments_is_one_piece ... ok
test both_word_flushed_as_spelling ... ok
test boundaries_with_an_empty_preedit ... ok
test judgment_flush_is_split_by_segment ... ok
test english_word_before_period_and_enter ... ok
test edit_mode_events ... ok
test english_word_and_space ... ok
test taking_events_changes_nothing ... ok
test reselect_before_the_flush ... ok
test triggers_in_candidate_mode ... ok
test triggers_of_every_flush ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s


running 3 tests
test unfinished_romaji_is_not_judged ... ok
test unfinished_romaji_is_flushed_not_lost ... ok
test flushed_plus_rest_equals_typed ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 4 tests
test space_after_period_flushes_too ... ok
test period_forcing_covers_only_up_to_the_period ... ok
test backspace_after_period_edits_the_last_segment ... ok
test period_decides_and_the_next_char_flushes ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 5 tests
test the_limit_is_4000_bytes ... ok
test long_input_unjudged_stays_under_the_limit_and_loses_nothing ... ok
test a_long_sentence_up_to_the_period_is_shown_whole ... ok
test edit_mode_and_the_limit ... ok
test long_input_judged_stays_under_the_limit_and_loses_nothing ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.84s


running 5 tests
test exclamation_then_question ... ok
test punctuation_with_nothing_before_it_flushes_at_once ... ok
test a_comma_segment_is_not_counted ... ok
test consecutive_punctuation_attaches_to_the_preceding_segment ... ok
test a_comma_flushes_with_the_preceding_segment ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 3 tests
test the_same_value_does_nothing ... ok
test new_values_apply_from_the_next_judgment ... ok
test hold_3_without_the_change ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test e7_reselected_segment_flushes_at_the_approval_and_holds_nothing ... ok
test e7_judged_candidate_is_not_a_reselection ... ok
test e7_forgotten_after_commit_all ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
test nothing_flushes_by_itself ... ok
test enter_flushes ... ok
test period_then_next_keystroke_flushes ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 5 tests
test set_config_keeps_the_count ... ok
test counts_reflected_judgments_only ... ok
test an_attached_comma_keeps_the_count ... ok
test k1_is_eng ... ok
test the_rejudgment_after_a_flush_counts ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 2 tests
test old_result_is_dropped ... ok
test old_result_does_not_flush ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 4 tests
test a_git_file_also_counts_and_is_checked_on_every_append ... ok
test log_dir_follows_xdg_state_home_then_home ... ok
test nothing_is_written_inside_a_git_repository ... ok
test relative_paths_are_resolved_against_the_current_directory ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
test keys_and_values_match_the_contract ... ok
test other_version_is_rejected ... ok
test newline_inside_strings_is_escaped ... ok
test trigger_forced ... ok
test strings_are_not_normalized ... ok
test truncated_and_garbage_lines_are_json_errors ... ok
test round_trip_every_event ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 6 tests
test creates_missing_directories_0700_and_file_0600 ... ok
test daily_file_follows_local_date_of_the_event ... ok
test interleaved_writers_never_split_lines ... ok
test open_directory_is_refused_without_change_and_warned_once ... ok
test open_file_is_refused_without_change_and_warned_once ... ok
test successful_appends_do_not_warn ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 1 test
test segments_cover_the_reading ... ignored, needs assets

test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 4 tests
test both_readable_words_findings ... ignored, needs assets
test empty_spellings_match_judge ... ignored, needs assets
test malformed_spellings_are_errors ... ignored, needs assets
test default_judge_spelled_is_judge ... ok

test result: ok. 1 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 14 tests
test decided_mask_and_agree ... ok
test cuts_follow_right_context_and_group ... ok
test fixed_cut_is_checked ... ok
test fixed_cut_splits_segments_at_c ... ok
test filtering_keeps_only_candidates_with_decided_surface ... ok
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


running 11 tests
test comma_at_head_moves_to_previous ... ok
test comma_between_segments_merges ... ok
test comma_segment_is_not_counted_to_the_right ... ok
test comma_only_segment_merges_into_previous ... ok
test consecutive_punctuation_all_attaches ... ok
test leading_punctuation_becomes_lead ... ok
test punct_is_exactly_the_six_characters ... ok
test other_symbols_stay_segments ... ok
test punctuation_only_reading_is_all_lead ... ok
test receiving_segment_keeps_its_values ... ok
test surface_not_starting_with_the_run_does_not_move ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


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


running 4 tests
test bound_drops_trailing_punct ... ok
test carry_survival_counts_same_bounds ... ok
test stable_counts_skip_candidate_and_rightmost ... ok
test stable_one_equals_eng ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 4 tests
test hold_range ... ok
test nats_range ... ok
test punct_parse_and_serde ... ok
test stable_k_parse ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 1 test
test ajimee::tests::uses_kana_readings_and_unicode_edit_distance ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 2 tests
test sudachi::tests::reads_quoted_fields ... ok
test sudachi::tests::keeps_japanese_surfaces ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 32 tests
test converter::rerank::tests::cached_generate_memoizes_some_and_none_and_invalidates_on_cost_change ... ok
test english::tests::spellings_accept_optional_separators_and_normalize_width ... ok
test learning::tests::forget_recent_keeps_older_entries ... ok
test number::tests::formats_numbers ... ok
test number::tests::parses_kana_numbers ... ok
test romaji::tests::basic ... ok
test romaji::tests::incremental ... ok
test romaji::tests::display_romaji_handles_combined_kana_and_preserves_literal_input ... ok
test romaji::tests::katakana ... ok
test romaji::tests::qu_composes_small_u_incrementally ... ok
test romaji::tests::custom_rules_compose_with_next_input ... ok
test romaji::tests::default_rules_keep_the_builtin_behavior ... ok
test learning::tests::learn_persist_reload ... ok
test romaji::tests::rows_that_push_back_their_own_input_do_not_hang ... ok
test romaji::tests::separators_between_digits ... ok
test special::tests::calculator_reads_kana_operators ... ok
test special::tests::dates_relative_to_today ... ok
test special::tests::emoji_by_reading ... ok
test text_file::tests::decodes_utf8_and_utf16_with_a_bom ... ok
test text_file::tests::rejects_text_that_cannot_be_told_apart_without_a_bom ... ok
test special::tests::ephemeral_candidates_are_detected ... ok
test user_dict::tests::pos_labels_map_to_features ... ok
test user_dict::tests::preserves_comment_markers_at_the_start_of_readings ... ok
test romaji::tests::rules_round_trip_through_tsv ... ok
test user_dict::tests::refuses_to_overwrite_an_unreadable_dictionary ... ok
test user_dict::tests::add_save_reload_and_import ... ok
test english::tests::readings_are_only_for_keys_that_are_not_romaji ... ok
test english::split_tests::letter_runs_join_across_little_kana ... ok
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
test keysym::tests::maps_m006_keys ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 20 tests
test e6_line_without_equals_is_skipped_with_one_warning ... ok
test e6_several_problems_give_one_warning_each ... ok
test e7_defaults_are_the_measured_values ... ok
test e7_empty_and_comment_only_text_gives_the_defaults ... ok
test e8_comma_reads_period_and_attach ... ok
test e6_unknown_key_is_ignored_with_one_warning ... ok
test e8_default_summary_has_comma_right_after_punct ... ok
test e8_invalid_comma_falls_back_to_attach_with_one_warning ... ok
test every_key_sets_its_value ... ok
test m008_e11_log_exclude_adds_comma_separated_names ... ok
test m008_log_defaults ... ok
test e6_invalid_value_resets_only_that_key_with_one_warning ... ok
test m008_e7_invalid_flag_falls_back_with_one_warning ... ok
test m008_log_keys_follow_zenz_model_in_order ... ok
test m008_e7_flags_take_on_off_true_false ... ok
test m008_summary_has_the_five_keys_and_the_whole_list ... ok
test the_later_line_wins ... ok
test summary_names_every_key_and_value ... ok
test whitespace_comments_and_crlf_are_handled ... ok
test e6_any_bytes_never_panic ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 9 tests
test ctrl_j_and_ctrl_k ... ok
test escape_arrows_and_keypad_arrows ... ok
test ctrl_j_k_with_other_modifiers_pass ... ok
test henkan_converts_and_no_longer_switches_on ... ok
test keys_outside_the_table_are_swallowed_only_with_a_preedit ... ok
test moving_keys ... ok
test space_return_backspace_and_printable_unchanged ... ok
test other_ctrl_and_alt_keys_pass ... ok
test switching_keys_unchanged ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 8 tests
test e10_unknown_application_needs_log_unknown_apps ... ok
test e10_xim_needs_log_xim ... ok
test e11_log_exclude_adds_and_cannot_remove ... ok
test e11_exclusion_is_by_name_after_the_last_slash_case_insensitive_exact ... ok
test e7_log_off_records_nothing ... ok
test e11_default_list_has_every_name_of_the_contract ... ok
test e8_the_flag_values_are_fcitx5s ... ok
test e8_any_one_of_the_flags_stops_recording ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 14 tests
test e9_a_preedit_emptied_without_a_boundary_ends_the_skip ... ok
test e6_log_off_from_the_start_creates_nothing ... ok
test e9_on_with_an_empty_preedit_writes_at_once ... ok
test e12_english_keeps_only_its_length_by_default ... ok
test e12_log_english_on_keeps_spelling_and_keystrokes ... ok
test e9_off_drops_everything_and_on_writes_a_gate_then_only_new_input ... ok
test n5_a_failing_writer_never_panics ... ok
test e12_nothing_is_written_before_the_flush ... ok
test e5_contexts_keep_their_own_numbers ... ok
test e19_the_records_carry_no_deleted_text ... ok
test e5_empty_focus_out_and_click_write_one_boundary_without_the_machine ... ok
test e5_events_are_written_in_order_with_the_contract_mapping ... ok
test e5_commit_all_stands_for_focus_click_or_ime_off ... ok
test e6_log_off_leaves_the_files_as_they_are_and_on_appends ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s


running 10 tests
test small_model_loads_from_the_package_when_given ... ok
test zenz_model_names ... ok
test the_ticket_spellings_reach_the_judge_through_judge_spelled ... ok
test a_result_for_an_older_reading_is_dropped ... ok
test a_failed_or_panicking_load_keeps_the_old_judge_and_the_worker_running ... ok
test judgment_from_the_worker_updates_the_preedit_and_flushes_by_the_rule ... ok
test replace_returns_at_once_the_old_judge_serves_until_the_new_one_is_loaded ... ok
test asking_for_the_judge_in_use_while_loading_cancels_the_load ... ok
test a_failed_judgment_is_dropped_and_input_goes_on ... ok
test only_the_latest_request_is_judged ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s


running 13 tests
test model::gguf::tests::loads_minimal_gpt2_gguf_and_packs_to_swz ... ok
test model::gguf::tests::rejects_oversized_counts_and_deep_nesting ... ok
test model::gguf::tests::reports_big_endian_files ... ok
test model::tests::sigmoid_gelu_matches_tanh_form ... ok
test kernels::tests::matmul_matches_naive ... ok
test model::weights::tests::decodes_f16_subnormal_and_minimum_normal ... ok
test model::gguf::tests::rejects_output_bias_and_excessive_block_count ... ok
test model::gguf::tests::rejects_invalid_head_count_and_misshaped_tensor ... ok
test model::gguf::tests::uses_untied_output_weight_for_lm_head ... ok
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


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

ok   current input method: 'sekkai'
ok   model loaded from the addon output: True
     log: sekkai: zenz model loaded from /nix/store/6mnl2a5y9jkibf6g0yszrh5n98z36lp9-sekkai-0.1.0/share/sekkai/zenz-v3.1-xsmall (system.dict: /nix/store/6mnl2a5y9jkibf6g0yszrh5n98z36lp9-sekkai-0.1.0/share/sekkai/system.dict)
     log: sekkai: config: threshold_nats = 3.0, strong_nats = 1.39, hold = 3, homophones = true, reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1, zenz_model = xsmall, log = on, log_xim = off, log_unknown_apps = off, log_english = off, log_exclude = foot,footclient,kitty,alacritty,wezterm,wezterm-gui,org.wezfurlong.wezterm,konsole,org.kde.konsole,gnome-terminal,gnome-terminal-server,org.gnome.terminal,org.gnome.console,kgx,xterm,uxterm,urxvt,rxvt,ghostty,com.mitchellh.ghostty,xfce4-terminal,tilix,com.gexperts.tilix,terminator,terminology,contour,blackbox,com.raggesilver.blackbox,ptyxis,org.gnome.ptyxis,keepassxc,org.keepassxc.keepassxc,keepass,keepass2,bitwarden,1password,seahorse,org.gnome.seahorse.application,kwalletmanager5,kwalletmanager,enpass,proton-pass
ok   no config.txt: one line of the defaults: True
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
ok   empty preedit: Ctrl+j not eaten: False
ok   empty preedit: Henkan not eaten: False
ok   empty preedit: Ctrl+k not eaten: False
ok   empty preedit: Escape not eaten: False
ok   empty preedit: Left not eaten: False
ok   empty preedit: Right not eaten: False
ok   empty preedit: Up not eaten: False
ok   empty preedit: Down not eaten: False
ok   empty preedit: Home not eaten: False
ok   empty preedit: End not eaten: False
ok   empty preedit: Tab not eaten: False
ok   empty preedit: the table's keys commit nothing: ''
ok   empty preedit: no candidate window: []
ok   Ctrl+J with a preedit: eaten: True
ok   Ctrl+J: UpdateClientSideUI arrives: True
ok   Ctrl+J: one or more candidates: True
ok   Ctrl+J: the first candidate selected: 0
ok   Ctrl+J: auxDown not empty: True
ok   Ctrl+J: exactly one highlighted span, the first: [0]
ok   Ctrl+J: caret at 0: 0
     finding: Ctrl+J: 6 candidate(s) on the page
ok   Ctrl+J in candidate mode: the selection moves: 1
ok   Escape in candidate mode: eaten: True
ok   Escape: the preedit as before Ctrl+J: '今日は雨がふる'
ok   Escape: the candidates gone: []
ok   Escape: no highlight: []
ok   Escape: nothing committed: ''
ok   Ctrl+K in candidate mode: eaten: True
ok   Ctrl+K in candidate mode: commit arrives: True
ok   Enter in candidate mode: candidates shown first: True
ok   Enter in candidate mode: not eaten: False
ok   Enter in candidate mode: commit arrives: True
ok   Enter in candidate mode: preedit cleared: ''
ok   Enter in candidate mode: candidates gone: []
ok   Left with a preedit: not eaten: False
ok   Left with a preedit: commit arrives: True
ok   Left with a preedit: preedit cleared: ''
     finding: cycle sentence 0: 6 step(s) back to the first, 1 range(s)
     finding: cycle sentence 1: 6 step(s) back to the first, 1 range(s)
     finding: cycle sentence 2: 8 step(s) back to the first, 2 range(s)
ok   candidate cycle: two or more ranges in auxDown for one sentence: True
ok   edit: the sentence ends with 。 before BackSpace: True
ok   edit: BackSpace eaten: True
ok   edit: the end of the preedit is ASCII romaji: True
ok   edit: no letters before the romaji: True
ok   edit: the caret at the end: 20
ok   edit: no highlight, no candidates: ([], [])
ok   edit: nothing committed: ''
ok   edit: Left eaten: True
ok   edit: Left moves the caret one keystroke: 19
ok   edit: Escape eaten: True
ok   edit: Escape goes back to the preedit before BackSpace: '今日は雨が降る。'
ok   edit: Escape commits nothing: ''
ok   edit: Enter eaten: True
ok   edit: Enter commits nothing: ''
ok   edit: Enter keeps the preedit: True
ok   edit: Ctrl+J eaten: True
ok   edit: Ctrl+J shows one or more candidates: True
ok   edit: Ctrl+J highlights the first span only: [0]
ok   edit: Left eaten until the start, then passed on: True
ok   edit: left past the start commits everything: True
     finding: edit: 18 Left key(s) eaten before the start
ok   Ctrl+K in normal input: eaten: True
ok   Ctrl+K in normal input: commit arrives: True
ok   Ctrl+K in normal input: preedit remains: True
ok   Ctrl+K in normal input: no candidates: []
     finding: Ctrl+K: committed 3 character(s), 4 left in the preedit
ok   Home with a preedit: not eaten: False
ok   Home with a preedit: everything committed: True
ok   End with a preedit: not eaten: False
ok   End with a preedit: everything committed: True
ok   Tab with a preedit: not eaten: False
ok   Tab with a preedit: everything committed: True
ok   Escape with a preedit: not eaten: False
ok   Escape with a preedit: everything committed: True
ok   first Ctrl+J: normal input: eaten and candidates shown: True
ok   first Ctrl+J: normal input: shown again after an empty update, caret 0, head highlighted: True
ok   first Ctrl+J: normal input: the preedit kept: True
ok   first Ctrl+J: the next candidate is not repeated: []
ok   first Ctrl+J: Henkan: eaten and candidates shown: True
ok   first Ctrl+J: Henkan: shown again after an empty update, caret 0, head highlighted: True
ok   first Ctrl+J: Henkan: the preedit kept: True
ok   first Ctrl+J: from edit mode: eaten and candidates shown: True
ok   first Ctrl+J: from edit mode: shown again after an empty update, caret 0, head highlighted: True
ok   first Ctrl+J: from edit mode: the preedit kept: True
ok   first Ctrl+J: Ctrl+K to the next segment: shown again after an empty update: True
ok   first Ctrl+J: Down to the next segment: shown again after an empty update: True
ok   English + Space (kyouha, then test): every letter eaten: True
ok   English + Space (kyouha, then test): nothing committed before Space: ''
ok   English + Space (kyouha, then test): Space eaten: True
ok   English + Space (kyouha, then test): the commit ends with 'test ': True
ok   English + Space (kyouha, then test): the Japanese on the left flushed first, without letters: True
ok   English + Space (kyouha, then test): the preedit is empty: ''
     finding: English + Space (kyouha, then test): committed '今日はtest ' in 1 commit(s)
ok   English + Space (kyouhatest): every letter eaten: True
ok   English + Space (kyouhatest): nothing committed before Space: ''
ok   English + Space (kyouhatest): Space eaten: True
ok   English + Space (kyouhatest): the commit ends with 'test ': True
ok   English + Space (kyouhatest): the Japanese on the left flushed first, without letters: True
ok   English + Space (kyouhatest): the preedit is empty: ''
     finding: English + Space (kyouhatest): committed '今日はtest ' in 1 commit(s)
ok   English + Space (GitHub): every letter eaten: True
ok   English + Space (GitHub): Space eaten: True
ok   English + Space (GitHub): the commit ends with 'GitHub ': True
ok   English + Space (GitHub): the preedit is empty: ''
ok   English before a period: nothing committed before the next key: ''
ok   English before a period: the commit ends with 'test。' (no space): True
ok   English before a period: the Japanese on the left without letters: True
ok   English before Enter: Enter not eaten: False
ok   English before Enter: the commit ends with 'test' (no space): True
ok   English before Enter: the preedit is empty: ''
ok   both ways: every letter eaten: True
ok   both ways: Space eaten: True
ok   both ways: nothing committed at Space: ''
ok   both ways: held in the preedit with the full-width space: True
ok   both ways: held as the spelling or as kana: True
     finding: both ways: held as 'まで\u3000'
     finding: both ways: after the right context: committed '', preedit 'made\u3000いきます'
ok   both ways: Enter not eaten: False
ok   both ways: Enter flushes everything: True
ok   both ways: the typed letters kept as the spelling or as kana: True
     finding: both ways: flushed as the spelling: 'made いきます'
ok   both ways: Ctrl+J eaten: True
ok   both ways: Ctrl+J lists the spelling as typed: True
     finding: both ways: Ctrl+J: 9 candidate(s)
     finding: defaults: first flush at key None, committed '私は明日の朝は6時に起きて駅まで歩いて授業に間に合うものだろうかと思います'
     finding: hold = 1: first flush at key 27, committed '私は明日の朝は6時に起きて駅まで歩いて授業に間に合うものだろうかと思います'
ok   hold = 1: read again on the next key: [True]
ok   hold = 1: flushes earlier than the defaults: True
ok   hold = 1: every key eaten, text committed: True
     finding: hold = 1, stable_k = 50: first flush at key None, committed '私は明日の朝は6時に起きて駅まで歩いて授業に間に合うものだろうかと思います'
ok   stable_k = 50: read again on the next key: [True]
ok   stable_k = 50: flushes later than with stable_k = 1: True
ok   stable_k = 50: every key eaten, text committed: True
     log: sekkai: config.txt:2: 知らない key "foo" を無視しました
     log: sekkai: config.txt:3: key "hold" の値が不正なので既定値 3 にしました: hold は 1 以上 4 以下でなければなりません（9）
     log: sekkai: config: threshold_nats = 3.0, strong_nats = 1.39, hold = 3, homophones = true, reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 2, zenz_model = xsmall, log = on, log_xim = off, log_unknown_apps = off, log_english = off, log_exclude = foot,footclient,kitty,alacritty,wezterm,wezterm-gui,org.wezfurlong.wezterm,konsole,org.kde.konsole,gnome-terminal,gnome-terminal-server,org.gnome.terminal,org.gnome.console,kgx,xterm,uxterm,urxvt,rxvt,ghostty,com.mitchellh.ghostty,xfce4-terminal,tilix,com.gexperts.tilix,terminator,terminology,contour,blackbox,com.raggesilver.blackbox,ptyxis,org.gnome.ptyxis,keepassxc,org.keepassxc.keepassxc,keepass,keepass2,bitwarden,1password,seahorse,org.gnome.seahorse.application,kwalletmanager5,kwalletmanager,enpass,proton-pass
ok   unknown key: one line: 1
ok   hold = 9: one line: 1
ok   E6: no other warning: 2
ok   E6: hold back to 3, stable_k kept: [True]
ok   E6: keys eaten and the preedit shown: True
ok   E6: Return commits what was typed: True
ok   E8: nothing changes before the next key: True
ok   E8: the key read the new values: [True]
ok   E8: the reload flushed nothing: ''
ok   E8: the preedit kept, the key added: 'わたしはk'
     finding: after the next judgment: committed '', preedit 'わたしはk'
ok   E8: everything typed is committed: True
ok   comma = period: read again on the next key: [True]
ok   comma = period: nothing committed before the next key: ''
ok   comma = period: the next key commits up to the comma: True
ok   comma = period: the key starts a new preedit: True
ok   comma = period: every key eaten: True
ok   comma = attach: read again: [True]
ok   comma = attach: the key after the comma does not commit up to it: False
ok   comma = attach: every key eaten: True
     finding: comma = attach: 0 commit(s) after the comma
ok   comma = both: one line: 1
ok   comma = both: no other warning: 1
ok   comma = both: back to attach: [True]
ok   comma = both: the key eaten: True
ok   long sentence: every key eaten: True
ok   long sentence: shown after every key, nothing committed before the period: True
ok   long sentence: the preedit ends with 。 and has no letters: True
ok   long sentence: Return commits the whole preedit shown: True
     finding: long sentence: 38 character(s), 112 byte(s) held up to the period
     log: sekkai: config: threshold_nats = 3.0, strong_nats = 1.39, hold = 3, homophones = true, reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1, zenz_model = small, log = on, log_xim = off, log_unknown_apps = off, log_english = off, log_exclude = foot,footclient,kitty,alacritty,wezterm,wezterm-gui,org.wezfurlong.wezterm,konsole,org.kde.konsole,gnome-terminal,gnome-terminal-server,org.gnome.terminal,org.gnome.console,kgx,xterm,uxterm,urxvt,rxvt,ghostty,com.mitchellh.ghostty,xfce4-terminal,tilix,com.gexperts.tilix,terminator,terminology,contour,blackbox,com.raggesilver.blackbox,ptyxis,org.gnome.ptyxis,keepassxc,org.keepassxc.keepassxc,keepass,keepass2,bitwarden,1password,seahorse,org.gnome.seahorse.application,kwalletmanager5,kwalletmanager,enpass,proton-pass
     log: sekkai: zenz model small loaded from /nix/store/6mnl2a5y9jkibf6g0yszrh5n98z36lp9-sekkai-0.1.0/share/sekkai/zenz-v3.1-small
ok   small: loaded from the addon output: True
ok   small: the settings line names small: [True]
ok   small: every key eaten while loading and after: True
ok   small: everything typed is committed, no romaji left: True
     finding: small loaded after the 9 quick keys; committed '今日は雨です'
ok   log: the log directory is under the temporary XDG_STATE_HOME: True
ok   log: BackSpace with an empty preedit not eaten: False
ok   log: the directory is 0700: 448
ok   log: every daily file is 0600: [384]
ok   log: boundary, flush, reselect and backspace lines: ['backspace', 'boundary', 'flush', 'reselect']
ok   log: one input context: 1
ok   log: the flushed pieces joined are what was committed: '今日は雨きょうは雨が降る'
ok   log: every line has v, t, ctx and kind: True
ok   log: Enter boundaries: 2
     finding: log: 9 line(s) for the scene, kinds ['backspace', 'boundary', 'flush', 'reselect']
ok   log: empty focus out: one focus boundary: [('boundary', 'focus')]
ok   log: empty focus out: nothing else flushed: []
ok   log: empty focus out: nothing committed: ''
ok   log: Password only: no file grows, no new file: False
     finding: log: Password only: sekkai current False, keys eaten False, 0 commit(s)
ok   log: Sensitive only: no file grows, no new file: False
     finding: log: Sensitive only: sekkai current True, keys eaten True, 1 commit(s)
ok   log: Terminal: no file grows, no new file: False
     finding: log: Terminal: sekkai current True, keys eaten True, 1 commit(s)
ok   log: Disable: no file grows, no new file: False
     finding: log: Disable: sekkai current False, keys eaten False, 0 commit(s)
ok   log: kitty: no file grows, no new file: False
     finding: log: kitty: sekkai current True, keys eaten True, 1 commit(s)
ok   log: /usr/bin/Alacritty: no file grows, no new file: False
     finding: log: /usr/bin/Alacritty: sekkai current True, keys eaten True, 1 commit(s)
ok   log: empty application name: no file grows, no new file: False
     finding: log: empty application name: sekkai current True, keys eaten True, 1 commit(s)
ok   log: log_unknown_apps = on: the unknown application is recorded: True
ok   log: password while typing: nothing recorded: []
     finding: log: password field: sekkai had no preedit when the flag was removed
ok   log: back to a normal field: the gate boundary first: [('boundary', 'gate')]
ok   log: back to a normal field: only what was typed after is recorded: 'フル'
ok   log: back to a normal field: new input is recorded: '海'
ok   log: back to a normal field: new input is non-empty: True
ok   log = off: BackSpace in the preedit eaten: True
ok   log = off: nothing changes in the log directory: True
ok   log = on: appended to the same daily file, earlier bytes kept: True
ok   IME off: only the IME-off boundary is recorded: [('boundary', 'ime_off')]
ok   Ctrl+a with the IME on: not eaten: False
ok   Ctrl+a with the IME on: not recorded: []
ok   IME on again: a letter is eaten: True
ok   English: one English piece, length only: [(None, None, None, 5)]
     finding: keystroke -> last preedit update over 1119 keys: median 0 ms, p95 37 ms (includes D-Bus)
ok   every preedit update: only underline and the leading highlight, no marks: []
ALL PASSED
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
   Compiling unicode-ident v1.0.27
   Compiling quote v1.0.47
   Compiling serde_core v1.0.229
   Compiling memchr v2.8.3
   Compiling serde v1.0.229
   Compiling zmij v1.0.23
   Compiling crossbeam-utils v0.8.23
   Compiling libc v0.2.191
   Compiling itoa v1.0.19
   Compiling crossbeam-epoch v0.9.21
   Compiling serde_json v1.0.154
   Compiling crossbeam-deque v0.8.8
   Compiling fst v0.4.7
   Compiling either v1.19.0
   Compiling rayon-core v1.13.0
   Compiling autocfg v1.5.1
   Compiling sweet-engine v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
   Compiling equivalent v1.0.3
   Compiling utf8parse v0.2.2
   Compiling regex-syntax v0.8.12
   Compiling hashbrown v0.17.2
   Compiling thiserror v1.0.69
   Compiling colorchoice v1.0.5
   Compiling anyhow v1.0.105
   Compiling anstyle-parse v1.0.0
   Compiling anstyle v1.0.14
   Compiling is_terminal_polyfill v1.70.2
   Compiling anstyle-query v1.1.5
   Compiling bit-vec v0.6.3
   Compiling num-traits v0.2.19
   Compiling anstream v1.0.0
   Compiling strsim v0.11.1
   Compiling cfg-if v1.0.5
   Compiling plotters-backend v0.3.7
   Compiling aho-corasick v1.1.5
   Compiling bit-set v0.5.3
   Compiling csv-core v0.1.13
   Compiling minimal-lexical v0.2.1
   Compiling toml_write v0.1.2
   Compiling winnow v0.7.15
   Compiling indexmap v2.14.2
   Compiling ryu v1.0.23
   Compiling tinyvec v1.13.3
   Compiling syn v3.0.10
   Compiling syn v2.0.119
   Compiling clap_lex v1.1.2
   Compiling heck v0.5.0
   Compiling nom v7.1.3
   Compiling clap_builder v4.6.10
   Compiling plotters-svg v0.3.7
   Compiling unicode-normalization v0.1.26
   Compiling libloading v0.8.9
   Compiling memmap2 v0.9.12
   Compiling itertools v0.13.0
   Compiling rayon v1.12.0
   Compiling lazy_static v1.5.1
   Compiling yada v0.5.1
   Compiling bitflags v2.13.2
   Compiling regex-automata v0.4.19
   Compiling plotters v0.3.7
   Compiling csv v1.4.0
   Compiling thiserror-impl v1.0.69
   Compiling serde_derive v1.0.229
   Compiling clap_derive v4.6.9
   Compiling sweet-zenz v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
   Compiling regex v1.13.2
   Compiling fancy-regex v0.13.0
   Compiling clap v4.6.10
   Compiling toml_datetime v0.6.11
   Compiling serde_spanned v0.6.9
   Compiling toml_edit v0.22.27
   Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
   Compiling sekkai-rule v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
   Compiling sekkai-log v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
   Compiling toml v0.8.23
   Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/project-verify)
    Finished `release` profile [optimized] target(s) in 12.41s
   Compiling bitflags v2.13.2
   Compiling getrandom v0.4.3
   Compiling rustix v1.1.6
   Compiling linux-raw-sys v0.12.1
   Compiling fastrand v2.5.0
   Compiling once_cell v1.21.4
   Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
   Compiling tempfile v3.27.0
   Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/project-verify)
    Finished `release` profile [optimized] target(s) in 10.54s
     Running unittests src/lib.rs (target/release/deps/tacitype-d460f13660b4404e)
     Running unittests src/main.rs (target/release/deps/tacitype-9316f7491d5f3320)
     Running tests/align.rs (target/release/deps/align-bafd53bc1660d282)
     Running tests/bench_ratio.rs (target/release/deps/bench_ratio-e3b702bf75cf772f)
     Running tests/check_privacy.rs (target/release/deps/check_privacy-f907b3e1625031d9)
     Running tests/counting_doc.rs (target/release/deps/counting_doc-5c2a6ba2b06ac3b0)
     Running tests/default_config.rs (target/release/deps/default_config-d572acbe978bc85a)
     Running tests/engine_logic.rs (target/release/deps/engine_logic-d263b3adea0cd45d)
     Running tests/engine_model.rs (target/release/deps/engine_model-7886918bd02f3973)
     Running tests/eval_atomic.rs (target/release/deps/eval_atomic-ffec5f09fdf06064)
     Running tests/eval_cli.rs (target/release/deps/eval_cli-278b9d4eaedb0c49)
     Running tests/eval_keystroke_metrics.rs (target/release/deps/eval_keystroke_metrics-096f5d5dc22c5e60)
     Running tests/eval_metrics.rs (target/release/deps/eval_metrics-a90d4799fd651762)
     Running tests/eval_outputs.rs (target/release/deps/eval_outputs-3cea98e65dc0c128)
     Running tests/fetch_tatoeba.rs (target/release/deps/fetch_tatoeba-32164be72614493a)
     Running tests/import_log.rs (target/release/deps/import_log-d6007c1de096aea7)
     Running tests/import_log_cli.rs (target/release/deps/import_log_cli-749b57c3d3c9d821)
     Running tests/learn_cli.rs (target/release/deps/learn_cli-bfa7bfc1b4040a77)
     Running tests/learn_split.rs (target/release/deps/learn_split-6d6ea466adb60951)
     Running tests/m003_samples_values.rs (target/release/deps/m003_samples_values-fb614569b6c58d7a)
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
   Compiling memchr v2.8.3
   Compiling serde_core v1.0.229
   Compiling libc v0.2.191
   Compiling zmij v1.0.23
   Compiling serde_json v1.0.154
   Compiling itoa v1.0.19
   Compiling fst v0.4.7
   Compiling sweet-engine v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/engine)
   Compiling crossbeam-utils v0.8.23
   Compiling crossbeam-epoch v0.9.21
   Compiling crossbeam-deque v0.8.8
   Compiling rayon-core v1.13.0
   Compiling proc-macro2 v1.0.107
   Compiling either v1.19.0
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling serde v1.0.229
   Compiling anyhow v1.0.104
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
   Compiling sekkai-log v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/log)
   Compiling sekkai-rule v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/rule)
   Compiling sekkai-input v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/input)
warning: `sweet-engine` (lib) generated 11 warnings
   Compiling sweet-dictc v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/dictc)
   Compiling sweet-fcitx5 v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/fcitx5)
warning: `sweet-engine` (lib test) generated 10 warnings (10 duplicates)
   Compiling sweet-cli v0.8.6 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/sekkai/crates/cli)
    Finished `release` profile [optimized + debuginfo] target(s) in 1m 06s
     Running unittests src/lib.rs (target/release/deps/sekkai_input-33d4454034e6cd45)
     Running tests/candidate.rs (target/release/deps/candidate-20c4a581ca2c64e3)
     Running tests/comma.rs (target/release/deps/comma-eb13e25e77a669a1)
     Running tests/counting.rs (target/release/deps/counting-532ded6740c6501c)
     Running tests/edit_mode.rs (target/release/deps/edit_mode-cd4ed19e42dfe057)
     Running tests/english_candidates.rs (target/release/deps/english_candidates-7a9db1920d071eac)
     Running tests/english_classify.rs (target/release/deps/english_classify-0f8cabaa6aa8d919)
     Running tests/english_edit.rs (target/release/deps/english_edit-de6bf4305b1e0832)
     Running tests/english_hold.rs (target/release/deps/english_hold-c1c9f089cdcdec2b)
     Running tests/english_space.rs (target/release/deps/english_space-b37bdecb08bb3ad8)
     Running tests/escape.rs (target/release/deps/escape-5b0540f21515fe0c)
     Running tests/flush_rule.rs (target/release/deps/flush_rule-16123f828ea9b5bd)
     Running tests/forced.rs (target/release/deps/forced-a535688af2c6a56e)
     Running tests/keys.rs (target/release/deps/keys-0872ab2856d75624)
     Running tests/log_events.rs (target/release/deps/log_events-432b05cd60900229)
     Running tests/pending_romaji.rs (target/release/deps/pending_romaji-2da9f598f5a99e31)
     Running tests/period.rs (target/release/deps/period-42248d9d9907e83d)
     Running tests/preedit_limit.rs (target/release/deps/preedit_limit-e064f97c9fb75c58)
     Running tests/punct.rs (target/release/deps/punct-3c234a592d6a0ce1)
     Running tests/reload.rs (target/release/deps/reload-2c644f8debb820aa)
     Running tests/reselected.rs (target/release/deps/reselected-8d824f4c741a1ae4)
     Running tests/short_sentence.rs (target/release/deps/short_sentence-e262360d5164023d)
     Running tests/stable_k.rs (target/release/deps/stable_k-d9790d2ff5fca2a7)
     Running tests/stale.rs (target/release/deps/stale-e3daa8cc011e76a2)
     Running unittests src/lib.rs (target/release/deps/sekkai_log-75800b9e855f0675)
     Running tests/paths.rs (target/release/deps/paths-bea16a6b67f9a47b)
     Running tests/record.rs (target/release/deps/record-2c97229b6024ab6c)
     Running tests/writer.rs (target/release/deps/writer-7bfbd31f0ab1d2e6)
     Running unittests src/lib.rs (target/release/deps/sekkai_rule-659057f7648d3771)
     Running tests/engine_model.rs (target/release/deps/engine_model-69538aef4e9f3c70)
     Running tests/english_model.rs (target/release/deps/english_model-3001588f806dc90a)
     Running tests/logic.rs (target/release/deps/logic-9cb8f7b3b9b41c13)
     Running tests/punct.rs (target/release/deps/punct-bc416b39298af00a)
     Running tests/rule_core.rs (target/release/deps/rule_core-2dde65f4de558045)
     Running tests/stable.rs (target/release/deps/stable-431223bbdd901be4)
     Running tests/values.rs (target/release/deps/values-3e0669feb0548765)
     Running unittests src/main.rs (target/release/deps/sweet_cli-c859c95792a63118)
     Running unittests src/main.rs (target/release/deps/sweet_dictc-92304daa05d05eee)
     Running unittests src/lib.rs (target/release/deps/sweet_engine-f0a3a4dbc5e7f9cc)
     Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-15b33c34666b028e)
     Running tests/romaji_table.rs (target/release/deps/romaji_table-2247b64cd21ff6aa)
     Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-bfebd488b83f0409)
     Running tests/config_txt.rs (target/release/deps/config_txt-5b3d93ca357eaa61)
     Running tests/keysym.rs (target/release/deps/keysym-67201b450dc9f884)
     Running tests/log_gate.rs (target/release/deps/log_gate-22251a4632b9c8d7)
     Running tests/log_recorder.rs (target/release/deps/log_recorder-bbf7261ffa5588cb)
     Running tests/worker.rs (target/release/deps/worker-8c4d339b298ae3a2)
     Running unittests src/lib.rs (target/release/deps/sweet_zenz-d1cb4b0d92585702)
     Running unittests src/bin/sweet-zenz-pack.rs (target/release/deps/sweet_zenz_pack-e56aed490224f104)
     Running tests/tokenizer.rs (target/release/deps/tokenizer-982c5b933cb0be32)
   Doc-tests sekkai_input
   Doc-tests sekkai_log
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
