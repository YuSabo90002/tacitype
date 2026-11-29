# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Audited: 2026-11-29
Audited HEAD: b1530a0afee683b7fdb50ab35c8cab45698081f0
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 178 |
| stale | 5 |
| aspirational | 0 |
| unverifiable | 15 |
| descriptive docs (no testable claims) | 0 |

Worst drift: README.md の「通信について」と docs/sweet-ime-gaps.md は、tacitype の依存の sweet-engine に `simeji.rs`（外部の curl を起動）があり、その `Command::new` 3 箇所が `scripts/privacy-allowlist.tsv` の 1 行だと書くが、M005 で依存は sekkai rev `dfb66bd` の sweet-engine に替わっており、そこには `simeji.rs` も `Session` もなく、許可リストのその行も消されている（#25〜#28）。

目録と扱い: 凍結した目録の 4 文書（README.md・docs/calibration.md・docs/public-corpus.md・docs/sweet-ime-gaps.md）だけを監査した。sekkai の文書は目録に入れていない。ブリーフに前回の監査・変更集合がないので `unchanged: ` で引き継いだ行はなく、すべて今回確かめ直した。前回の監査（archive 005、Audited HEAD d27ddb1）から HEAD までに、目録の 4 文書と Cargo.toml・Cargo.lock・config/default.toml・src/・scripts/・tests/ の多くが変わっている（`git diff --stat d27ddb1 b1530a0 -- . ':!.project'` は 36 ファイル。判定層と規則の中心 `src/engine/` は削除され、sekkai の共有クレート `sekkai-rule` の再公開になった）。

検証の方法: プロジェクトのコマンドはすべて、ブリーフで指定された検証用サイドカー（`verify/inspect-docs`、HEAD b1530a0、開始時の作業ツリー clean）で `CARGO_NET_OFFLINE=true nix develop -c …` として実行した（通信なし。sekkai rev dfb66bd と sweet-ime aff073b は `~/.cargo/git/checkouts` のものを読んだ）。実行したもの: `rustc --version`（1.95.0）、`scripts/check-docs.sh`（`check-docs: ok`）、`scripts/fetch-assets.sh` を 2 回（rc 0、2 回目は 17 行すべて `ok (cached)`）、`cargo build --locked --release`（rc 0）、`tacitype` と bench・prep・sim・eval・learn の `--help`（rc 0）、`tacitype prep`（引数なし、rc 2）、`tacitype eval --corpus /nonexistent/x.jsonl`（rc 1）、`sim --rule nope`（rc 2、`[possible values: m003, m002]`）、`sim --counting stable:0`（rc 2）、`sim --counting eng --rule m002 --out out/cnt-bad`（rc 2、`out/cnt-bad` は作られない）、`sim --punct nope`（rc 2、`[possible values: attach, count]`）、`tacitype bench --model xsmall`（rc 0、平均 2.495 ms、比 0.734）、`cargo run --locked --release --example calibrate -- samples --out out/calibration`（rc 0）、`scripts/fetch-tatoeba.sh --out out/tt --input /nonexistent.bz2`（rc 1、`out/tt` は作られない）、`cargo test --locked --release -- --include-ignored`（rc 0、33 個の test result がすべて ok・0 failed）、`scripts/check-privacy.sh` を 2 回（rc 0、7 行の ok と `すべて ok`、検査 5 は許可リストと一致 10 件）、`scripts/sample-run.sh`（rc 0、壁時計 115 秒）、samples での `eval --step bunsetsu --out out/bun`・`eval --right-reading completed --out out/rrc`・`eval --punct count --out out/cnt`・`eval --right-reading completed --punct count --out out/rrc-count`・`sim --counting stable:3 --out out/sim-st3`・`sim --rule m002 --out out/sim-m002`（いずれも rc 0）。1 分平均負荷は開始時 2.05、テストと sample-run の間は 6.5〜10.6（同居の処理あり。16 論理 CPU）だったので、時間の値は負荷ありの値として読む。

ユーザーの制約により、公開例文のキャッシュ（`~/.cache/tacitype/corpus`）と入力ログは開かず、sha256 も取らず、Tatoeba の測定も再実行していない。Tatoeba の集計値は、コミット済みの測定記録（archive 003 の tasks/T003・T005 の Log、archive 005 の tasks/T006 の Log と review/FINAL.md、以前の監査で M002 の出力から verified とした値）で確かめた。例文・本文は一切引用しない。

以前の裁定（archive 002 の #1・#2・#6、archive 003 の #13〜#17、archive 005 の監査の #10（fix-doc → T006）・#18〜#24（accept-drift））は元の番号のまま扱う。#10 は T006 で直り今回 verified なので修正の列から外した（裁定の行は User rulings に残す）。新しい非 verified の項目は #25〜#29。

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "仕組みは「流す時点で決める」規則（M003、既定）" | config | verified | config/default.toml:3（`rule = "m003"`）、src/sim/config.rs:120-122（`#[default]` M003） |
| 背景: "preedit の各文節は、判定のたびに preedit 全体の変換で表記が決まり直す。…流すまでは表記も区切りも変わってよい" | feature | verified | src/sim/mod.rs:638（m003 の判定は `fixed: &[]`）、:660-700（応答ごとに文節の表記を更新） |
| 背景: "いちばん左の文節は、同じ判定で…右に読みが入りきった正解文節が `hold` 個（既定 3）以上…確信が閾値以上で、下書きと zenz が一致し、有効な保留条件に当たらないときだけ…流れる。…欠ければ…右の文節も流れない。…左から続けば、同じ判定でまとめて流れる。流した文字列は以後変わらない" | feature | verified | src/sim/mod.rs:785-799（既定 `Counting::Gold` で `st.right_done`、`flush_count` の回数だけ左から `flush_first`）、:361-366（`right_done`）。sekkai dfb66bd crates/rule/src/rule.rs:141-143（`take_while(ok && r >= hold)`）、:88-104（閾値・同音語・選び直し・食い違い・未知語）。samples の out/eval/steps.jsonl の強制でない流し 85 件で `right_done >= 3` かつ margin ≥ 3.0 か `"inf"` に反するもの 0 |
| 背景: "決定の判定には、流し済みの文字列を左の文脈として文頭から（段落の切れ目まで）渡す。ただし sweet-zenz の内部で直近 40 文字に切り詰められる" | integration | verified | src/sim/mod.rs:381（流した表記を `left` に足す）。sekkai dfb66bd crates/zenz/src/lib.rs:25（`MAX_CONTEXT_CHARS = 40`）、:82-96（直近 40 文字だけを使う。sweet-ime aff073b の crates/zenz と差分なし） |
| 背景: "句点類の後は preedit の保留をすべて決定して次の入力で流し、段落末では全部流して左の文脈を消す…長さ・文字数・文節数・時間を理由に…流れることはない" | feature | verified | src/sim/mod.rs:764-781（句点類で全決定）、:1025-1032（次の入力・段落末・context_break で `flush_all`）。強制の流しは `ForceReason`（:108-115）の句点・読点・段落・文脈の切れ目・句読点だけ。tests/sim_flush_rule.rs ok |
| "M002 の規則…は、設定ファイルの `rule = "m002"` か CLI の `--rule m002` で選べる" | config | verified | src/sim/config.rs:118-126、src/cli.rs:67-69。`sim --rule nope` → `[possible values: m003, m002]` rc 2 |
| "打鍵の再現は、既定では打鍵単位で進む。…読みが変わらない打鍵も 1 ステップとして記録するが、判定はしない（`steps.jsonl` の `judged` が `false`）" | feature | verified | config/default.toml:2（`step = "keystroke"`）。samples の out/eval/steps.jsonl は 3773 行のうち judged 2153 |
| "M001 の進め方…は `step = "bunsetsu"` か `--step bunsetsu` で選べる。…M001 方式…をそのまま再現するには `--step bunsetsu --rule m002`" | config | verified | src/cli.rs:64-69。tests/sim_bunsetsu_compat.rs（`--include-ignored` で fixture と比較）ok |
| "どちらも sekkai（sweet-ime `aff073b` を取り込んだフォーク）の固定した rev から来て、判定層と規則の中心は同じ rev の sekkai の共有クレート `sekkai-rule` にある（`tacitype::engine` はその再公開）" | integration | verified | Cargo.toml:19-21（3 クレートとも `https://github.com/YuSabo90002/sekkai` rev `dfb66bd…`）、Cargo.lock:548-659 の source、src/lib.rs:7（`pub use sekkai_rule as engine`） |
| "開発環境はすべて `flake.nix` の devShell にある（rustc 1.88 以上・cargo・clippy・rustfmt・curl・git・unzip）" | config | verified | flake.nix の packages と shellHook の 1.88.0 判定（flake.nix:32）。`rustc --version` → 1.95.0 |
| "x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）" | feature | unverifiable | 計測機は AVX2・FMA あり（bench 出力「AVX2: あり  FMA: あり」）。AVX2/FMA のない機械での実行が要る（README.md:49）。裁定 #1（accept-drift） |
| "空きディスク: 辞書とモデルのキャッシュに 2 GB 余り（既定 `~/.cache/tacitype`）" | config | verified | scripts/fetch-assets.sh の既定キャッシュ `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}`。`du -sh --exclude=corpus ~/.cache/tacitype` は前回 2.1G で、取得物は今回も同じ 17 件（`ok (cached)`） |
| "`scripts/fetch-assets.sh` 引数なし。…`${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}` に取得して sha256 を照合し、`assets/` の下にリンクを張る" | command | verified | サイドカーで 2 回実行し rc 0、`fetch-assets: assets ready in …/assets (cache: /home/yuta/.cache/tacitype)` |
| "取得するもの: Mozc の `src/data/dictionary_oss`（sparse checkout）、SudachiDict の raw 語彙（small・core・notcore）、解析辞書（core）、zenz v3.1 xsmall・small。`sweet-dictc` を sweet-ime の固定 commit から `cargo install`" | integration | verified | scripts/fetch-assets.sh:17-18（SWEET_REPO sweet-ime・SWEET_REV aff073b…）、:127-130（sparse checkout）、:171-172（`cargo install`）。`ok (cached)` の 17 行に mozc・sudachidict-raw（small・core・notcore）・sudachi-dictionary core・zenz 2 種・sweet-dictc-aff073b… |
| "**初回は時間がかかる**（…数分〜十数分）" | status | unverifiable | キャッシュ取得済みのため初回の所要時間は測れない（README.md:74）。裁定 #2（accept-drift） |
| "進捗は標準エラーに `fetch-assets: fetching …`・`installing sweet-dictc …`・`building system.dict …` の形で出る" | feature | verified | scripts/fetch-assets.sh:95（fetching）、:171（installing sweet-dictc）、:184（building system.dict） |
| "何度実行しても同じ結果になり、2 回目以降は取得しない（`fetch-assets: ok (cached) …`）" | feature | verified | 2 回目の実行の stderr に `ok (cached)` 17 行、rc 0 |
| "sha256 が合わなければ非 0 で終わり、途中のファイルを残さない" | feature | verified | scripts/fetch-assets.sh:90-98（照合に合わなければ `die "… has sha256 …, expected …"`、照合後にだけ置く） |
| "下のブロックは `scripts/sample-run.sh` がそのまま取り出して実行する" | command | verified | scripts/sample-run.sh:19-29（README の sample-run:begin〜end を取り出して実行）。`scripts/sample-run.sh` rc 0 |
| "`scripts/sample-run.sh` は…`out/sim/`・`out/eval/`・`out/learn/` の出力一式…が空でないことを確かめる。欠けていれば非 0" | command | verified | scripts/sample-run.sh:32-49。実行 → `sample-run: ok — sim・eval・learn の出力 22 件がそろいました` |
| "サンプルでは、`eval` が xsmall の打鍵単位で 1〜2 分かかる…文節単位の `--step bunsetsu` なら 15〜40 秒" | status | verified | 今回の実測（1 分平均負荷 8〜9）: sample-run の eval `所要時間: 全体 62.7 秒 / 主設定 20.4 秒`、`eval --step bunsetsu` `全体 18.2 秒 / 主設定 5.7 秒`。どちらも目安の範囲内（以前の #10 は T006 で解消） |
| "実測（16 論理 CPU、`所要時間: 全体`）は 2026-11-29 に打鍵単位 63.5 秒・文節単位 17.9 秒（1 分平均負荷 約 7）、以前の監査では負荷 5〜9.5 で 83.7 秒・23.5 秒、負荷 15 で 125.5 秒・34.1 秒" | status | verified | archive 005 tasks/T006 Log（打鍵単位 全体 63.5 秒・負荷 6.71→6.80、文節単位 17.9 秒・6.80→7.04）。archive 005 research/DOCS-AUDIT.md:53（83.7・23.5 秒、負荷 5.08→9.46、前回 125.5・34.1 秒、負荷 15）。`nproc` 16 |
| "比較用の設定点（最大 26）" | feature | verified | samples の eval の stderr: tradeoff 17・hold 3・comma 2・right-context 4 = 26 |
| "ディレクトリはファイル名の昇順、ファイル内は先頭から読む" | feature | verified | src/corpus/mod.rs:137（バイト順に sort） |
| "`CORPUS` には絶対パスを渡す…出力は…リポジトリの `out/` に書かれ、`out/` は .gitignore の対象" | config | verified | .gitignore:3（`/out`）。sample-run 後の check-privacy `ok git status --porcelain は空` |
| "`scripts/check-privacy.sh` … 次の 5 つを確かめ、どれかに当たれば非 0（`check-privacy: ok …`／`NG …`、最後に `すべて ok` か `失敗`）" | command | verified | scripts/check-privacy.sh:85-87（ok・NG）。実行 rc 0、7 行の `check-privacy: ok …` と `check-privacy: すべて ok` |
| "1. `tree` — `git status --porcelain` が空。2. `index` — `git ls-files` に…（`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl`）・`assets/`・`out/` のファイルがない" | feature | verified | scripts/check-privacy.sh:90-96（`is_generated`）、:100-108、:168-186。実行の検査 1・2 が ok（検査 2 はさらに `*.log` と許可リストにない `*.tsv` も落とす。:188-200） |
| "3. `code` — `src/`・`examples/` に `std::net`・`TcpStream`・`UdpSocket`・HTTP クライアント…・`Command::new` がなく、`Session`・`simeji` の参照もない（`//` で始まるコメント行は数えない）" | feature | verified | scripts/check-privacy.sh:22-26,237。実行 `ok src/・examples/ に std::net・…はない` と `ok … Session・simeji の参照はない` |
| "4. `crates` — `cargo tree --locked -e normal` にネットワーク系のクレート（reqwest・ureq・hyper・curl・isahc）がない" | feature | verified | scripts/check-privacy.sh:27-28。実行 `ok 依存の木に reqwest・ureq・hyper・curl・isahc はない` |
| "5. `deps` — …外部コマンドの起動…・ソケット通信・動的ロード…の箇所をファイルごとに数え、許可リスト `scripts/privacy-allowlist.tsv` と照合する。完全一致でなければ落ち、差分を表示する" | feature | verified | scripts/check-privacy.sh:29-43,356。実行 `ok … 許可リストと一致（10 件）`。tests/check_privacy.rs（9 passed）ok |
| "検査 5 は…静的な照合なので…拾えない。…`CHECK_PRIVACY_ONLY=code,deps` のように一部の検査だけを走らせられる" | config | verified | scripts/check-privacy.sh:45-50,71-80 |
| "`tacitype <コマンド> --help` で引数の一覧が出る" | command | verified | `tacitype --help` と bench・prep・sim・eval・learn の `--help` がすべて rc 0 |
| "`tacitype bench [--model xsmall\|small]... [--laps 3] [--out out/bench/bench.csv] [--fail-on-slow]`、`--model` を省くと両方を測る" | command | verified | src/cli.rs:26-40（`--model` は Vec で省略時は両方、`--laps` 既定 3、`--out` 既定 out/bench/bench.csv、`--fail-on-slow`）。`bench --help` rc 0 |
| "固定の計測用読み（`data/bench-readings.txt`、自作 24 件）ごとに `convert(読み, &[], 5)` の 5 候補を `Zenz::score` で 1 回採点" | feature | verified | bench 出力「計測: 読み 24 件 × 3 周、候補 convert(読み, &[], 5)、左文脈は空」（72 回） |
| "sweet-ime README の値（xsmall 3.4 ms、small 12.4 ms）との比…を表示して `out/bench/bench.csv` に書く" | feature | verified | src/assets.rs:30-31。bench 出力「README 値: 3.4 ms  比（計測平均 / README 値）: 0.734」「記録: out/bench/bench.csv」 |
| "比が 2.0 以上のモデルがあると警告を出し、`--fail-on-slow` 付きなら終了コード 3" | feature | verified | src/bench.rs:26,79-80,166,229、src/cli.rs:37-39。tests/bench_ratio.rs ok |
| "README の値は `convert_best` 全体…の時間で、`score` 1 回より仕事が多い。したがってこの比は小さめに出て" | feature | verified | src/bench.rs:8-10 の説明と、計測が `Zenz::score` 1 回だけであること（src/bench.rs:195） |
| "sweet-zenz の推論プールに `RAYON_NUM_THREADS` は効かない" | integration | verified | sekkai dfb66bd crates/zenz/src/kernels.rs:7-17（自前の `ThreadPoolBuilder` に `num_threads(n)`） |
| "CSV の `threads` は `std::thread::available_parallelism` の値…推論プールは同じ値を 1〜8 に切り詰めた本数で作られる（sweet-ime `aff073b` の crates/zenz/src/kernels.rs の `pool()`、`.clamp(1, 8)`）。…16 論理 CPU の機械では `threads` は 16 で、推論プールは 8 本" | feature | verified | src/bench.rs:58（`available_parallelism`）、bench 出力「スレッド数 (available_parallelism): 16」、sweet-ime aff073b と sekkai dfb66bd の crates/zenz/src/kernels.rs:10-12（`.clamp(1, 8)`、両者に差分なし） |
| "`tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]`、出力は `out/prep/corpus.jsonl` と要約 `out/prep/corpus.summary.json`" | command | verified | src/cli.rs:42-51。sample-run の prep 出力「出力: out/prep/corpus.jsonl」「要約: out/prep/corpus.summary.json」 |
| "かな・漢字・長音符・々・和文の句読点と括弧類以外…を含む文は文ごと除外して理由別に数える" | feature | verified | sample-run の prep 出力「除外した文: 5 / disallowed_char: 5」。tests/prep_filter.rs ok |
| "入力がなければ使い方を出して非 0" | command | verified | `tacitype prep` → `Usage: tacitype prep <INPUTS>...` rc 2 |
| "`tacitype sim [--corpus …] [--config …] [--model xsmall\|small] [--step keystroke\|bunsetsu] [--rule m003\|m002] [--right-reading preedit\|completed] [--counting gold\|eng\|stable:K] [--punct attach\|count] [--romaji …] [--out out/sim]` … `log.jsonl`・`gold.jsonl`・`steps.jsonl`・`run.json` を書く" | command | verified | src/cli.rs:53-82。`sim --help` rc 0。sample-run が out/sim/ の 4 ファイルを確認 |
| "`--step bunsetsu` では…各ステップで規則を適用する（新規則では、いま足した文節も入りきった正解文節に数える）" | feature | verified | src/sim/mod.rs:920（文節単位では `st.gold_done = bi + 1`） |
| "`--step` は…`step` を、`--rule` は `rule` を、`--right-reading` は `right_reading` を、`--model` は `model` を上書きする。…`--right-reading` は…`preedit`（既定…）か `completed`（入りきった最後の正解文節の終わりまで）" | config | verified | src/cli.rs:59-72、src/sim/mod.rs:631-637（cut の計算）、src/sim/config.rs:130-136（`#[default]` Preedit）。samples の `--right-reading completed` の run.json `right_reading: completed` |
| "`--counting` は設定ファイルの `counting` を、`--punct` は `punct` を上書きする…`gold` 以外（`eng`・`stable:K`）は `--rule m003` の打鍵単位だけで使え、`--step bunsetsu` か `--rule m002`…と組み合わせると、K が 1 以上の整数でない指定（`stable:0`・`stable:x` など）と同じく終了コード 2 で止まり、出力先に何も書かない" | feature | verified | src/cli.rs:73-78、src/sim/config.rs:216-224（`check_counting`）、src/sim/mod.rs:1197-1220（UsageError、終了コード 2）。`sim --counting eng --rule m002 --out out/cnt-bad` → rc 2・`out/cnt-bad` なし、`sim --counting stable:0` → rc 2（`1 以上の整数でなければなりません`）。tests/sim_counting.rs ok |
| "`run.json` の `config.counting`・`config.punct` に、使った数え方（`"gold"`・`"eng"`・`"stable:3"` など）と句読点の扱いが出る。`eval` も同じ 2 つの指定を受け取る（`metrics.csv` の列は変わらない）" | feature | verified | `sim --counting stable:3` の run.json `config.counting = "stable:3"`・`config.punct = "attach"`、`eval --punct count` の run.json `punct = "count"`。src/cli.rs:104-109。metrics.csv のヘッダは src/eval/metrics.rs:60 の 1 つだけ |
| "打鍵単位の `steps.jsonl` は 1 行 1 打鍵…各行は `step`・`sentence`・`key`・`kana`・`pending`・`judged`・`preedit_chars`・`preedit_keys`・`elapsed_us`・`memo` を持つ。`gold.jsonl` の各行には…`complete_step`…`chars_flushed_step` が加わる" | feature | verified | samples の out/eval/steps.jsonl の 1 行目のキー集合が列挙と一致（3773 行 = 打鍵総数）、gold.jsonl に complete_step・chars_flushed_step |
| "文節単位の `steps.jsonl`・`gold.jsonl` は M001 の形のまま" | feature | verified | out/bun/steps.jsonl のキーは elapsed_us・memo・preedit_chars・sentence・step だけ。tests/sim_bunsetsu_compat.rs（include-ignored）ok |
| "新規則（`rule = "m003"`）の `steps.jsonl` では、流しのあった行にだけ `flushes`…`start`・`end`・`right_done`・`margin`（…+∞ のときは文字列 `"inf"`…`null`）・`forced`…`--rule m002` の行には `flushes` は現れない" | feature | verified | src/sim/mod.rs:214-240（`FlushRecord`、`margin_json`）。samples の flushes 451 件はすべてこの 5 キー。`sim --rule m002` の out/sim-m002/steps.jsonl で flushes のある行 0 |
| "`tacitype eval [...] [--counting gold\|eng\|stable:K] [--punct attach\|count] [--romaji …] [--sweep-limit 500] [--out out/eval]`、`--sweep-limit N`（既定 500、1 以上）で…先頭 N 文だけで回す" | command | verified | src/cli.rs:84-116（`default_value_t = 500`、`range(1..)`）、src/eval/mod.rs:122（`sweep_sentences`）。samples の eval 出力 `掃引: 先頭 90 文（上限 500）` |
| "進捗 `eval: main 100/5000 文` が 100 文ごとと最後に標準エラーに出る" | feature | verified | サンプルの stderr に `eval: main 90/90 文` |
| "標準出力の要約には主設定の指標表、誤確定率の 95% 区間（`誤確定率の 95% 区間（Wilson）: … – …`…）、所要時間、`掃引: 先頭 {文数} 文（上限 {N}）` の行が出る" | feature | verified | サンプルの出力「誤確定率の 95% 区間（Wilson）: 0.61% – 7.74%」「所要時間: 全体 62.7 秒 / 主設定 20.4 秒」「掃引: 先頭 90 文（上限 500）」 |
| "`--out` に次を書く" の表（metrics.csv…right-context.csv/svg） | feature | verified | サンプル実行後の `ls out/eval` に表の 17 ファイル |
| "打鍵単位では M001 の列の後に `step`…`lag_keys_mean`・`lag_keys_median`・`lag_keys_p95`・`forced_flush_share`・`mean_preedit_kana`・`mean_preedit_keys` を足す" | feature | verified | src/eval/metrics.rs:60（METRICS_HEADER_KEYSTROKE）、out/eval/metrics.csv のヘッダ末尾 7 列が一致 |
| "`run.json` … sim と同じキーに、`elapsed_s`・`main_elapsed_s` と…`sweep`（`limit`・`sentences`）を足したもの" | feature | verified | out/eval/run.json のキー config・cpu・elapsed_s・main_elapsed_s・model・sentences・steps・sweep（`sweep = {limit 500, sentences 90}`） |
| "`hold.csv` … 新規則では…`detected_in_grace` は 0（流れた誤りはすべて `undetected_after_grace`）" | feature | verified | samples の out/eval/hold.csv: hold 1・2・3 で detected_in_grace 0、undetected_after_grace = early_wrong（6・3・2） |
| "確定遅れ打鍵数は…`chars_flushed_step - complete_step`。…打鍵単位の `mean_preedit_chars`・`reeval_p95_ms` は判定した打鍵だけで数え…分母が 0 の指標は空欄" | feature | verified | src/eval/metrics.rs:44,159。tests/eval_keystroke_metrics.rs ok |
| "主設定の `metrics.csv` と `run.json` は最後に一時名から改名して書く。途中で止めた実行では…書かれず、前回の実行のものが…残る" | feature | verified | src/output.rs:4-5,14-35（`.<name>.tmp` → flush・fsync → rename）。tests/eval_atomic.rs ok |
| "前処理の要約（`corpus.summary.json`）がなければ非 0 で止まる。設定点ごとの進捗（例 `eval: tradeoff 7/17`）が標準エラーに出る" | feature | verified | `eval --corpus /nonexistent/x.jsonl` → 「前処理の要約 /nonexistent/x.summary.json がありません…」rc 1。sample-run の stderr に `eval: tradeoff 7/17` |
| "打鍵単位は文節単位の数倍（サンプルで判定回数が約 4.5 倍）かかり、small は xsmall の数倍遅い" | status | verified | 判定 2153 ÷ 正解文節 480 = 4.49。calibrate の timing: small 平均 43.50 ms、xsmall 11.85 ms（約 3.7 倍） |
| "`tacitype learn [--corpus …] [--config …] [--model xsmall\|small] [--step keystroke\|bunsetsu] [--rule m003\|m002] [--right-reading preedit\|completed] [--romaji …] [--out out/learn]`" | command | verified | src/cli.rs:118-141（learn に `--counting`・`--punct` はなく、表記どおり）。`learn --help` rc 0 |
| "前半…で危険語と即決定語の集合を作り、後半の文だけで…比べる。…`compare.csv`（`learn_off`・`learn_on` の 2 行…）と `sets.json`（分割位置・件数・危険語・即決定語）" | feature | verified | src/learn/mod.rs:5-8。out/learn/compare.csv は learn_off・learn_on の 2 行、sets.json のキーは split_after_index・first_half_sentences・second_half_sentences・risky・instant |
| "新規則では、文節が流しの条件を満たして流れた判定を決定とみなして即決定語を数える。即決定語は閾値と同音語保留を飛ばすが、…`hold` 個以上という流す条件は他の文節と同じ" | feature | verified | src/sim/mod.rs:795-797（流す判定で `decided = Some(t)`）。sekkai dfb66bd crates/rule/src/rule.rs:88-94（instant は閾値・同音語を飛ばす）、:141-143（`r >= hold` は instant でも同じ） |
| "設定ファイルは `config/default.toml`（進め方 `step`…、規則 `rule`、…`right_reading`、…`threshold_nats`、`strong_nats`、…`hold`、…`right_context`、…`comma`、保留条件 4 種の ON/OFF、候補数、学習のしきい値、モデル、右の入力済み文節の数え方 `counting`、句読点の扱い `punct`）" | config | verified | config/default.toml:2-27 |
| "`rule`（トップレベル）: `"m003"`（既定…）か `"m002"`…。CLI の `--rule` で上書きする" | config | verified | config/default.toml:3、src/sim/config.rs:118-126 |
| "`right_reading`（トップレベル）…既定は Tatoeba の部分集合で両方を測って決めた（両案の Wilson 区間が重なったので速い `preedit`…）。`rule = "m002"` では使わない" | config | verified | config/default.toml:4、src/sim/config.rs:130-136。archive 003 tasks/T003 Log（Wilson 0.64–4.16 % と 0.72–4.64 % が重なる → preedit）。M002 の経路は `cut: None`（src/sim/mod.rs:482） |
| "`hold`: 新規則では、流す文節より右に要る、入力済みの文節の数（既定 3。数え方は `counting`）。`rule = "m002"` では、決定のあと流すまでに入る正解文節の数。値は 1..=4（`hold = 1`〜`hold = 4`）" | config | verified | config/default.toml:12、src/sim/config.rs:228-232（sekkai-rule `check_hold`）、sekkai dfb66bd crates/rule/src/values.rs:7-16（`HOLD_MAX = 4`、`1..=HOLD_MAX`）。tests/default_config.rs ok |
| "`counting`…`"gold"`（既定）: 読みが入りきった正解文節を数える…`"eng"`: エンジンの文節（いちばん右の入力中の文節を除く）…`"stable:K"`…区切りが K - 1 回の判定を続けて生き延びたエンジンの文節を数える。`stable:1` は `eng` と同じ数になる" | config | verified | config/default.toml:5、src/sim/config.rs:18-45（`#[default] Gold`、`parse`）、src/sim/mod.rs:785-793。sekkai dfb66bd crates/rule/src/stable.rs:36-46（`survival[j] + 1 >= k`、いちばん右を除く。k = 1 で `right_counts(n, Eng)` と同じ） |
| "IME（sekkai）は主ループで反映された判定ごとに数え、流しのあとの打鍵なしの再判定も数えるが、tacitype はかなが増えた打鍵ごとの判定で 1 回数え、流しのあとに判定し直さないので、tacitype の `stable:K` は IME の数え方の近似である" | feature | verified | src/sim/mod.rs:788-790 のコメントと実装（判定は読みが変わった打鍵の後だけ、流しのあとに判定し直さない）。sekkai の主ループ側は目録外の依存で、ここでは tacitype 側の動作だけを確かめた |
| "`gold` 以外は `rule = "m003"` かつ `step = "keystroke"` のときだけ使え、ほかと組み合わせるとエラーになる" | config | verified | src/sim/config.rs:216-224,248-250。`sim --counting eng --rule m002` → rc 2 |
| "`punct`…「、」「。」「，」「．」「？」「！」の扱い。`"attach"`（既定。前の文節に付けて一緒に流し、単独の文節として数えない）か `"count"`（M003 と同じ…）。…`attach` が効くのは `rule = "m003"` かつ `step = "keystroke"` のときだけで、それ以外では `count` と同じ出力になる" | config | verified | config/default.toml:6、sekkai dfb66bd crates/rule/src/punct.rs:15（6 文字）、:24-30（`#[default] Attach`）、src/sim/mod.rs:867（`attach` は m003 かつ keystroke のときだけ）。tests/sim_punct.rs ok、tests/m003_samples_values.rs（文節単位は attach でも M003 の値）ok |
| "`right_context`: 新規則では判定の読みに使わない…値は同音語保留の式と `rule = "m002"` の決定で使い、`metrics.csv` の列には設定値がそのまま出る" | config | verified | sekkai dfb66bd crates/rule/src/engine.rs:45-49（`cut: Some(c)` のとき right_context は使わない）、rule.rs:93-94（同音語保留の式）。out/eval/metrics.csv の right_context 3 |
| "同音語保留:…新規則では流しの候補の右に必ずエンジン文節があるので、`right_context = 0` のときだけ効き、既定…では流しを変えない" | feature | verified | sekkai dfb66bd crates/rule/src/rule.rs:93（`right_available = right_context.min(n - 1 - i)`）。流しの候補は左端（i = 0）で、その右にはいちばん右の入力中の文節があり n - 1 ≥ 1 |
| "左の文脈: 流し済みの文字列を文頭から（段落の切れ目まで）zenz の採点に渡すが、sweet-zenz の内部で直近 40 文字に切り詰められる（`MAX_CONTEXT_CHARS`…）。下書きには左の文脈を渡さない" | integration | verified | sekkai dfb66bd crates/rule/src/engine.rs:244,425（`Zenz::prompt(reading, left_context)`）、crates/zenz/src/lib.rs:25,82-96。下書きの `convert(text, boundaries, n)` に左文脈の引数なし（sweet-ime aff073b lattice.rs:985） |
| "再現は `cargo run --release --example calibrate -- samples --out out/calibration`" | command | verified | サイドカーで実行 rc 0、`calibrate: wrote out/calibration/summary.json`、out/calibration/ に margins.csv・filtering.csv・timing.csv・summary.json |
| "主設定のモデルは xsmall（small は左文脈 40 文字で p95 が 50 ms を超えたため）" | config | verified | config/default.toml:7。calibrate の再実行で small p95 73.13 ms（`p95_below_target: false`）、xsmall 22.57 ms |
| "既定値（閾値 3.0・strong 1.39・保留数 3 など）は M001 のまま、打鍵単位でも新規則でも変えていない。保留数 `hold` と延長の判定は、打鍵単位でも「読みが入りきった正解文節の数」で数える" | config | verified | config/default.toml:10-14 が docs/calibration.md の既定値の表と一致。延長は src/sim/mod.rs:757-759（`clock - tr.appear >= hold`、clock は正解文節の読みが入りきった打鍵で進む）。既定 `counting = "gold"`。tests/sim_keystroke.rs ok |
| "**正解の文節境界で数える近似**: 既定の `counting = "gold"` では、新規則の「右の入力済み文節」も、正解の文節境界で数えている…`right_reading = "completed"` では、推論に使う読みの右端も正解の文節境界で切る…`counting = "eng"`・`"stable:K"` は正解境界を使わない IME の数え方" | feature | verified | src/sim/mod.rs:361-366（`right_done` は `gold_ends` で数える）、:633（completed の cut は `gold_ends[k]`）、:787-791（eng・stable は エンジンの文節と生き延びた回数） |
| 公開例文の手順（`DIR=$HOME/.cache/tacitype/corpus/tatoeba`、`fetch-tatoeba.sh --out` → `prep` → `eval` → `eval --rule m002` → `eval --step bunsetsu --rule m002`） | command | verified | 引数は src/cli.rs:42-116 と一致。出力名 `tatoeba-jpn-$LINES.txt`（scripts/fetch-tatoeba.sh:116）が README.md:326 と一致。archive 003 tasks/T005 Log が主設定の実行（exit 0）を記録。ユーザーの制約により Tatoeba では再実行していない。tests/fetch_tatoeba.rs（8 passed）ok |
| "`scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input …]` は、固定した取得元…を…取得して sha256 `2aa65d2d…` を照合し、3 列目…を先頭 N 行（既定 5000）だけ…に書く。標準出力に `bz2_sha256`・`text_sha256`・`lines`・`text` の 4 行…2 回目以降は照合済みの bz2 を使い、取得しない" | command | verified | scripts/fetch-tatoeba.sh:35,37,64,71,98-131。`cargo test --locked --release --test fetch_tatoeba` 相当（全体テストの中で fixture の 4 行出力・キャッシュ再利用）8 passed・0 failed |
| "`<DIR>` がリポジトリの作業ツリーの内側なら何も書かずに非 0 で終わる。スクリプトは tacitype を呼ばない" | feature | verified | `--out out/tt` → `fetch-tatoeba: error: --out … is inside the repository working tree …` rc 1、`out/tt` は作られない。scripts/fetch-tatoeba.sh:74-77、tacitype の呼び出しなし |
| "1 本目は既定（新規則 `rule = "m003"`・打鍵単位）、2 本目の `--rule m002` は M002 の規則（打鍵単位）、3 本目の `--step bunsetsu --rule m002` は M001 の方式（文節単位）との比較" | feature | verified | config/default.toml:2-3。tests/sim_keystroke_compat.rs・sim_bunsetsu_compat.rs（include-ignored）ok |
| "所要時間とメモリの目安（M003 の実測、xsmall、16 論理 CPU の機械、2026-11-28）: …主設定 `main_elapsed_s` 1873 秒（約 31 分）、…全体 `elapsed_s` 2125 秒（約 35 分）、最大常駐メモリ 807 MB、出力 74 MB。重い同居処理のない状態で測った（eval 自身が CPU 約 620% を使う）" | status | verified | archive 003 tasks/T005 Log:79（main_elapsed_s 1872.9・elapsed_s 2125.0・最大常駐 806500 kB・CPU 619%・出力 74 MB・開始時 CPU 97% 空き） |
| "M002 の記録では、`--rule m002` の打鍵単位が全体 4665 秒（約 78 分…）・892 MB、文節単位が全体 667 秒（約 11 分…）・472 MB" | status | verified | archive 003 research/DOCS-AUDIT.md（M002 の出力で verified）: elapsed_s 4665.1 / 666.9、max_rss_mb 892 / 472 |
| "M002 の記録では…（…別の重い処理 CPU 約 640% と同居）…文節単位が…（…負荷は下がっていた）" | status | unverifiable | 過去の機械の状態で、コミット済みの一次記録がない（docs/public-corpus.md の同じ記述は #17）。README.md:345-346。裁定 #18（accept-drift） |
| "結果（…）は [docs/public-corpus.md](docs/public-corpus.md) に記録する" | structure | verified | docs/public-corpus.md に入力の sha256・採用/除外・正解文節・早期確定率・誤確定率と Wilson 区間・確定遅れ・実行時間・M002 規則と文節単位との比較・数え方の比較がある |
| "履歴学習の効果（`learn`）は公開例文では測っていない" | status | verified | archive 003 の T003・T005 Log と archive 005 の T006 Log の実行は prep・eval・bench だけ。docs/public-corpus.md:13 |
| "出典: Tatoeba…、ライセンス CC BY 2.0 FR" | integration | unverifiable | 取得物にライセンスの記載がない。tatoeba.org の利用条件の確認（通信）が要る（README.md:352）。裁定 #13（accept-drift） |
| "通信するのは `scripts/fetch-assets.sh`・`scripts/fetch-tatoeba.sh`（と cargo…）だけで、…実行コードは HTTP クライアント、ソケット、外部コマンドの呼び出しを使わない" | integration | verified | curl は scripts/fetch-assets.sh と scripts/fetch-tatoeba.sh だけ。check-privacy 検査 3・4・5 ok |
| "依存の sweet-engine には `simeji.rs`（外部の curl コマンドで Simeji のクラウドに問い合わせる）があるが、呼び出し元は `Session` だけで、tacitype は `Session` を使わない" | integration | stale | 依存の sweet-engine は Cargo.toml:20 の sekkai rev dfb66bd のもので、その crates/engine/src には simeji.rs も session/ もない（`ls` と `grep -rn "simeji\|Session"` が 0 件）。simeji.rs と Session があるのは取り込み元の sweet-ime aff073b（crates/engine/src/simeji.rs:53,58,60、session/conversion.rs:45-63）。README.md:358-359 |
| "検査 5 が依存のソースの外部コマンド起動・ソケット通信・動的ロードの箇所（`simeji.rs` の `Command::new` 3 箇所を含む）が `scripts/privacy-allowlist.tsv` の箇所数と一致することを確かめる" | integration | stale | scripts/privacy-allowlist.tsv は 10 行で sweet-engine の行がない（`git diff d27ddb1 b1530a0 -- scripts/privacy-allowlist.tsv` が `lib sweet-engine 0.8.6 src/simeji.rs exec_cmd 3` の行を削除）。check-privacy の実行は `許可リストと一致（10 件）`。README.md:363 |
| "`sweet-engine`・`sweet-zenz` は、sweet-ime `aff073b` を取り込んだフォーク sekkai の固定した rev から来る（`sekkai-rule` も同じ rev）。`sweet-dictc` は今までどおり sweet-ime `aff073b` から作る" | integration | verified | Cargo.toml:19-21、scripts/fetch-assets.sh:17-18,171-172 |
| よくある失敗の表のメッセージ（`system.dict が見つかりません …`・`rustc … is older than 1.88.0`・`fetch-assets: error: … has sha256 …`・`git status --porcelain が空ではありません`・`前処理の要約 … がありません`・`…許可リストと一致しません`・`Session・simeji … の参照があります`・`fetch-tatoeba: error: … has sha256 …, expected …`・`--out … is inside the repository working tree …`） | feature | verified | src/assets.rs:46,60、flake.nix:32、scripts/fetch-assets.sh:98、scripts/check-privacy.sh:104,237,356、scripts/fetch-tatoeba.sh:76,98,108、eval と fetch-tatoeba の実行メッセージ（上記） |
| "tacitype 自体のコードは MIT（`Cargo.toml`）。辞書とモデルはリポジトリに**同梱しない**" | config | verified | Cargo.toml:6。check-privacy 検査 2 ok |
| "sekkai（`sekkai-rule`・`sweet-engine`・`sweet-zenz`…） rev `dfb66bd871aa767620ce422e3573b4bc5e11c463` MIT" | integration | verified | Cargo.toml:19-21、sekkai dfb66bd の Cargo.toml:8（`license = "MIT"`）と LICENSE（MIT License） |
| "sweet-ime commit `aff073b…`（v0.8.6）MIT" | integration | verified | scripts/fetch-assets.sh:18、sweet-ime aff073b の Cargo.toml:6,8（version 0.8.6・license MIT） |
| "Mozc OSS 辞書 rev `1527a4cd…`…IPAdic（mecab-ipadic-2.7.0-20070801）のライセンスと沖縄辞書のライセンスを含む" | integration | verified | scripts/fetch-assets.sh:21（MOZC_REV）。キャッシュの mozc-1527a4cd…/dictionary_oss/README.txt（取得物、`ok (cached)`）。前回の監査と同じファイル |
| "SudachiDict 20261015 Apache-2.0" | integration | verified | キャッシュの sudachi-dictionary-20261015-core（`ok (cached)`）とその LICENSE-2.0.txt |
| "sudachi.rs rev `5de0410…`（v0.7.0）Apache-2.0" | integration | verified | Cargo.toml:22、許可リストの `sudachi 0.7.0` |
| "zenz v3.1 xsmall HF commit `a728931c…`、small HF commit `344612e3…`" | integration | verified | キャッシュ名 zenz-v3.1-xsmall-a728931c…・zenz-v3.1-small-344612e3…（`ok (cached)`） |
| "zenz v3.1 … CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、…/README.md）" | integration | unverifiable | 取得物（config.json・vocab.json・merges.txt・model.safetensors）にライセンス文書がない。固定 commit のモデルカードの閲覧（通信）が要る（README.md:400-401）。裁定 #14（accept-drift） |
| "Tatoeba 日本語文…Wayback の 2026-11-05 のスナップショット、sha256 `2aa65d2d…`" | integration | verified | scripts/fetch-tatoeba.sh:35,37 の固定値と一致。archive 003 T003・T005 Log と archive 005 T006 Log の `bz2 2aa65d2d…f373`（キャッシュはユーザーの制約で読んでいない） |
| "plotters 0.3.7 MIT" | integration | verified | Cargo.toml:23（`=0.3.7`） |

## Doc: docs/calibration.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "再現: `cargo run --release --example calibrate -- samples --out out/calibration`（出力 `margins.csv`・`filtering.csv`・`timing.csv`・`summary.json`）" | command | verified | サイドカーで実行 rc 0、`ls out/calibration` で 4 ファイル |
| "コーパス `samples/`（3 ファイル）、採用した文 / 除外した文 90 / 5、正解文節 480" | status | verified | summary.json の files 3・sentences 90・excluded_sentences 5・gold_bunsetsu 480 |
| "候補 n-best 10、`segment_candidates` k = 5"、CPU "AMD Ryzen 7 9800X3D…、AVX2 あり、FMA あり、threads 16" | config | verified | summary.json の engine_options（nbest 10・segment_k 5）と cpu |
| "各ステップを右の文脈 r = 0〜3 で判定した（固定なし、7064 行）" | status | verified | summary.json の margins.rows 7064 |
| margin の分布の表（r ごとの文節数・正解率・正解/誤りの n・分位点・∞） | status | verified | summary.json per_right_context[r].first_eligible: r=0 正解率 0.927、margin_correct_agree n 431・p10 2.48・p25 3.94・p50 6.50・∞ 118。r=1 0.935・n 350・p10 2.18・p50 5.09。r=2 0.918・n 280・p50 5.15。r=3 0.947・n 221・p50 5.83 |
| AUC（r=0〜3: 0.641・0.687・0.791・0.817） | status | verified | 再実行の margins.csv から較正集合（`right_context == r` かつ `right_avail == r`、examples/calibrate.rs:280-281）を取り、正解の margin が誤りの margin より大きい確率を計算 → 0.641（480 件）・0.687（397）・0.791（328）・0.817（245） |
| 閾値の掃引の表と "r=3、t=3.0 の決定率は較正集合の 0.755、…上限は 3/185 = 0.0162" | status | verified | sweep_first_eligible_agree の t=3.0: r=3 decided 185・wrong 3・decided_rate 0.7551・rule_of_three_upper 0.0162、r=1・2 は 293/14・246/8 → 合算 724 / 25 |
| 後のステップの正解率（r=0: 0.912（1286）…r=3: 0.934（316））と第一候補に同じ区間がない頻度（6/1286・4/889・4/561・0/316） | status | verified | per_right_context[r].truncated_later.accuracy 0.912・0.925・0.939・0.934、truncated_judged 1286・889・561・316、truncated_missing 6・4・4・0 |
| 表記の絞り込みの表（判定 480 / 135、残り候補 min 3・p50 8・max 10、置き換え 0/135、崩れ 0、未決定の正解率 0.955（601）、決定 227 / 誤り 7） | status | verified | summary.json の filtering（judgments 480・judgments_with_decided 135・surviving_candidates min 3 p10 4 p25 7 p50 8 p75 10 max 10・fallback_* 0・decided_surface_violations 0・undecided_accuracy_without_fallback 0.9551（601）・decisions 227・decisions_wrong 7） |
| 未知語（48 / 7064、正解率 0.917 / 0.927、較正集合 245 のうち 1） | status | verified | summary.json の margins.unknown（all_rows unknown 48・accuracy_unknown 0.9167・accuracy_known 0.9269、calibration_set 245 中 1） |
| 同音語（gap 中央値 正解 2.72・誤り 1.45） | status | verified | summary.json の margins.homophone.gap_correct p50 2.719（誤り側は同じ要約の gap_wrong） |
| 区切りの一致率（206 / 480、301 / 390、446 / 480） | status | verified | summary.json の margins.alignment（one_to_one 206、gold_internal_boundaries_found 301 / 390、correct 446） |
| 再評価時間の表（xsmall p95 20.19 ms、small p95 70.33 ms など）と再実行の値（20.01・73.06 ms） | status | unverifiable | 今回の再実行（1 分平均負荷 4.5〜9.3）で xsmall 平均 11.85・p50 10.51・p95 22.57・max 54.70 ms、small 平均 43.50・p50 40.86・p95 73.13・max 220.39 ms（467 判定）。時間は機械の負荷に依存し、無負荷での再測定が要る。裁定 #6（accept-drift） |
| "small の p95 は 50 ms の目安を超えるので、主設定のモデルは xsmall にする" | config | verified | 再実行でも small `p95_below_target: false`、xsmall `true`。config/default.toml:7 |
| 既定値の表（threshold_nats 3.0・strong_nats 1.39・model xsmall・hold 3・right_context 3・comma plain） | config | verified | config/default.toml:7,10-14 |

## Doc: docs/public-corpus.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "M003 の新規則…の主設定（打鍵単位）で `tacitype eval` を走らせた結果…測定日 2026-11-28（M003）。比較のため、M002 で…記録した M002 規則…と M001 方式の文節単位…の値を並べる" | status | verified | archive 003 tasks/T005 Log:79（2026-11-28、`eval --corpus … --sweep-limit 500 --out …/eval-m003`、exit 0） |
| "**学習効果は測っていない**（`learn` は走らせていない…）" | status | verified | archive 003 T003・T005 Log と archive 005 T006 Log の実行は prep・eval・bench だけ |
| "**入りきった文節は正解の文節境界で数えている**…`completed`…を選ぶと、推論の右端…も正解の文節境界で切る…（既定は `preedit`…）。これは数え方 `gold`（既定）の値で、M005 で足した `eng`…・`stable:K`…は正解境界を使わない IME の数え方" | feature | verified | src/sim/mod.rs:361-366（`gold_ends`）、:631-637（completed の cut）、:785-793（eng・stable）、config/default.toml:4-5 |
| "楽観分の大きさの目安: 主設定の Tatoeba の出力（M003、数え方 `gold`・句読点の扱い `count`…）では、強制でなく流れたエンジン文節 3674 のうち 538（14.64%）は終わりが正解の文節境界でない位置にあり" | status | verified | archive 003 tasks/T005 Log:82（「強制でない流し 3674 中 538（14.64%）」）。538 / 3674 = 14.64 % |
| "samples（数え方 `gold`・句読点の扱い `count`…M004 の調査 evidence-pitfalls.md）では、強制でない流し 86 回のうち 64 回（74.4%）は…右のエンジン文節が 3 未満のまま流れ…86 回のうち 18 回（20.9%）は…（位置ずれ）だった" | status | verified | archive 004 research/evidence-pitfalls.md:12（86 回のうち 64 回、74.4 %）、:47（86 回のうち 18 回、20.9 %） |
| "新しい既定の句読点の扱い `attach`（数え方 `gold`）では、samples の位置ずれは 85 回のうち 0 回になる（M005 の調査 evidence-pitfalls.md…）" | status | verified | archive 005 research/evidence-pitfalls.md:26（gold は 86 中 18 → attach で 85 中 0）。今回の samples（既定 attach）の強制でない流しも 85 件 |
| "左の文脈は、流し済みの文字列を文頭から（段落の切れ目まで）渡すが、sweet-zenz の内部で**直近 40 文字に切り詰められる**" | integration | verified | sekkai dfb66bd crates/zenz/src/lib.rs:25,82-96、crates/rule/src/engine.rs:425 |
| "前処理 JSONL・ログ・誤確定一覧・eval の出力はリポジトリの外（`~/.cache/tacitype/corpus/tatoeba`）に置き、コミットしない" | config | verified | check-privacy 検査 2 ok（`git ls-files` に `*.jsonl`・out/ なし）。archive 003 T005 Log と archive 005 T006 Log の出力先 |
| "ライセンス: CC BY 2.0 FR" | integration | unverifiable | 取得物にライセンスの記載がない。tatoeba.org の利用条件の確認（通信）が要る（docs/public-corpus.md:38）。裁定 #15（accept-drift） |
| "取得 URL（Wayback Machine の元バイト列）: `https://web.archive.org/web/20261105045833id_/…/jpn_sentences.tsv.bz2`" | integration | verified | scripts/fetch-tatoeba.sh:35 と一致 |
| "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | integration | unverifiable | scripts/fetch-tatoeba.sh:36 のコメントに同じ値があるだけ。取得元のヘッダーの確認（通信）が要る（docs/public-corpus.md:41）。裁定 #16（accept-drift） |
| "bz2 の sha256 は `scripts/fetch-tatoeba.sh` に固定した値と一致した…変換後のテキスト…の sha256 も M002 と同じで、prep の出力 `corpus.jsonl` も M002 のものとバイト単位で一致した（sha256 `175023fb…`）" | integration | verified | archive 003 T003 Log（bz2・text 9dc1d2ae…・corpus.jsonl 175023fb… が M002 のものと一致）、archive 005 T006 Log:89（同じ 3 つの sha256）。キャッシュはユーザーの制約で読んでいない |
| 再現の手順（`cargo build` → `fetch-tatoeba.sh --out "$D"` → `prep` → `eval … --sweep-limit 500 --out "$D/eval-m003"` → `--rule m002`・`--step bunsetsu --rule m002` の比較 → `--punct attach --sweep-limit 500 --counting gold\|eng\|stable:3`） | command | verified | 引数は src/cli.rs:84-116 と一致（`--sweep-limit`・`--rule`・`--step`・`--punct`・`--counting`）。archive 003 T005 Log が主設定、archive 005 T006 Log:90-92 が M005 の 3 本（いずれも exit 0）を記録。Tatoeba では再実行していない（ユーザーの制約） |
| "M003 の主設定は既定のまま（`step = "keystroke"`・`rule = "m003"`・`right_reading = "preedit"`、閾値 3.0 nats・strong 1.39 nats・保留 3・右の文脈 3・読点 plain・xsmall）" | config | verified | config/default.toml:2-4,7,10-14 |
| "測定では `/usr/bin/env time -v` で最大常駐メモリを取り、開始と終了の `uptime` を記録した" | status | verified | archive 003 T005 Log:79（開始 18:20:07 負荷 5.09、終了 18:55:33 負荷 6.18、最大常駐 806500 kB） |
| 要約の表の入力と前処理（M003 列: bz2/text sha256、lines 5000、split_sentences 5640、採用 5144、除外 496（すべて disallowed_char）、正解文節 26149） | status | verified | archive 003 T003 Log（prep → 採用 5144・除外 496（disallowed_char 496）・正解文節 26149、lines 5000）。5144 + 496 = 5640 |
| 要約の表の M003 指標（早期確定 3483、誤り 194、早期確定率 13.32、誤確定率 5.57、Wilson 4.86 – 6.38、文末の正解率 85.42、確定遅れ 20.43・19・53、強制 86.68、reeval_p95_ms 42.38） | status | verified | archive 003 T005 Log の結果行と一致。3483 / 26149 = 13.32 %、194 / 3483 = 5.57 %、Wilson（z = 1.959963984540054、src/eval/metrics.rs:70）を再計算 → 4.86 – 6.38 |
| 要約の表の M003 の `mean_preedit_chars` 14.65 | status | unverifiable | archive 003 の T005 Log・wave-2・FINAL のどれにも記録がない。公開例文の metrics.csv（キャッシュ）を読むか測り直す必要がある（docs/public-corpus.md:105）。裁定 #19（accept-drift） |
| 要約の表の M003 の `steps` 222949 | status | verified | 打鍵単位のステップ数は corpus.jsonl の打鍵総数で規則に依らない（samples でも steps.jsonl 3773 行 = 打鍵数）。corpus.jsonl は M002 と sha256 が同じ（T003 Log）で、M002 の 222949 は以前の監査で verified |
| 要約の表の M003 の実行の値（main_elapsed_s 1872.9、elapsed_s 2125.0、max_rss_mb 807、out_size_mb 74、sweep 500 / 500） | status | verified | archive 003 T005 Log:79（1872.9・2125.0・806500 kB・74 MB・`--sweep-limit 500`）。掃引 500 文は T003 Log（head500 = 先頭 500 採用文） |
| `load` の M003 の値（1 分平均負荷 開始 5.09・終了 6.18、eval 自身が平均 619%）と "開始時の `top` では CPU の 97% が空いていた" | status | verified | archive 003 T005 Log:79（負荷 5.09 → 6.18、CPU 97% 空き、CPU 619%） |
| "16 論理 CPU の機械で、終了時の 15 分平均負荷 8.18 のうち約 6 は eval 自身で、ほかはブラウザなどの軽い処理" | status | unverifiable | T005 Log には 1 分平均負荷（5.09・6.18）だけで、15 分平均 8.18 と内訳の記録がない。測定時の記録が要る（docs/public-corpus.md:128）。裁定 #20（accept-drift） |
| M002 規則・M001 方式の列の値（早期確定 1730 / 2989、誤り 138 / 85、率 6.62 / 11.43、誤確定率 7.98 / 2.84、Wilson、文末 79.64 / 85.75、確定遅れ、強制 93.38、mean_preedit_chars 15.00 / 16.26、reeval_p95_ms 119.41 / 66.09、steps、時間、メモリ、出力） | status | verified | archive 003 research/DOCS-AUDIT.md の要約の表の行（M002 の出力で verified）と一致。Wilson を再計算 → 6.79 – 9.35、2.31 – 3.50 |
| M002 規則の `load` "大半の間 別の重い処理（CPU 約 640%）が同居"（表・比較表・壁時計の注記） | status | unverifiable | 過去の機械の状態で、記録が残っていない（docs/public-corpus.md:79,157,162-163）。裁定 #17（accept-drift） |
| "誤確定率は ÷ 早期確定数。÷ 全正解文節数では M003 0.74%、M002 規則 0.53%、文節単位 0.33%" | status | verified | 194 / 26149 = 0.742 %、138 / 26149 = 0.528 %、85 / 26149 = 0.325 % |
| 結論（M003 は区間の上限 6.38% で「0.5% 未満とは言えない」、M002 規則の区間とも文節単位の区間とも重ならない） | status | verified | Wilson の再計算 4.86 – 6.38、6.79 – 9.35、2.31 – 3.50（6.38 < 6.79、3.50 < 4.86）。tests/public_corpus_doc.rs ok |
| "`--rule m002` が M002 と同じ数字（時間の列以外）を出すことは、samples の fixture テスト（…tests/sim_keystroke_compat.rs・tests/sim_bunsetsu_compat.rs…）で示している" | feature | verified | 両テストを `--include-ignored` で実行して ok（全体テスト rc 0、0 failed） |
| "**`reeval_p95_ms` の注記**: M002 規則の値は暴走検出（detect）の時間を含まず、新規則には detect がない" | feature | verified | sekkai dfb66bd crates/rule/src/engine.rs:115-116（`last_detect` は `Response::elapsed` に入らない）、:421、src/sim/mod.rs:638（m003 は `detect: false`） |
| "壁時計の比較…（調査の見積もりは新規則が M002 の 1.3〜1.9 倍）" と "調査の見積もり（主設定で約 1.5〜2.2 時間）より短かった" | status | verified | archive 003 research/evidence-pitfalls.md:73。実測 1872.9 秒 = 31 分 |
| "新規則では早期確定が 1730 → 3483 に増え、誤確定率は 7.98% → 5.57% に下がり、文末の正解率は 79.64% → 85.42%" | status | verified | 上の M003・M002 列（T005 Log と以前の監査） |
| "**主設定の再評価時間 p95 は 42.38 ms で、目安の 50 ms を下回った**" | status | verified | archive 003 T005 Log の reeval_p95 42.38 ms |
| preedit のかな文字数ごとの表（5 以下 24497・2.96・5.91、6〜10 24278・6.57・11.75、11〜20 49740・13.38・23.84、21 以上 28634・34.02・78.15）と "21 かな以上の判定（全判定の 22%）の p95 が 78 ms" | status | unverifiable | archive 003 の記録にこの集計がない。28634 / 127149 = 22.5 % で内部では整合。公開例文の steps.jsonl（キャッシュ）から数え直す必要がある（docs/public-corpus.md:176-183）。裁定 #21（accept-drift） |
| "M002 規則の表（同じ区分で 21 以上の p95 287.88 ms）" | status | verified | 以前の監査（archive 003 research/DOCS-AUDIT.md）で M002 の steps.jsonl から再計算 → 287.88 |
| "測定後の `tacitype bench --model xsmall` は `Zenz::score` 1 回の平均 3.575 ms で、README 値 3.4 ms との比は 1.051" | status | verified | archive 003 T005 Log:83（平均 3.575 ms、比 1.051）。3.575 / 3.4 = 1.0515 |
| "所要時間は主設定…1872.9 秒・全体…2125.0 秒（壁時計 35 分 25 秒…）、最大常駐メモリ 807 MB、出力 74 MB" と "出力の大きさは M003 主設定 74 MB…最大常駐メモリは 807 MB（M002 規則 892 MB、文節単位 472 MB）" | status | verified | archive 003 T005 Log:79（壁時計 35:25、806500 kB、74 MB）、M002 の値は以前の監査 |
| "早期確定 600 件以上が既定の 5000 行（採用 5144 文）で得られたので、行数は増やしていない" | status | verified | early_flushed 3483、lines 5000（T005 Log） |
| "**掃引は先頭 500 文**（`--sweep-limit 500`…正解文節 2104）" | status | verified | archive 003 T003 Log（先頭 500 採用文の gold_bunsetsu 2104、`sweep_sentences(&sentences, 500)`（src/eval/mod.rs:122）と同じ集合） |
| 掃引の表の保留数・右の文脈・読点と閾値 3.0 の行（558/14・374/8・243/4、右の文脈 0 = 167/3・1〜3 = 243/4、period 211/2） | status | verified | archive 003 T005 Log の掃引行と一致。誤確定率 14/558 = 2.51 %、8/374 = 2.14 %、4/243 = 1.65 %、3/167 = 1.80 %、2/211 = 0.95 % |
| 掃引の表の閾値 0.0・1.0・2.0・4.0・5.0・6.0・8.0 の行（336/15・313/8・290/4・214/5・170/4・145/2・69/1）と "早期確定率…6.0 で 6.89%、8.0 で 3.28%" | status | unverifiable | T005 Log は「閾値 17 点を記録」とだけ書き、値がない。率は表の件数と整合（145 / 2104 = 6.89 %、69 / 2104 = 3.28 %）。公開例文の tradeoff.csv（キャッシュ）を読むか測り直す必要がある（docs/public-corpus.md:200-207,218-219）。裁定 #22（accept-drift） |
| "早期確定率…は 3.0 で 11.55%" | status | verified | 243 / 2104 = 11.55 %、T003 Log の preedit early_commit_rate 0.11549（同じ 500 文・既定設定） |
| "**右の文脈の掃引は 1・2・3 で同じ値になった**。新規則では `right_context` を判定の読みに使わないため。0 だけ値が変わる…のは、同音語保留の式…" | feature | verified | sekkai dfb66bd crates/rule/src/engine.rs:45-49、rule.rs:93-94（`right_available = right_context.min(n - 1 - i) < 1`）。値は T005 Log |
| "先頭 500 文の既定設定（1.65%）は全文の主設定（5.57%）より低く…（M002 でも同じ傾向: 3.66% と 7.98%）" | status | verified | 4 / 243 = 1.65 %、T005 Log 5.57 %。M002 の 3.66 % は以前の監査（tradeoff.csv misdecision_rate 0.03659） |
| 右の読みの 2 案の表（sentences 500、gold 2104、早期確定 243 / 217、誤り 4 / 4、率 11.55 / 10.31、誤確定率 1.65 / 1.84、Wilson 0.64 – 4.16 / 0.72 – 4.64、文末 88.97、強制 88.45 / 89.69、reeval_p95 33.17 / 63.77、main_elapsed_s 118.75 / 208.30） | status | verified | archive 003 T003 Log の preedit・completed の値と一致。Wilson を再計算 → 0.64 – 4.16、0.72 – 4.64 |
| 部分集合の作り方（`head -n 500` の切り出し、要約は文数だけ 500、両案は同じファイル sha256 `9a42c84d…` を読み、文数・正解文節数も一致） | status | verified | archive 003 T003 Log（head500.jsonl sha256 9a42c84d…、両 run.json の sentences 500・steps 17177、gold_bunsetsu 2104） |
| "既定: preedit"、決め方（SYNTHESIS U1: 区間が重なるなら `preedit`） | config | verified | config/default.toml:4、src/sim/config.rs:130-136、archive 003 T003 Log（0.72 < 4.16 で重なる → preedit） |
| "壁時計 `preedit` 5 分 55 秒、`completed` 7 分 37 秒…1 分平均負荷は開始前 3.46、`preedit` の終わり 6.83、`completed` の終わり 7.45" | status | verified | archive 003 T003 Log（5:55.00、7:36.66、負荷 3.46・6.83・7.45） |
| "測定後の `tacitype bench --model xsmall` は…平均 3.450 ms、README 値 3.4 ms との比 1.015" | status | verified | archive 003 T003 Log（3.450 ms、1.015） |
| samples の表の件数（early_flushed 77 / 72 / 試作 74、early_wrong 1 / 1 / 1、misdecision_rate 1.30 / 1.39、final_accuracy 92.71 / 92.71） | status | stale | 表と節（docs/public-corpus.md:282-292）は句読点の扱いを書いていないが、M005 で既定が `punct = "attach"` に変わった（config/default.toml:6）。今回、既定のまま samples で `eval` → preedit 90 / 誤り 2（2.22 %）、`--right-reading completed` → 84 / 2（2.38 %）。`--punct count` を付けると 77 / 1（1.30 %、92.71 %）と 72 / 1（1.39 %、92.71 %）で表と一致（tests/m003_samples_values.rs も count で 77 / 1 を固定）。試作の値は archive 003 tasks/T002 の記載 |
| samples の表の時間（reeval_p95_ms 52.56 / 39.73 / 49.65、main_elapsed_s 43.08 / 37.75 / 34.56）と "samples では `completed` のほうが速く、部分集合とは逆になった" | status | unverifiable | 今回の再実行（`--punct count`、1 分平均負荷 6.5〜9.9）では主設定 preedit 20.5 秒・completed 30.5 秒で completed のほうが遅かった。時間は負荷に依存し、無負荷での再測定が要る（docs/public-corpus.md:291-295）。裁定 #23（accept-drift） |
| "M005（sekkai M005 SC3）で、Tatoeba 全文（採用 5144 文、正解文節 26149）の主設定（`rule = "m003"`・打鍵単位・xsmall・閾値 3.0 nats・strong 1.39 nats・`hold = 3`・`right_reading = "preedit"`）を、句読点の新しい既定の扱い `attach`…で、右の入力済み文節の数え方 3 通りで測った値（測定日 2026-11-29、tacitype base `155208e`、sekkai rev `dfb66bd`）" | status | verified | archive 005 tasks/T006 Log:89-92（base 155208e の使い捨て clone、sekkai rev dfb66bd、`eval --punct attach --sweep-limit 500 --counting gold\|eng\|stable:3`、run.json の punct "attach"・hold 3、2026-11-29） |
| 数え方の比較の表（`attach` の gold 4044 / 237 / 5.86 / 5.18 / 6.63 / 86.44、eng 4247 / 243 / 5.72 / 5.06 / 6.46 / 86.42、stable:3 3730 / 207 / 5.55 / 4.86 / 6.33 / 86.47、参考の `count` gold 3483 / 194 / 5.57 / 4.86 / 6.38 / 85.42） | status | verified | archive 005 tasks/T006 Log:90-92 の metrics.csv `main` 行と Wilson の値（例 eng misdecision_rate 0.0572168…・Wilson 0.0506236 – 0.0646104、final_accuracy 0.8642013）。件数から Wilson（src/eval/metrics.rs:70 の z）を再計算 → 5.18–6.63・5.06–6.46・4.86–6.33・4.86–6.38。archive 005 review/FINAL.md:33。tests/counting_doc.rs（5 passed）ok |
| "入力の sha256（bz2・テキスト・corpus.jsonl）…3 本の入力は M002・M003 と同じ…出力はリポジトリの外（`~/.cache/tacitype/corpus/tatoeba/eval-m005-gold`・`eval-m005-eng`・`eval-m005-stable3`）に置き、コミットしない" | integration | verified | archive 005 tasks/T006 Log:89（bz2 2aa65d2d…f373・text 9dc1d2ae…affb・corpus.jsonl 175023fb…、M002・M003 と一致）、:90-92（出力先 $D/eval-m005-*）。check-privacy 検査 2 ok |
| "所要時間…: 壁時計 `gold` 31 分 01 秒・`eng` 28 分 30 秒・`stable:3` 29 分 09 秒、最大常駐メモリ 677 MB・581 MB・558 MB。…1 分平均負荷は開始前 3.94、各本の終わり 7.86・6.80・8.46（16 論理 CPU、eval 自身が約 660〜690% を使う）" | status | verified | archive 005 tasks/T006 Log:90-92（壁時計 31:00.97・28:30.31・29:09.40、最大常駐 676924・581188・558468 kB、負荷 3.94 → 7.86・6.80・8.46、CPU 658・692・691 %） |
| E5 の判定（(1) `eng` の区間 5.06% – 6.46% は `attach` の `gold` の区間 5.18% – 6.63% と重なる → 既定の数え方は `eng`。hold 4 の `eng` は走らせていない）と "sekkai の既定: `stable_k = 1`・`hold = 3`（E5 の (1)）" | status | verified | 丸める前の区間 0.0506236–0.0646104 と 0.0517762–0.0662722 は共通部分を持つ（T006 Log:90-91）。T006 Log に hold 4 の実行はない。sekkai origin/main の crates/fcitx5/src/config.rs:28-31（`DEFAULT_STABLE_K = NonZeroU32::MIN`（= 1）、`DEFAULT_HOLD = 3`）。tests/counting_doc.rs `the_sekkai_default_follows_the_e5_order` ok |
| "**強制的に流れた割合が高いまま残るのは構造上の上限のため**…26149 のうち 11727（44.85%）で…下限は 55.15%…（1 文あたり 5.08 文節。samples では上限 45.0%、1 文あたり 5.33 文節）" | status | verified | archive 003 T005 Log:82（11727 / 26149 を gold.jsonl から集計）、11727 / 26149 = 44.85 %、26149 / 5144 = 5.08。samples の 216 / 480 = 45.0 % は archive 003 research/evidence-pitfalls.md:40、480 / 90 = 5.33 |
| "強制でない流しの記録（…`forced` が false の 3674 件）は、右の入りきった正解文節（`right_done`）がすべて 3 以上（ちょうど 3 が 3286 件）だった" | status | unverifiable | 「すべて 3 以上」は規則から必ず成り立つ（sekkai-rule rule.rs:141-143）、3674 件は T005 Log:82 にある。「ちょうど 3 が 3286 件」は一次記録にない。公開例文の steps.jsonl（キャッシュ）から数える必要がある（docs/public-corpus.md:350-351）。裁定 #24（accept-drift） |
| "M002 の調査では、保留を正解文節・判定の回数・打鍵の数で数えると samples の誤確定率が 8.6 %・8.7 %・10.2 % と違った（M002 の evidence-pitfalls.md）" | status | verified | archive 002 research/evidence-pitfalls.md:33,54 |
| "**再評価時間 p95 は 42.38 ms**…21 かな以上の preedit の判定では p95 78.15 ms で目安を超える" | status | verified | 42.38 は T005 Log。78.15 は上の preedit の内訳表の値の再掲（その表は unverifiable、#21） |
| "zenz v3.1 の学習データと Tatoeba の重なりは一次資料で確認できず、**不明（ありうる）**" | status | verified | archive 002 research/evidence-domain.md:50-52（学習データは非公開、モデルカードに datasets なし） |
| "3 文節以下の短い文では早期確定が出ない" | feature | verified | 既定の `counting = "gold"` では、強制でない流しは同じ文の中で右に入りきった正解文節が `hold`（3）個以上要る（src/sim/mod.rs:785-797、sekkai-rule rule.rs:141-143）。3 文節以下の文の左端の文節の右には 2 つ以下しかない |

## Doc: docs/sweet-ime-gaps.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "対象は sweet-ime commit `aff073b…`（v0.8.6）の `sweet-engine`・`sweet-zenz` と `sweet-dictc`（取得手順で `cargo install`）" | integration | verified | sweet-ime aff073b の Cargo.toml:6（0.8.6）、scripts/fetch-assets.sh:17-18,171-172 |
| "**sweet-engine・sweet-zenz は sekkai から来る（sekkai M005）。**…tacitype は `Cargo.toml` で sekkai の固定した rev（`dfb66bd…`）の `sweet-engine`・`sweet-zenz` と…`sekkai-rule` を、同じ git URL と同じ rev で使う（`tacitype::engine` は `sekkai-rule` の再公開）。`sweet-dictc` だけは今までどおり sweet-ime `aff073b` から作る" | integration | verified | Cargo.toml:19-21、Cargo.lock:548-659、src/lib.rs:7、scripts/fetch-assets.sh:17-18 |
| "`boundaries`…は区切りの位置だけを固定し…（`crates/engine/src/converter/lattice.rs` L982–1047）" | integration | verified | sweet-ime aff073b crates/engine/src/converter/lattice.rs:982-986（`convert` の説明と定義、`convert_pool` へ委譲）〜:1047 |
| "決定済み文節の終わりまでの区切りを `boundaries` で固定し…置き換えた候補を作る（sekkai の共有クレート `sekkai-rule` の `logic::constrain`・`logic::replace_decided`）" | feature | verified | sekkai dfb66bd crates/rule/src/logic.rs:107（`replace_decided`）、:153（`constrain`）。tests/engine_logic.rs ok |
| 頻度（決定済み区間がある判定 135 件で置き換え 0 / 135、残り候補 最少 3・中央値 8、崩れ 0 件） | status | verified | calibrate 再実行の summary.json filtering（docs/calibration.md の行と同じ） |
| "`Zenz::score(prompt, candidates) -> Vec<f32>`…`score_candidates(…, relative)` は非公開（`crates/zenz/src/lib.rs` L176–294）" | integration | verified | sweet-ime aff073b（sekkai dfb66bd も同一）crates/zenz/src/lib.rs:172（`pub fn score`）、:176（`fn score_candidates`、pub なし） |
| "**同じプロンプトで `score` を 2 回呼ぶ**" | feature | verified | sekkai dfb66bd crates/rule/src/engine.rs:244,248,263（同じ `prompt` で `self.score` を 2 回） |
| "3 つのクレートには `[features]` がなく" | integration | verified | sweet-ime aff073b の crates/engine・zenz・dictc の Cargo.toml で `[features]` の出現 0（`grep -n "^\[features\]"` が 0 件） |
| "切れるのは実行時の `Converter::configure(rerank, learning)` と `set_english_words(on, katakana)` だけ（`converter.rs` L200–203…・L214–217…、`converter/extras.rs` L539・L610・L769）" | integration | verified | sweet-ime aff073b crates/engine/src/converter.rs:200-203（set_english_words）・:214-217（configure）、extras.rs:539,610,769 がいずれも `english_words_enabled()` の分岐 |
| "初期化で `configure(false, false)`…と `set_english_words(false, false)`…を呼ぶ（sekkai の共有クレート `sekkai-rule` の `Engine::load`、tacitype の `src/bench.rs`）" | feature | verified | sekkai dfb66bd crates/rule/src/engine.rs:146-150、src/bench.rs:305-306 |
| "`Converter::convert` には左文脈の引数がない。…左文脈は `Zenz::prompt(読み, 左文脈)` で zenz の採点にだけ渡している" | integration | verified | sweet-ime aff073b lattice.rs:985（`convert(text, boundaries, n)`）、zenz/src/lib.rs:82（`prompt(reading, left_context)`）、sekkai dfb66bd crates/rule/src/engine.rs:244,425 |
| "**左文脈は直近 40 文字に切り詰められる**: `Zenz::prompt` は…直近 `MAX_CONTEXT_CHARS = 40` 文字だけをプロンプトに入れる（定義は crates/zenz/src/lib.rs:25、使用は…`prompt` の L82–96）…sekkai の sweet-zenz でもこの制限は外しておらず（変えるのは ROADMAP M009 で効果が示されたときだけ）" | integration | verified | sekkai dfb66bd crates/zenz/src/lib.rs:25,82-96（sweet-ime aff073b の crates/zenz と `diff -rq` で差分なし）。.project/ROADMAP.md:156（「sweet-zenz の左の文脈 40 文字の制限の変更 — M009 で効果が示されたときだけ」） |
| "`sweet-engine` の `simeji.rs` は外部の `curl` コマンドで Simeji のクラウドに問い合わせる。呼び出し元は `Session`（`session/conversion.rs` L48–63）だけで、tacitype は `Session` を使わないので、この経路には届かない" | integration | stale | 取り込み元の sweet-ime aff073b には simeji.rs（:53,58,60 の `Command::new`）と session/conversion.rs:45-63 の参照があるが、tacitype が使う sweet-engine は sekkai rev dfb66bd のもので（docs/sweet-ime-gaps.md:9-12、Cargo.toml:20）、その crates/engine/src には simeji.rs も session/ もない。docs/sweet-ime-gaps.md:73-75 |
| "`scripts/check-privacy.sh` が確かめるのは次の範囲に限る:…（検査 3…）…（検査 4）…許可リスト `scripts/privacy-allowlist.tsv`…と完全一致すること（検査 5）。…静的な照合なので…拾えず" | integration | verified | scripts/check-privacy.sh:22-50,237,356。実行 rc 0、検査 5 は許可リストと一致（10 件） |
| "（検査 5。この `simeji.rs` の `Command::new` 3 箇所も許可リストの 1 行）" | integration | stale | scripts/privacy-allowlist.tsv（10 行）に sweet-engine・simeji.rs の行はない。M005 の `git diff d27ddb1 b1530a0 -- scripts/privacy-allowlist.tsv` がその行を削除した。docs/sweet-ime-gaps.md:81-82 |
| "`ZenzReranker`・`convert_best`・`with_reranker`・`Session`・`learn`・`with_history` は呼ばない。履歴学習は tacitype の中だけで行う（`src/learn/mod.rs`）" | integration | verified | `grep -rnE 'Session\|ZenzReranker\|convert_best\|with_reranker\|with_history\|\.learn\(\|simeji' src examples` はコメント（src/bench.rs:8）のみ |
| "sweet-zenz の推論は自前の rayon プールを使い、`RAYON_NUM_THREADS` が効かない" | integration | verified | sekkai dfb66bd crates/zenz/src/kernels.rs:7-17 |
| "かなからローマ字への逆変換はない（`romaji::Table` はローマ字→かなの向きだけ）。…`Table::to_hiragana` で往復を確かめている（`src/corpus/romaji.rs`）" | feature | verified | src/corpus/romaji.rs:157（`to_hiragana`）。tests/prep_romaji.rs ok |
| "`sweet-dictc` はライブラリではなく実行ファイルなので、…`cargo install --git … --rev aff073b… sweet-dictc`…" | integration | verified | sweet-ime aff073b crates/dictc/src は main.rs・sudachi.rs と TSV（lib.rs なし）。scripts/fetch-assets.sh:171-172 |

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
| 25 | fix-doc | 推奨どおり：5 件とも fix-doc | T005 |
| 26 | fix-doc | 推奨どおり：5 件とも fix-doc | T005 |
| 27 | fix-doc | 推奨どおり：5 件とも fix-doc | T005 |
| 28 | fix-doc | 推奨どおり：5 件とも fix-doc | T005 |
| 29 | fix-doc | 推奨どおり：5 件とも fix-doc | T005 |

## Remediation queue

<!-- Every non-verified claim, classified. The user rules on this queue;
     the auditor never fixes anything.
     Numbers are unique and strictly increasing, not necessarily contiguous.
     A persisting row keeps its number; a new row takes a number above every
     prior queue number and every User rulings Queue #. Never reuse a retired
     number: a ruling stays bound to the item it was made for. -->

#1・#2・#6 は archive 002、#13〜#17 は archive 003、#18〜#24 は archive 005 の監査で accept-drift と裁定された項目で、元の番号のまま載せる。#10 は T006 で直り verified になったので載せない（番号は再使用しない）。以前の番号のうち 3〜5・7〜9・11・12 も使わない。新しい項目は #25〜#29。

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002）。記述が変わらない限り新しい裁定は要らない |
| 2 | README.md | "**初回は時間がかかる**（…数分〜十数分）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002）。記述が変わらない限り新しい裁定は要らない |
| 6 | docs/calibration.md | 再評価時間の表（xsmall p95 20.19 ms、small p95 70.33 ms など）と再実行の値（20.01・73.06 ms） | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 002）。記述が変わらない限り新しい裁定は要らない |
| 13 | README.md | "出典: Tatoeba…、ライセンス CC BY 2.0 FR" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 14 | README.md | "zenz v3.1 … CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、…/README.md）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 15 | docs/public-corpus.md | "ライセンス: CC BY 2.0 FR" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 16 | docs/public-corpus.md | "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 17 | docs/public-corpus.md | M002 規則の `load` "大半の間 別の重い処理（CPU 約 640%）が同居"（表・比較表・壁時計の注記） | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 003）。記述が変わらない限り新しい裁定は要らない |
| 18 | README.md | "M002 の記録では…（…別の重い処理 CPU 約 640% と同居）…文節単位が…（…負荷は下がっていた）" | unverifiable | NEEDS-USER | archive 005 の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 19 | docs/public-corpus.md | 要約の表の M003 の `mean_preedit_chars` 14.65 | unverifiable | NEEDS-USER | archive 005 の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 20 | docs/public-corpus.md | "16 論理 CPU の機械で、終了時の 15 分平均負荷 8.18 のうち約 6 は eval 自身で、ほかはブラウザなどの軽い処理" | unverifiable | NEEDS-USER | archive 005 の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 21 | docs/public-corpus.md | preedit のかな文字数ごとの表（5 以下 24497・2.96・5.91、6〜10 24278・6.57・11.75、11〜20 49740・13.38・23.84、21 以上 28634・34.02・78.15）と "21 かな以上の判定（全判定の 22%）の p95 が 78 ms" | unverifiable | NEEDS-USER | archive 005 の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 22 | docs/public-corpus.md | 掃引の表の閾値 0.0・1.0・2.0・4.0・5.0・6.0・8.0 の行（336/15・313/8・290/4・214/5・170/4・145/2・69/1）と "早期確定率…6.0 で 6.89%、8.0 で 3.28%" | unverifiable | NEEDS-USER | archive 005 の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 23 | docs/public-corpus.md | samples の表の時間（reeval_p95_ms 52.56 / 39.73 / 49.65、main_elapsed_s 43.08 / 37.75 / 34.56）と "samples では `completed` のほうが速く、部分集合とは逆になった" | unverifiable | NEEDS-USER | archive 005 の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 24 | docs/public-corpus.md | "強制でない流しの記録（…`forced` が false の 3674 件）は、右の入りきった正解文節（`right_done`）がすべて 3 以上（ちょうど 3 が 3286 件）だった" | unverifiable | NEEDS-USER | archive 005 の監査で accept-drift と裁定済み。記述が変わらない限り新しい裁定は要らない |
| 25 | README.md | "依存の sweet-engine には `simeji.rs`（外部の curl コマンドで Simeji のクラウドに問い合わせる）があるが、呼び出し元は `Session` だけで、tacitype は `Session` を使わない" | stale | fix-doc | 依存の sweet-engine（sekkai dfb66bd）には simeji.rs も Session もないと書き直す（取り込み元の sweet-ime aff073b にはあった、と注記してよい） |
| 26 | README.md | "検査 5 が依存のソースの外部コマンド起動・ソケット通信・動的ロードの箇所（`simeji.rs` の `Command::new` 3 箇所を含む）が `scripts/privacy-allowlist.tsv` の箇所数と一致することを確かめる" | stale | fix-doc | 「（`simeji.rs` の `Command::new` 3 箇所を含む）」を消す（許可リストは 10 行で、sweet-engine の行はない） |
| 27 | docs/sweet-ime-gaps.md | "`sweet-engine` の `simeji.rs` は外部の `curl` コマンドで Simeji のクラウドに問い合わせる。呼び出し元は `Session`（`session/conversion.rs` L48–63）だけで、tacitype は `Session` を使わないので、この経路には届かない" | stale | fix-doc | 取り込み元の sweet-ime aff073b の観察だと明記し、tacitype が使う sekkai の sweet-engine にはこの経路自体がないと書き足す |
| 28 | docs/sweet-ime-gaps.md | "（検査 5。この `simeji.rs` の `Command::new` 3 箇所も許可リストの 1 行）" | stale | fix-doc | この括弧書きを消す（M005 で許可リストの sweet-engine 行は削除済み） |
| 29 | docs/public-corpus.md | samples の表の件数（early_flushed 77 / 72 / 試作 74、early_wrong 1 / 1 / 1、misdecision_rate 1.30 / 1.39、final_accuracy 92.71 / 92.71） | stale | fix-doc | 表か節の頭に「句読点の扱い `count`（M003 の値。既定の `attach` では 90 / 2・84 / 2）」と測った条件を書く。値はそのまま（`--punct count` で再現する） |
