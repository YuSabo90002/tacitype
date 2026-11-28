# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Audited: 2026-11-28
Audited HEAD: 476a1f649ed2d33d1c67a746dcf45f3bbe73a43f
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 117 |
| stale | 1 |
| aspirational | 1 |
| unverifiable | 9 |
| descriptive docs (no testable claims) | 0 |

Worst drift: README.md の「公開例文で測る」は Tatoeba 5000 行の所要時間の目安を「主設定 20 分前後、掃引約 10 分」と書くが、同じ測定を記録した docs/public-corpus.md は主設定 `main_elapsed_s` 4135.0 秒（約 69 分、負荷あり）と記録しており、二つの文書が 3 倍以上食い違う。

検証の方法: プロジェクトのコマンドはすべて、ブリーフで指定された検証用サイドカー（`verify/inspect-docs`、HEAD 476a1f6、作業ツリー clean）で `nix develop -c` の中から実行した（`CARGO_NET_OFFLINE=true`、通信なし）。資産キャッシュ `~/.cache/tacitype` は取得済み。実行したもの: `scripts/check-docs.sh`（ok）、`scripts/fetch-assets.sh`（rc 0、全項目 `ok (cached)`）、`cargo build --locked --release`（rc 0）、各サブコマンドの `--help`（rc 0）、`tacitype prep`（引数なし、rc 2）、`tacitype eval --corpus /nonexistent/x.jsonl`（rc 1）、`scripts/sample-run.sh`（rc 0、real 5m24s）、`tacitype bench --model xsmall`（rc 0）、`cargo test --locked --release`（rc 0、全件 ok、ignored あり）、`scripts/check-privacy.sh`（rc 0、すべて ok）、`cargo run --release --example calibrate -- samples --out out/calibration`（rc 0、2m47s）、`scripts/fetch-tatoeba.sh --input <キャッシュの bz2> --out <スクラッチ>`（rc 0、出力の本文は開かずに削除）と `--out <サイドカー内>`（rc 1）。測定時の機械は別の重い処理で負荷が高かった（`uptime` の平均負荷 15.74、bench 比 1.633 は記録時の 0.908 より大きい）。公開例文のキャッシュ（`~/.cache/tacitype/corpus/tatoeba`）は sha256 と集計値（`metrics.csv`・`run.json`・`exclusions.csv`・`corpus.summary.json`・掃引の CSV・GNU time の記録、および `steps.jsonl`・`corpus.jsonl` からスクリプトで数えた件数だけ）で確かめ、本文は読まず引用もしない。依存の sweet-ime（commit aff073b）は `~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b` で読んだ。以前の監査（`.project/archive/002-keystroke-sim-public-corpus/research/DOCS-AUDIT.md`）の accept-drift 裁定 #1・#2・#6 の対象は、検証結果だけを記録し、修正の列には載せない。

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "開発環境はすべて `flake.nix` の devShell にある（rustc 1.88 以上・cargo・clippy・rustfmt・curl・git・unzip）" | config | verified | flake.nix:16-29 の packages（列挙のほか coreutils・cacert・jq・bzip2 もある）と shellHook の 1.88.0 判定（flake.nix:30-35）。`nix develop -c rustc --version` → 1.95.0 |
| "x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）" | feature | unverifiable | 計測機は AVX2・FMA あり（bench 出力）。AVX2/FMA のない機械での実行が要る。以前の裁定 #1（accept-drift）で抑止 |
| "空きディスク: 辞書とモデルのキャッシュに 2 GB 余り（既定 `~/.cache/tacitype`）" | config | verified | `du -sh ~/.cache/tacitype` → 2.2G（公開例文のキャッシュを含む）。既定パス scripts/fetch-assets.sh:12 |
| "`scripts/fetch-assets.sh` 引数なし。…キャッシュ `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}` に取得して sha256 を照合し、`assets/` の下にリンクを張る" | command | verified | scripts/fetch-assets.sh:12。実行 rc 0、`assets ready in …/assets (cache: /home/yuta/.cache/tacitype)` |
| "取得するもの: Mozc の `src/data/dictionary_oss`（sparse checkout）、SudachiDict の raw 語彙（small・core・notcore）、解析辞書（core）、zenz v3.1 xsmall・small。`sweet-dictc` を…固定 commit から `cargo install`" | integration | verified | scripts/fetch-assets.sh:128-133（sparse checkout）、:172-173（cargo install --git … --rev）。実行の出力に small_lex・core_lex・notcore_lex・system_core.dic・zenz 2 種の各ファイル |
| "**初回は時間がかかる**（…数分〜十数分）" | status | unverifiable | キャッシュが取得済みのため初回の所要時間は測れない。以前の裁定 #2（accept-drift）で抑止 |
| "進捗は標準エラーに `fetch-assets: fetching …`・`installing sweet-dictc …`・`building system.dict …` の形で出る" | feature | verified | scripts/fetch-assets.sh の log（stderr）と fetching・installing・building の出力行（`grep -n` で確認、:96 付近・:171 付近・:184 付近） |
| "何度実行しても同じ結果になり、2 回目以降は取得しない（`fetch-assets: ok (cached) …`）" | feature | verified | 2 回の実行の出力がすべて `fetch-assets: ok (cached) …`、rc 0 |
| "sha256 が合わなければ非 0 で終わり、途中のファイルを残さない" | feature | verified | scripts/fetch-assets.sh:90（再取得）、:96（一時ディレクトリへ curl）、照合後にだけ rename、`die` で exit 1 |
| 背景: "打鍵の再現は、既定では打鍵単位で進む。…打ちかけのローマ字…は未変換のまま残し…読みが変わった打鍵の後にだけ判定…（`steps.jsonl` の `judged` が `false`）" | feature | verified | config/default.toml:2（`step = "keystroke"`）、src/sim/mod.rs:577（`judged = !added.is_empty()`）。サンプルの out/eval/steps.jsonl は 3773 行のうち judged 2153。tests/sim_keystroke.rs ok |
| "M001 の進め方…は、設定ファイルの `step = "bunsetsu"` か CLI の `--step bunsetsu` で選べる" | config | verified | src/cli.rs:64-66,83-85,105-107（`--step` が設定の step を上書き）。tests/sim_bunsetsu_compat.rs ok |
| "下のブロックは `scripts/sample-run.sh` がそのまま取り出して実行する" | command | verified | scripts/sample-run.sh:19-29。`scripts/sample-run.sh` rc 0 |
| "`scripts/sample-run.sh` は…`out/sim/`・`out/eval/`・`out/learn/` の出力一式…が空でないことを確かめる。欠けていれば非 0" | command | verified | scripts/sample-run.sh:31-50（22 件を `-s` で確認）。実行 → `sample-run: ok — sim・eval・learn の出力 22 件がそろいました` |
| "サンプルでは、`eval` が xsmall で 2〜3 分かかる（…文節単位の `--step bunsetsu` なら 1 分前後）" | status | unverifiable | 今回の実行は eval の `所要時間: 全体 223.8 秒`（約 3.7 分）、文節単位は未計測。機械に別の負荷があり（平均負荷 15.74、bench 比 1.633）、所要時間は負荷に依存する。無負荷での再測定が要る（README.md:87-88） |
| "ディレクトリはファイル名の昇順、ファイル内は先頭から読む" | feature | verified | src/corpus/mod.rs:137（バイト順に sort） |
| "`CORPUS` には絶対パスを渡す…出力は…リポジトリの `out/` に書かれ、`out/` は .gitignore の対象" | config | verified | .gitignore の `/out`。sample-run 後の `git status --porcelain` は空 |
| "`scripts/check-privacy.sh` … 次の 5 つを確かめ、どれかに当たれば非 0（`check-privacy: ok …`／`NG …`、最後に `すべて ok` か `失敗`）" | command | verified | scripts/check-privacy.sh:81-82,289,292。実行 rc 0、5 検査 6 行の `ok` と `check-privacy: すべて ok` |
| "1. `tree` — `git status --porcelain` が空。2. `index` — `git ls-files` に…（`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl`）・`assets/`・`out/` のファイルがない" | feature | verified | scripts/check-privacy.sh:84-88,95-102,127-137 |
| "3. `code` — `src/`・`examples/` に `std::net`・`TcpStream`・`UdpSocket`・HTTP クライアント（reqwest・ureq・hyper・isahc）・`Command::new` がなく、`Session`・`simeji` の参照もない（`//` で始まるコメント行は数えない）" | feature | verified | scripts/check-privacy.sh:154,161（drop_comment_lines）。`grep -rn 'Session\|simeji' src examples` は該当なし |
| "4. `crates` — `cargo tree --locked -e normal` にネットワーク系のクレート（reqwest・ureq・hyper・curl・isahc）がない" | feature | verified | scripts/check-privacy.sh:173-182。実行 `ok 依存の木に reqwest・ureq・hyper・curl・isahc はない` |
| "5. `deps` — …外部コマンドの起動（`Command::new`、`libc` の exec・fork・posix_spawn・system・popen）・ソケット通信・動的ロード（`Library::new`）の箇所をファイルごとに数え、許可リスト `scripts/privacy-allowlist.tsv` と照合する。完全一致でなければ落ち、差分を表示する" | feature | verified | scripts/check-privacy.sh:25-38,228-233,242-282。scripts/privacy-allowlist.tsv の 11 行。実行 `ok … 許可リストと一致（11 件）`。tests/check_privacy.rs ok |
| "検査 5 は…静的な照合なので、マクロ展開・別名の取り込み…・複数行に分けたパス・build スクリプトが生成するコード…は拾えない。…`CHECK_PRIVACY_ONLY=code,deps` のように一部の検査だけを走らせられる" | config | verified | scripts/check-privacy.sh:40-49,66-72 |
| "`tacitype <コマンド> --help` で引数の一覧が出る" | command | verified | `tacitype --help` と bench・prep・sim・eval・learn の `--help` がすべて rc 0 |
| "`tacitype bench [--model xsmall\|small]... [--laps 3] [--out out/bench/bench.csv] [--fail-on-slow]`、`--model` を省くと両方を測る" | command | verified | src/cli.rs:26-40 |
| "固定の計測用読み（`data/bench-readings.txt`、自作 24 件）ごとに `convert(読み, &[], 5)` の 5 候補を `Zenz::score` で 1 回採点" | feature | verified | bench 出力「計測: 読み 24 件 × 3 周、候補 convert(読み, &[], 5)」（72 回） |
| "sweet-ime README の値（xsmall 3.4 ms、small 12.4 ms）との比…を表示して `out/bench/bench.csv` に書く" | feature | verified | src/assets.rs:28-29。bench 出力「比（計測平均 / README 値）: 1.633」「記録: out/bench/bench.csv」 |
| "比が 2.0 以上のモデルがあると警告を出し、`--fail-on-slow` 付きなら終了コード 3" | feature | verified | src/cli.rs:37-39。tests/bench_ratio.rs は `cargo test` で ok |
| "sweet-zenz の推論プールに `RAYON_NUM_THREADS` は効かない" | integration | verified | sweet-ime crates/zenz/src/kernels.rs:7-17（自前の `ThreadPoolBuilder` に `num_threads(n)` を明示） |
| "CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される" | feature | aspirational | CSV の `threads` は `available_parallelism`（src/bench.rs:58、CSV に 16）で、推論プールのスレッド数ではない。sweet-zenz のプールは `available_parallelism().clamp(1, 8)`（kernels.rs:10-12）なので、この機械では 8 本で動き、CSV の 16 と食い違う（README.md:151） |
| "`tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]`、出力は `out/prep/corpus.jsonl` と要約 `out/prep/corpus.summary.json`" | command | verified | src/cli.rs:42-51。sample-run の出力「出力: out/prep/corpus.jsonl」「要約: out/prep/corpus.summary.json」 |
| "かな・漢字・長音符・々・和文の句読点と括弧類以外…を含む文は文ごと除外して理由別に数える" | feature | verified | sample-run の prep 出力「除外した文: 5 / disallowed_char: 5」。tests/prep_filter.rs ok |
| "入力がなければ使い方を出して非 0" | command | verified | `tacitype prep` → Usage を表示して rc 2 |
| "`tacitype sim [--corpus …] [--config …] [--model xsmall\|small] [--step keystroke\|bunsetsu] [--romaji …] [--out out/sim]` … `log.jsonl`・`gold.jsonl`・`steps.jsonl`・`run.json` を書く。`--step` は…`step` を、`--model` は `model` を上書き" | command | verified | src/cli.rs:53-70。sample-run が out/sim/ の 4 ファイルを確認 |
| "打鍵単位の `steps.jsonl` は 1 行 1 打鍵…各行は `step`・`sentence`・`key`・`kana`・`pending`・`judged`・`preedit_chars`・`preedit_keys`・`elapsed_us`・`memo` を持つ。`gold.jsonl` の各行には…`complete_step`…`chars_flushed_step` が加わる" | feature | verified | 打鍵単位の steps.jsonl のキー集合が列挙と一致（スクリプトでキー名だけを表示）。サンプルでステップ 3773 > 正解文節 480。src/sim/mod.rs:153,157,732-733 |
| "文節単位の `steps.jsonl`・`gold.jsonl` は M001 の形のまま" | feature | verified | tests/sim_bunsetsu_compat.rs（fixtures/m001-samples-metrics.csv と比較）ok |
| "`tacitype eval [...] [--sweep-limit 500] [--out out/eval]`、`--sweep-limit N`（既定 500、1 以上）で、採用後の文の先頭 N 文だけで回す（N が文数以上なら全文）" | command | verified | src/cli.rs:89-91（`range(1..)`）、src/eval/mod.rs:120-124。サンプルで `掃引: 先頭 90 文（上限 500）` |
| "進捗 `eval: main 100/5000 文` が 100 文ごとと最後に標準エラーに出る" | feature | verified | src/eval/mod.rs:158-161。サンプルの stderr に `eval: main 90/90 文` |
| "標準出力の要約には主設定の指標表、誤確定率の 95% 区間（`誤確定率の 95% 区間（Wilson）: … – …`…）、所要時間、`掃引: 先頭 {文数} 文（上限 {N}）` の行が出る" | feature | verified | サンプルの出力「誤確定率の 95% 区間（Wilson）: 5.40% – 20.90%」「所要時間: 全体 223.8 秒 / 主設定 40.5 秒」「掃引: 先頭 90 文（上限 500）」。src/eval/metrics.rs:291、src/eval/mod.rs:246-247 |
| "`--out` に次を書く" の表（metrics.csv・run.json・exclusions.csv・misdecisions.csv・log/gold/steps.jsonl・hold.csv・comma.csv・boundary.csv・candidates.csv・extended*.csv・tradeoff.csv/svg・right-context.csv/svg） | feature | verified | サンプル実行後の `ls out/eval` に 17 ファイル。tradeoff.csv はヘッダ＋17 行、right-context.csv は 0〜3 の 4 行 |
| "打鍵単位では M001 の列の後に `step`…`lag_keys_mean`・`lag_keys_median`・`lag_keys_p95`・`forced_flush_share`・`mean_preedit_kana`・`mean_preedit_keys` を足す" | feature | verified | src/eval/metrics.rs:60（METRICS_HEADER_KEYSTROKE）。Tatoeba の打鍵単位 metrics.csv のヘッダが一致、文節単位のヘッダは M001 の列のまま |
| "`run.json` … sim と同じキーに、`elapsed_s`・`main_elapsed_s` と…`sweep`（`limit`・`sentences`）を足したもの" | feature | verified | out/eval/run.json のキー（config・cpu・elapsed_s・main_elapsed_s・model・sentences・steps・sweep）。src/eval/mod.rs:185-187 |
| "確定遅れ打鍵数は…`chars_flushed_step - complete_step`。…打鍵単位の `mean_preedit_chars`・`reeval_p95_ms` は判定した打鍵だけで数え…分母が 0 の指標は空欄" | feature | verified | src/eval/metrics.rs:164-167。tests/eval_keystroke_metrics.rs ok |
| "主設定の `metrics.csv` と `run.json` は最後に一時名から改名して書く。途中で止めた実行では…書かれず、前回の実行のものが…残る" | feature | verified | src/output.rs:4-5,14-44（`.<name>.tmp` → fsync → rename）、src/eval/mod.rs:150-151。tests/eval_atomic.rs ok |
| "前処理の要約（`corpus.summary.json`）がなければ非 0 で止まる。設定点ごとの進捗（例 `eval: tradeoff 7/17`）が標準エラーに出る" | feature | verified | `tacitype eval --corpus /nonexistent/x.jsonl` → 「前処理の要約 … がありません」rc 1。src/eval/mod.rs の `eval: {kind} {i}/{n}` |
| "打鍵単位は文節単位の数倍（サンプルで判定回数が約 4.5 倍）かかる" | status | verified | サンプルの打鍵単位 steps.jsonl の judged 2153 ÷ 文節単位のステップ 480 = 4.49 |
| "`tacitype learn` … 前半…で危険語と即決定語の集合を作り、後半の文だけで…比べる。`compare.csv`（`learn_off`・`learn_on` の 2 行…）と `sets.json`（分割位置・件数・危険語・即決定語）" | feature | verified | src/learn/mod.rs:5-19,35。out/learn/compare.csv は learn_off・learn_on の 2 行、sets.json のキーは split_after_index・first_half_sentences・second_half_sentences・risky・instant |
| "設定ファイルは `config/default.toml`（`step`…`threshold_nats`、`strong_nats`、`hold`、`right_context`、`comma`、保留条件 4 種の ON/OFF、候補数、学習のしきい値、モデル）" | config | verified | config/default.toml:2-24 |
| "再現は `cargo run --release --example calibrate -- samples --out out/calibration`" | command | verified | 実行 rc 0、out/calibration/ に margins.csv・filtering.csv・timing.csv・summary.json |
| "主設定のモデルは xsmall（small は左文脈 40 文字で p95 が 50 ms を超えたため）" | config | verified | config/default.toml:3。calibrate の再実行で small p95 136.21 ms（`p95_below_target: false`）、xsmall 36.35 ms |
| "保留数 `hold` と延長の判定は、打鍵単位でも「読みが入りきった正解文節の数」で数える" | feature | verified | src/sim/mod.rs:9-11,22（hold clock は正解文節の読みが入りきった打鍵で進む）。tests/sim_keystroke.rs ok |
| 公開例文の手順（`DIR=$HOME/.cache/tacitype/corpus/tatoeba`、`fetch-tatoeba.sh --out` → `prep` → `eval` → `eval --step bunsetsu`） | command | verified | `fetch-tatoeba.sh --input <キャッシュの bz2> --out <スクラッチ>` rc 0。prep・eval の引数は src/cli.rs と一致。キャッシュに prep/corpus.jsonl・eval-keystroke・eval-bunsetsu がある（全文の再実行は所要 1 時間超のため行わない） |
| "`scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input …]` は、固定した取得元…を…取得して sha256 `2aa65d2d…` を照合し、3 列目…を先頭 N 行（既定 5000）だけ…に書く。標準出力に `bz2_sha256`・`text_sha256`・`lines`・`text` の 4 行…2 回目以降は照合済みの bz2 を使い、取得しない" | command | verified | scripts/fetch-tatoeba.sh:35,37,59,101-102,116-132。実行の標準出力が 4 行（bz2_sha256 2aa65d2d…、text_sha256 9dc1d2ae…、lines 5000、text）。tests/fetch_tatoeba.rs ok |
| "`<DIR>` がリポジトリの作業ツリーの内側なら何も書かずに非 0 で終わる。スクリプトは tacitype を呼ばない" | feature | verified | サイドカー内の `--out` で rc 1、`out/tt` は作られない。scripts/fetch-tatoeba.sh:74-77 に tacitype の呼び出しなし |
| "所要時間の目安（見込み、xsmall）は、主設定 5000 行で 20 分前後、掃引（既定の先頭 500 文）で約 10 分、メモリ約 1 GB" | status | stale | docs/public-corpus.md:75-77,131 と キャッシュの run.json: `main_elapsed_s` 4135.0（約 69 分、壁時計 1:17:45、負荷あり）、掃引 = 4665.1 − 4135.0 ≈ 530 秒（約 9 分）、最大常駐 891944 kB。主設定の目安が記録の 3 倍以上外れる（README.md:271-272） |
| "結果（…）は [docs/public-corpus.md](docs/public-corpus.md) に記録する" | structure | verified | docs/public-corpus.md に入力の sha256・採用/除外・正解文節・早期確定率・誤確定率と Wilson 区間・確定遅れ・実行時間・文節単位との比較がある |
| "履歴学習の効果（`learn`）は公開例文では測っていない" | status | verified | キャッシュに learn の出力ディレクトリがない（eval-keystroke・eval-bunsetsu・bench だけ）。docs/public-corpus.md:10 |
| "出典: Tatoeba…、ライセンス CC BY 2.0 FR" | integration | unverifiable | ライセンスの記載は取得物（bz2 は本文の TSV だけ）にない。tatoeba.org の利用条件の確認（通信）が要る |
| "通信するのは `scripts/fetch-assets.sh`・`scripts/fetch-tatoeba.sh`（と cargo…）だけで、…実行コードは HTTP クライアント、ソケット、外部コマンドの呼び出しを使わない" | integration | verified | `grep -rn 'curl\|wget' src examples scripts/*.sh` は fetch-assets.sh:96 と fetch-tatoeba.sh:106 だけ（fetch-assets の git fetch :131 も同スクリプト）。check-privacy 検査 3 ok |
| "依存の sweet-engine には `simeji.rs`…があるが、呼び出し元は `Session` だけで、tacitype は `Session` を使わない" | integration | verified | sweet-engine 内の `crate::simeji::` 参照は session/conversion.rs:48,57,63 と session.rs のテストだけ。`grep -rn Session src examples` 該当なし |
| "`scripts/check-privacy.sh` が確かめるのは…検査 1〜5 の範囲に限る。…検査 5 が…（`simeji.rs` の `Command::new` 3 箇所を含む）…許可リストの箇所数と一致することを確かめる" | integration | verified | scripts/privacy-allowlist.tsv の `sweet-engine 0.8.6 src/simeji.rs exec_cmd 3`。sweet-ime crates/engine/src/simeji.rs:53,58,60 の 3 箇所。check-privacy 検査 5 ok |
| "sweet-ime はフォークせず、固定 commit のまま使っている" | integration | verified | Cargo.toml:19-20（git rev aff073b…）、`[patch` セクションなし |
| よくある失敗の表のメッセージ（`system.dict が見つかりません … scripts/fetch-assets.sh を実行してください`・`TACITYPE_ASSETS`・`rustc … is older than 1.88.0`・`fetch-assets: error: … has sha256 …`・`git status --porcelain が空ではありません`・`前処理の要約 … がありません`・`…許可リストと一致しません`・`Session・simeji … の参照があります`・`fetch-tatoeba: error: … has sha256 …, expected …`・`--out … is inside the repository working tree …`） | feature | verified | src/assets.rs:44,58、flake.nix:32、scripts/check-privacy.sh:99,163,282、scripts/fetch-tatoeba.sh:76,98,108、eval の実行メッセージ（上記） |
| "tacitype 自体のコードは MIT（`Cargo.toml`）。辞書とモデルはリポジトリに**同梱しない**" | config | verified | Cargo.toml:6。check-privacy 検査 2 ok |
| "sweet-ime commit `aff073b…`（v0.8.6）MIT" | integration | verified | Cargo.toml:19-20、sweet-ime Cargo.toml:6,8（version 0.8.6・license MIT） |
| "Mozc OSS 辞書 rev `1527a4cd…`…IPAdic（mecab-ipadic-2.7.0-20070801）のライセンスと沖縄辞書のライセンスを含む" | integration | verified | キャッシュの mozc-1527a4cd…/dictionary_oss/README.txt:5-11 |
| "SudachiDict 20261015 Apache-2.0" | integration | verified | キャッシュの sudachi-dictionary-20261015-core/LICENSE-2.0.txt |
| "sudachi.rs rev `5de0410…`（v0.7.0）Apache-2.0" | integration | verified | Cargo.toml:21、許可リストの `sudachi 0.7.0` |
| "zenz v3.1 xsmall HF commit `a728931c…`、small HF commit `344612e3…`" | integration | verified | 実行の出力のキャッシュ名 zenz-v3.1-xsmall-a728931c…・zenz-v3.1-small-344612e3… |
| "zenz v3.1 … CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、…/README.md）" | integration | unverifiable | 取得物（config.json・vocab.json・merges.txt・model.safetensors）にライセンス文書がない。固定 commit のモデルカードの閲覧（通信）が要る |
| "Tatoeba 日本語文…Wayback の 2026-11-05 のスナップショット、sha256 `2aa65d2d…`" | integration | verified | scripts/fetch-tatoeba.sh:35,37。`sha256sum ~/.cache/tacitype/corpus/tatoeba/jpn_sentences.tsv.bz2` が一致 |
| "plotters 0.3.7 MIT" | integration | verified | Cargo.toml:22（`=0.3.7`） |

## Doc: docs/calibration.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "再現: `cargo run --release --example calibrate -- samples --out out/calibration`（出力 `margins.csv`・`filtering.csv`・`timing.csv`・`summary.json`）" | command | verified | 実行 rc 0、`ls out/calibration` で 4 ファイル |
| "コーパス `samples/`（3 ファイル）、採用した文 / 除外した文 90 / 5、正解文節 480" | status | verified | summary.json の files 3・sentences 90・excluded_sentences 5・gold_bunsetsu 480 |
| "候補 n-best 10、`segment_candidates` k = 5"、CPU "AMD Ryzen 7 9800X3D…、AVX2 あり、FMA あり、threads 16" | config | verified | summary.json の engine_options と cpu |
| "各ステップを右の文脈 r = 0〜3 で判定した（固定なし、7064 行）" | status | verified | summary.json の margins.rows 7064、margins.csv は 7064 行 |
| margin の分布の表（r ごとの文節数・正解率・正解/誤りの n・分位点・∞） | status | verified | summary.json margins.per_right_context[r].first_eligible（r=0: 正解率 0.927、正解 n 431 p10 2.48 p50 6.50 ∞ 118、誤り n 25 p50 8.38 ∞ 10。r=3: 0.947、正解 n 221 p50 5.83、誤り n 8 p50 2.00 max 9.91） |
| AUC（r=0〜3: 0.641・0.687・0.791・0.817） | status | verified | margins.csv の較正集合（`right_context == right_avail`、各 480・397・328・245 行）で P(正解 margin > 誤り margin)（同値 0.5）を再計算 → 0.641・0.687・0.791・0.817 |
| 閾値の掃引の表と "r=3、t=3.0 の決定率は較正集合の 0.755、…上限は 3/185 = 0.0162" | status | verified | sweep_first_eligible_agree: r=3 t=3.0 decided 185・wrong 3・decided_rate 0.7551。合算 t=3.0: 293+246+185 = 724、14+8+3 = 25 |
| 後のステップの正解率（r=0: 0.912（1286）…r=3: 0.934（316））と第一候補に同じ区間がない頻度（6/1286・4/889・4/561・0/316） | status | verified | per_right_context[r].truncated_later.accuracy と truncated_judged・truncated_missing |
| 表記の絞り込みの表（判定 480 / 135、置き換え 0/135、崩れ 0、未決定の正解率 0.955（601）、決定 227 / 誤り 7） | status | verified | summary.json の filtering（judgments 480・judgments_with_decided 135・fallback_* 0・decided_surface_violations 0・undecided_accuracy_without_fallback 0.9551・undecided_without_fallback 601・decisions 227・decisions_wrong 7） |
| 未知語（48 / 7064、正解率 0.917 / 0.927、較正集合 245 のうち 1） | status | verified | summary.json の margins.unknown.all_rows と calibration_set |
| 同音語（gap 中央値 正解 2.72・誤り 1.45） | status | verified | summary.json の margins.homophone（gap_correct p50 2.719、gap_wrong の n 13） |
| 区切りの一致率（206 / 480、301 / 390、446 / 480） | status | verified | summary.json の margins.alignment |
| 再評価時間の表（xsmall p95 20.19 ms、small p95 70.33 ms など） | status | unverifiable | 再実行（負荷あり）で xsmall 平均 22.06・p95 36.35・max 94.77 ms、small 平均 85.02・p95 136.21・max 387.45 ms。時間は機械の負荷に依存する。以前の裁定 #6（accept-drift）で抑止 |
| "small の p95 は 50 ms の目安を超えるので、主設定のモデルは xsmall にする" | config | verified | 再実行でも small `p95_below_target: false`、xsmall `true`。config/default.toml:3 |
| 既定値の表（threshold_nats 3.0・strong_nats 1.39・model xsmall・hold 3・right_context 3・comma plain） | config | verified | config/default.toml:3,6-10 |

## Doc: docs/public-corpus.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "主設定（打鍵単位）と…文節単位（`--step bunsetsu`）で `tacitype eval` を走らせた…測定日 2026-11-28" | status | verified | キャッシュの keystroke.start `2026-11-28T10:46:34+09:00`、bunsetsu.start `2026-11-28T12:04:19+09:00`。run.json の step が keystroke・bunsetsu |
| "**学習効果は測っていない**（`learn` は走らせていない…）" | status | verified | キャッシュに learn の出力がない |
| "前処理 JSONL・ログ・誤確定一覧・eval の出力はリポジトリの外（`~/.cache/tacitype/corpus/tatoeba`）に置き、コミットしない" | config | verified | 出力はキャッシュにある。check-privacy 検査 2 ok（`git ls-files` に `*.jsonl`・out/ なし） |
| "ライセンス: CC BY 2.0 FR" | integration | unverifiable | 取得物にライセンスの記載がない。tatoeba.org の利用条件の確認（通信）が要る |
| "取得 URL（Wayback Machine の元バイト列）: `https://web.archive.org/web/20261105045833id_/…/jpn_sentences.tsv.bz2`" | integration | verified | scripts/fetch-tatoeba.sh:35 と一致 |
| "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | integration | unverifiable | scripts/fetch-tatoeba.sh:36 のコメントに同じ値があるだけ。取得元のヘッダーの確認（通信）が要る |
| "bz2 の sha256 は `scripts/fetch-tatoeba.sh` に固定した値と一致した" | integration | verified | `sha256sum` → 2aa65d2d…af373（scripts/fetch-tatoeba.sh:37 と一致）、3418173 バイト（:36 のコメントと一致） |
| 再現の手順（`cargo build` → `fetch-tatoeba.sh --out "$D"` → `prep` → `eval … --sweep-limit 500 --out "$D/eval-keystroke"` → `eval --step bunsetsu …`） | command | verified | fetch-tatoeba.sh の実行 rc 0、引数は src/cli.rs と一致、キャッシュに eval-keystroke・eval-bunsetsu の出力がある（全文の再実行は行わない） |
| "設定は `config/default.toml` のまま（閾値 3.0 nats・strong 1.39 nats・保留 3・右の文脈 3・読点 plain・xsmall）" | config | verified | 両方の run.json の config が config/default.toml と一致 |
| 要約の表の入力と前処理（text_sha256 9dc1d2ae…、lines 5000、split_sentences 5640、採用 5144、除外 496（すべて disallowed_char）、正解文節 26149） | status | verified | `sha256sum`・`wc -l` の tatoeba-jpn-5000.txt（9dc1d2ae…、5000）、prep/corpus.summary.json（sentences 5144・excluded_total 496）、exclusions.csv、metrics.csv の gold_bunsetsu 26149。5144 + 496 = 5640 |
| 要約の表の指標（早期確定 1730 / 2989、誤り 138 / 85、早期確定率 6.62 / 11.43、誤確定率 7.98 / 2.84、文末の正解率 79.64 / 85.75、確定遅れ 21.94・19・61、強制 93.38、mean_preedit_chars 15.00 / 16.26、reeval_p95_ms 119.41 / 66.09） | status | verified | eval-keystroke・eval-bunsetsu の metrics.csv の main 行と一致 |
| Wilson 95% 区間（6.79 – 9.35、2.31 – 3.50） | status | verified | 138/1730・85/2989 から再計算 → 6.791–9.349、2.306–3.503 |
| 実行の値（steps 222949 / 26149、main_elapsed_s 4135.0 / 545.3、elapsed_s 4665.1 / 666.9、max_rss_mb 892 / 472、out_size_mb 72 / 29、sweep 500 / 500） | status | verified | run.json、keystroke.time・bunsetsu.time の Maximum resident set size 891944・471800 kB、`du -sh` 72M・29M |
| "誤確定率は ÷ 早期確定数。÷ 全正解文節数では打鍵単位 0.53%、文節単位 0.33%" | status | verified | metrics.csv の misdecision_rate_all 0.005277・0.003251 |
| 結論（どちらも区間の上限が 0.5% 以上で「0.5% 未満とは言えない」） | status | verified | 上の Wilson 区間の上限 9.35%・3.50% |
| "悪化の主な原因は…決定の約 6 割が正解の区切りでない位置で終わる。evidence-pitfalls.md" | status | verified | .project/archive/002-keystroke-sim-public-corpus/research/evidence-pitfalls.md:38,97（59.6 %）。文書はパスなしで名前だけを引く（いまは archive の中にある） |
| 再評価時間 p95 119.41 ms と preedit のかな文字数ごとの表（5 以下 24497・3.44・7.28、6〜10 25197・5.80・12.79、11〜20 48697・14.57・41.96、21 以上 28758・91.12・287.88） | status | verified | eval-keystroke/steps.jsonl の judged 行を preedit_chars で分けて再計算（件数だけを出力）→ 件数と平均は一致、p95 は 7.28・12.79・41.95・287.88（11〜20 だけ 0.01 ms の丸め差） |
| "測定後の `tacitype bench --model xsmall` は `Zenz::score` 1 回の平均 3.089 ms で、README 値 3.4 ms との比は 0.91" | status | verified | キャッシュの bench/bench.csv: score_mean_ms 3.0890、ratio 0.9085 |
| "打鍵単位の実行の大半の間、別の重い処理（…CPU 約 640%）が同じ機械で動いていた" | status | unverifiable | 過去の機械の状態で、記録が残っていない。壁時計 1:17:45・11:07 は keystroke.time・bunsetsu.time と一致 |
| "主設定は早期確定 600 件以上が既定の 5000 行（採用 5144 文）で得られたので、行数は増やしていない" | status | verified | metrics.csv の early_flushed 1730、lines 5000 |
| 比較の掃引の表（閾値 2.0〜8.0、保留数 1〜3、右の文脈 0・1・3、読点 plain・period の早期確定・誤確定・誤確定率） | status | verified | eval-keystroke の tradeoff.csv・hold.csv・right-context.csv・comma.csv の各行と一致 |
| "先頭 500 文の正解文節に対する早期確定率は 3.0 で 7.79%、6.0 で 4.80%、8.0 で 2.85%"、"既定設定（3.66%）は全文の主設定（7.98%）より低く" | status | verified | tradeoff.csv の early_commit_rate 0.07795・0.04800・0.02852、misdecision_rate 0.03659 |
| "保留を正解文節・判定の回数・打鍵の数で数えると誤確定率が 8.6 %・8.7 %・10.2 % と違った（evidence-pitfalls.md）" | status | verified | .project/archive/002-keystroke-sim-public-corpus/research/evidence-pitfalls.md:33,54 |
| "E2 の場面…は実データで 0 件。…このコーパスでは `xtu` で終わる文節が 12、子音で終わる文節が 0" | status | verified | prep/corpus.jsonl の文節の keys をスクリプトで数えた → `xtu` 終わり 12、n 以外の子音で終わる文節 0（`n` 終わり 125 は「ん」の綴り） |
| "出力の大きさは打鍵単位 72 MB・文節単位 29 MB…最大常駐メモリは 892 MB・472 MB" | status | verified | `du -sh` と GNU time の記録（上と同じ） |

## Doc: docs/sweet-ime-gaps.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "対象は sweet-ime commit `aff073b…`（v0.8.6）の `sweet-engine`・`sweet-zenz`（Git 依存）と `sweet-dictc`（取得手順で `cargo install`）" | integration | verified | Cargo.toml:19-20、scripts/fetch-assets.sh:172-173 |
| "**なし。sweet-ime はフォークしていない。**" | integration | verified | Cargo.toml:19-20 は upstream の git rev、`[patch` なし |
| "`boundaries`…は区切りの位置だけを固定し…（`crates/engine/src/converter/lattice.rs` L982–1047）" | integration | verified | sweet-ime crates/engine/src/converter/lattice.rs:982-985（`convert` の説明と定義、`convert_pool` へ委譲）〜:1047 |
| "決定済み文節の終わりまでの区切りを `boundaries` で固定し…置き換えた候補を作る（`src/engine/logic.rs` の `constrain`・`replace_decided`）" | feature | verified | src/engine/logic.rs:107,153。tests/engine_logic.rs ok |
| 頻度（決定済み区間がある判定 135 件で置き換え 0 / 135、残り候補 最少 3・中央値 8、崩れ 0 件） | status | verified | calibrate 再実行の summary.json filtering（docs/calibration.md の行と同じ） |
| "`Zenz::score(prompt, candidates) -> Vec<f32>`…`score_candidates(…, relative)` は非公開（`crates/zenz/src/lib.rs` L176–294）" | integration | verified | sweet-ime crates/zenz/src/lib.rs:172（`pub fn score`）、:176（`fn score_candidates`、pub なし）〜:294 |
| "**同じプロンプトで `score` を 2 回呼ぶ**" | feature | verified | src/engine/mod.rs:242,257（同じ `prompt` で `self.score`） |
| "3 つのクレートには `[features]` がなく" | integration | verified | sweet-ime crates/engine・zenz・dictc の Cargo.toml で `features` の出現 0 |
| "切れるのは実行時の `Converter::configure(rerank, learning)` と `set_english_words(on, katakana)` だけ（`converter.rs` L200–203・L214–217、`converter/extras.rs` L539・L610・L769）" | integration | verified | sweet-ime crates/engine/src/converter.rs:200-203（set_english_words）・:214-217（configure）、extras.rs:539,610,769 がいずれも `english_words_enabled()` の分岐 |
| "初期化で `configure(false, false)`…と `set_english_words(false, false)`…を呼ぶ（`src/engine/mod.rs`、`src/bench.rs`）" | feature | verified | src/engine/mod.rs:142-143、src/bench.rs:305-306 |
| "`Converter::convert` には左文脈の引数がない。…左文脈は `Zenz::prompt(読み, 左文脈)` で zenz の採点にだけ渡している" | integration | verified | lattice.rs:985（`convert(text, boundaries, n)`）、zenz/src/lib.rs:82（`prompt(reading, left_context)`）、src/engine/mod.rs:413 |
| "`simeji.rs` は外部の `curl` コマンドで…問い合わせる。呼び出し元は `Session`（`session/conversion.rs` L48–63）だけで、tacitype は `Session` を使わない" | integration | verified | sweet-ime crates/engine/src/simeji.rs:53,58,60、session/conversion.rs:48-63。`grep -rn Session src examples` 該当なし |
| "`scripts/check-privacy.sh` が確かめるのは次の範囲に限る:…（検査 3）…（検査 4）…（検査 5。この `simeji.rs` の `Command::new` 3 箇所も許可リストの 1 行）。…静的な照合なので…拾えず" | integration | verified | scripts/check-privacy.sh:18-46,154,161,173-182,242-282、scripts/privacy-allowlist.tsv の sweet-engine 行。実行 rc 0 |
| "`ZenzReranker`・`convert_best`・`with_reranker`・`Session`・`learn`・`with_history` は呼ばない。履歴学習は tacitype の中だけで行う（`src/learn/mod.rs`）" | integration | verified | `grep -rnE 'Session\|ZenzReranker\|convert_best\|with_reranker\|with_history\|\.learn\(' src examples` はコメント（src/bench.rs:8）のみ。src/learn/mod.rs:19 |
| "sweet-zenz の推論は自前の rayon プールを使い、`RAYON_NUM_THREADS` が効かない" | integration | verified | sweet-ime crates/zenz/src/kernels.rs:7-17 |
| "かなからローマ字への逆変換はない（`romaji::Table` はローマ字→かなの向きだけ）。…`Table::to_hiragana` で往復を確かめている（`src/corpus/romaji.rs`）" | feature | verified | src/corpus/romaji.rs:4,156-157。tests/prep_romaji.rs ok |
| "`sweet-dictc` はライブラリではなく実行ファイルなので、…`cargo install --git … --rev aff073b… sweet-dictc`…" | integration | verified | sweet-ime crates/dictc/src は main.rs と sudachi.rs・TSV（lib.rs なし）。scripts/fetch-assets.sh:172-173 |

## Descriptive docs

<!-- Every inventoried doc with no testable claims, one path per line.
     The union of this list and the Doc section paths must equal the frozen
     inventory exactly. -->

（なし。目録の 4 件はすべて検証できる記述を含む。）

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
| 10 | accept-drift | 推奨どおり | n/a (accept-drift) |
| 11 | fix-doc | 推奨どおり | T005 |
| 12 | fix-doc | 推奨どおり | T005 |
| 13 | accept-drift | 推奨どおり | n/a (accept-drift) |
| 14 | accept-drift | 推奨どおり | n/a (accept-drift) |
| 15 | accept-drift | 推奨どおり | n/a (accept-drift) |
| 16 | accept-drift | 推奨どおり | n/a (accept-drift) |
| 17 | accept-drift | 推奨どおり | n/a (accept-drift) |

## Remediation queue

<!-- Every non-verified claim, classified. The user rules on this queue;
     the auditor never fixes anything.
     Numbers are unique and strictly increasing, not necessarily contiguous.
     A persisting row keeps its number; a new row takes a number above every
     prior queue number and every User rulings Queue #. Never reuse a retired
     number: a ruling stays bound to the item it was made for. -->

#1・#2・#6 は以前の監査（archive 002）で accept-drift と裁定された項目で、元の番号のまま載せる。ほかの以前の番号（3〜5・7〜9）は使わない。

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002 の User rulings）。記述が変わらない限り新しい裁定は要らない |
| 2 | README.md | "**初回は時間がかかる**（…数分〜十数分）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002 の User rulings）。記述が変わらない限り新しい裁定は要らない |
| 6 | docs/calibration.md | 再評価時間の表（xsmall p95 20.19 ms、small p95 70.33 ms など） | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002 の User rulings）。記述が変わらない限り新しい裁定は要らない |
| 10 | README.md | "サンプルでは、`eval` が xsmall で 2〜3 分かかる（…文節単位の `--step bunsetsu` なら 1 分前後）" | unverifiable | NEEDS-USER | 無負荷の機械で測り直すか、負荷に依存する目安として受け入れる（accept-drift）。今回は負荷ありで 223.8 秒 |
| 11 | README.md | "CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される" | aspirational | fix-doc | CSV の `threads` は `available_parallelism` で、sweet-zenz の推論プールは最大 8 本に切られる旨を書く（または記録を推論プールの本数に合わせる fix-code） |
| 12 | README.md | "所要時間の目安（見込み、xsmall）は、主設定 5000 行で 20 分前後、掃引（既定の先頭 500 文）で約 10 分、メモリ約 1 GB" | stale | NEEDS-USER | docs/public-corpus.md の実測（主設定 4135 秒・負荷あり、掃引 約 530 秒、892 MB）に合わせて書き直すか、無負荷で測り直してから目安を決める |
| 13 | README.md | "出典: Tatoeba…、ライセンス CC BY 2.0 FR" | unverifiable | NEEDS-USER | 通信できる環境で tatoeba.org の利用条件を確かめる |
| 14 | README.md | "zenz v3.1 … CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、…/README.md）" | unverifiable | NEEDS-USER | 通信できる環境で固定 commit のモデルカードを確かめる |
| 15 | docs/public-corpus.md | "ライセンス: CC BY 2.0 FR" | unverifiable | NEEDS-USER | #13 と同じ確認 |
| 16 | docs/public-corpus.md | "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | unverifiable | NEEDS-USER | 通信できる環境で取得元のヘッダーを確かめるか、取得時の記録として受け入れる（accept-drift） |
| 17 | docs/public-corpus.md | "打鍵単位の実行の大半の間、別の重い処理（…CPU 約 640%）が同じ機械で動いていた" | unverifiable | NEEDS-USER | 測定時の観察の記録として受け入れる（accept-drift）か、無負荷で測り直して所要時間と再評価時間を書き換える |
