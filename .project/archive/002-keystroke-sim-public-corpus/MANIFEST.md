# Archive — 002-keystroke-sim-public-corpus

Milestone: keystroke-sim-public-corpus
Shipped: 2026-11-28
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 6 done / 6 total  Review cycles used: 1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| `tacitype sim`・`eval`・`learn` が既定で打鍵単位で進む：正解文節の打鍵列（`prep` の `keys`）を 1 打鍵ずつ入力として与え、打鍵ごとに preedit の読み（かなに変換済みの部分）を更新し、読みが変わった打鍵の後に判定と決定・流しの規則を適用する。`steps.jsonl` の各行に打鍵の通し番号・入力した打鍵・その時点の読み・未変換のローマ字が載り、サンプルで実行するとステップ数が正解文節数より多く、打鍵総数と一致する。 | met | src/sim/mod.rs:548-602（打鍵の駆動と記録）、config/default.toml:2（`step = "keystroke"`）、tests/sim_keystroke.rs（E1・E2）、.project/build/verify-ledger.jsonl（089c32e）、.project/review/wave-1.cycle1.md（T001/AC1–AC4）、/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-2.md |
| `eval` の指標表（`metrics.csv`）に打鍵ベースの指標を加える：正解文節の最後の打鍵から、その文節の全文字が流れるまでに打った打鍵数（確定遅れ打鍵数）の平均・中央値・p95、句点類・改行・段落末で強制的に流れた文節の割合、平均 preedit 長（かな文字数と打鍵数）。M001 の既存の列（早期確定率、誤確定率、文末の正解率、再評価時間 p95 など）は名前と定義を変えずに残り、早期確定・誤確定の数え方は正解側の文節単位のまま。 | met | src/eval/metrics.rs:122-151、tests/eval_keystroke_metrics.rs（E4）、.project/build/verify-ledger.jsonl（089c32e）、.project/review/wave-2.cycle1.md（T004/AC1–AC2）、/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-2.md |
| M001 の文節単位の進め方を設定（`step = "bunsetsu"`、CLI `--step bunsetsu`）で選べ、`samples/` で文節単位を選んだ `eval` の `metrics.csv` は、時間の列を除いて M001（base 28f6ad0）の出力と一致する。 | met | tests/fixtures/m001-samples-metrics.csv、tests/sim_bunsetsu_compat.rs:72-105、.project/review/wave-1.cycle1.md（T001/AC5）、.project/build/verify-ledger.jsonl（089c32e） |
| 公開例文の測定が README の手順どおりにできる：Tatoeba の日本語文（research が固定する取得元とスナップショット）をリポジトリ外に取得し、1 行 1 文のテキストに変換して `prep` に渡す手順がスクリプトまたは README のコマンドとして書かれている。主設定（打鍵単位）での `eval` の結果が `docs/public-corpus.md` に記録され、そこには入力ファイルの sha256、採用文数と除外文数（理由別）、正解文節数、早期確定数、早期確定率、誤確定率とその 95% 信頼区間（Wilson）、確定遅れ打鍵数、実行時間、M001 方式（文節単位）との比較が載る。早期確定が 600 文節に満たない場合や信頼区間の上限が 0.5% 以上の場合は、「0.5% 未満とは言えない」とそのまま書く。 | met | README.md:249-278、docs/public-corpus.md:1-172、scripts/fetch-tatoeba.sh、tests/public_corpus_doc.rs（`wilson_interval_and_conclusion_follow_the_rules ... ok`、ledger 089c32e）、.project/tasks/T005-public-corpus-measurement.md の Log、/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-3.md |
| 公開例文の規模で実行が完走する：主設定の `eval` を早期確定 600 文節以上が得られる文数で走らせ、進捗が標準エラーに出て、所要時間が `run.json` と `docs/public-corpus.md` に記録される。比較用の掃引（保留数・読点・右文脈・閾値）は、文数の上限を指定する CLI オプションで部分集合に絞って走らせられ、絞った場合は使った文数が出力に載る。 | met | src/eval/mod.rs（run_eval・原子的な書き込み）、src/output.rs、src/cli.rs:89-91（`--sweep-limit`）、tests/eval_atomic.rs（E11）、docs/public-corpus.md:115-159、.project/build/verify-ledger.jsonl（089c32e）、.project/review/wave-2.cycle1.md（T004/AC3–AC5） |
| 文書が裁定どおりに直っている：`docs/sweet-ime-gaps.md` のパスが `crates/engine/src/converter/lattice.rs`、行番号が `converter.rs` L200–203（`set_english_words`）・L214–217（`configure`）になる（#7・#8）。README の zenz v3.1 のライセンス記述に、固定した HF commit のモデルカードを出典として書く（#5）。README の「打鍵を再現する」は SC1 の動作と一致する説明になり、文節単位の選択肢（SC3）も書かれる。`scripts/check-docs.sh` が ok を返す。 | met | README.md:14-25、README.md:320-326、docs/sweet-ime-gaps.md:15-20・48-51、scripts/check-docs.sh |
| `scripts/check-privacy.sh` の検査が広がる（#3・#4・#9）：(a) `src/`・`examples/` に `Session`・`simeji` の参照があれば非 0 で落ちる、(b) 依存の木（`Cargo.lock` に載るクレートのソース）にある外部コマンド起動・ソケット通信の箇所を探し、リポジトリに置いた許可リスト（クレート・ファイル・箇所数と、tacitype から届かない理由）と照合し、リストにない箇所があれば非 0 で落ちる。わざと `Session` 参照を足した場合と、許可リストから `simeji.rs` を消した場合に落ちることを、テストまたはスクリプトの自己検査で確かめる。README と `docs/sweet-ime-gaps.md` の検査の説明は、この実際の検査範囲と一致する。 | met | scripts/check-privacy.sh:154-167・242-286、scripts/privacy-allowlist.tsv、tests/check_privacy.rs、README.md:106-129・281-291、docs/sweet-ime-gaps.md:63-71、.project/review/wave-1.cycle1.md（T002/AC1） |
| 既存の検査がすべて通る：`cargo test --release -- --include-ignored --test-threads=1`、`scripts/sample-run.sh`、`scripts/check-docs.sh`、`scripts/check-privacy.sh`。公開例文で SC4 を実行した後も、作業ツリー全体を探索範囲として `git status --porcelain` の出力が空で、`git ls-files` に例文のテキスト・その派生物・`out/` のファイルが含まれない。 | met | .project/build/verify-ledger.jsonl（089c32eb1183221faf4c056127d40a749b69c2d7）、/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md、.gitignore:1-3、scripts/check-privacy.sh:97-102 |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/RESEARCH.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- research/evidence-domain.md
- research/evidence-pitfalls.md
- research/evidence-stack.md
- review/FINAL.md
- review/final-gap-1.md
- review/final-gap-2.md
- review/final-gap-3.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-keystroke-driver.md
- tasks/T002-privacy-check-deps.md
- tasks/T003-fetch-tatoeba.md
- tasks/T004-eval-keystroke-metrics.md
- tasks/T005-public-corpus-measurement.md
- tasks/T006-docs-rulings.md

## Notes

- none
