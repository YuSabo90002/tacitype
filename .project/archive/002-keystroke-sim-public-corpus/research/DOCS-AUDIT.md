# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Audited: 2026-11-28
Audited HEAD: 28f6ad02d6d58e16c59ecafbc495253891428661
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 73 |
| stale | 2 |
| aspirational | 3 |
| unverifiable | 4 |
| descriptive docs (no testable claims) | 0 |

Worst drift: README.md と docs/sweet-ime-gaps.md は `scripts/check-privacy.sh` が「依存の木にネットワークの手段がない」こと（および tacitype が `Session` を使わないこと）を静的に確かめると書くが、実際の検査はクレート名（reqwest・ureq・hyper・curl・isahc）の照合だけで、依存の sweet-engine `simeji.rs` にある外部 `curl` の `Command::new` はそのまま通る。

検証の方法: プロジェクトのコマンドはすべて、ブリーフで指定された検証用サイドカー（`verify/inspect-docs`、HEAD 28f6ad0、作業ツリー clean）で `nix develop -c` の中から実行した。資産キャッシュ `~/.cache/tacitype` は取得済み。実行したもの: `scripts/check-docs.sh`（ok）、`scripts/fetch-assets.sh`（rc 0、全項目 `ok (cached)`）、`cargo build --locked --release`（rc 0）、各サブコマンドの `--help`、`scripts/sample-run.sh`（rc 0、1m08.8s、出力 22 件）、`cargo run --release --example calibrate -- samples --out out/calibration`（rc 0、2m47.7s）、`tacitype bench --model xsmall`（rc 0）、`cargo test --locked --release`（rc 0、全件 ok、ignored あり）、`scripts/check-privacy.sh`（rc 0）。依存の sweet-ime（commit aff073b）と sudachi.rs（rev 5de0410）は cargo の git checkout（`~/.cargo/git/checkouts/`）で読んだ。

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "開発環境はすべて `flake.nix` の devShell にある（rustc 1.88 以上・cargo・clippy・rustfmt・curl・git・unzip）" | config | verified | flake.nix:16-26 の packages と shellHook の 1.88.0 判定（flake.nix:27-34）。`nix develop -c rustc --version` → 1.95.0 |
| "x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）" | feature | unverifiable | 計測機は AVX2・FMA あり（bench 出力）。AVX2/FMA のない機械での実行が要る |
| "空きディスク: 辞書とモデルのキャッシュに 2 GB 余り（既定 `~/.cache/tacitype`）" | config | verified | `du -sh ~/.cache/tacitype` → 2.1G。既定パス scripts/fetch-assets.sh:12 |
| "`scripts/fetch-assets.sh` 引数なし。…キャッシュに取得して sha256 を照合し、`assets/` の下にリンクを張る（system.dict・zenz-v3.1-xsmall/・zenz-v3.1-small/・sudachi/system_core.dic）" | command | verified | 実行 rc 0、`ls -la assets assets/sudachi` で 4 つのシンボリックリンクがキャッシュを指す。scripts/fetch-assets.sh:12,222-225 |
| "取得するもの: Mozc の `src/data/dictionary_oss`（sparse checkout）、SudachiDict の raw 語彙（small・core・notcore）、解析辞書（core）、zenz v3.1 xsmall・small。`sweet-dictc` を…固定 commit から `cargo install`" | integration | verified | scripts/fetch-assets.sh:119-139（sparse checkout）、:144-146（raw 3 種）、:170-174（cargo install --git … --rev）、:194（解析辞書）、:216-217（zenz 2 種） |
| "**初回は時間がかかる**（…数分〜十数分）" | status | unverifiable | キャッシュが取得済みのため初回の所要時間は測れない（今回の実行は 0.75s）。空のキャッシュでの初回実行が要る |
| "進捗は標準エラーに `fetch-assets: fetching …`・`installing sweet-dictc …`・`building system.dict …` の形で出る" | feature | verified | scripts/fetch-assets.sh:71（log は stderr）、:95,127（fetching）、:171（installing sweet-dictc from …）、:184（building system.dict with sweet-dictc） |
| "何度実行しても同じ結果になり、2 回目以降は取得しない（`fetch-assets: ok (cached) …`）" | feature | verified | 実行の出力がすべて `fetch-assets: ok (cached) …`、rc 0 |
| "sha256 が合わなければ非 0 で終わり、途中のファイルを残さない" | feature | verified | scripts/fetch-assets.sh:98,72（`die` → exit 1）、:78,69（一時ディレクトリはキャッシュ内に作り EXIT で削除）、:99（照合後にだけ rename） |
| "下のブロックは `scripts/sample-run.sh` がそのまま取り出して実行する" | command | verified | scripts/sample-run.sh:19-29 が sample-run:begin/end の間を取り出して `bash -euo pipefail -c` で実行。`scripts/sample-run.sh` rc 0 |
| "`scripts/sample-run.sh` は…`out/sim/`・`out/eval/`・`out/learn/` の出力一式…が空でないことを確かめる。欠けていれば非 0" | command | verified | scripts/sample-run.sh:31-50（22 件を `-s` で確認、欠けがあれば die）。実行 → `sample-run: ok — sim・eval・learn の出力 22 件がそろいました` |
| "サンプルでは、`eval` が xsmall で 1 分前後かかる（主設定のほかに比較用の設定点（最大 26）を回すため）" | status | verified | 進捗が hold 3・comma 2・right-context 4・tradeoff 17 = 26 点。sample-run 全体で real 1m08.8s |
| "ディレクトリはファイル名の昇順、ファイル内は先頭から読む" | feature | verified | src/corpus/mod.rs:127-137（read_dir の結果をバイト順に sort）。out/prep/corpus.summary.json の files が samples/01-asa.txt, 02-shigoto.txt, sub/03-kisetsu.txt の順 |
| "出力は…リポジトリの `out/` に書かれ、`out/` は .gitignore の対象" | config | verified | .gitignore:3（`/out`）。実行後 `git status --porcelain` は空 |
| "`scripts/check-privacy.sh` … `git status --porcelain` が空であること、`git ls-files` に辞書・モデル・コーパスの派生物…・`assets/`・`out/` のファイルがないこと、実行コード（`src/`・`examples/`）…にネットワークの手段がないことを確かめ、どれかに当たれば非 0" | command | verified | scripts/check-privacy.sh:46-74（作業ツリー）、:76-88（索引）、:90-98（実行コード）、:114-117（非 0 で終了）。実行 rc 0、各項目 `ok` |
| "…と依存の木にネットワークの手段がないことを確かめ" | integration | aspirational | scripts/check-privacy.sh:100-112 は `cargo tree` のクレート名（reqwest・ureq・hyper・curl・isahc）を照合するだけ。依存の sweet-engine は `crates/engine/src/simeji.rs:53-60` で外部 `curl` を `Command::new` で起動するが、検査は ok を返す（README.md:98-100） |
| "`tacitype <コマンド> --help` で引数の一覧が出る" | command | verified | `tacitype --help` と bench・prep・sim・eval・learn の `--help` がすべて rc 0 で引数一覧を表示 |
| "`tacitype bench [--model xsmall\|small]... [--laps 3] [--out out/bench/bench.csv] [--fail-on-slow]`、`--model` を省くと両方を測る" | command | verified | src/cli.rs:26-40（既定 laps 3、out/bench/bench.csv、省略時 両方）。`--help` の出力が一致 |
| "固定の計測用読み（`data/bench-readings.txt`、自作 24 件）ごとに `convert(読み, &[], 5)` の 5 候補を `Zenz::score` で 1 回採点" | feature | verified | data/bench-readings.txt:4-27 の 24 行。src/bench.rs:190-197。bench 出力「読み 24 件 × 3 周、候補 convert(読み, &[], 5)」 |
| "sweet-ime README の値（xsmall 3.4 ms、small 12.4 ms）との比（計測平均 / README 値）を表示して `out/bench/bench.csv` に書く" | feature | verified | src/assets.rs:138-143。`tacitype bench --model xsmall` → 比 1.469、out/bench/bench.csv に 1 行 |
| "比が 2.0 以上のモデルがあると警告を出し、`--fail-on-slow` 付きなら終了コード 3" | feature | verified | src/bench.rs:26-28,78-80,229、src/main.rs:105-109。tests/bench_ratio.rs は `cargo test` で ok |
| "sweet-zenz の推論プールに `RAYON_NUM_THREADS` は効かない" | integration | verified | sweet-ime crates/zenz/src/kernels.rs:7-17（自前の `ThreadPoolBuilder` に `available_parallelism` から `num_threads` を明示） |
| "CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される" | feature | verified | src/bench.rs:246 の CSV ヘッダ（avx2,fma,threads,cpu）。out/bench/bench.csv に `true,true,16,AMD Ryzen 7 9800X3D …` |
| "`tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]`、出力は `out/prep/corpus.jsonl` と要約 `out/prep/corpus.summary.json`" | command | verified | src/cli.rs:42-51。sample-run で両ファイルが作られた |
| "かな・漢字・長音符・々・和文の句読点と括弧類以外…を含む文は文ごと除外して理由別に数える" | feature | verified | src/corpus/text.rs:31-42。corpus.summary.json の excluded_by_reason（disallowed_char 5）。tests/prep_filter.rs ok |
| "入力がなければ使い方を出して非 0" | command | verified | `tacitype prep` → 使い方を表示して rc 2 |
| "`tacitype sim` … `--out` に `log.jsonl`・`gold.jsonl`・`steps.jsonl`・`run.json`（設定・モデル・CPU・件数）を書く。`--model` は設定ファイルの `model` を上書き" | command | verified | src/cli.rs:53-64。out/sim/ に 4 ファイル、run.json のキーは config・cpu・model・sentences・steps |
| "`tacitype eval` … `--out` に次を書く（metrics.csv・exclusions.csv・misdecisions.csv・log/gold/steps.jsonl・hold.csv・comma.csv・boundary.csv・candidates.csv・extended*.csv・tradeoff.csv/svg・right-context.csv/svg）" | feature | verified | sample-run 後の `ls out/eval/` に全 17 ファイルがあり空でない |
| "表記は NFC 後の完全一致で正誤を判定する" | feature | verified | src/align.rs:6,12-17。tests/align.rs ok |
| "`hold.csv` 保留数 1・2・3 別の…、`comma.csv` 読点の扱い 2 通り（`plain`・`period`）" | feature | verified | out/eval/hold.csv の行 1・2・3（列 misdecision_rate・mean_preedit_chars・detected_in_grace・undetected_after_grace）、comma.csv の行 plain・period |
| "`tradeoff.csv`・`tradeoff.svg` 閾値 0〜8 nats（0.5 刻み 17 点）、`right-context.csv` 右の文脈 0〜3" | feature | verified | src/eval/compare.rs:26-28。tradeoff.csv はヘッダ＋17 行、right-context.csv は 0〜3 の 4 行 |
| "前処理の要約（`corpus.summary.json`）がなければ非 0 で止まる。設定点ごとの進捗（例 `eval: tradeoff 7/17`）が標準エラーに出る" | feature | verified | `tacitype eval --corpus /nonexistent/x.jsonl` → 「前処理の要約 … がありません」rc 1。sample-run の stderr に `eval: tradeoff 7/17` |
| "`tacitype learn` … 前半で…集合を作り、後半の文だけで…比べる。`compare.csv`（`learn_off`・`learn_on` の 2 行、列は `metrics.csv` と同じ）と `sets.json`" | feature | verified | src/learn/mod.rs:5-19。out/learn/compare.csv は 2 行でヘッダが metrics.csv と同一、sets.json に split_after_index・risky・instant |
| "設定ファイルは `config/default.toml`（`threshold_nats`、`strong_nats`、`hold`、`right_context`、`comma`、保留条件 4 種の ON/OFF、候補数、学習のしきい値、モデル）" | config | verified | config/default.toml:2-24 |
| "再現は `cargo run --release --example calibrate -- samples --out out/calibration`" | command | verified | 実行 rc 0、out/calibration/ に margins.csv・filtering.csv・timing.csv・summary.json |
| "主設定のモデルは xsmall（small は左文脈 40 文字で p95 が 50 ms を超えたため）" | config | verified | config/default.toml:2。calibrate の再実行で small p95 133.56 ms（`p95_below_target: false`）、xsmall 34.26 ms |
| "`prep`・`sim`・`eval`・`learn`・`bench` の実行コードにはネットワークアクセスがない（HTTP クライアント、ソケット、外部コマンドの呼び出しを使わない）" | integration | verified | check-privacy 項目 3 が ok（src/・examples/ に std::net・TcpStream・UdpSocket・HTTP クライアント・Command::new なし） |
| "依存の sweet-engine には `simeji.rs`…があるが、呼び出し元は `Session` だけで、tacitype は `Session` を使わない（`Converter`・`Dictionary`・`Zenz` を直接呼ぶ）" | integration | verified | sweet-ime の `crate::simeji::` 参照は crates/engine/src/session/conversion.rs:48,57,63 と session.rs のテストだけ。`grep -rn Session src examples` は該当なし |
| "`scripts/check-privacy.sh` がこれを静的に確かめる" | integration | aspirational | scripts/check-privacy.sh に Session・simeji を調べる処理はない（`grep -n 'Session\|simeji' scripts/check-privacy.sh` は該当なし）。依存の `Command::new("curl")`（simeji.rs:53-60）も検出しない（README.md:197） |
| "sweet-ime はフォークせず、固定 commit のまま使っている" | integration | verified | Cargo.toml:16-17（git rev aff073b…）、`[patch` セクションなし |
| よくある失敗の表のメッセージ（`system.dict が見つかりません … scripts/fetch-assets.sh を実行してください`・`rustc … is older than 1.88.0`・`fetch-assets: error: … has sha256 …, expected …`・`git status --porcelain が空ではありません`・`前処理の要約 … がありません`）と `TACITYPE_ASSETS` | feature | verified | src/assets.rs:156-171、flake.nix:30、scripts/fetch-assets.sh:72,98、scripts/check-privacy.sh:51、eval の実行メッセージ（上記） |
| "tacitype 自体のコードは MIT（`Cargo.toml`）。辞書とモデルはリポジトリに**同梱しない**" | config | verified | Cargo.toml:6。check-privacy 項目 2 が ok（git ls-files に *.dict・*.dic・*.safetensors なし） |
| "sweet-ime commit `aff073b…`（v0.8.6）MIT" | integration | verified | Cargo.toml:16-17、sweet-ime Cargo.toml の version 0.8.6・license MIT、LICENSE 先頭 "MIT License" |
| "Mozc OSS 辞書 rev `1527a4cd…`、IPAdic（mecab-ipadic-2.7.0-20070801）のライセンスと沖縄辞書のライセンスを含む" | integration | verified | scripts/fetch-assets.sh:21。キャッシュの dictionary_oss/README.txt:5-9 |
| "SudachiDict 20261015 Apache-2.0" | integration | verified | scripts/fetch-assets.sh:28,37。取得済み zip に LICENSE-2.0.txt（Apache License 2.0） |
| "sudachi.rs rev `5de0410…`（v0.7.0）Apache-2.0" | integration | verified | Cargo.toml:18、Cargo.lock:614、sudachi.rs Cargo.toml:15,23 |
| "zenz v3.1 xsmall HF commit `a728931c…`、small HF commit `344612e3…`" | integration | verified | scripts/fetch-assets.sh:41-42 と一致 |
| "zenz v3.1 … CC BY-SA 4.0（同梱しない）" | integration | unverifiable | 取得物（config.json・vocab.json・merges.txt・model.safetensors）にライセンス文書がない。Hugging Face のモデルカードの確認が要る |
| "plotters 0.3.7 MIT" | integration | verified | Cargo.toml:19、Cargo.lock の plotters 0.3.7、registry の plotters-0.3.7/Cargo.toml:39 license MIT |

## Doc: docs/calibration.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "再現: `cargo run --release --example calibrate -- samples --out out/calibration`（出力 `margins.csv`・`filtering.csv`・`timing.csv`・`summary.json`）" | command | verified | 実行 rc 0、`ls out/calibration` で 4 ファイル |
| "コーパス `samples/`（3 ファイル）、採用した文 / 除外した文 90 / 5、正解文節 480" | status | verified | summary.json の files 3・sentences 90・excluded_sentences 5・gold_bunsetsu 480 |
| "候補 n-best 10、`segment_candidates` k = 5"、CPU "AMD Ryzen 7 9800X3D…、AVX2 あり、FMA あり、threads 16" | config | verified | summary.json の engine_options（nbest 10・segment_k 5）と cpu |
| "各ステップを右の文脈 r = 0〜3 で判定した（固定なし、7064 行）" | status | verified | summary.json の margins.rows 7064、margins.csv はヘッダ＋7064 行 |
| margin の分布の表（r ごとの文節数・正解率・正解/誤りの n・分位点・∞） | status | verified | summary.json の per_right_context[r].first_eligible（r=0: 480・0.927・margin_correct_agree n 431 p50 6.50 ∞ 118、margin_wrong_agree n 25 p50 8.38 ∞ 10。r=3: 245・0.947・n 221 p50 5.83、誤り n 8 p50 2.00 max 9.91） |
| AUC（r=0〜3: 0.641・0.687・0.791・0.817） | status | verified | margins.csv から較正集合（`right_context == right_avail`）の全文節で P(正解 margin > 誤り margin)（同値 0.5）を再計算 → 0.641・0.687・0.791・0.817 |
| 閾値の掃引の表と "r=3、t=3.0 の決定率は較正集合の 0.755、…上限は 3/185 = 0.0162" | status | verified | sweep_first_eligible_agree: r=3 t=3.0 decided 185・wrong 3・decided_rate 0.7551。合算 t=3.0: 293+246+185 = 724、14+8+3 = 25 |
| 後のステップの正解率（r=0: 0.912（1286）…r=3: 0.934（316））と第一候補に同じ区間がない頻度（6/1286・4/889・4/561・0/316） | status | verified | per_right_context[r].truncated_later.accuracy と truncated_judged・truncated_missing |
| 表記の絞り込みの表（判定 480 / 135、残り候補 min 3・p50 8・max 10、度数、置き換え 0/135、崩れ 0、未決定の正解率 0.955（601）、決定 227 / 誤り 7） | status | verified | summary.json の filtering（judgments 480・judgments_with_decided 135・surviving_histogram・fallback_* 0・decided_surface_violations 0・undecided_accuracy_without_fallback 0.9551・undecided_without_fallback 601・decisions 227・decisions_wrong 7） |
| 未知語（48 / 7064、正解率 0.917 / 0.927、較正集合 245 のうち 1） | status | verified | summary.json の margins.unknown.all_rows と calibration_set |
| 同音語（別表記のある読み 227、gap 中央値 正解 2.72・誤り 1.45、s ごとの割合、t=3.0 を通る誤りで止まるもの 0） | status | verified | summary.json の homophone（with_alternative 227、gap_correct p50 2.719、gap_wrong p50 1.445、sweep の s=1.39 で 0.259 / 0.462、wrong_passing_provisional_threshold_flagged 全て 0） |
| 区切りの一致率（206 / 480、301 / 390、446 / 480） | status | verified | summary.json の margins.alignment |
| 再評価時間の表（xsmall p95 20.19 ms、small p95 70.33 ms など） | status | unverifiable | 同じコマンドの再実行（2026-11-28、同じ CPU）で xsmall 平均 20.61・p95 34.26・max 92.22 ms、small 平均 82.83・p95 133.56・max 592.60 ms。時間は機械の負荷に依存し、記録した値は再現しない。無負荷の状態での再測定が要る |
| "small の p95 は 50 ms の目安を超えるので、主設定のモデルは xsmall にする" | config | verified | 再実行でも small `p95_below_target: false`、xsmall `true`。config/default.toml:2 |
| 既定値の表（threshold_nats 3.0・strong_nats 1.39・model xsmall・hold 3・right_context 3・comma plain） | config | verified | config/default.toml:2,5-9 |

## Doc: docs/sweet-ime-gaps.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "対象は sweet-ime commit `aff073b…`（v0.8.6）の `sweet-engine`・`sweet-zenz`（Git 依存）と `sweet-dictc`（取得手順で `cargo install`）" | integration | verified | Cargo.toml:16-17、scripts/fetch-assets.sh:18,170-174 |
| "**なし。sweet-ime はフォークしていない。**" | integration | verified | Cargo.toml:16-17 は upstream の git rev、`[patch` セクションなし |
| "`boundaries`…は区切りの位置だけを固定し…（`crates/engine/src/lattice.rs` L982–1047）" | integration | stale | sweet-ime aff073b に crates/engine/src/lattice.rs はない。該当コードは crates/engine/src/converter/lattice.rs:982-1047（`convert` は :985、`convert_pool` へ委譲）（docs/sweet-ime-gaps.md:19） |
| "決定済み文節の終わりまでの区切りを `boundaries` で固定し、…候補だけを残す。…置き換えた候補を作る（`src/engine/logic.rs` の `constrain`・`replace_decided`）" | feature | verified | src/engine/logic.rs:107,153-160、src/engine/mod.rs:232-235。tests/engine_logic.rs ok |
| 頻度（決定済み区間がある判定 135 件で置き換え 0 / 135、残り候補 最少 3・中央値 8、崩れ 0 件） | status | verified | calibrate の summary.json filtering（上記 docs/calibration.md の行と同じ） |
| "`Zenz::score(prompt, candidates) -> Vec<f32>` は…文節ごとの採点がない。…`score_candidates(…, relative)` は非公開（`crates/zenz/src/lib.rs` L176–294）" | integration | verified | sweet-ime crates/zenz/src/lib.rs:172（`pub fn score`）、:176（`fn score_candidates`、pub なし）〜:294 |
| "**同じプロンプトで `score` を 2 回呼ぶ**" | feature | verified | src/engine/mod.rs:238-257（同じ `prompt` で `self.score` を 2 回） |
| "3 つのクレートには `[features]` がなく" | integration | verified | sweet-ime crates/engine・zenz・dictc の Cargo.toml に `[features]` なし（grep 該当なし） |
| "切れるのは実行時の `Converter::configure(rerank, learning)` と `set_english_words(on, katakana)` だけ（`crates/engine/src/converter.rs` L19–43、…）" | integration | stale | crates/engine/src/converter.rs:17-44 は `Word`・`Segment`・`Conversion` の構造体。`set_english_words` は :200、`configure` は :214（docs/sweet-ime-gaps.md:50） |
| "`converter/extras.rs` L539・L610・L769" | integration | verified | sweet-ime crates/engine/src/converter/extras.rs:539,610,769 がいずれも `english_words_enabled()` の分岐 |
| "初期化で `configure(false, false)`…と `set_english_words(false, false)`…を呼ぶ（`src/engine/mod.rs`、`src/bench.rs`）" | feature | verified | src/engine/mod.rs:142-143、src/bench.rs:305-306 |
| "`Converter::convert` には左文脈の引数がない。…左文脈は `Zenz::prompt(読み, 左文脈)` で zenz の採点にだけ渡している" | integration | verified | sweet-ime converter/lattice.rs:985（`convert(text, boundaries, n)`）、zenz/src/lib.rs:82（`prompt(reading, left_context)`）、src/engine/mod.rs:208-210,238 |
| "`simeji.rs` は外部の `curl` コマンドで…問い合わせる。呼び出し元は `Session`（`session/conversion.rs` L48–63）だけで、tacitype は `Session` を使わない" | integration | verified | sweet-ime crates/engine/src/simeji.rs:53-60（`Command::new` で curl）、session/conversion.rs:48-63。`grep -rn Session src examples` 該当なし |
| "`scripts/check-privacy.sh` が tacitype の実行コードと依存の木にネットワークの手段がないことを確かめる" | integration | aspirational | 実行コードの検査（scripts/check-privacy.sh:90-98）はある。依存の木はクレート名の照合（:100-112）だけで、sweet-engine simeji.rs:53-60 の `Command::new` 経由の curl を検出しない（docs/sweet-ime-gaps.md:64-65） |
| "`ZenzReranker`・`convert_best`・`with_reranker`・`Session`・`learn`・`with_history` は呼ばない。履歴学習は tacitype の中だけで行う（`src/learn/mod.rs`）" | integration | verified | `grep -rnE 'Session\|ZenzReranker\|convert_best\|with_reranker\|with_history\|\.learn\(' src examples` はコメント（src/bench.rs:8）のみ。src/learn/mod.rs:19 |
| "sweet-zenz の推論は自前の rayon プールを使い、`RAYON_NUM_THREADS` が効かない" | integration | verified | sweet-ime crates/zenz/src/kernels.rs:7-17 |
| "かなからローマ字への逆変換はない（`romaji::Table` はローマ字→かなの向きだけ）。…`Table::to_hiragana` で往復を確かめている（`src/corpus/romaji.rs`）" | feature | verified | sweet-ime crates/engine/src/romaji.rs:208,377（to_hiragana のみ）。src/corpus/romaji.rs:4,156-158。tests/prep_romaji.rs ok |
| "`sweet-dictc` はライブラリではなく実行ファイルなので、…`cargo install --git … --rev aff073b… sweet-dictc` をキャッシュに入れて `system.dict` を作る" | integration | verified | sweet-ime crates/dictc/src は main.rs のみ（lib.rs なし）。scripts/fetch-assets.sh:170-174,184-185 |

## Descriptive docs

<!-- Every inventoried doc with no testable claims, one path per line.
     The union of this list and the Doc section paths must equal the frozen
     inventory exactly. -->

（なし。目録の 3 件はすべて検証できる記述を含む。）

## Alignment (alignment mode only)

対象外（Alignment mode: no）。

## User rulings

<!-- Appended after the ruling walk (standalone runs). Verbatim, append-only.
     accept-drift rulings suppress the item in future audits.
     `planned: no` rows are the alignment queue: /gsd-path and /gsd-path-plan offer
     to absorb them until drained. When a ruling becomes a task, set
     planned to the task id — never delete the row. -->

| Queue # | Ruling | User's words | Planned |
|---------|--------|--------------|---------|
| 1 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 2 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 3 | fix-code | 文書は推奨どおり | T002, T006 |
| 4 | fix-code | 文書は推奨どおり | T002, T006 |
| 5 | fix-doc | 文書は推奨どおり | T006 |
| 6 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 7 | fix-doc | 文書は推奨どおり | T006 |
| 8 | fix-doc | 文書は推奨どおり | T006 |
| 9 | fix-code | 文書は推奨どおり | T002, T006 |

## Remediation queue

<!-- Every non-verified claim, classified. The user rules on this queue;
     the auditor never fixes anything.
     Numbers are unique and strictly increasing, not necessarily contiguous.
     A persisting row keeps its number; a new row takes a number above every
     prior queue number and every User rulings Queue #. Never reuse a retired
     number: a ruling stays bound to the item it was made for. -->

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）" | unverifiable | NEEDS-USER | AVX2/FMA のない機械で確かめるか、未確認の推奨として受け入れる（accept-drift） |
| 2 | README.md | "**初回は時間がかかる**（…数分〜十数分）" | unverifiable | NEEDS-USER | 空のキャッシュで一度測るか、目安として受け入れる（accept-drift） |
| 3 | README.md | "…と依存の木にネットワークの手段がないことを確かめ" | aspirational | NEEDS-USER | 記述を「依存の木にネットワーク系クレートがないこと」に狭める（fix-doc）か、検査に依存の外部コマンド経路を加える（fix-code）かを決める |
| 4 | README.md | "`scripts/check-privacy.sh` がこれを静的に確かめる" | aspirational | NEEDS-USER | check-privacy.sh に `Session`・`simeji` の不使用の検査を加える（fix-code）か、記述を実際の検査範囲に合わせる（fix-doc） |
| 5 | README.md | "zenz v3.1 … CC BY-SA 4.0（同梱しない）" | unverifiable | NEEDS-USER | Hugging Face のモデルカードで固定 commit のライセンスを確かめる |
| 6 | docs/calibration.md | 再評価時間の表（xsmall p95 20.19 ms、small p95 70.33 ms など） | unverifiable | NEEDS-USER | 値は測定日の記録として受け入れる（accept-drift）か、負荷に依存して再現しない旨と再測定値を書き足す（fix-doc） |
| 7 | docs/sweet-ime-gaps.md | "`boundaries`…は区切りの位置だけを固定し…（`crates/engine/src/lattice.rs` L982–1047）" | stale | fix-doc | パスを `crates/engine/src/converter/lattice.rs` に直す |
| 8 | docs/sweet-ime-gaps.md | "切れるのは実行時の `Converter::configure(rerank, learning)` と `set_english_words(on, katakana)` だけ（`crates/engine/src/converter.rs` L19–43、…）" | stale | fix-doc | 行番号を `converter.rs` L200–203（set_english_words）・L214–217（configure）に直す |
| 9 | docs/sweet-ime-gaps.md | "`scripts/check-privacy.sh` が tacitype の実行コードと依存の木にネットワークの手段がないことを確かめる" | aspirational | NEEDS-USER | #3 と同じ判断（記述を狭めるか、検査を広げるか） |
