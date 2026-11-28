# Gap Review — 2: 打鍵単位の sim 出力（T001）が eval・learn の打鍵指標（T004）へ同じ意味で流れる

Reviewed HEAD: 089c32eb1183221faf4c056127d40a749b69c2d7
Gap verdict: pass
Risk: 打鍵単位の sim 出力（T001）が eval・learn の打鍵指標（T004）へ同じ意味で流れる
Waves checked: 1, 2

## Checked evidence

- **Check**: `nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh; cargo build --locked --release; target/release/tacitype prep samples; target/release/tacitype sim --out out/gk/sim; target/release/tacitype eval --out out/gk/eval; target/release/tacitype eval --step bunsetsu --out out/gk/evalb; target/release/tacitype learn --out out/gk/learn'` を検証用サイドカーで実行（samples/ のみ）。その後、出力の steps.jsonl・gold.jsonl・out/prep/corpus.jsonl から指標を Python（`python3 -I`、スクラッチの recompute.py）で独立に数え直し、`diff <(cut -d, -f1-18,20- out/gk/evalb/metrics.csv) <(cut -d, -f1-18,20- tests/fixtures/m001-samples-metrics.csv)` で文節単位を照合した。
- **Observed**: 全コマンド exit 0。sim はステップ 3773・正解文節 480。steps.jsonl は 3773 行で、全行に key・kana・pending・judged・preedit_keys があり、step は 0..3772 の通し番号。key を連結した列は prep の keys の連結と一致し、総数 3773 は prep の打鍵総数と同じ。preedit_chars は全行で kana の文字数と同じ（違反 0）。judged=false の行の elapsed_us は全部 0（判定率 57.1%）。sim と eval の steps.jsonl は elapsed_us を除いて 3773 行すべて同じ。gold.jsonl は 480 行すべてに complete_step・chars_flushed_step があり、complete_step は 480/480 で各正解文節の最後の打鍵の通し番号と一致。負の遅れは 0 件。数え直した値は lag_keys_mean 16.9・median 18・p95 35・forced_flush_share 0.8666666666666667（416/480）・mean_preedit_kana 10.886562417174662・mean_preedit_keys 19.465677179962896・mean_preedit_chars（判定した打鍵だけ）11.53506734788667 で、eval の metrics.csv（ヘッダーは METRICS_HEADER_KEYSTROKE の 27 列、step=keystroke）の値と全桁で一致した。learn の compare.csv も同じ 27 列のヘッダーで、learn_off/learn_on に打鍵の列（lag 平均 17.02/17.16、median 18/18、p95 35/36 など）が入る。run.json は steps 3773、sweep {limit 500, sentences 90}。`--step bunsetsu` の metrics.csv は M001 の 20 列のヘッダーで、reeval_p95_ms の列を除き tests/fixtures/m001-samples-metrics.csv と一致（diff の出力なし、BUNSETSU_MATCH）。実行後の `git status --porcelain` は空。
- **Reference**: src/sim/mod.rs:600（kana＝その打鍵の流し前の読み `st.reading[judge_off..]`）、src/sim/mod.rs:602（preedit_keys）、src/eval/metrics.rs:122（判定した打鍵だけの mean_preedit_chars・reeval_p95_ms）、src/eval/metrics.rs:151（keystroke_metrics：lag＝chars_flushed_step − complete_step、forced_flushed / gold_bunsetsu、全打鍵の kana・keys の平均）、.project/tasks/T004-eval-keystroke-metrics.md の Interface contract、tests/fixtures/m001-samples-metrics.csv

## Finding

- **Found**: samples/ を打鍵単位で通すと、T001 の steps.jsonl・gold.jsonl の各フィールドは契約どおりの意味（打鍵の通し番号、入力した 1 打鍵、同じ打鍵の流し前に測った読みと preedit_chars・preedit_keys、未変換のローマ字、判定の有無、正解文節の最後の打鍵）で出ていて、T004 の eval・learn はそれを同じ意味で使っている。出力から独立に数え直した lag_keys・forced_flush_share・平均 preedit 長は metrics.csv と全桁で一致した。sim と eval の記録は時間を除いて同じ。文節単位は時間の列を除いて M001 の fixture とバイト一致する。
- **Fix direction**: none
