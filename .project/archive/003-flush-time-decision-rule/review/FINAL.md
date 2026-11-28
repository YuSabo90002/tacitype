# Final Review — tacitype M003 flush-time-decision-rule

Reviewed HEAD: 5ba95e1baf7d1514fa844665ac367755827c49e5
Overall verdict: pass

<!-- Evidence: verify sidecar gsd-path-verify/review-final at the reviewed HEAD
     (`CARGO_NET_OFFLINE=true nix develop -c bash -c 'scripts/fetch-assets.sh && cargo build --locked --release'`
     exit 0, then `target/release/tacitype prep samples`); all CLI runs wrote only to ignored out/.
     Project Verify was not re-run: its recorded execution is .project/build/verify-ledger.jsonl
     (commit 5ba95e1…, exit 0, result pass, 2026-11-28T10:31:35Z) and final-gap-1.md (pass).
     final-gap-2.md (docs vs implementation) is pass. No Tatoeba run, no read of ~/.cache/tacitype/corpus. -->

## Success criteria

### SC1 — 新しい規則（流す時点で決める規則）が `sim`・`eval`・`learn` の既定になる。規則の中身は次のとおり。 preedit の各文節は、判定のたびに preedit 全体の変換で表記が決まり直す。流すまでは表記も区切りも変わってよい。 preedit のいちばん左の文節は、2 つの条件を同じ判定で満たしたときだけ流れる。1 つ目は、その文節より右に入力済みの正解文節が `hold` 個（既定 3）以上あること。入力中の文節は数えない。2 つ目は、その判定で確信が閾値以上で、下書きと zenz が一致し、有効な保留条件に当たらないこと。どちらかが欠ければ流れず、その右の文節も流れない。 決定の判定には、流し済みの文字列を左の文脈として渡す。左の文脈は文頭から、段落の切れ目まで。 句点類と段落末の扱いは M002 と同じ。preedit の長さや文節数を理由に、閾値に届かない文節が流れることはない。 `steps.jsonl` の流しの記録には、流れた文節ごとに、その判定での右の入力済み正解文節の数・margin・強制かどうかが載る。samples で実行すると、強制でない流しはすべて「右の入力済み正解文節が `hold` 以上、margin が閾値以上」である。

- **Verdict**: met
- **Surface**: 評価出力（steps.jsonl・metrics.csv・run.json）
- **Check**: Surface walkthrough 「評価出力」 steps 1–5 on samples: `target/release/tacitype sim --out out/fr/sim` (no `--rule`), `tacitype sim --right-reading completed --out out/fr/sim-c`, `tacitype eval --out out/fr/eval`, `tacitype learn --out out/fr/learn`; Python (`-I`) parsed `steps.jsonl`/`log.jsonl`/`run.json`/`hold.csv`/`sets.json` (no sentence text read or printed). Step 5 (`sim_flush_rule`, `sim_flush_samples`) and held-out edges E1, E2, E3, E5, E6 taken from the recorded project Verify output (not re-run).
- **Observed**: Step 1 — default sim exit 0, `run.json config.rule = m003`, `right_reading = preedit`, `hold = 3`; 177 step rows carry `flushes` with 564 items = 564 `log.jsonl` rows; every item has exactly `start, end, right_done, margin, forced`; 86 non-forced items, 0 violate `right_done >= 3 && (margin >= 3.0 || margin == "inf")`; multiset of (start, end, forced, step) in `flushes` equals (start, end, forced, flushed_step) in `log.jsonl`. `completed` run: 564 items, 80 non-forced, 0 violations. Step 2 — non-forced segments with `decided_step != flushed_step`: 0; `force_reason` only `period` (477) and `paragraph_end` (1) (E4/N2: forced flushes only by period class / paragraph end, no length-based flush). Step 3 — default eval exit 0, `metrics.csv` header byte-identical to `METRICS_HEADER_KEYSTROKE` / the M002 fixture header; `hold.csv` `detected_in_grace` = 0 for hold 1, 2, 3; `run.json` rule m003. Step 4 — default learn exit 0, `sets.json` `instant` = 8 (non-zero). Step 5 / held-out (ledger, commit 5ba95e1…, exit 0): E1 `e1_exactly_hold_complete_bunsetsu_flushes_and_hold_minus_one_does_not` ok and `e1_the_bunsetsu_driver_counts_the_bunsetsu_appended_at_this_step` ok; E2 `e2_the_rest_of_a_gold_bunsetsu_the_leftmost_segment_ends_inside_is_not_counted` ok; E3 `e3_a_left_segment_below_the_threshold_stops_the_flush_until_a_later_judgment` ok and `e3_a_held_left_segment_also_stops_the_flush` ok; E5 `e5_an_instant_reading_skips_the_threshold_but_not_the_count` ok; E6 `e6_surfaces_change_until_the_flush_and_flushed_text_is_only_left_context` ok; N2 `n2_a_long_preedit_below_the_threshold_flushes_only_by_force` ok; `sim_flush_rule` 12 passed; `default_sim_on_the_samples_flushes_only_by_the_m003_rule_or_by_force` ok (`sim_flush_samples` 1 passed, 60.34s).
- **Reference**: config/default.toml:3–4; src/sim/config.rs (`Rule::M003` `#[default]`); src/sim/mod.rs `judge_and_flush`, `SentenceState::right_done`, `FlushRecord`/`margin_json`; tests/sim_flush_rule.rs (PLAN.md `## Held-out checks` E1, E2, E3, E5, E6); tests/sim_flush_samples.rs; .project/build/verify-ledger.jsonl (commit 5ba95e1…, project Verify); .project/review/wave-1.cycle1.md T002/AC1–AC15
- **Finding**: none
- **Fix direction**: none

### SC2 — M002 の規則が設定 `rule = "m002"`（CLI `--rule m002`）で選べる。`--step bunsetsu --rule m002` の samples の `metrics.csv` は、時間の列を除いて M001 の fixture（tests/fixtures/m001-samples-metrics.csv）と一致する。打鍵単位の `--rule m002` の samples の `metrics.csv` は、時間の列を除いて M002（base 476a1f6）の出力と一致する。`metrics.csv` の既存の列は、名前も定義も変えずに残る。早期確定・誤確定の数え方も、正解側の文節単位のまま変えない。

- **Verdict**: met
- **Surface**: CLI（tacitype sim・eval・learn の規則の選択）
- **Check**: Surface walkthrough 「CLI」 steps 1–5: build + `tacitype prep samples`; `tacitype eval --rule m002 --out out/fr/eval-m002`; `tacitype eval --step bunsetsu --rule m002 --out out/fr/eval-b`; `tacitype sim --out out/fr/sim` and `tacitype sim --right-reading completed --out out/fr/sim-c`; `tacitype sim --rule nope`; `tacitype sim --config out/fr/bad.toml` (copy of config/default.toml with `rule = "x"`); Python compared each `metrics.csv` with its fixture dropping only `reeval_p95_ms`.
- **Observed**: Step 1 — build exit 0, prep wrote `out/prep/corpus.jsonl` (5 excluded, disallowed_char). Step 2 — eval exit 0; `out/fr/eval-m002/metrics.csv` (header + 1 row) equal to `tests/fixtures/m002-samples-keystroke-metrics.csv` except `reeval_p95_ms`, header identical; 0 `steps.jsonl` rows carry `flushes`. Step 3 — eval exit 0; `out/fr/eval-b/metrics.csv` equal to `tests/fixtures/m001-samples-metrics.csv` except `reeval_p95_ms`, header identical. Step 4 — sim exit 0, summary `sim: model xsmall / 文 90 / ステップ 3773 / エンジン文節 564 / 正解文節 480`; `run.json config.rule = m003`, `config.right_reading = preedit` (= config/default.toml); `--right-reading completed` exit 0. Step 5 — `--rule nope`: `error: invalid value 'nope' for '--rule <RULE>'  [possible values: m003, m002]`, exit 2; bad config: `エラー: 設定ファイルの形式が不正です: … unknown variant \`x\`, expected \`m003\` or \`m002\``, exit 1. Recorded project Verify (ledger 5ba95e1…): `keystroke_eval_matches_m002_except_the_time_column` ok, `bunsetsu_eval_matches_m001_except_the_time_column` ok (E7, N5: byte match except the time column, existing columns unchanged).
- **Reference**: tests/fixtures/m002-samples-keystroke-metrics.csv; tests/fixtures/m001-samples-metrics.csv; tests/sim_keystroke_compat.rs; tests/sim_bunsetsu_compat.rs; src/eval/metrics.rs:60 (`METRICS_HEADER_KEYSTROKE`, unchanged since 476a1f6 per wave-1 T002/AC11); .project/review/final-gap-2.md
- **Finding**: none
- **Fix direction**: none

### SC3 — 公開例文で測り直す。入力は M002 と同じ Tatoeba 5000 行（sha256 が同じ）。新規則の主設定（打鍵単位）での `eval` の結果を `docs/public-corpus.md` に記録する。載せる項目は M002 と同じ（採用文数・正解文節数・早期確定数と率・誤確定率と Wilson 95 % 区間・文末正解率・確定遅れ打鍵数・強制的に流れた割合・再評価時間 p95・実行時間）。さらに、M002 規則の打鍵単位と M001 方式（文節単位）の値を並べた比較表を載せる。早期確定が 600 文節に満たないとき、または区間の上限が 0.5 % 以上のときは、「0.5 % 未満とは言えない」とそのまま書く。新規則での閾値と `hold` の掃引は部分集合（`--sweep-limit`）で行い、使った文数を明記する。

- **Verdict**: met
- **Surface**: README と docs/
- **Check**: Surface walkthrough 「README と docs/」 step 3: read docs/public-corpus.md 「要約の表」「結論」「M002 規則・M001 方式との比較」「新規則の掃引（主設定とは別の部分集合）」「この数字の位置づけ」; cross-checked against T005 Log (recorded Tatoeba run, not re-run) and the recorded project Verify (`public_corpus_doc` 6 passed). Judgment prohibition N3 judged against its Detail.
- **Observed**: 要約の表 M003 column: bz2_sha256 `2aa65d2d…f373` and text_sha256 `9dc1d2ae…affb`, lines 5000, identical to the M002 columns; adopted_sentences 5144, gold_bunsetsu 26149, early_flushed 3483, early_commit_rate_pct 13.32, misdecision_rate_pct 5.57, Wilson 4.86–6.38, final_accuracy_pct 85.42, lag_keys 20.43/19/53, forced_flush_share_pct 86.68, reeval_p95_ms 42.38, main_elapsed_s 1872.9, elapsed_s 2125.0, alongside the M002 規則（打鍵単位） and M001 方式（文節単位） columns with provenance base `476a1f6`. T005 Log records the same run (`eval --corpus … --sweep-limit 500`, exit 0, corpus.jsonl sha256 `175023fb…b7a7` equal to M002). Conclusion: 「0.5% 未満とは言えない（早期確定 3483 で 600 以上、…上限 6.38%）」 (E8: upper bound ≥ 0.5 %; E9: 3483 ≥ 600 so 件数不足 not applicable). Sweep section opens 「掃引は先頭 500 文（`--sweep-limit 500`…正解文節 2104）」 with 閾値 and 保留数 rows. N3 (judgment) — no violation: 「この数字の位置づけ」 states 入りきった文節は正解の文節境界で数えている, 楽な近似, 「ここの数字は IME で実現できる数字ではない（M003 N3）」, sizes the optimism (538/3674 = 14.64 % Tatoeba; 6/82 samples), and 「結論」 repeats 「実際の IME で出せる数字ではない」; README.md:290–293 「正解の文節境界で数える近似」 says the same. No sentence text quoted (aggregates and sha256 only).
- **Reference**: docs/public-corpus.md:8–27, :59–129, :131–159, :182–217; .project/tasks/T005-public-corpus-m003.md Log; README.md:290–293; .project/build/verify-ledger.jsonl (`public_corpus_doc` 6 passed, `right_reading_doc` 4 passed)
- **Finding**: none
- **Fix direction**: none

### SC4 — 文書が新規則に合っている。 - README の決定・切り離しの説明は、SC1 の新規則と、`rule = "m002"` の選択肢を書く。 - `docs/sweet-ime-gaps.md` には次の 2 点を記録する。sweet-zenz が左の文脈を直近 40 文字に切り詰めること（`MAX_CONTEXT_CHARS`、crates/zenz/src/lib.rs:25、aff073b）。そのため、設計の「左は文頭から」とは長い文で一致しないこと。 - 公開例文の結果の説明には、入力済みの文節を正解の文節境界で数えていることを書く。IME は正解の文節境界を知り得ないので、これは楽な近似である。

- **Verdict**: met
- **Surface**: README と docs/
- **Check**: Surface walkthrough 「README と docs/」 steps 1–3: read README.md 「背景」 and `tacitype sim` section; read docs/sweet-ime-gaps.md 「その他の観察」; `grep -n '文頭' README.md docs/*.md` and `grep -n 'MAX_CONTEXT\|40 文字\|正解の文節境界'`; judgment prohibition N4 judged against its Detail.
- **Observed**: README.md:6–38 describes the M003 rule (表記は判定ごとに決まり直す; 右に読みが入りきった正解文節 `hold` 個（既定 3）以上 and, in the same judgment, 閾値・一致・保留条件; 欠ければ右も流れない; 流した文字列は以後変わらない; 句点類・段落末は M002 と同じ, no length/count/time flush) and 「`rule = "m002"` か CLI の `--rule m002` で選べる」, plus `--step bunsetsu --rule m002` for M001. docs/sweet-ime-gaps.md:62–67: `Zenz::prompt` keeps `MAX_CONTEXT_CHARS = 40` (crates/zenz/src/lib.rs:25, aff073b), so long sentences do not match 「左は文頭から推論に使う」. docs/public-corpus.md:14–22 and README.md:290–293 state the gold-boundary counting and that it is an optimistic approximation the IME cannot know. N4 (judgment) — no violation: every 「文頭から」 occurrence (README.md:18–19, :280–281; docs/public-corpus.md:24–25; docs/sweet-ime-gaps.md:64–67) is paired with the 40-char truncation; no bare 「文頭から使っている」 claim. Recorded project Verify: `check-docs: ok`.
- **Reference**: README.md:6–38, :280–293; docs/sweet-ime-gaps.md:62–67; docs/public-corpus.md:14–25; scripts/check-docs.sh; .project/review/final-gap-2.md
- **Finding**: none
- **Fix direction**: none

### SC5 — 文書監査の裁定が反映されている。README の「CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される」には、CSV の `threads` が `available_parallelism` の値であり、sweet-zenz の推論プールの本数とは限らないことを書く（#11）。README の公開例文の所要時間とメモリの目安は、実測（M002 または M003 の記録と、そのときの負荷の有無）に合わせて書き直す（#12）。`scripts/check-docs.sh` が ok を返す。

- **Verdict**: met
- **Surface**: README と docs/
- **Check**: Surface walkthrough 「README と docs/」 steps 4–5: read README.md:160–170 and :318–326; `nix develop -c scripts/check-docs.sh` in the sidecar
- **Observed**: README.md:165–168: CSV `threads` is `std::thread::available_parallelism`, 「sweet-zenz の推論プールの本数とは限らない」, pool = `.clamp(1, 8)` in kernels.rs `pool()` (#11). README.md:320–324: 「所要時間とメモリの目安（M003 の実測、…2026-11-28）」 main 1873 s / total 2125 s / 807 MB / 74 MB, 「重い同居処理のない状態で測った」, plus M002 records with their load (#12); values match docs/public-corpus.md 要約の表 and T005 Log. `check-docs: ok`, exit 0.
- **Reference**: README.md:160–168, :318–324; docs/public-corpus.md:59–120; .project/research/DOCS-AUDIT.md #11, #12
- **Finding**: none
- **Fix direction**: none

### SC6 — 既存の検査がすべて通る：`cargo test --release -- --include-ignored --test-threads=1`、`scripts/sample-run.sh`、`scripts/check-docs.sh`、`scripts/check-privacy.sh`。公開例文で SC3 を実行した後、作業ツリー全体を探索範囲として `git status --porcelain` の出力が空になる。また `git ls-files` に例文のテキスト・その派生物・`out/` のファイルが含まれない。

- **Verdict**: met
- **Surface**: README と docs/
- **Check**: Surface walkthrough 「README と docs/」 step 5: project Verify taken from its recorded execution (not re-run); after all review runs in this sidecar, `git status --porcelain`, `git ls-files | grep -Ei '^out/|tatoeba|jsonl$|\.tsv|\.bz2|corpus|assets/|\.gguf|\.zip|misdecision'`, `git check-ignore out assets target`; primary worktree `git status --porcelain`
- **Observed**: Recorded project Verify (ledger, commit 5ba95e1…, exit 0): all `cargo test --locked --release -- --include-ignored --test-threads=1` binaries `test result: ok` with 0 failed; `sample-run: ok — sim・eval・learn の出力 22 件がそろいました`; `check-docs: ok`; `check-privacy: ok git status --porcelain は空`, `ok git ls-files に辞書・モデル・派生物・出力のファイルはない`, `すべて ok` (final-gap-1.md pass). Search space = whole working tree at the reviewed HEAD (after SC3's recorded Tatoeba run, T005): sidecar `git status --porcelain` empty after the review's CLI runs (outputs under ignored `out/`; `out`, `assets`, `target` are ignored). `git ls-files` (142 paths): pattern hits are only pipeline docs under `.project/`, source/tests named corpus/tatoeba (`src/corpus/*.rs`, `scripts/fetch-tatoeba.sh`, `tests/fetch_tatoeba.rs`, `tests/public_corpus_doc.rs`), `config/romaji.tsv`, `scripts/privacy-allowlist.tsv`, `docs/public-corpus.md` (aggregates only) and `tests/fixtures/tatoeba-mini.tsv` (synthetic 10-line fixture from M002 `06c5f3b`, documented 「no Tatoeba text」 in tests/fetch_tatoeba.rs:2); no example text, prep JSONL, log, misdecision list or `out/` file. Primary worktree status shows only the uncommitted `.project` review/ledger bookkeeping (`.project/build/verify-ledger.jsonl`, `.project/review/final-gap-{1,2}.md`), which the criterion's check ignores.
- **Reference**: .project/build/verify-ledger.jsonl (commit 5ba95e1…); .project/review/final-gap-1.md; scripts/check-privacy.sh; .gitignore
- **Finding**: none
- **Fix direction**: none

<!-- Non-blocking observation (carried from wave-2 and final-gap-2): the PLAN Surface contract 「README と docs/」
     error state lists 「`--rule` の値の誤り」 among よくある失敗, but README.md:350–363 has no such row. No SC
     or walkthrough step requires it; clap's message names the valid values (observed above, exit 2). Optional fix-doc. -->
