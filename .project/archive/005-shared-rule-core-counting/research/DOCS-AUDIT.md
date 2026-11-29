# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Audited: 2026-11-29
Audited HEAD: d27ddb12adbcc0a6e47ba74565eef814041ebbf3
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 163 |
| stale | 1 |
| aspirational | 0 |
| unverifiable | 15 |
| descriptive docs (no testable claims) | 0 |

Worst drift: README.md の「サンプルで一通り動かす」は samples の `eval` を xsmall で「2〜3 分」、文節単位の `--step bunsetsu` を「1 分前後」とするが、今回の実測（1 分平均負荷 5〜9.5）では打鍵単位が全体 83.7 秒、文節単位が全体 23.5 秒で、どちらも目安を下回る（#10、fix-doc の裁定済みで未計画）。

差分の扱い: 前回の監査（Audited HEAD ee34e31a814d5c133dec673063de1b8b3bfb0def、HEAD の祖先）から HEAD までの変更は `.project/` だけで、目録の 4 文書と、根拠に挙げたコード・スクリプト・設定はどれも変わっていない（`git diff --stat ee34e31 d27ddb1 -- . ':!.project'` は空）。そこで、コマンドでない verified の行（148 行）は根拠の前に `unchanged: ` を付けて引き継いだ。コマンドの行（15 行）と verified でない行（16 行）は今回確かめ直した。

検証の方法: プロジェクトのコマンドはすべて、ブリーフで指定された検証用サイドカー（`verify/inspect-docs`、HEAD d27ddb1、開始時の作業ツリー clean）で `CARGO_NET_OFFLINE=true nix develop -c …` として実行した（通信なし）。資産キャッシュ `~/.cache/tacitype`（`corpus/` を除く）は取得済み。実行したもの: `scripts/check-docs.sh`（`check-docs: ok`）、`scripts/fetch-assets.sh` を 2 回（rc 0、2 回目は 17 行すべて `ok (cached)`）、`cargo build --locked --release`（rc 0）、`rustc --version`（1.95.0）、`tacitype` と bench・prep・sim・eval・learn の `--help`（rc 0）、`tacitype prep`（引数なし、rc 2）、`tacitype eval --corpus /nonexistent/x.jsonl`（rc 1、`前処理の要約 … がありません`）、`tacitype sim --rule nope`（rc 2、`[possible values: m003, m002]`）、`scripts/sample-run.sh`（rc 0、壁時計 約 2 分 17 秒）、samples での `tacitype eval --step bunsetsu --out out/bun` と `tacitype eval --right-reading completed --out out/rrc`（rc 0）、`tacitype bench --model xsmall`（rc 0、平均 2.670 ms、比 0.785）、`cargo run --locked --release --example calibrate -- samples --out out/calibration`（rc 0）、`scripts/fetch-tatoeba.sh --out out/tt --input /nonexistent.bz2`（rc 1、`--out … is inside the repository working tree …`、`out/tt` は作られない）、`cargo test --locked --release --test fetch_tatoeba`（8 passed・0 failed）、`scripts/check-privacy.sh`（rc 0、すべて ok）。開始時の 1 分平均負荷は 2.09 だったが、途中で別の処理が加わり 5.08 → 9.46 → 15.16 まで上がったので、時間の値は負荷ありの値として読む。

ユーザーの制約により、公開例文のキャッシュ（`~/.cache/tacitype/corpus`）は開かず、sha256 も取らず、Tatoeba の測定も再実行していない。Tatoeba の集計値は、前回と同じく M003 のコミット済みの測定記録（`.project/archive/003-flush-time-decision-rule/`）で確かめた行を引き継いだ。archive 004 に加わった記録（`research/evidence-codebase.md`）は docs/public-corpus.md を出典として値を写したものなので、unverifiable の行の一次記録にはならない。例文・本文は一切引用しない。

以前の裁定（archive 002 の #1・#2・#6、archive 003 の #13〜#17、前回の監査の #10（fix-doc）・#18〜#24（accept-drift））は元の番号のまま修正の列に載せる。今回、新しい非 verified の項目はない。

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "開発環境はすべて `flake.nix` の devShell にある（rustc 1.88 以上・cargo・clippy・rustfmt・curl・git・unzip）" | config | verified | unchanged: flake.nix:17-23 の packages、shellHook の 1.88.0 判定 flake.nix:30-32。`rustc --version` → 1.95.0 |
| "x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）" | feature | unverifiable | 再確認: 計測機は AVX2・FMA あり（bench 出力「AVX2: あり  FMA: あり」）。AVX2/FMA のない機械での実行が要る（README.md:48）。裁定 #1（accept-drift） |
| "空きディスク: 辞書とモデルのキャッシュに 2 GB 余り（既定 `~/.cache/tacitype`）" | config | verified | unchanged: `du -sh --exclude=corpus ~/.cache/tacitype` → 2.1G。既定パス scripts/fetch-assets.sh:12 |
| "`scripts/fetch-assets.sh` 引数なし。…`${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}` に取得して sha256 を照合し、`assets/` の下にリンクを張る" | command | verified | scripts/fetch-assets.sh:12。サイドカーで 2 回実行し rc 0、`fetch-assets: assets ready in …/assets (cache: /home/yuta/.cache/tacitype)` |
| "取得するもの: Mozc の `src/data/dictionary_oss`（sparse checkout）、SudachiDict の raw 語彙（small・core・notcore）、解析辞書（core）、zenz v3.1 xsmall・small。`sweet-dictc` を…固定 commit から `cargo install`" | integration | verified | unchanged: scripts/fetch-assets.sh:128-133（sparse checkout）、:172-173（`cargo install --git … --rev`）。キャッシュに mozc-1527a4cd…・sudachidict-raw-20261015・sudachi-dictionary-20261015-core・zenz 2 種・sweet-dictc-aff073b… がある |
| "**初回は時間がかかる**（…数分〜十数分）" | status | unverifiable | 再確認: キャッシュ取得済みのため初回の所要時間は測れない（README.md:73）。裁定 #2（accept-drift） |
| "進捗は標準エラーに `fetch-assets: fetching …`・`installing sweet-dictc …`・`building system.dict …` の形で出る" | feature | verified | unchanged: scripts/fetch-assets.sh の `log`（stderr）と fetching（:96 付近）・installing（:171 付近）・building（:184 付近）の行 |
| "何度実行しても同じ結果になり、2 回目以降は取得しない（`fetch-assets: ok (cached) …`）" | feature | verified | unchanged: 2 回目の実行の stderr に `ok (cached)` 17 行、rc 0 |
| "sha256 が合わなければ非 0 で終わり、途中のファイルを残さない" | feature | verified | unchanged: scripts/fetch-assets.sh:90-96（一時ディレクトリへ取得し照合後にだけ rename、`die` で exit 1） |
| 背景: "preedit の各文節は、判定のたびに preedit 全体の変換で表記が決まり直す。…流すまでは表記も区切りも変わってよい" | feature | verified | unchanged: src/sim/mod.rs:15-17（固定なし）、:595（`fixed: &[]`）、:604-617（応答ごとに表記を更新） |
| 背景: "いちばん左の文節は、同じ判定で…右に読みが入りきった正解文節が `hold` 個（既定 3）以上…確信が閾値以上で、下書きと zenz が一致し、有効な保留条件に当たらないときだけ…流れる。…欠ければ…右の文節も流れない。…左から続けば、同じ判定でまとめて流れる。流した文字列は以後変わらない" | feature | verified | unchanged: src/sim/mod.rs:651-686（条件）、:700-713（左から順に、満たさない文節で break）、:323-330（`right_done`）、:332-344（`left.push_str`）。samples の `out/eval/steps.jsonl` の flushes 564 件のうち強制でない 86 件で `right_done >= 3 && margin >= 3.0 or "inf"` に反するもの 0 |
| 背景: "決定の判定には、流し済みの文字列を左の文脈として文頭から（段落の切れ目まで）渡す。ただし sweet-zenz の内部で直近 40 文字に切り詰められる" | integration | verified | unchanged: src/sim/mod.rs:341（流した表記を `left` に足す）、:44-49（段落末・context_break で消す）。sweet-ime crates/zenz/src/lib.rs:25（`MAX_CONTEXT_CHARS = 40`）、:82-96（`prompt` が直近 40 文字だけを使う） |
| 背景: "句点類の後は preedit の保留をすべて決定して次の入力で流し、段落末では全部流して左の文脈を消す…長さ・文字数・文節数・時間を理由に…流れることはない" | feature | verified | unchanged: src/sim/mod.rs:27-28、:689-699（句点類で全決定）。強制の流しは `ForceReason` の period・comma・paragraph 系だけ。tests/sim_flush_rule.rs ok |
| "M002 の規則…は、設定ファイルの `rule = "m002"` か CLI の `--rule m002` で選べる" | config | verified | unchanged: src/sim/config.rs:32-42（`Rule::{M003(default), M002}`）、src/cli.rs:67-69。`sim --rule nope` → `[possible values: m003, m002]` rc 2 |
| "打鍵の再現は、既定では打鍵単位で進む。…読みが変わらない打鍵も 1 ステップとして記録するが、判定はしない（`steps.jsonl` の `judged` が `false`）" | feature | verified | unchanged: config/default.toml:2（`step = "keystroke"`）。samples の out/eval/steps.jsonl は 3773 行のうち judged 2153 |
| "M001 の進め方…は `step = "bunsetsu"` か `--step bunsetsu` で選べる。…M001 方式…をそのまま再現するには `--step bunsetsu --rule m002`" | config | verified | unchanged: src/cli.rs:64-66,89-91,117-119。tests/sim_bunsetsu_compat.rs（`--rule m002` で fixtures/m001-samples-metrics.csv と比較、include-ignored 実行）ok |
| "下のブロックは `scripts/sample-run.sh` がそのまま取り出して実行する" | command | verified | scripts/sample-run.sh:19-29（README の sample-run:begin〜end を取り出して実行）。`scripts/sample-run.sh` rc 0 |
| "`scripts/sample-run.sh` は…`out/sim/`・`out/eval/`・`out/learn/` の出力一式…が空でないことを確かめる。欠けていれば非 0" | command | verified | scripts/sample-run.sh:31-50。実行 → `sample-run: ok — sim・eval・learn の出力 22 件がそろいました` |
| "サンプルでは、`eval` が xsmall で 2〜3 分かかる（…文節単位の `--step bunsetsu` なら 1 分前後）" | status | stale | 打鍵単位: sample-run の eval `所要時間: 全体 83.7 秒 / 主設定 37.1 秒`（1 分平均負荷 5.08→9.46 の下）。文節単位（既定 rule m003）: `eval --step bunsetsu` `全体 23.5 秒 / 主設定 7.7 秒`（負荷 9.46）。前回（負荷 15）は 125.5 秒・34.1 秒。負荷が下がると打鍵単位も「2〜3 分」を下回り、文節単位は「1 分前後」の半分以下（README.md:101-102） |
| "比較用の設定点（最大 26）" | feature | verified | unchanged: samples の eval の stderr: tradeoff 17・hold 3・comma 2・right-context 4 = 26（ほかに下書きのみの区切り） |
| "ディレクトリはファイル名の昇順、ファイル内は先頭から読む" | feature | verified | unchanged: src/corpus/mod.rs:137（バイト順に sort） |
| "`CORPUS` には絶対パスを渡す…出力は…リポジトリの `out/` に書かれ、`out/` は .gitignore の対象" | config | verified | unchanged: .gitignore の `/out`。sample-run 後の check-privacy `ok git status --porcelain は空` |
| "`scripts/check-privacy.sh` … 次の 5 つを確かめ、どれかに当たれば非 0（`check-privacy: ok …`／`NG …`、最後に `すべて ok` か `失敗`）" | command | verified | 実行 rc 0、6 行の `check-privacy: ok …` と `check-privacy: すべて ok`（検査 5 は許可リストと一致 11 件） |
| "1. `tree` — `git status --porcelain` が空。2. `index` — `git ls-files` に…（`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl`）・`assets/`・`out/` のファイルがない" | feature | verified | unchanged: scripts/check-privacy.sh:84-88,95-102,127-137。実行の検査 1・2 が ok |
| "3. `code` — `src/`・`examples/` に `std::net`・`TcpStream`・`UdpSocket`・HTTP クライアント…・`Command::new` がなく、`Session`・`simeji` の参照もない（`//` で始まるコメント行は数えない）" | feature | verified | unchanged: scripts/check-privacy.sh:154,161。`grep -rnE 'Session\|ZenzReranker\|…' src examples` はコメント src/bench.rs:8 だけ |
| "4. `crates` — `cargo tree --locked -e normal` にネットワーク系のクレート（reqwest・ureq・hyper・curl・isahc）がない" | feature | verified | unchanged: scripts/check-privacy.sh:173-182。実行 `ok 依存の木に reqwest・ureq・hyper・curl・isahc はない` |
| "5. `deps` — …外部コマンドの起動…・ソケット通信・動的ロード…の箇所をファイルごとに数え、許可リスト `scripts/privacy-allowlist.tsv` と照合する。完全一致でなければ落ち、差分を表示する" | feature | verified | unchanged: scripts/check-privacy.sh:25-38,228-282。実行 `ok … 許可リストと一致（11 件）`。tests/check_privacy.rs ok |
| "検査 5 は…静的な照合なので…拾えない。…`CHECK_PRIVACY_ONLY=code,deps` のように一部の検査だけを走らせられる" | config | verified | unchanged: scripts/check-privacy.sh:40-49,66-72 |
| "`tacitype <コマンド> --help` で引数の一覧が出る" | command | verified | `tacitype --help` と bench・prep・sim・eval・learn の `--help` がすべて rc 0 |
| "`tacitype bench [--model xsmall\|small]... [--laps 3] [--out out/bench/bench.csv] [--fail-on-slow]`、`--model` を省くと両方を測る" | command | verified | src/cli.rs:25-39（`--model` は Vec で省略時は両方、`--laps` 既定 3、`--out` 既定 out/bench/bench.csv、`--fail-on-slow`）。`bench --help` rc 0 |
| "固定の計測用読み（`data/bench-readings.txt`、自作 24 件）ごとに `convert(読み, &[], 5)` の 5 候補を `Zenz::score` で 1 回採点" | feature | verified | unchanged: bench 出力「計測: 読み 24 件 × 3 周、候補 convert(読み, &[], 5)」（72 回） |
| "sweet-ime README の値（xsmall 3.4 ms、small 12.4 ms）との比…を表示して `out/bench/bench.csv` に書く" | feature | verified | unchanged: src/assets.rs:28-29。bench 出力「README 値: 3.4 ms 比（計測平均 / README 値）: 1.502」「記録: out/bench/bench.csv」 |
| "比が 2.0 以上のモデルがあると警告を出し、`--fail-on-slow` 付きなら終了コード 3" | feature | verified | unchanged: src/bench.rs:26,79-80、src/cli.rs:37-39。tests/bench_ratio.rs ok |
| "sweet-zenz の推論プールに `RAYON_NUM_THREADS` は効かない" | integration | verified | unchanged: sweet-ime crates/zenz/src/kernels.rs:7-17（自前の `ThreadPoolBuilder` に `num_threads(n)`） |
| "CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される。ただし CSV の `threads` は `std::thread::available_parallelism` の値…推論プールは同じ値を 1〜8 に切り詰めた本数で作られる（…`.clamp(1, 8)`）。…16 論理 CPU の機械では `threads` は 16 で、推論プールは 8 本" | feature | verified | unchanged: src/bench.rs:58（`available_parallelism`）、out/bench/bench.csv の `avx2,fma,threads,cpu` = `true,true,16,AMD Ryzen 7 9800X3D…`、kernels.rs:10-12（`.clamp(1, 8)`）。以前の #11 は T005 で解消 |
| "`tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]`、出力は `out/prep/corpus.jsonl` と要約 `out/prep/corpus.summary.json`" | command | verified | src/cli.rs:41-51（inputs required、`--out`・`--romaji` の既定値）。sample-run の prep が out/prep/ に出力 |
| "かな・漢字・長音符・々・和文の句読点と括弧類以外…を含む文は文ごと除外して理由別に数える" | feature | verified | unchanged: sample-run の prep 出力「除外した文: 5 / disallowed_char: 5」。tests/prep_filter.rs ok |
| "入力がなければ使い方を出して非 0" | command | verified | `tacitype prep` → `Usage: tacitype prep <INPUTS>...`（必須引数なし）rc 2 |
| "`tacitype sim [--corpus …] [--config …] [--model xsmall\|small] [--step keystroke\|bunsetsu] [--rule m003\|m002] [--right-reading preedit\|completed] [--romaji …] [--out out/sim]` … `log.jsonl`・`gold.jsonl`・`steps.jsonl`・`run.json` を書く" | command | verified | src/cli.rs:53-77（corpus・config・model・out・step・rule・right_reading・romaji）。`sim --help` rc 0。sample-run が out/sim/ の 4 ファイルを確認 |
| "`--step bunsetsu` では…各ステップで規則を適用する（新規則では、いま足した文節も入りきった正解文節に数える）" | feature | verified | unchanged: src/sim/mod.rs:830（文節単位では `gold_done = bi + 1`） |
| "`--step` は…`step` を、`--rule` は `rule` を、`--right-reading` は `right_reading` を、`--model` は `model` を上書きする。…`--right-reading` は…`preedit`（既定…）か `completed`（入りきった最後の正解文節の終わりまで）" | config | verified | unchanged: src/eval/mod.rs:211-219・src/learn/mod.rs:155-163 の上書き、src/sim/mod.rs:586-594（cut の計算）、src/sim/config.rs:45-52（`#[default] Preedit`）。samples の `--right-reading completed` の run.json `right_reading: completed` |
| "打鍵単位の `steps.jsonl` は 1 行 1 打鍵…各行は `step`・`sentence`・`key`・`kana`・`pending`・`judged`・`preedit_chars`・`preedit_keys`・`elapsed_us`・`memo` を持つ。`gold.jsonl` の各行には…`complete_step`…`chars_flushed_step` が加わる" | feature | verified | unchanged: samples の out/eval/steps.jsonl の 1 行目のキー集合が列挙と一致、gold.jsonl に complete_step・chars_flushed_step |
| "文節単位の `steps.jsonl`・`gold.jsonl` は M001 の形のまま" | feature | verified | unchanged: tests/sim_bunsetsu_compat.rs（include-ignored 実行）ok |
| "新規則（`rule = "m003"`）の `steps.jsonl` では、流しのあった行にだけ `flushes`…`start`・`end`・`right_done`・`margin`（…+∞ のときは文字列 `"inf"`…`null`）・`forced`…`--rule m002` の行には `flushes` は現れない" | feature | verified | unchanged: src/sim/mod.rs:181-220（`FlushRecord`、`margin_json`）、:251-255（`skip_serializing_if`）。samples の flushes 564 件はすべて 5 キー。FINAL.md（archive 003）が `--rule m002` で flushes 0 行を観察 |
| "`tacitype eval [...] [--sweep-limit 500] [--out out/eval]`、`--sweep-limit N`（既定 500、1 以上）で…先頭 N 文だけで回す" | command | verified | src/cli.rs:101-103（`default_value_t = 500`、`range(1..)`）。samples の eval 出力 `掃引: 先頭 90 文（上限 500）` |
| "進捗 `eval: main 100/5000 文` が 100 文ごとと最後に標準エラーに出る" | feature | verified | unchanged: サンプルの stderr に `eval: main 90/90 文` |
| "標準出力の要約には主設定の指標表、誤確定率の 95% 区間（`誤確定率の 95% 区間（Wilson）: … – …`…）、所要時間、`掃引: 先頭 {文数} 文（上限 {N}）` の行が出る" | feature | verified | unchanged: サンプルの出力「誤確定率の 95% 区間（Wilson）: 0.23% – 7.00%」「所要時間: 全体 125.5 秒 / 主設定 40.1 秒」「掃引: 先頭 90 文（上限 500）」 |
| "`--out` に次を書く" の表（metrics.csv…right-context.csv/svg） | feature | verified | unchanged: サンプル実行後の `ls out/eval` に表の 17 ファイル |
| "打鍵単位では M001 の列の後に `step`…`lag_keys_mean`・`lag_keys_median`・`lag_keys_p95`・`forced_flush_share`・`mean_preedit_kana`・`mean_preedit_keys` を足す" | feature | verified | unchanged: src/eval/metrics.rs:60（METRICS_HEADER_KEYSTROKE）、out/eval/metrics.csv のヘッダ末尾 8 列が一致 |
| "`run.json` … sim と同じキーに、`elapsed_s`・`main_elapsed_s` と…`sweep`（`limit`・`sentences`）を足したもの" | feature | verified | unchanged: out/eval/run.json のキー config・cpu・elapsed_s・main_elapsed_s・model・sentences・steps・sweep |
| "`hold.csv` … 新規則では…`detected_in_grace` は 0（流れた誤りはすべて `undetected_after_grace`）" | feature | verified | unchanged: samples の out/eval/hold.csv: hold 1・2・3 で detected_in_grace 0、undetected_after_grace = early_wrong（6・2・1） |
| "確定遅れ打鍵数は…`chars_flushed_step - complete_step`。…打鍵単位の `mean_preedit_chars`・`reeval_p95_ms` は判定した打鍵だけで数え…分母が 0 の指標は空欄" | feature | verified | unchanged: src/eval/metrics.rs:44,159。tests/eval_keystroke_metrics.rs ok |
| "主設定の `metrics.csv` と `run.json` は最後に一時名から改名して書く。途中で止めた実行では…書かれず、前回の実行のものが…残る" | feature | verified | unchanged: src/output.rs:4-5,37-50（`.<name>.tmp` → sync_all → rename）。tests/eval_atomic.rs ok |
| "前処理の要約（`corpus.summary.json`）がなければ非 0 で止まる。設定点ごとの進捗（例 `eval: tradeoff 7/17`）が標準エラーに出る" | feature | verified | unchanged: `eval --corpus /nonexistent/x.jsonl` → 「前処理の要約 /nonexistent/x.summary.json がありません…」rc 1。sample-run の stderr に `eval: tradeoff 7/17` |
| "打鍵単位は文節単位の数倍（サンプルで判定回数が約 4.5 倍）かかり、small は xsmall の数倍遅い" | status | verified | unchanged: 判定 2153 ÷ 正解文節 480 = 4.49。calibrate の timing: small 平均 83.79 ms、xsmall 20.81 ms（約 4 倍） |
| "`tacitype learn` … 前半…で危険語と即決定語の集合を作り、後半の文だけで…比べる。…`compare.csv`（`learn_off`・`learn_on` の 2 行…）と `sets.json`（分割位置・件数・危険語・即決定語）" | feature | verified | unchanged: src/cli.rs:107-130。out/learn/compare.csv は learn_off・learn_on の 2 行、sets.json のキーは split_after_index・first_half_sentences・second_half_sentences・risky・instant |
| "新規則では、文節が流しの条件を満たして流れた判定を決定とみなして即決定語を数える。即決定語は閾値と同音語保留を飛ばすが、…`hold` 個以上という流す条件は他の文節と同じ" | feature | verified | unchanged: src/sim/mod.rs:709-711（流す判定で `decided = Some(t)`）、:656-661（instant は閾値・同音語を飛ばす）、:705（`right_done < hold` は instant でも break） |
| "設定ファイルは `config/default.toml`（進め方 `step`…、規則 `rule`、…`right_reading`、…`threshold_nats`、`strong_nats`、…`hold`、…`right_context`、…`comma`、保留条件 4 種の ON/OFF、候補数、学習のしきい値、モデル）" | config | verified | unchanged: config/default.toml:2-25 |
| "`rule`（トップレベル）: `"m003"`（既定…）か `"m002"`…。CLI の `--rule` で上書きする" | config | verified | unchanged: config/default.toml:3、src/sim/config.rs:96-98 |
| "`right_reading`（トップレベル）…既定は Tatoeba の部分集合で両方を測って決めた（両案の Wilson 区間が重なったので速い `preedit`…）。`rule = "m002"` では使わない" | config | verified | unchanged: config/default.toml:4、src/sim/config.rs:45-52,99-102。archive 003 tasks/T003 Log（Wilson 0.64–4.16 % と 0.72–4.64 % が重なる → preedit）。M002 の経路 `judge_and_apply` は `cut: None`（src/sim/mod.rs:440） |
| "`hold`: 新規則では、流す文節より右に要る、読みが入りきった正解文節の数（既定 3）。`rule = "m002"` では、決定のあと流すまでに入る正解文節の数" | config | verified | unchanged: config/default.toml:10、src/sim/mod.rs:705（m003）、:554（m002 の `clock - tr.since >= hold`） |
| "`right_context`: 新規則では判定の読みに使わない…値は同音語保留の式と `rule = "m002"` の決定で使い、`metrics.csv` の列には設定値がそのまま出る" | config | verified | unchanged: src/engine/mod.rs:49-56（`cut: Some(c)` のとき right_context は使わない）、src/sim/mod.rs:661（同音語保留の式）、out/eval/metrics.csv の right_context 3 |
| "同音語保留:…新規則では流しの候補の右に必ずエンジン文節があるので、`right_context = 0` のときだけ効き、既定…では流しを変えない" | feature | verified | unchanged: src/sim/mod.rs:661-663（`right_available = right_context.min(n - 1 - i)`、左端以外は流しの候補にならず、左端の右には未入力の文節も含め n-1 ≥ 1 がある） |
| "左の文脈: 流し済みの文字列を文頭から（段落の切れ目まで）zenz の採点に渡すが、sweet-zenz の内部で直近 40 文字に切り詰められる（`MAX_CONTEXT_CHARS`…）。下書きには左の文脈を渡さない" | integration | verified | unchanged: src/engine/mod.rs:427（`Zenz::prompt(reading, req.left_context)`）、sweet-ime crates/zenz/src/lib.rs:25,82-96、lattice.rs:985（`convert` に左文脈の引数なし） |
| "再現は `cargo run --release --example calibrate -- samples --out out/calibration`" | command | verified | サイドカーで実行 rc 0、`calibrate: wrote out/calibration/summary.json`、out/calibration/ に margins.csv・filtering.csv・timing.csv・summary.json |
| "主設定のモデルは xsmall（small は左文脈 40 文字で p95 が 50 ms を超えたため）" | config | verified | unchanged: config/default.toml:5。calibrate の再実行で small p95 135.57 ms（`p95_below_target: false`）、xsmall 34.15 ms |
| "既定値（閾値 3.0・strong 1.39・保留数 3 など）は M001 のまま、打鍵単位でも新規則でも変えていない。保留数 `hold` と延長の判定は、打鍵単位でも「読みが入りきった正解文節の数」で数える" | config | verified | unchanged: config/default.toml:8-12 が docs/calibration.md の既定値の表と一致。src/sim/mod.rs:8-10（hold clock は正解文節の読みが入りきった打鍵で進む）。tests/sim_keystroke.rs ok |
| "**正解の文節境界で数える近似**: 新規則の「右の入力済み文節」も、正解の文節境界で数えている…`right_reading = "completed"` では、推論に使う読みの右端も正解の文節境界で切る" | feature | verified | unchanged: src/sim/mod.rs:318-330（`right_done` は `gold_ends` で数える）、:590（completed の cut は `gold_ends[k]`） |
| 公開例文の手順（`DIR=$HOME/.cache/tacitype/corpus/tatoeba`、`fetch-tatoeba.sh --out` → `prep` → `eval` → `eval --rule m002` → `eval --step bunsetsu --rule m002`） | command | verified | 引数は src/cli.rs:41-103 と一致（`--rule`・`--step`・`--out`・`--corpus`）。fetch-tatoeba の出力名 `tatoeba-jpn-$LINES.txt`（scripts/fetch-tatoeba.sh:116）が README.md:304 と一致。archive 003 tasks/T005 Log がこの順の実行（rc 0）を記録。ユーザーの制約により Tatoeba では再実行していない。`cargo test --test fetch_tatoeba` 8 passed |
| "`scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input …]` は、固定した取得元…を…取得して sha256 `2aa65d2d…` を照合し、3 列目…を先頭 N 行（既定 5000）だけ…に書く。標準出力に `bz2_sha256`・`text_sha256`・`lines`・`text` の 4 行…2 回目以降は照合済みの bz2 を使い、取得しない" | command | verified | scripts/fetch-tatoeba.sh:35,37,64,71,101-111,116-131。`cargo test --locked --release --test fetch_tatoeba`（fixture で 4 行出力・キャッシュ再利用）8 passed・0 failed |
| "`<DIR>` がリポジトリの作業ツリーの内側なら何も書かずに非 0 で終わる。スクリプトは tacitype を呼ばない" | feature | verified | unchanged: `--out out/tt` → `fetch-tatoeba: error: --out … is inside the repository working tree …` rc 1、`out/tt` は作られない。scripts/fetch-tatoeba.sh:74-77、tacitype の呼び出しなし |
| "1 本目は既定（新規則 `rule = "m003"`・打鍵単位）、2 本目の `--rule m002` は M002 の規則（打鍵単位）、3 本目の `--step bunsetsu --rule m002` は M001 の方式（文節単位）との比較" | feature | verified | unchanged: config/default.toml:2-3。tests/sim_keystroke_compat.rs・sim_bunsetsu_compat.rs（include-ignored 実行）ok |
| "所要時間とメモリの目安（M003 の実測、xsmall、16 論理 CPU の機械、2026-11-28）: …主設定 `main_elapsed_s` 1873 秒（約 31 分）、…全体 `elapsed_s` 2125 秒（約 35 分）、最大常駐メモリ 807 MB、出力 74 MB。重い同居処理のない状態で測った（eval 自身が CPU 約 620% を使う）" | status | verified | unchanged: archive 003 tasks/T005 Log: main_elapsed_s 1872.9・elapsed_s 2125.0・最大常駐 806500 kB・CPU 619%・出力 74 MB・開始時 CPU 97% 空き。以前の #12 は T005 で解消 |
| "M002 の記録では、`--rule m002` の打鍵単位が全体 4665 秒（約 78 分…）・892 MB、文節単位が全体 667 秒（約 11 分…）・472 MB" | status | verified | unchanged: archive 003 の DOCS-AUDIT.md（M002 の出力で verified）: elapsed_s 4665.1 / 666.9、max_rss_mb 892 / 472 |
| "M002 の記録では…（…別の重い処理 CPU 約 640% と同居）…文節単位が…（…負荷は下がっていた）" | status | unverifiable | 再確認: 過去の機械の状態で、コミット済みの記録がない（docs/public-corpus.md の同じ記述は #17）。README.md:323-324。裁定 #18（accept-drift） |
| "結果（…）は [docs/public-corpus.md](docs/public-corpus.md) に記録する" | structure | verified | unchanged: docs/public-corpus.md に入力の sha256・採用/除外・正解文節・早期確定率・誤確定率と Wilson 区間・確定遅れ・実行時間・M002 規則と文節単位との比較がある |
| "履歴学習の効果（`learn`）は公開例文では測っていない" | status | verified | unchanged: archive 003 の T003・T005 Log の実行は prep・eval・bench だけ。docs/public-corpus.md:12 |
| "出典: Tatoeba…、ライセンス CC BY 2.0 FR" | integration | unverifiable | 再確認: 取得物にライセンスの記載がない。tatoeba.org の利用条件の確認（通信）が要る。裁定 #13（accept-drift） |
| "通信するのは `scripts/fetch-assets.sh`・`scripts/fetch-tatoeba.sh`（と cargo…）だけで、…実行コードは HTTP クライアント、ソケット、外部コマンドの呼び出しを使わない" | integration | verified | unchanged: curl は scripts/fetch-assets.sh:96 と scripts/fetch-tatoeba.sh:106 だけ。check-privacy 検査 3・4・5 ok |
| "依存の sweet-engine には `simeji.rs`…があるが、呼び出し元は `Session` だけで、tacitype は `Session` を使わない" | integration | verified | unchanged: sweet-ime crates/engine/src/session/conversion.rs:45-65 の `crate::simeji::` 参照。`grep -rn Session src examples` はコメント 1 行だけ |
| "`scripts/check-privacy.sh` が確かめるのは…検査 1〜5 の範囲に限る。…（`simeji.rs` の `Command::new` 3 箇所を含む）…許可リストの箇所数と一致することを確かめる" | integration | verified | unchanged: scripts/privacy-allowlist.tsv の sweet-engine simeji.rs 行、sweet-ime crates/engine/src/simeji.rs:53,58,60 の 3 箇所。検査 5 ok |
| "sweet-ime はフォークせず、固定 commit のまま使っている" | integration | verified | unchanged: Cargo.toml:18-19（git rev aff073b…）、`[patch` なし |
| よくある失敗の表のメッセージ（`system.dict が見つかりません …`・`rustc … is older than 1.88.0`・`fetch-assets: error: … has sha256 …`・`git status --porcelain が空ではありません`・`前処理の要約 … がありません`・`…許可リストと一致しません`・`Session・simeji … の参照があります`・`fetch-tatoeba: error: … has sha256 …, expected …`・`--out … is inside the repository working tree …`） | feature | verified | unchanged: src/assets.rs:44,58、flake.nix:32、scripts/check-privacy.sh:99,163,282、scripts/fetch-tatoeba.sh:76,98,108、eval と fetch-tatoeba の実行メッセージ（上記） |
| "tacitype 自体のコードは MIT（`Cargo.toml`）。辞書とモデルはリポジトリに**同梱しない**" | config | verified | unchanged: Cargo.toml:6。check-privacy 検査 2 ok |
| "sweet-ime commit `aff073b…`（v0.8.6）MIT" | integration | verified | unchanged: Cargo.toml:18-19、sweet-ime の Cargo.toml（version 0.8.6・license MIT） |
| "Mozc OSS 辞書 rev `1527a4cd…`…IPAdic（mecab-ipadic-2.7.0-20070801）のライセンスと沖縄辞書のライセンスを含む" | integration | verified | unchanged: キャッシュの mozc-1527a4cd…/dictionary_oss/README.txt:5-11 |
| "SudachiDict 20261015 Apache-2.0" | integration | verified | unchanged: キャッシュの sudachi-dictionary-20261015-core/LICENSE-2.0.txt |
| "sudachi.rs rev `5de0410…`（v0.7.0）Apache-2.0" | integration | verified | unchanged: Cargo.toml:20、許可リストの `sudachi 0.7.0` |
| "zenz v3.1 xsmall HF commit `a728931c…`、small HF commit `344612e3…`" | integration | verified | unchanged: キャッシュ名 zenz-v3.1-xsmall-a728931c…・zenz-v3.1-small-344612e3… |
| "zenz v3.1 … CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、…/README.md）" | integration | unverifiable | 再確認: 取得物（config.json・vocab.json・merges.txt・model.safetensors）にライセンス文書がない。固定 commit のモデルカードの閲覧（通信）が要る。裁定 #14（accept-drift） |
| "Tatoeba 日本語文…Wayback の 2026-11-05 のスナップショット、sha256 `2aa65d2d…`" | integration | verified | unchanged: scripts/fetch-tatoeba.sh:35,37 の固定値と一致。archive 003 T003・T005 Log の `bz2_sha256 2aa65d2d…f373`（キャッシュはユーザーの制約で読んでいない） |
| "plotters 0.3.7 MIT" | integration | verified | unchanged: Cargo.toml:21（`=0.3.7`） |

## Doc: docs/calibration.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "再現: `cargo run --release --example calibrate -- samples --out out/calibration`（出力 `margins.csv`・`filtering.csv`・`timing.csv`・`summary.json`）" | command | verified | サイドカーで実行 rc 0、`ls out/calibration` で 4 ファイル |
| "コーパス `samples/`（3 ファイル）、採用した文 / 除外した文 90 / 5、正解文節 480" | status | verified | unchanged: summary.json の files 3・sentences 90・excluded_sentences 5・gold_bunsetsu 480 |
| "候補 n-best 10、`segment_candidates` k = 5"、CPU "AMD Ryzen 7 9800X3D…、AVX2 あり、FMA あり、threads 16" | config | verified | unchanged: summary.json の engine_options（nbest 10・segment_k 5）と cpu |
| "各ステップを右の文脈 r = 0〜3 で判定した（固定なし、7064 行）" | status | verified | unchanged: summary.json の margins.rows 7064 |
| margin の分布の表（r ごとの文節数・正解率・正解/誤りの n・分位点・∞） | status | verified | unchanged: summary.json per_right_context[r].first_eligible: r=0 正解率 0.927、margin_correct_agree n 431 p10 2.48 p50 6.50 ∞ 118。r=1 0.935・n 350・p10 2.18・p50 5.09。r=2 0.918・n 280。r=3 0.947・n 221・p50 5.83 |
| AUC（r=0〜3: 0.641・0.687・0.791・0.817） | status | verified | unchanged: margins.csv は再実行で前回と同じ（下の閾値・分布の値が一致）。前回の監査で較正集合から再計算 → 0.641・0.687・0.791・0.817。examples/calibrate.rs の変更は `cut: None` の 3 行だけ（`git diff 476a1f6 HEAD -- examples/calibrate.rs`） |
| 閾値の掃引の表と "r=3、t=3.0 の決定率は較正集合の 0.755、…上限は 3/185 = 0.0162" | status | verified | unchanged: sweep_first_eligible_agree の t=3.0: r=3 decided 185・wrong 3・decided_rate 0.7551、r=1・2 は 293/14・246/8 → 合算 724 / 25 |
| 後のステップの正解率（r=0: 0.912（1286）…r=3: 0.934（316））と第一候補に同じ区間がない頻度（6/1286・4/889・4/561・0/316） | status | verified | unchanged: per_right_context[r].truncated_later.accuracy 0.912・0.925・0.939・0.934、truncated_judged 1286・889・561・316、truncated_missing 6・4・4・0 |
| 表記の絞り込みの表（判定 480 / 135、残り候補 min 3・p50 8・max 10・度数、置き換え 0/135、崩れ 0、未決定の正解率 0.955（601）、決定 227 / 誤り 7） | status | verified | unchanged: summary.json の filtering（judgments 480・judgments_with_decided 135・surviving_candidates min 3 p10 4 p25 7 p50 8 p75 10 max 10・histogram 4/13/9/7/22/22/16/42・fallback_* 0・decided_surface_violations 0・undecided_accuracy_without_fallback 0.9551（601）・decisions 227・decisions_wrong 7） |
| 未知語（48 / 7064、正解率 0.917 / 0.927、較正集合 245 のうち 1） | status | verified | unchanged: summary.json の margins.unknown（all_rows unknown 48・accuracy_unknown 0.9167・accuracy_known 0.9269、calibration_set 245 中 1） |
| 同音語（gap 中央値 正解 2.72・誤り 1.45） | status | verified | unchanged: summary.json の margins.homophone.gap_correct p50 2.719 |
| 区切りの一致率（206 / 480、301 / 390、446 / 480） | status | verified | unchanged: summary.json の margins.alignment（one_to_one 206、gold_internal_boundaries_found 301 / 390、correct 446） |
| 再評価時間の表（xsmall p95 20.19 ms、small p95 70.33 ms など）と再実行の値（20.01・73.06 ms） | status | unverifiable | 再実行（1 分平均負荷 9.45→15.16）で xsmall 平均 21.55・p50 20.58・p95 36.06・max 102.53 ms、small 平均 79.85・p50 76.20・p95 128.24・max 338.66 ms（467 判定）。時間は機械の負荷に依存し、無負荷での再測定が要る。裁定 #6（accept-drift） |
| "small の p95 は 50 ms の目安を超えるので、主設定のモデルは xsmall にする" | config | verified | unchanged: 再実行でも small `p95_below_target: false`、xsmall `true`。config/default.toml:5 |
| 既定値の表（threshold_nats 3.0・strong_nats 1.39・model xsmall・hold 3・right_context 3・comma plain） | config | verified | unchanged: config/default.toml:5,8-12 |

## Doc: docs/public-corpus.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "M003 の新規則…の主設定（打鍵単位）で `tacitype eval` を走らせた結果…測定日 2026-11-28（M003）。比較のため、M002 で…記録した M002 規則…と M001 方式の文節単位…の値を並べる" | status | verified | unchanged: archive 003 tasks/T005 Log（2026-11-28、`eval --corpus … --sweep-limit 500 --out …/eval-m003`、exit 0）、review/FINAL.md SC3 |
| "**学習効果は測っていない**（`learn` は走らせていない…）" | status | verified | unchanged: archive 003 T003・T005 Log の実行は prep・eval・bench だけ |
| "**入りきった文節は正解の文節境界で数えている**…`completed`…を選ぶと、推論の右端…も正解の文節境界で切る…（既定は `preedit`…）" | feature | verified | unchanged: src/sim/mod.rs:318-330（`gold_ends`）、:586-594（completed の cut）、config/default.toml:4 |
| "楽観分の大きさの目安:…強制でなく流れたエンジン文節 3674 のうち 538（14.64%）は終わりが正解の文節境界でない位置にあり" | status | verified | unchanged: archive 003 tasks/T005 Log「強制でない流し 3674 中 538（14.64%）」、538 / 3674 = 14.64 % |
| "試作（samples、M003 の調査 evidence-pitfalls.md）では、強制でない流し 82 回のうち 6 回（7.3%）は…エンジンの文節としては右に 2 つしかないまま流れた" | status | verified | unchanged: archive 003 research/evidence-pitfalls.md:33（82 回のうち右のエンジン文節 2 が 6 回、7.3 %、右の完了済み正解文節は全てちょうど 3） |
| "左の文脈は、流し済みの文字列を文頭から（段落の切れ目まで）渡すが、sweet-zenz の内部で**直近 40 文字に切り詰められる**" | integration | verified | unchanged: sweet-ime crates/zenz/src/lib.rs:25,82-96、src/engine/mod.rs:427 |
| "前処理 JSONL・ログ・誤確定一覧・eval の出力はリポジトリの外（`~/.cache/tacitype/corpus/tatoeba`）に置き、コミットしない" | config | verified | unchanged: check-privacy 検査 2 ok（`git ls-files` に `*.jsonl`・out/ なし）。archive 003 T005 Log の出力先 |
| "ライセンス: CC BY 2.0 FR" | integration | unverifiable | 再確認: 取得物にライセンスの記載がない。tatoeba.org の利用条件の確認（通信）が要る。裁定 #15（accept-drift） |
| "取得 URL（Wayback Machine の元バイト列）: `https://web.archive.org/web/20261105045833id_/…/jpn_sentences.tsv.bz2`" | integration | verified | unchanged: scripts/fetch-tatoeba.sh:35 と一致 |
| "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | integration | unverifiable | 再確認: scripts/fetch-tatoeba.sh:36 のコメントに同じ値があるだけ。取得元のヘッダーの確認（通信）が要る。裁定 #16（accept-drift） |
| "bz2 の sha256 は `scripts/fetch-tatoeba.sh` に固定した値と一致した…変換後のテキスト…の sha256 も M002 と同じで、prep の出力 `corpus.jsonl` も M002 のものとバイト単位で一致した（sha256 `175023fb…`）" | integration | verified | unchanged: archive 003 T003 Log（bz2_sha256 2aa65d2d…・text_sha256 9dc1d2ae…・corpus.jsonl sha256 175023fb… が M002 のファイルと一致）、T005 Log も同じ。キャッシュはユーザーの制約で読んでいない |
| 再現の手順（`cargo build` → `fetch-tatoeba.sh --out "$D"` → `prep` → `eval … --sweep-limit 500 --out "$D/eval-m003"` → `--rule m002`・`--step bunsetsu --rule m002` の比較） | command | verified | 引数は src/cli.rs:41-103 と一致（`--sweep-limit`・`--rule`・`--step`）。archive 003 T005 Log が主設定の実行（exit 0）を記録。Tatoeba では再実行していない（ユーザーの制約） |
| "M003 の主設定は既定のまま（`step = "keystroke"`・`rule = "m003"`・`right_reading = "preedit"`、閾値 3.0 nats・strong 1.39 nats・保留 3・右の文脈 3・読点 plain・xsmall）" | config | verified | unchanged: config/default.toml:2-12 |
| "測定では `/usr/bin/env time -v` で最大常駐メモリを取り、開始と終了の `uptime` を記録した" | status | verified | unchanged: archive 003 T005 Log（開始 18:20:07 負荷 5.09、終了 18:55:33 負荷 6.18、最大常駐 806500 kB） |
| 要約の表の入力と前処理（M003 列: bz2/text sha256、lines 5000、split_sentences 5640、採用 5144、除外 496（すべて disallowed_char）、正解文節 26149） | status | verified | unchanged: archive 003 T003 Log（prep → 採用 5144・除外 496（disallowed_char 496）・正解文節 26149、lines 5000）。5144 + 496 = 5640 |
| 要約の表の M003 指標（早期確定 3483、誤り 194、早期確定率 13.32、誤確定率 5.57、Wilson 4.86 – 6.38、文末の正解率 85.42、確定遅れ 20.43・19・53、強制 86.68、reeval_p95_ms 42.38） | status | verified | unchanged: archive 003 T005 Log の結果行と一致。3483 / 26149 = 13.32 %、194 / 3483 = 5.57 %、Wilson（z = 1.96）を再計算 → 4.86 – 6.38 |
| 要約の表の M003 の `mean_preedit_chars` 14.65 | status | unverifiable | 再確認: archive 003 の T005 Log・wave-2・FINAL のどれにも記録がない（archive 004 の evidence-codebase.md は文書を出典とする再掲）。公開例文の metrics.csv（キャッシュ）を読むか測り直す必要がある（docs/public-corpus.md:95）。裁定 #19（accept-drift） |
| 要約の表の M003 の `steps` 222949 | status | verified | unchanged: 打鍵単位のステップ数は corpus.jsonl の打鍵総数で規則に依らない（src/sim/mod.rs:5-10）。corpus.jsonl は M002 と sha256 が同じ（T003 Log）で、M002 の 222949 は以前の監査で verified |
| 要約の表の M003 の実行の値（main_elapsed_s 1872.9、elapsed_s 2125.0、max_rss_mb 807、out_size_mb 74、sweep 500 / 500） | status | verified | unchanged: archive 003 T005 Log（1872.9・2125.0・806500 kB・74 MB・`--sweep-limit 500`）。掃引 500 文は T003 Log（head500 = 先頭 500 採用文） |
| `load` の M003 の値（1 分平均負荷 開始 5.09・終了 6.18、eval 自身が平均 619%）と "開始時の `top` では CPU の 97% が空いていた" | status | verified | unchanged: archive 003 T005 Log（負荷 5.09 → 6.18、CPU 97% 空き、CPU 619%） |
| "16 論理 CPU の機械で、終了時の 15 分平均負荷 8.18 のうち約 6 は eval 自身で、ほかはブラウザなどの軽い処理" | status | unverifiable | 再確認: T005 Log には 1 分平均負荷（5.09・6.18）だけで、15 分平均 8.18 と内訳の記録がない。測定時の記録が要る（docs/public-corpus.md:117-118）。裁定 #20（accept-drift） |
| M002 規則・M001 方式の列の値（早期確定 1730 / 2989、誤り 138 / 85、率 6.62 / 11.43、誤確定率 7.98 / 2.84、Wilson、文末 79.64 / 85.75、確定遅れ、強制 93.38、mean_preedit_chars 15.00 / 16.26、reeval_p95_ms 119.41 / 66.09、steps、時間、メモリ、出力） | status | verified | unchanged: archive 003 の DOCS-AUDIT.md の要約の表の行（M002 の出力で verified）と一致。Wilson を再計算 → 6.79 – 9.35、2.31 – 3.50 |
| M002 規則の `load` "大半の間 別の重い処理（CPU 約 640%）が同居"（表・比較表・壁時計の注記） | status | unverifiable | 再確認: 過去の機械の状態で、記録が残っていない。裁定 #17（accept-drift） |
| "誤確定率は ÷ 早期確定数。÷ 全正解文節数では M003 0.74%、M002 規則 0.53%、文節単位 0.33%" | status | verified | unchanged: 194 / 26149 = 0.742 %。M002 の 0.5277 %・0.3251 % は以前の監査で verified |
| 結論（M003 は区間の上限 6.38% で「0.5% 未満とは言えない」、M002 規則の区間とも文節単位の区間とも重ならない） | status | verified | unchanged: Wilson の再計算 4.86 – 6.38、6.79 – 9.35、2.31 – 3.50（6.38 < 6.79、2.31 < 3.50 < 4.86）。tests/public_corpus_doc.rs ok |
| "`--rule m002` が M002 と同じ数字（時間の列以外）を出すことは、samples の fixture テスト（…tests/sim_keystroke_compat.rs・tests/sim_bunsetsu_compat.rs…）で示している" | feature | verified | unchanged: 両テスト（`#[ignore = "needs assets"]`）を `--include-ignored` で実行して ok |
| "**`reeval_p95_ms` の注記**: M002 規則の値は暴走検出（detect）の時間を含まず、新規則には detect がない" | feature | verified | unchanged: src/engine/mod.rs:117-118（`last_detect` は `Response::elapsed` に入らない）、:421-433、src/sim/mod.rs:595（m003 は `detect: false`） |
| "壁時計の比較…（調査の見積もりは新規則が M002 の 1.3〜1.9 倍）" と "調査の見積もり（主設定で約 1.5〜2.2 時間）より短かった" | status | verified | unchanged: archive 003 research/evidence-pitfalls.md:73。実測 1872.9 秒 = 31 分 |
| "新規則では早期確定が 1730 → 3483 に増え、誤確定率は 7.98% → 5.57% に下がり、文末の正解率は 79.64% → 85.42%" | status | verified | unchanged: 上の M003・M002 列（T005 Log と以前の監査） |
| "**主設定の再評価時間 p95 は 42.38 ms で、目安の 50 ms を下回った**" | status | verified | unchanged: archive 003 T005 Log の reeval_p95 42.38 ms |
| preedit のかな文字数ごとの表（5 以下 24497・2.96・5.91、6〜10 24278・6.57・11.75、11〜20 49740・13.38・23.84、21 以上 28634・34.02・78.15）と "21 かな以上の判定（全判定の 22%）の p95 が 78 ms" | status | unverifiable | 再確認: archive 003 の記録にこの集計がない。28634 / 127149 = 22.5 % で内部では整合。公開例文の steps.jsonl（キャッシュ）から数え直す必要がある（docs/public-corpus.md:166-173）。裁定 #21（accept-drift） |
| "M002 規則の表（同じ区分で 21 以上の p95 287.88 ms）" | status | verified | unchanged: 以前の監査で M002 の steps.jsonl から再計算 → 287.88 |
| "測定後の `tacitype bench --model xsmall` は `Zenz::score` 1 回の平均 3.575 ms で、README 値 3.4 ms との比は 1.051" | status | verified | unchanged: archive 003 T005 Log（平均 3.575 ms、比 1.051）。3.575 / 3.4 = 1.0515 |
| "所要時間は主設定…1872.9 秒・全体…2125.0 秒（壁時計 35 分 25 秒…）、最大常駐メモリ 807 MB、出力 74 MB" と "出力の大きさは M003 主設定 74 MB…最大常駐メモリは 807 MB（M002 規則 892 MB、文節単位 472 MB）" | status | verified | unchanged: archive 003 T005 Log（壁時計 35:25、806500 kB、74 MB）、M002 の値は以前の監査 |
| "早期確定 600 件以上が既定の 5000 行（採用 5144 文）で得られたので、行数は増やしていない" | status | verified | unchanged: early_flushed 3483、lines 5000（T005 Log） |
| "**掃引は先頭 500 文**（`--sweep-limit 500`…正解文節 2104）" | status | verified | unchanged: archive 003 T003 Log（先頭 500 採用文の gold_bunsetsu 2104、`sweep_sentences(&sentences, 500)` と同じ集合） |
| 掃引の表の保留数・右の文脈・読点と閾値 3.0 の行（558/14・374/8・243/4、右の文脈 0 = 167/3・1〜3 = 243/4、period 211/2） | status | verified | unchanged: archive 003 T005 Log の掃引行と一致。誤確定率 14/558 = 2.51 %、8/374 = 2.14 %、4/243 = 1.65 %、3/167 = 1.80 %、2/211 = 0.95 % |
| 掃引の表の閾値 0.0・1.0・2.0・4.0・5.0・6.0・8.0 の行（336/15・313/8・290/4・214/5・170/4・145/2・69/1）と "早期確定率…6.0 で 6.89%、8.0 で 3.28%" | status | unverifiable | 再確認: T005 Log は「閾値 17 点を記録」とだけ書き、値がない。率は表の件数と整合（145 / 2104 = 6.89 %、69 / 2104 = 3.28 %）。公開例文の tradeoff.csv（キャッシュ）を読むか測り直す必要がある（docs/public-corpus.md:190-197,208-210）。裁定 #22（accept-drift） |
| "早期確定率…は 3.0 で 11.55%" | status | verified | unchanged: 243 / 2104 = 11.55 %、T003 Log の preedit early_commit_rate 0.11549（同じ 500 文・既定設定） |
| "**右の文脈の掃引は 1・2・3 で同じ値になった**。新規則では `right_context` を判定の読みに使わないため。0 だけ値が変わる…のは、同音語保留の式…" | feature | verified | unchanged: src/engine/mod.rs:49-56、src/sim/mod.rs:661（`right_available = right_context.min(n - 1 - i) < 1`）。値は T005 Log |
| "先頭 500 文の既定設定（1.65%）は全文の主設定（5.57%）より低く…（M002 でも同じ傾向: 3.66% と 7.98%）" | status | verified | unchanged: 4 / 243 = 1.65 %、T005 Log 5.57 %。M002 の 3.66 % は以前の監査（tradeoff.csv misdecision_rate 0.03659） |
| 右の読みの 2 案の表（sentences 500、gold 2104、早期確定 243 / 217、誤り 4 / 4、率 11.55 / 10.31、誤確定率 1.65 / 1.84、Wilson 0.64 – 4.16 / 0.72 – 4.64、文末 88.97、強制 88.45 / 89.69、reeval_p95 33.17 / 63.77、main_elapsed_s 118.75 / 208.30） | status | verified | unchanged: archive 003 T003 Log の preedit・completed の値と一致。Wilson を再計算 → 0.64 – 4.16、0.72 – 4.64 |
| 部分集合の作り方（`head -n 500` の切り出し、要約は文数だけ 500、両案は同じファイル sha256 `9a42c84d…` を読み、文数・正解文節数も一致） | status | verified | unchanged: archive 003 T003 Log（head500.jsonl sha256 9a42c84d…、両 run.json の sentences 500・steps 17177、gold_bunsetsu 2104） |
| "既定: preedit"、決め方（SYNTHESIS U1: 区間が重なるなら `preedit`） | config | verified | unchanged: config/default.toml:4、src/sim/config.rs:50-52、archive 003 T003 Log（0.72 < 4.16 で重なる → preedit） |
| "壁時計 `preedit` 5 分 55 秒、`completed` 7 分 37 秒…1 分平均負荷は開始前 3.46、`preedit` の終わり 6.83、`completed` の終わり 7.45" | status | verified | unchanged: archive 003 T003 Log（5:55.00、7:36.66、負荷 3.46・6.83・7.45） |
| "測定後の `tacitype bench --model xsmall` は…平均 3.450 ms、README 値 3.4 ms との比 1.015" | status | verified | unchanged: archive 003 T003 Log（3.450 ms、1.015） |
| samples の表の件数（early_flushed 77 / 72 / 試作 74、early_wrong 1 / 1 / 1、misdecision_rate 1.30 / 1.39、final_accuracy 92.71 / 92.71） | status | verified | unchanged: 今回の samples の eval: preedit 77・1・1.30 %・0.92708、`--right-reading completed` 72・1・1.39 %・0.92708。試作の値は archive 003 tasks/T002 の記載（evidence-pitfalls の試作値 74・1） |
| samples の表の時間（reeval_p95_ms 52.56 / 39.73 / 49.65、main_elapsed_s 43.08 / 37.75 / 34.56）と "samples では `completed` のほうが速く、部分集合とは逆になった" | status | unverifiable | 今回の再実行（1 分平均負荷 5〜9.5）では preedit reeval_p95 57.97 ms・主設定 37.1 秒、completed 89.68 ms・57.2 秒で、前回同様 completed のほうが遅かった。件数（77 / 72、誤り 1 / 1）は一致。時間は負荷に依存し、無負荷での再測定が要る（docs/public-corpus.md:281-285）。裁定 #23（accept-drift） |
| "**強制的に流れた割合が高いまま残るのは構造上の上限のため**…26149 のうち 11727（44.85%）で…下限は 55.15%…（1 文あたり 5.08 文節。samples では上限 45.0%、1 文あたり 5.33 文節）" | status | verified | unchanged: archive 003 T005 Log（11727 / 26149 を gold.jsonl から集計）、11727 / 26149 = 44.85 %、26149 / 5144 = 5.08。samples の 216 / 480 = 45.0 % は archive 003 research/evidence-pitfalls.md:40、480 / 90 = 5.33 |
| "強制でない流しの記録（…`forced` が false の 3674 件）は、右の入りきった正解文節（`right_done`）がすべて 3 以上（ちょうど 3 が 3286 件）だった" | status | unverifiable | 再確認: 「すべて 3 以上」は規則から必ず成り立つ（src/sim/mod.rs:705）、3674 件は T005 Log にある。「ちょうど 3 が 3286 件」は一次記録にない（archive 004 evidence-codebase.md:36 は docs/public-corpus.md を出典とする再掲）。公開例文の steps.jsonl（キャッシュ）から数える必要がある（docs/public-corpus.md:294-295）。裁定 #24（accept-drift） |
| "M002 の調査では、保留を正解文節・判定の回数・打鍵の数で数えると samples の誤確定率が 8.6 %・8.7 %・10.2 % と違った（M002 の evidence-pitfalls.md）" | status | verified | unchanged: archive 002 research/evidence-pitfalls.md:33,54 |
| "**再評価時間 p95 は 42.38 ms**…21 かな以上の preedit の判定では p95 78.15 ms で目安を超える" | status | verified | unchanged: 42.38 は T005 Log。78.15 は上の preedit の内訳表の値の再掲（その表は unverifiable、#21） |
| "zenz v3.1 の学習データと Tatoeba の重なりは一次資料で確認できず、**不明（ありうる）**" | status | verified | unchanged: archive 002 research/evidence-domain.md:50-52（学習データは非公開、モデルカードに datasets なし） |
| "3 文節以下の短い文では早期確定が出ない" | feature | verified | unchanged: 強制でない流しは同じ文の中で右に入りきった正解文節が `hold`（3）個以上要る（src/sim/mod.rs:705）。3 文節以下の文の左端の文節の右には 2 つ以下しかない |

## Doc: docs/sweet-ime-gaps.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "対象は sweet-ime commit `aff073b…`（v0.8.6）の `sweet-engine`・`sweet-zenz`（Git 依存）と `sweet-dictc`（取得手順で `cargo install`）" | integration | verified | unchanged: Cargo.toml:18-19、scripts/fetch-assets.sh:172-173 |
| "**なし。sweet-ime はフォークしていない。**" | integration | verified | unchanged: Cargo.toml:18-19 は upstream の git rev、`[patch` なし |
| "`boundaries`…は区切りの位置だけを固定し…（`crates/engine/src/converter/lattice.rs` L982–1047）" | integration | verified | unchanged: sweet-ime crates/engine/src/converter/lattice.rs:982-986（`convert` の説明と定義、`convert_pool` へ委譲）〜:1047 |
| "決定済み文節の終わりまでの区切りを `boundaries` で固定し…置き換えた候補を作る（`src/engine/logic.rs` の `constrain`・`replace_decided`）" | feature | verified | unchanged: src/engine/logic.rs:107,153。tests/engine_logic.rs ok |
| 頻度（決定済み区間がある判定 135 件で置き換え 0 / 135、残り候補 最少 3・中央値 8、崩れ 0 件） | status | verified | unchanged: calibrate 再実行の summary.json filtering（docs/calibration.md の行と同じ） |
| "`Zenz::score(prompt, candidates) -> Vec<f32>`…`score_candidates(…, relative)` は非公開（`crates/zenz/src/lib.rs` L176–294）" | integration | verified | unchanged: sweet-ime crates/zenz/src/lib.rs:172（`pub fn score`）、:176（`fn score_candidates`、pub なし）〜:294 |
| "**同じプロンプトで `score` を 2 回呼ぶ**" | feature | verified | unchanged: src/engine/mod.rs:246,250,265（同じ `prompt` で `self.score` を 2 回） |
| "3 つのクレートには `[features]` がなく" | integration | verified | unchanged: sweet-ime crates/engine・zenz・dictc の Cargo.toml で `features` の出現 0 |
| "切れるのは実行時の `Converter::configure(rerank, learning)` と `set_english_words(on, katakana)` だけ（`converter.rs` L200–203・L214–217、`converter/extras.rs` L539・L610・L769）" | integration | verified | unchanged: sweet-ime crates/engine/src/converter.rs:200-203（set_english_words）・:214-217（configure）、extras.rs:539,610,769 がいずれも `english_words_enabled()` の分岐 |
| "初期化で `configure(false, false)`…と `set_english_words(false, false)`…を呼ぶ（`src/engine/mod.rs`、`src/bench.rs`）" | feature | verified | unchanged: src/engine/mod.rs:150-151、src/bench.rs:305-306 |
| "`Converter::convert` には左文脈の引数がない。…左文脈は `Zenz::prompt(読み, 左文脈)` で zenz の採点にだけ渡している" | integration | verified | unchanged: lattice.rs:985（`convert(text, boundaries, n)`）、zenz/src/lib.rs:82（`prompt(reading, left_context)`）、src/engine/mod.rs:427 |
| "**左文脈は直近 40 文字に切り詰められる**: `Zenz::prompt` は…直近 `MAX_CONTEXT_CHARS = 40` 文字だけをプロンプトに入れる（定義は crates/zenz/src/lib.rs:25、使用は…`prompt` の L82–96）…sweet-ime を変えない制約…のためこの制限は外しておらず" | integration | verified | unchanged: sweet-ime crates/zenz/src/lib.rs:25（`pub const MAX_CONTEXT_CHARS: usize = 40`）、:82-96（`n.saturating_sub(MAX_CONTEXT_CHARS)` から後ろだけを使う）。Cargo.toml に `[patch` なし |
| "`simeji.rs` は外部の `curl` コマンドで…問い合わせる。呼び出し元は `Session`（`session/conversion.rs` L48–63）だけで、tacitype は `Session` を使わない" | integration | verified | unchanged: sweet-ime crates/engine/src/simeji.rs:53,58,60、session/conversion.rs:45-65 の `crate::simeji::` 参照。`grep -rn Session src examples` はコメントだけ |
| "`scripts/check-privacy.sh` が確かめるのは次の範囲に限る:…（検査 3）…（検査 4）…（検査 5。この `simeji.rs` の `Command::new` 3 箇所も許可リストの 1 行）。…静的な照合なので…拾えず" | integration | verified | unchanged: scripts/check-privacy.sh:18-46,154,161,173-182,242-282、scripts/privacy-allowlist.tsv の sweet-engine 行。実行 rc 0 |
| "`ZenzReranker`・`convert_best`・`with_reranker`・`Session`・`learn`・`with_history` は呼ばない。履歴学習は tacitype の中だけで行う（`src/learn/mod.rs`）" | integration | verified | unchanged: `grep -rnE 'Session\|ZenzReranker\|convert_best\|with_reranker\|with_history\|\.learn\(' src examples` はコメント（src/bench.rs:8）のみ |
| "sweet-zenz の推論は自前の rayon プールを使い、`RAYON_NUM_THREADS` が効かない" | integration | verified | unchanged: sweet-ime crates/zenz/src/kernels.rs:7-17 |
| "かなからローマ字への逆変換はない（`romaji::Table` はローマ字→かなの向きだけ）。…`Table::to_hiragana` で往復を確かめている（`src/corpus/romaji.rs`）" | feature | verified | unchanged: src/corpus/romaji.rs:4,156-157。tests/prep_romaji.rs ok |
| "`sweet-dictc` はライブラリではなく実行ファイルなので、…`cargo install --git … --rev aff073b… sweet-dictc`…" | integration | verified | unchanged: sweet-ime crates/dictc/src は main.rs・sudachi.rs・TSV（lib.rs なし）。scripts/fetch-assets.sh:172-173 |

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
| 10 | fix-doc | 文書は推奨どおり | T006 |
| 18 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 19 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 20 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 21 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 22 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 23 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |
| 24 | accept-drift | 文書は推奨どおり | n/a (accept-drift) |

## Remediation queue

<!-- Every non-verified claim, classified. The user rules on this queue;
     the auditor never fixes anything.
     Numbers are unique and strictly increasing, not necessarily contiguous.
     A persisting row keeps its number; a new row takes a number above every
     prior queue number and every User rulings Queue #. Never reuse a retired
     number: a ruling stays bound to the item it was made for. -->

#1・#2・#6 は archive 002、#13〜#17 は archive 003、#10・#18〜#24 は前回の監査（HEAD ee34e31）で裁定された項目で、元の番号のまま載せる。以前の番号のうち 3〜5・7〜9・11・12 は使わない。新しい項目は 25 から（今回はなし）。

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002）。記述が変わらない限り新しい裁定は要らない |
| 2 | README.md | "**初回は時間がかかる**（…数分〜十数分）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002）。記述が変わらない限り新しい裁定は要らない |
| 6 | docs/calibration.md | 再評価時間の表（xsmall p95 20.19 ms、small p95 70.33 ms など）と再実行の値（20.01・73.06 ms） | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002）。記述が変わらない限り新しい裁定は要らない |
| 10 | README.md | "サンプルでは、`eval` が xsmall で 2〜3 分かかる（…文節単位の `--step bunsetsu` なら 1 分前後）" | stale | fix-doc | 文節単位・打鍵単位の両方の目安を実測に合わせる（今回 負荷 5〜9.5 で打鍵単位 83.7 秒・文節単位 23.5 秒、前回 負荷 15 で 125.5 秒・34.1 秒。例「1〜2 分」「30 秒前後」）。fix-doc の裁定済み（planned: no）。今回の実測で打鍵単位の目安も外れたので、直すときに両方を合わせる |
| 13 | README.md | "出典: Tatoeba…、ライセンス CC BY 2.0 FR" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 14 | README.md | "zenz v3.1 … CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、…/README.md）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 15 | docs/public-corpus.md | "ライセンス: CC BY 2.0 FR" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 16 | docs/public-corpus.md | "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 17 | docs/public-corpus.md | M002 規則の `load` "大半の間 別の重い処理（CPU 約 640%）が同居"（表・比較表・壁時計の注記） | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003、同じ観察の記録）。記述が変わらない限り新しい裁定は要らない |
| 18 | README.md | "M002 の記録では…（…別の重い処理 CPU 約 640% と同居）…文節単位が…（…負荷は下がっていた）" | unverifiable | NEEDS-USER | 前回の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 19 | docs/public-corpus.md | 要約の表の M003 の `mean_preedit_chars` 14.65 | unverifiable | NEEDS-USER | 前回の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 20 | docs/public-corpus.md | "16 論理 CPU の機械で、終了時の 15 分平均負荷 8.18 のうち約 6 は eval 自身で、ほかはブラウザなどの軽い処理" | unverifiable | NEEDS-USER | 前回の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 21 | docs/public-corpus.md | preedit のかな文字数ごとの表（5 以下 24497・2.96・5.91、6〜10 24278・6.57・11.75、11〜20 49740・13.38・23.84、21 以上 28634・34.02・78.15）と "21 かな以上の判定（全判定の 22%）の p95 が 78 ms" | unverifiable | NEEDS-USER | 前回の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 22 | docs/public-corpus.md | 掃引の表の閾値 0.0・1.0・2.0・4.0・5.0・6.0・8.0 の行（336/15・313/8・290/4・214/5・170/4・145/2・69/1）と "早期確定率…6.0 で 6.89%、8.0 で 3.28%" | unverifiable | NEEDS-USER | 前回の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 23 | docs/public-corpus.md | samples の表の時間（reeval_p95_ms 52.56 / 39.73 / 49.65、main_elapsed_s 43.08 / 37.75 / 34.56）と "samples では `completed` のほうが速く、部分集合とは逆になった" | unverifiable | NEEDS-USER | 前回の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 24 | docs/public-corpus.md | "強制でない流しの記録（…`forced` が false の 3674 件）は、右の入りきった正解文節（`right_done`）がすべて 3 以上（ちょうど 3 が 3286 件）だった" | unverifiable | NEEDS-USER | 前回の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
