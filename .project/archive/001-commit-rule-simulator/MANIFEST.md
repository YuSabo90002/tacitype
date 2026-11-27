# Archive — 001-commit-rule-simulator

Milestone: commit-rule-simulator
Shipped: 2026-11-28
Final verdict: all criteria met; project verify passed
Waves: 3  Tasks: 9 done / 9 total  Review cycles used: 1/1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| README の手順どおりに、flake.nix の devShell 内で、sweet-ime を commit `aff073b` に固定した Git 依存（`sweet-engine`・`sweet-zenz`）として `cargo build` が通り、取得手順で `sweet-dictc` による `system.dict`（Mozc OSS辞書＝sweet-ime README 指定リビジョン＋SudachiDict）と zenz v3.1 の xsmall・small のモデルを用意できる。 | met | Cargo.toml:19-20; scripts/fetch-assets.sh; README.md "辞書とモデルの取得"; .project/review/wave-1.cycle1.md T001/AC1–AC2 |
| 速度計測コマンドが、xsmall と small それぞれについて `Zenz::score` 採点1回の時間（平均・p95）を表示・記録し、README 記載値（xsmall 約3.4ms、small 約12.4ms）との比を出す。比が 2 倍以上のモデルは警告として目立つ形で表示する。 | met | src/bench.rs:26,79-80,229; tests/bench_ratio.rs; .project/build/verify-ledger.jsonl (7d5bf27…, also 9e509610 T001 receipt) |
| 前処理コマンドが、引数で指定したテキスト（リポジトリ外のパス可、複数ファイル・ディレクトリ可）を読み、1行1文の JSONL を出す。各文は入力順の位置、段落番号（改行ごとに段落が変わる）、正解文節の列（各文節の表記・かなの読み・ローマ字の打鍵列）を持つ。打鍵列はローマ字表の設定ファイルから作り、既定表は一般的IMEの打ち方（「ん」は子音の前で `n`、母音・や行・な行の前と末尾で `nn`／「っ」は次の子音を重ね、続かなければ `xtu`／「ー」は `-`）。除外した文の件数と理由別内訳を表示する。 | met | src/corpus/; config/romaji.tsv; tests/prep_romaji.rs; tests/prep_filter.rs; tests/prep_cli.rs; .project/build/verify-ledger.jsonl (7d5bf27…); .project/tasks/T002-corpus-prep.md (log-only receipt) |
| 変換呼び出し層が、確定済みの左文脈と preedit 全体の読みを受け取り、`Converter::convert` で上位候補を出し `Zenz::score` で採点して、文節ごとの第一候補と確信度（上位候補どうしの対数確率の差と、下書き第一候補との一致）を返す。`ZenzReranker` を使わない：探索範囲はリポジトリで追跡されている全 `*.rs` と `Cargo.toml`、確認は `git grep -n ZenzReranker -- '*.rs' 'Cargo.toml'`、出力が空なら不使用。 | met | src/engine/mod.rs:142-242; src/engine/logic.rs; tests/engine_model.rs; .project/build/verify-ledger.jsonl (7d5bf27…, 9ed42101 T003) |
| シミュレーターが「決定と切り離しの規則」を実装し、設定で次を切り替えられる：確信の閾値、同音語保留の「有力」線引き、保留数（1・2・3文節）、読点の扱い（特別扱いなし／句点と同じ）、既定の保留条件4種（有力な同音語が複数、過去に選び直した読み、下書きとzenzの食い違い、未知語らしい読み）の個別 ON/OFF、決定に使う右の文脈（0・1・2・3文節）、モデル（xsmall／small）。動作として、決定済みの表記は自動では変わらず境界固定の再変換で保たれる／未決定の文節は文字数や文節数を理由に流れない／決定済みの文節は、いまの表記になってから後ろに保留数ぶんの文節が入力された時点で流れる／未決定の文節より右の文節は一緒に待つ／句点類で保留をすべて決定し、流すのは次の文節入力時／改行で全部流して左文脈を無効にする。文節ごとのログ（決定した時点、流れた時点、表記の変遷、候補、正誤、強制の理由）を出す。 | met | src/sim/mod.rs; src/sim/config.rs; config/default.toml; tests/sim_rules.rs; .project/build/verify-ledger.jsonl (7d5bf27…, a1b987c6 T005); .project/review/wave-2.cycle1.md T005 |
| 評価コマンドが、正解側の文節を単位とし表記は NFC 後の完全一致で正誤を判定して、指標表（早期確定率、誤確定率、文末の正解率、平均 preedit 長、再評価時間 p95）と追加比較（保留数 1・2・3 別の流れた誤り率と平均 preedit 長、猶予中に検出できた誤りと猶予後に流れた誤りの別、読点の扱い2通りの比較、区切りの正解率を下書きのみとzenz検証ありで、候補一覧に正解が含まれる率、延長された保留の割合と語一覧）を CSV で、閾値を振ったトレードオフ曲線と右の文脈 0〜3 の正解率比較をグラフで、誤確定した文節の一覧をファイルで出す。 | met | src/eval/mod.rs; src/eval/metrics.rs; src/eval/compare.rs; src/eval/plot.rs; tests/eval_metrics.rs; tests/eval_cli.rs; tests/eval_outputs.rs; .project/build/verify-ledger.jsonl (7d5bf27…, ae108b3d T006, a8127ee9 T007) |
| 履歴学習コマンドが、時系列の前半（引数の順、ディレクトリはファイル名順、ファイル内は上から）で危険語／即決定語の集合を作り、後半だけで学習あり／なしの指標を比較して出す。 | met | src/learn/mod.rs; tests/learn_cli.rs; tests/learn_split.rs; .project/build/verify-ledger.jsonl (7d5bf27…, bed6e09d T008) |
| README に実行方法（devShell、取得、各コマンド）と、sweet-ime（MIT）・Mozc OSS辞書・SudachiDict（Apache-2.0）・zenz モデル（CC BY-SA 4.0）の出典とライセンスが書かれ、sweet-ime のクレートで足りなかった機能と手を入れた箇所（フォークした場合は差分と理由）の一覧が文書として出ている。 | met | README.md; docs/sweet-ime-gaps.md; docs/calibration.md; scripts/check-docs.sh |
| リポジトリ同梱のサンプルコーパス（自作の短文、個人の文章を含まない）で、前処理→シミュレーション→評価→履歴学習が README のコマンドどおりに一続きで走り、SC6・SC7 の全出力が出る。リポジトリ外の実コーパスでも同じコマンドで指標が出る。完了は「指標が出せたこと」で、早期確定率 50%・誤確定率 0.5% の目安は合否条件ではない。 | met | README.md sample-run block; scripts/sample-run.sh; scripts/check-privacy.sh; src/engine/mod.rs; ~/.cargo/git/checkouts/sweet-ime-*/aff073b/crates/engine/src/simeji.rs, session/conversion.rs:57; .project/review/final-gap-2.md; .project/build/verify-ledger.jsonl (fdfcd12c T009, 7d5bf27… project Verify) |
| 辞書・モデル・コーパス・その派生物（前処理 JSONL、文節ログ、誤確定一覧、評価出力の既定出力先）が .gitignore の対象で、実コーパスで SC9 を実行した後に、作業ツリー全体を探索範囲として `git status --porcelain` の出力が空、かつ `git ls-files` に辞書・モデル・コーパス・出力ディレクトリのファイルが含まれない。 | met | .gitignore; scripts/check-privacy.sh; .project/review/final-gap-2.md |
| 指標が実際より良く見えない：句点類・改行・段落末で強制的に流れた文節は早期確定に数えない、除外した文の件数と理由を評価出力に必ず載せる、履歴学習の効果は後半だけで測る、の3点をテストで確かめる。 | met | tests/eval_metrics.rs; tests/eval_outputs.rs; tests/learn_split.rs; tests/learn_cli.rs; tests/sim_rules.rs; .project/build/verify-ledger.jsonl (7d5bf27…) |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/RESEARCH.md
- research/SYNTHESIS.md
- research/evidence-domain.md
- research/evidence-pitfalls.md
- research/evidence-stack.md
- review/FINAL.md
- review/final-gap-1.md
- review/final-gap-2.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- review/wave-3.cycle1.md
- tasks/T001-foundation-fetch-bench.md
- tasks/T002-corpus-prep.md
- tasks/T003-engine-layer.md
- tasks/T004-calibration-spike.md
- tasks/T005-simulator.md
- tasks/T006-eval-core.md
- tasks/T007-eval-comparisons-graphs.md
- tasks/T008-history-learning.md
- tasks/T009-docs-e2e-privacy.md

## Notes

- none
