# tacitype

エンジン主導の暗黙確定型日本語入力を、IME を作る前にオフラインで数字で確かめるための
シミュレーター（Rust）。

## 背景

SKK 系の「前から組み上げ、次の入力を始めれば前が確定する（暗黙の確定）」操作感と、
ニューラルかな漢字変換（zenz）の文脈理解を両立させる入力方式を考えている。仕組みは「流す時点で決める」規則（M003、既定）:

- **preedit の表記**: preedit の各文節は、判定のたびに preedit 全体の変換で表記が決まり直す。preedit の中の漢字は仮の表示で、
  流すまでは表記も区切りも変わってよい。
- **決定と切り離し**: preedit のいちばん左の文節は、同じ判定で次の 2 つを満たしたときだけ preedit の左端から流れる（確定する）。
  1 つ目は、その文節より右に読みが入りきった正解文節が `hold` 個（既定 3）以上あること（入力中の文節は数えない）。
  2 つ目は、その判定で確信が閾値以上で、下書きと zenz が一致し、有効な保留条件に当たらないこと。
  どちらかが欠ければその文節は流れず、その右の文節も流れない（以後の判定のたびに評価し直す）。条件を満たす文節が
  左から続けば、同じ判定でまとめて流れる。流した文字列は以後変わらない。
- **左の文脈**: 決定の判定には、流し済みの文字列を左の文脈として文頭から（段落の切れ目まで）渡す。ただし sweet-zenz の内部で
  直近 40 文字に切り詰められるので、長い文では文頭からにならない（[docs/sweet-ime-gaps.md](docs/sweet-ime-gaps.md)「その他の観察」）。
- **強制の流し**: 句点類の後は preedit の保留をすべて決定して次の入力で流し、段落末では全部流して左の文脈を消す
  （M002 と同じ）。preedit の長さ・文字数・文節数・時間を理由に、閾値に届かない文節が流れることはない。

M002 の規則（決定した文節の表記をその場で固定し、決定のあと正解文節が `hold` 個入ったら流す）は、設定ファイルの
`rule = "m002"` か CLI の `--rule m002` で選べる。

この方式が実用になるか（誤確定をほぼゼロに保ったまま、どれだけ早く流せるか）は
作ってみるまで分からない。tacitype は、自分の書いた文章を正解として打鍵を再現し、
早期確定率・誤確定率などの指標を出す。

打鍵の再現は、既定では打鍵単位で進む。正解の文をローマ字の打鍵列（`prep` が作る正解文節ごとの `keys`）にして
1 打鍵ずつ入力し、打鍵ごとに preedit の読み（かなに変換済みの部分）を伸ばす。打ちかけのローマ字
（`k`・`ky`、次の打鍵で「ん」か な行かが決まる `n`、重ね子音の 1 打鍵目など）は未変換のまま残し、エンジンには渡さない。
読みが変わった打鍵の後にだけ判定し、決定と流しの規則を適用する。読みが変わらない打鍵も 1 ステップとして記録するが、
判定はしない（`steps.jsonl` の `judged` が `false`）。したがって打ちかけの読みを含む preedit での判定・流しも起きて数えられる
（新規則では、流れる文節の右に入りきった正解文節が `hold` 個以上あることが条件）。
M001 の進め方（正解文節 1 つ分の読みをまとめて足す文節単位）は、設定ファイルの `step = "bunsetsu"` か
CLI の `--step bunsetsu` で選べる。文節単位でも既定の規則は新規則なので、M001 方式（文節単位・M001 と同じ決定と流し）を
そのまま再現するには `--step bunsetsu --rule m002` と指定する。

変換は `sweet-engine`（辞書による下書き）と `sweet-zenz`（zenz v3.1 による採点）を使う。どちらも
[sekkai](https://github.com/YuSabo90002/sekkai)（[sweet-ime](https://github.com/frost-1256/sweet-ime) `aff073b` を取り込んだフォーク）の
固定した rev から来て、判定層と規則の中心は同じ rev の sekkai の共有クレート `sekkai-rule` にある（`tacitype::engine` はその再公開）。
推論はすべてローカルで行い、IME への組み込み・英日判別・打ち間違いの補正は扱わない。

## 必要なもの

- [Nix](https://nixos.org/)（flakes を有効にしたもの）。開発環境はすべて `flake.nix` の devShell にある
  （rustc 1.88 以上・cargo・clippy・rustfmt・curl・git・unzip）。
- x86_64 なら AVX2/FMA のある CPU を推奨（なくても動くが遅い）。
- 空きディスク: 辞書とモデルのキャッシュに 2 GB 余り（既定 `~/.cache/tacitype`）。

devShell に入る:

```bash
nix develop
```

以下のコマンドはすべて devShell の中で、リポジトリの直下から実行する
（devShell に入らずに一つだけ実行するなら `nix develop -c <コマンド>`）。
flake は Git が追跡しているファイルしか見ないので、新しいファイルを足したときは `git add` してから `nix develop` する。

## 辞書とモデルの取得

```bash
scripts/fetch-assets.sh
```

- 引数なし。リポジトリ外のキャッシュ `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}` に取得して
  sha256 を照合し、`assets/` の下にリンクを張る:
  `assets/system.dict`、`assets/zenz-v3.1-xsmall/`、`assets/zenz-v3.1-small/`、`assets/sudachi/system_core.dic`。
- 取得するもの: Mozc の `src/data/dictionary_oss`（sparse checkout）、SudachiDict の raw 語彙（small・core・notcore）、
  sudachi.rs 用の解析辞書（core）、zenz v3.1 xsmall・small（Hugging Face）。`sweet-dictc` を sweet-ime の
  固定 commit から `cargo install` でキャッシュに入れ、Mozc 辞書と SudachiDict から `system.dict` を作る。
- **初回は時間がかかる**（ダウンロード、`sweet-dictc` のビルド、`system.dict` の作成で数分〜十数分）。
  進捗は標準エラーに `fetch-assets: fetching …`・`installing sweet-dictc …`・`building system.dict …` の形で出る。
- 何度実行しても同じ結果になり、2 回目以降は取得しない（`fetch-assets: ok (cached) …`）。
- sha256 が合わなければ非 0 で終わり、途中のファイルを残さない。

## サンプルで一通り動かす

リポジトリにある自作の短文コーパス `samples/` で、取得 → ビルド → 前処理 → シミュレーション →
評価 → 履歴学習を一続きで走らせる。下のブロックは `scripts/sample-run.sh` がそのまま取り出して
実行するので、手で上から順に打っても、スクリプトで流しても同じになる。

<!-- sample-run:begin -->
```bash
scripts/fetch-assets.sh
cargo build --locked --release
target/release/tacitype prep "${CORPUS:-samples}"
target/release/tacitype sim
target/release/tacitype eval
target/release/tacitype learn
```
<!-- sample-run:end -->

```bash
scripts/sample-run.sh
```

`scripts/sample-run.sh` は、ブロックを実行したあと、`out/sim/`・`out/eval/`・`out/learn/` の
出力一式（下の「各コマンド」の出力すべて）が空でないことを確かめる。欠けていれば非 0 で終わる。
サンプルでは、`eval` が xsmall の打鍵単位で 1〜2 分かかる（主設定のほかに比較用の設定点（最大 26）を回すため）。
文節単位の `--step bunsetsu` なら 15〜40 秒。実測（16 論理 CPU、`所要時間: 全体`）は 2026-11-29 に打鍵単位 63.5 秒・
文節単位 17.9 秒（1 分平均負荷 約 7）、以前の監査では負荷 5〜9.5 で 83.7 秒・23.5 秒、負荷 15 で 125.5 秒・34.1 秒で、
同居する処理の負荷で変わる（目安で、止める条件ではない）。

## 実コーパスで動かす

コーパスはリポジトリの**外**に置き、パスを渡す（ファイルでもディレクトリでもよい。ディレクトリは
ファイル名の昇順、ファイル内は先頭から読む。この順が履歴学習の時系列になる）。

```bash
CORPUS=/path/to/my-corpus scripts/sample-run.sh
```

または `prep` に直接渡す（`target/release/tacitype prep /path/to/a.txt /path/to/dir`）。
`CORPUS` には絶対パスを渡す（ブロックはリポジトリの直下で実行される）。出力はどちらも
リポジトリの `out/` に書かれ、`out/` は .gitignore の対象なのでコミットされない。

**実コーパスで実行したあとは、必ず次を実行する:**

```bash
scripts/check-privacy.sh
```

次の 5 つを確かめ、どれかに当たれば非 0 で終わる（各検査の結果が標準エラーに `check-privacy: ok …` か
`check-privacy: NG …` で出て、最後に `check-privacy: すべて ok` か `check-privacy: 失敗`）。

1. `tree` — 作業ツリー: `git status --porcelain` が空。
2. `index` — `git ls-files` に辞書・モデル・コーパスの派生物（`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl`）・
   ログ（`*.log`。許可リストでも許可できない）・`assets/`・`out/` のファイルがない（自作の `samples/` は追跡してよい）。
   追跡してよい `*.tsv` は、`scripts/privacy-tsv-allowlist.tsv` に 1 行 1 ファイルで名指ししたもの（と 2 つの許可リスト
   `scripts/privacy-tsv-allowlist.tsv`・`scripts/privacy-allowlist.tsv` 自身）だけで、許可リスト外の `*.tsv` を追跡していれば落ちる。
   名指ししたのに追跡していない行も落ちる。`.project/` の下（パイプラインの記録。verify ledger の `.jsonl` など）は数えない。
3. `code` — 実行コード（`src/`・`examples/`）に `std::net`・`TcpStream`・`UdpSocket`・HTTP クライアント
   （reqwest・ureq・hyper・isahc）・`Command::new` がなく、`Session`・`simeji` の参照もない（`//` で始まるコメント行は数えない）。
4. `crates` — `cargo tree --locked -e normal` にネットワーク系のクレート（reqwest・ureq・hyper・curl・isahc）がない。
5. `deps` — 依存のソース: `Cargo.lock` のクレートのうち tacitype から通常の依存（normal）でたどれるもの
   （実行時に入るライブラリと proc-macro、およびそれらの build スクリプト）のソースから、外部コマンドの起動
   （`Command::new`、`libc` の exec・fork・posix_spawn・system・popen）・ソケット通信・動的ロード（`Library::new`）の
   箇所をファイルごとに数え、許可リスト `scripts/privacy-allowlist.tsv`（クレート・版・ファイル・パターン・箇所数と、
   tacitype から届かない理由）と照合する。完全一致でなければ落ち、差分を表示する。リストにない箇所が増えても、
   箇所数が変わっても、許可した箇所が見つからなくなっても落ちる。許可リストの更新（依存の更新のときなど）は、
   理由を書いたコミットで行う。

検査 5 はソースの文字列を数える静的な照合なので、マクロ展開・別名の取り込み（`use std::process::Command as C` の後の
`C::new` など）・複数行に分けたパス・build スクリプトが生成するコードを経由する呼び出しは拾えない。また呼び出しの
解析で到達しないことを証明するものではなく、届かないことは許可リストの各行の理由と、検査 3 が `Session`・`simeji` の
参照を禁じることで支えている。`CHECK_PRIVACY_ONLY=code,deps` のように一部の検査だけを走らせられる。

## 各コマンド

`tacitype <コマンド> --help` で引数の一覧が出る。既定のパスはどれもリポジトリの直下からの相対パス。

### `tacitype bench` — 採点 1 回の速度計測

```bash
target/release/tacitype bench [--model xsmall|small]... [--laps 3] [--out out/bench/bench.csv] [--fail-on-slow]
```

固定の計測用読み（`data/bench-readings.txt`、自作 24 件）ごとに `convert(読み, &[], 5)` の 5 候補を
`Zenz::score` で 1 回採点し、平均・p95・最大と、sweet-ime README の値（xsmall 3.4 ms、small 12.4 ms）との比
（計測平均 / README 値）を表示して `out/bench/bench.csv` に書く。`--model` を省くと両方を測る。
比が 2.0 以上のモデルがあると警告を出し、`--fail-on-slow` 付きなら終了コード 3。

- **比較の偏り**: README の値は `convert_best` 全体（`ZenzReranker` の採点、場合により生成と 2 回目の採点を含む）の
  時間で、`score` 1 回より仕事が多い。したがってこの比は小さめに出て、警告が出にくい側に偏る。
  比が 2 以上なら、その機械は明らかに遅いと言える。
- **スレッド数**: sweet-zenz の推論プールに `RAYON_NUM_THREADS` は効かない。スレッド数を変えて測るときは
  `taskset -c 0-3 target/release/tacitype bench` のように `taskset` で CPU を絞る。
  CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される。ただし CSV の `threads` は
  `std::thread::available_parallelism` の値（taskset で絞ればその CPU 数）で、sweet-zenz の推論プールの本数とは限らない。
  推論プールは同じ値を 1〜8 に切り詰めた本数で作られる（sweet-ime `aff073b` の crates/zenz/src/kernels.rs の `pool()`、
  `.clamp(1, 8)`）。たとえば 16 論理 CPU の機械では `threads` は 16 で、推論プールは 8 本。

### `tacitype prep` — コーパスの前処理

```bash
target/release/tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]
```

本文を文・段落に分け、sudachi.rs で読みと文節に分けて、ローマ字の打鍵列と正解の表記を JSONL にする。
出力は `out/prep/corpus.jsonl` と、除外の理由別件数などの要約 `out/prep/corpus.summary.json`。
空行は段落の区切り。かな・漢字・長音符・々・和文の句読点と括弧類以外（英字・数字・URL・絵文字など）を
含む文は文ごと除外して理由別に数える。ローマ字表は `config/romaji.tsv`（Mozc 既定表に準じる）で差し替えられる。
入力がなければ使い方を出して非 0。

### `tacitype sim` — 決定と切り離しのシミュレーション

```bash
target/release/tacitype sim [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--step keystroke|bunsetsu] [--rule m003|m002] [--right-reading preedit|completed] [--counting gold|eng|stable:K] [--punct attach|count] [--romaji config/romaji.tsv] [--out out/sim]
```

既定の打鍵単位（`--step keystroke`）では、文ごとに正解文節の打鍵列を `--romaji` のローマ字表で 1 打鍵ずつかなにし、
読みが変わった打鍵の後に決定と切り離しの規則を適用する（「背景」を参照）。`--step bunsetsu` では M001 と同じく
正解文節を一つずつ入力し、各ステップで規則を適用する（新規則では、いま足した文節も入りきった正解文節に数える）。
`--step` は設定ファイルの `step` を、`--rule` は `rule` を、`--right-reading` は `right_reading` を、`--model` は `model` を上書きする。
`--rule m003`（既定）は「背景」の流す時点で決める規則、`--rule m002` は M002 の規則。`--right-reading` は新規則で判定に使う読みで、
`preedit`（既定。preedit 全体、打ちかけの読みを含む）か `completed`（入りきった最後の正解文節の終わりまで）。
M001 方式の再現は `--step bunsetsu --rule m002`。
`--counting` は設定ファイルの `counting` を、`--punct` は `punct` を上書きする（下の「設定と既定値」）。`--counting` の
`gold` 以外（`eng`・`stable:K`）は `--rule m003` の打鍵単位だけで使え、`--step bunsetsu` か `--rule m002`（CLI か設定ファイル）と
組み合わせると、K が 1 以上の整数でない指定（`stable:0`・`stable:x` など）と同じく終了コード 2 で止まり、出力先に何も書かない。
`run.json` の `config.counting`・`config.punct` に、使った数え方（`"gold"`・`"eng"`・`"stable:3"` など）と句読点の扱いが出る。
`eval` も同じ 2 つの指定を受け取る（`metrics.csv` の列は変わらない）。
ローマ字表は `prep` に渡したものと同じにする。`--out` に
`log.jsonl`（文節ログ）・`gold.jsonl`（正解文節ごとの結果）・`steps.jsonl`（ステップごとの再評価時間など）・
`run.json`（設定・モデル・CPU・件数）を書く。

- 打鍵単位の `steps.jsonl` は 1 行 1 打鍵で、ステップ数は打鍵総数と同じ（正解文節数より多い）。各行は
  `step`（打鍵の通し番号）・`sentence`・`key`（入力した打鍵）・`kana`（その時点の読み）・`pending`（未変換のローマ字）・
  `judged`（この打鍵の後に判定したか）・`preedit_chars`（preedit のかな文字数）・`preedit_keys`（preedit の打鍵数）・
  `elapsed_us`（再評価時間）・`memo` を持つ。`gold.jsonl` の各行には、文節の読みが入りきったステップ `complete_step` と、
  その文節の全文字が流れたステップ `chars_flushed_step` が加わる。
- 文節単位の `steps.jsonl`・`gold.jsonl` は M001 の形のまま（打鍵のフィールドを出さない）。
- 新規則（`rule = "m003"`）の `steps.jsonl` では、流しのあった行にだけ `flushes`（流れた順の配列）が加わる。各要素は
  `start`・`end`（流れた文節の、文の読みでのバイト位置。`log.jsonl` の文節と同じ）・`right_done`（流した判定での、
  その文節より右の入りきった正解文節の数）・`margin`（その判定の margin、nats。対抗候補がなく +∞ のときは文字列 `"inf"`、
  強制の流しで判定の値がなければ `null`）・`forced`（句点類・段落末による強制の流しなら `true`）。強制でない流しは
  `right_done` が `hold` 以上、`margin` が閾値以上になる。`--rule m002` の行には `flushes` は現れない（M002 の形のまま）。

### `tacitype eval` — 指標表・追加比較・グラフ・誤確定一覧

```bash
target/release/tacitype eval [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--step keystroke|bunsetsu] [--rule m003|m002] [--right-reading preedit|completed] [--counting gold|eng|stable:K] [--punct attach|count] [--threshold-nats F64] [--hold N] [--romaji config/romaji.tsv] [--sweep-limit 500] [--out out/eval]
```

`--threshold-nats <F64>` は設定ファイルの `[decision].threshold_nats` を、`--hold <N>` は `[decision].hold` を上書きする
（`sim` にはない）。範囲は設定ファイルと同じで、`--threshold-nats` は 0 以上の有限の値、`--hold` は 1..=4。範囲外
（例 `--hold 5`・`--hold 0`・`--threshold-nats -1`・`--threshold-nats nan`）は終了コード 2 で、資産を読む前に止まり
何も書かない。上書きの後の値が `run.json` の `config.decision` と `metrics.csv` の `threshold_nats`・`hold` 列に出る。

打鍵単位でも文節単位でも、早期確定・誤確定は正解側の文節を単位に数え、表記は NFC 後の完全一致で正誤を判定する。
主設定は全文で 1 回走らせ（進捗 `eval: main 100/5000 文` が 100 文ごとと最後に標準エラーに出る）、比較用の設定点
（保留数・読点・右の文脈・閾値の掃引と下書きのみの区切り）は `--sweep-limit N`（既定 500、1 以上）で、採用後の文の
先頭 N 文だけで回す（N が文数以上なら全文）。標準出力の要約には主設定の指標表、誤確定率の 95% 区間
（`誤確定率の 95% 区間（Wilson）: … – …`、早期確定 0 件なら `-`）、早期確定率の 95% 区間
（`早期確定率の 95% 区間（Wilson）: … – …`、正解文節 0 件なら `-`）、所要時間、`掃引: 先頭 {文数} 文（上限 {N}）` の行が出る。
掃引の CSV は主設定の指標と数えた文が違うので、比べるときは使った文数を確かめる。`--out` に次を書く
（CSV の値は丸めない。丸めは画面の表とグラフだけ）:

| ファイル | 中身 |
|---------|------|
| `metrics.csv` | 指標表（早期確定率、誤確定率 2 通り、rule-of-three の上限、文末の正解率、平均 preedit 長、再評価時間 p95、除外文数）。打鍵単位では M001 の列の後に `step`（値は `keystroke`）・確定遅れ打鍵数の `lag_keys_mean`・`lag_keys_median`・`lag_keys_p95`・強制的に流れた文節の割合 `forced_flush_share`・平均 preedit 長の `mean_preedit_kana`（かな文字数）・`mean_preedit_keys`（打鍵数）を足す。どちらの単位でも最後に Wilson の 95% 区間の 4 列 `misdecision_rate_lo95`・`misdecision_rate_hi95`・`early_commit_rate_lo95`・`early_commit_rate_hi95` を足す（下を参照） |
| `run.json` | sim と同じキー（設定・モデル・CPU・件数）に、所要時間 `elapsed_s`（eval 全体の秒）・`main_elapsed_s`（主設定の秒）と、掃引に使った文数 `sweep`（`limit`・`sentences`）と、主設定の指標 `metrics`（下を参照）を足したもの |
| `exclusions.csv` | 除外の理由別件数と合計 |
| `misdecisions.csv` | 誤確定した文節の一覧（入力順） |
| `log.jsonl`・`gold.jsonl`・`steps.jsonl` | 主設定の実行の記録（sim と同じ形） |
| `hold.csv` | 保留数 1・2・3 別の流れた誤り率・平均 preedit 長・猶予中に検出できた誤り・猶予後に流れた誤り。新規則では流すまで表記を固定せず猶予中の検出もないので、`detected_in_grace` は 0（流れた誤りはすべて `undetected_after_grace`） |
| `comma.csv` | 読点の扱い 2 通り（`plain`・`period`）の比較 |
| `boundary.csv` | 区切りの正解率（下書きのみ／zenz 検証あり） |
| `candidates.csv` | 候補一覧に正解が含まれる率 |
| `extended.csv`・`extended-words.csv` | 延長された保留の割合と語一覧 |
| `tradeoff.csv`・`tradeoff.svg` | 閾値 0〜8 nats（0.5 刻み 17 点）のトレードオフ曲線 |
| `right-context.csv`・`right-context.svg` | 右の文脈 0〜3 の文末の正解率 |

- 確定遅れ打鍵数は、正解文節の最後の打鍵を 0 として、その文節の全文字が流れるまでに打った打鍵数
  （`chars_flushed_step - complete_step`）。句点類・改行・段落末で強制的に流れた文節も含めて平均・中央値・p95 を出し、
  その割合を `forced_flush_share` に出す。打鍵単位の `mean_preedit_chars`・`reeval_p95_ms` は判定した打鍵だけで数え、
  `mean_preedit_kana`・`mean_preedit_keys` は全打鍵で数える。分母が 0 の指標は空欄。
- `metrics.csv` の最後の 4 列は 95% の Wilson 区間（z = 1.96、0〜1 に収める。丸めない）。`misdecision_rate_lo95`・
  `misdecision_rate_hi95` は誤確定率（`early_wrong / early_flushed`）の区間で、早期確定が 0 件なら空欄。
  `early_commit_rate_lo95`・`early_commit_rate_hi95` は早期確定率（`early_flushed / gold_bunsetsu`）の区間で、
  正解文節が 0 件なら空欄。同じ書き方の `learn` の `compare.csv` にも同じ 4 列が付く。掃引の CSV には付かない。
- `run.json` の `metrics` は主設定の `gold_bunsetsu`・`early_flushed`・`early_wrong`・`forced_flushed`・
  `early_commit_rate`・`misdecision_rate`・`misdecision_rate_wilson95`・`early_commit_rate_wilson95`・`lag_keys_mean`・
  `lag_keys_median`・`lag_keys_p95`・`forced_flush_share`（丸めない）。2 つの区間は `[下限, 上限]` で、分母が 0 なら
  `null`。決まらない率と、打鍵の列がない実行（文節単位）の確定遅れ・`forced_flush_share` も `null`。
- 主設定の `metrics.csv` と `run.json` は最後に一時名から改名して書く。途中で止めた実行（エラー、Ctrl-C）では
  その実行の `metrics.csv`・`run.json` は書かれず、前回の実行のものがあればそのまま残る。再実行は最初からやり直す。

前処理の要約（`corpus.summary.json`）がなければ非 0 で止まる。設定点ごとの進捗
（例 `eval: tradeoff 7/17`）が標準エラーに出る。打鍵単位は文節単位の数倍（サンプルで判定回数が約 4.5 倍）かかり、
small は xsmall の数倍遅い。

### `tacitype learn` — 履歴学習

```bash
target/release/tacitype learn [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--step keystroke|bunsetsu] [--rule m003|m002] [--right-reading preedit|completed] [--romaji config/romaji.tsv] [--out out/learn]
```

時系列の前半（正解文節数の累計が半分に達した文まで）で危険語と即決定語の集合を作り、後半の文だけで
学習あり／なしの指標を比べる。`--step`・`--rule`・`--right-reading`・`--romaji` は sim と同じ。新規則では、文節が流しの条件を
満たして流れた判定を決定とみなして即決定語を数える。即決定語は閾値と同音語保留を飛ばすが、右に入りきった正解文節が
`hold` 個以上という流す条件は他の文節と同じ。`--out` に `compare.csv`（`learn_off`・`learn_on` の 2 行、
列は `metrics.csv` と同じで、打鍵単位なら打鍵の列を含む）と
`sets.json`（分割位置・件数・危険語・即決定語）を書く。

### `tacitype import-log` — sekkai の入力ログを確定文字列のテキストと代理指標にする

```bash
target/release/tacitype import-log [--log-dir DIR] [--out DIR]
```

sekkai が手元に残す入力ログ（JSON Lines、日ごとの `YYYY-MM-DD.jsonl`）を読み、入力コンテキストの区切りを段落の切れ目にした
確定文字列のテキスト `log.txt` と要約 `import-summary.json` を書く。`log.txt` はそのまま `prep` に渡せる。
記録の型は sekkai の `sekkai-log` クレート（Cargo.toml で sekkai の rev に固定）から読む。

- **既定の読み先**: `--log-dir` を省くと `$XDG_STATE_HOME/sekkai/log`（`XDG_STATE_HOME` が絶対パスのとき）、そうでなければ
  `$HOME/.local/state/sekkai/log`。直下の `*.jsonl` をファイル名の順に読む。
- **既定の書き先**: `--out` を省くと `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log`（空の値はないものとみなす。
  `scripts/fetch-assets.sh` と同じ規則）。つまり通常は `~/.cache/tacitype/log/` の下で、リポジトリの外。
- **リポジトリの中の `--out` は拒む**: `--out` がそれ自身かどこかの祖先に `.git` を持つ場所（git のリポジトリの中。相対パスは
  今の作業ディレクトリに対して見る）なら、何も作らずに終了コード 2 で止まる。
- **何も書かないとき**: ログ置き場がない、`*.jsonl` がない、または文字を作る流し（`surface` が null でない `flush`）が 1 つもない
  （区切り・BackSpace・文字数だけの英語だけ）ときは、理由を 1 行出して終了コード 1 で止まり、テキストを書かない。
- **読めない行**: 途中で切れた行（書きかけで落ちたとき）・JSON でない行・版の違う行は飛ばして、`飛ばした行` に数える。
- **段落の作り方**: 入力コンテキスト（`ctx`）ごとに、`flush` の `surface` を行の順につなぐ。`boundary`（フォーカス・Enter・
  移動キー・クリックなどの区切り）で段落を閉じる。文字数だけの英語の `flush`（`surface` が null）の所でも段落を閉じ、前後の
  日本語をつなげない。流した後の素通りの `backspace` は、その段落の末尾を 1 文字消す（段落の先頭より前は消さない）。
  段落の中の改行も段落の切れ目。段落は、その段落の最初の事象が読まれた順に 1 行ずつ書く。表記は正規化しない（`prep` が NFC にする）。
- **代理指標**: 正解なしで数える「流した直後（その文節を流した後、同じ入力コンテキストに別の事象が入る前）に素通りの BackSpace で
  消された文節の割合」。直後の BackSpace の回数が文節の文字数以上なら「消された」、1 以上で文字数未満なら「一部消された」として、
  件数と割合（分母は流した文節すべて。文字数だけの英語も含む）を両方出す。
- **E5 の件数**: `log.txt` の各行を NFC にして `prep` と同じ規則で文に分け、E5 で落ちる文（かな・漢字・長音符・々・和文の句読点と
  括弧類以外を含む文）の数を理由ごとに全部出す: `latin_digit`（ASCII と全角の英字・数字）、`ascii_space`（半角空白）、
  `ideographic_space`（全角空白 U+3000。sekkai の Space が入れる）、`symbol`（それ以外。`，`・`．`・`〜`・`：`・ASCII の記号など）。
  1 つの文は含む理由のそれぞれに 1 回ずつ数え、0 件の理由も 0 と出す。これは `prep` と同じ規則での予測で、`prep` の実際の除外
  （`no_reading` など）は `prep` の要約（`*.summary.json`）を見る。
- **偏りの注意**: 最終文字列を正解にすると、気づかれずに流れた誤確定が正解に混ざり、誤確定率は楽観側に偏る。英字・数字・空白・記号を含む文は E5 で落ちる
  （この注意は標準出力と `import-summary.json` の `bias_note` にも出る）。
- 標準出力には件数だけを出し、ログの中身（文字列）は出さない。`import-summary.json` のキーは `files`・`lines`・`skipped_lines`・
  `paragraphs`・`flushes`・`erased`・`partly_erased`・`erased_rate`・`partly_erased_rate`・`english_length_only`・`e5_sentences`・
  `e5_dropped`・`e5_by_reason`・`bias_note`。

手順（`prep`・`eval` にもリポジトリの外の `--out` を渡す。リポジトリの直下で実行する）:

```bash
L="${XDG_CACHE_HOME:-$HOME/.cache}/tacitype/log"
target/release/tacitype import-log --out "$L"
target/release/tacitype prep "$L/log.txt" --out "$L/prep/corpus.jsonl"
target/release/tacitype eval --corpus "$L/prep/corpus.jsonl" --out "$L/eval"
```

ログの例（作った中立の文。1 行が 1 つの記録で、英語の語は既定で文字数だけが残る）:

```json
{"v":1,"t":1796040000000,"ctx":1796000000000001,"kind":"flush","surface":"今日は","reading":"きょうは","keys":"kyouha","chars":3,"english":false,"forced":false,"trigger":"judgment"}
{"v":1,"t":1796040000500,"ctx":1796000000000001,"kind":"flush","surface":null,"reading":null,"keys":null,"chars":5,"english":true,"forced":false,"trigger":"english_space"}
{"v":1,"t":1796040001000,"ctx":1796000000000001,"kind":"flush","surface":"晴れです。","reading":"はれです。","keys":"haredesu.","chars":5,"english":false,"forced":false,"trigger":"period"}
{"v":1,"t":1796040001500,"ctx":1796000000000001,"kind":"backspace"}
{"v":1,"t":1796040002000,"ctx":1796000000000001,"kind":"boundary","cause":"enter"}
{"v":1,"t":1796040003000,"ctx":1796000000000001,"kind":"flush","surface":"明日も","reading":"あしたも","keys":"asitamo","chars":3,"english":false,"forced":false,"trigger":"judgment"}
```

この例からは `今日は`・`晴れです`（`backspace` が `。` を消す）・`明日も` の 3 行ができる。ログの置き場・形式・止め方（config.txt の
`log = off`）・消し方は sekkai の README にある。

## 設定と既定値

設定ファイルは `config/default.toml`（進め方 `step`（`"keystroke"` が既定、`"bunsetsu"` で M001 の文節単位）、規則 `rule`、
新規則で判定に使う読み `right_reading`、確信の閾値 `threshold_nats`、同音語保留の「有力」線引き `strong_nats`、
保留数 `hold`、右の文脈 `right_context`、読点の扱い `comma`、保留条件 4 種の ON/OFF、候補数、学習のしきい値、モデル、
右の入力済み文節の数え方 `counting`、句読点の扱い `punct`）。

- `rule`（トップレベル）: `"m003"`（既定。流す時点で決める規則、「背景」を参照）か `"m002"`（M002 の規則）。CLI の `--rule` で上書きする。
- `right_reading`（トップレベル）: 新規則で判定に使う読み。`"preedit"`（既定。preedit 全体、打ちかけの読みを含む）か
  `"completed"`（入りきった最後の正解文節の終わりまで切り、入力中の文節を推論に入れない）。CLI の `--right-reading` で上書きする。
  既定は Tatoeba の部分集合で両方を測って決めた（両案の Wilson 区間が重なったので速い `preedit`。
  [docs/public-corpus.md](docs/public-corpus.md)「右の読みの 2 案（部分集合）」）。`rule = "m002"` では使わない。
- `hold`: 新規則では、流す文節より右に要る、入力済みの文節の数（既定 3。数え方は `counting`）。`rule = "m002"` では、決定のあと流すまでに入る正解文節の数。
  値は 1..=4（`hold = 1`〜`hold = 4`）。4 は sekkai M005 の既定の数え方を決める予備の測定のために受け付ける。
- `counting`（トップレベル）: 新規則で、流す文節より右の入力済み文節をどう数えるか。CLI の `--counting` で上書きする。
  - `"gold"`（既定）: 読みが入りきった正解文節を数える（M003 と同じ）。正解の文節境界を使う楽な近似で、IME では使えない。
  - `"eng"`: エンジンの文節（いちばん右の入力中の文節を除く）を数える。IME の数え方。
  - `"stable:K"`（K は 1 以上の整数）: 区切りが K - 1 回の判定を続けて生き延びたエンジンの文節を数える。`stable:1` は `eng` と同じ数になる。
    IME（sekkai）は主ループで反映された判定ごとに数え、流しのあとの打鍵なしの再判定も数えるが、tacitype はかなが増えた打鍵ごとの
    判定で 1 回数え、流しのあとに判定し直さないので、tacitype の `stable:K` は IME の数え方の近似である。
  - `gold` 以外は `rule = "m003"` かつ `step = "keystroke"` のときだけ使え、ほかと組み合わせるとエラーになる。
- `punct`（トップレベル）: 句読点「、」「。」「，」「．」「？」「！」の扱い。`"attach"`（既定。前の文節に付けて一緒に流し、
  単独の文節として数えない）か `"count"`（M003 と同じ。エンジンの区切りのまま数える）。CLI の `--punct` で上書きする。
  `attach` が効くのは `rule = "m003"` かつ `step = "keystroke"` のときだけで、それ以外では `count` と同じ出力になる。
- `right_context`: 新規則では判定の読みに使わない（判定の読みは `right_reading` で決まる）。値は同音語保留の式と
  `rule = "m002"` の決定で使い、`metrics.csv` の列には設定値がそのまま出る。
- 同音語保留: 「右に使える文節がない」の式は `right_context` の設定値で評価する。新規則では流しの候補の右に必ずエンジン文節が
  あるので、`right_context = 0` のときだけ効き、既定（`right_context = 3`）では流しを変えない。
- 左の文脈: 流し済みの文字列を文頭から（段落の切れ目まで）zenz の採点に渡すが、sweet-zenz の内部で直近 40 文字に
  切り詰められる（`MAX_CONTEXT_CHARS`、[docs/sweet-ime-gaps.md](docs/sweet-ime-gaps.md)）。下書きには左の文脈を渡さない。
既定値の根拠（サンプルで測った margin の分布、閾値の掃引、再評価時間）は
[docs/calibration.md](docs/calibration.md) にある。再現は
`cargo run --release --example calibrate -- samples --out out/calibration`。
主設定のモデルは xsmall（small は左文脈 40 文字で p95 が 50 ms を超えたため）。

既定値（閾値 3.0・strong 1.39・保留数 3 など）は M001 のまま、打鍵単位でも新規則でも変えていない。保留数 `hold` と延長の判定は、
打鍵単位でも「読みが入りきった正解文節の数」で数える（`hold = 3` は M001 と同じ 3 文節の意味）。

**正解の文節境界で数える近似**: 既定の `counting = "gold"` では、新規則の「右の入力済み文節」も、正解の文節境界で数えている（流す文節の終わり以降に始まり、
読みが入りきった正解文節の数）。実際の IME は正解の文節の区切りを知り得ないので、これは楽な側の近似であり、
公開例文や samples の数字は実際の IME で実現できる値ではない（実際より良く出る）。`right_reading = "completed"` では、
推論に使う読みの右端も正解の文節境界で切るので、その分も同じ近似になる。`counting = "eng"`・`"stable:K"` は正解境界を使わない
IME の数え方で、Tatoeba での 3 つの比較と sekkai の既定の決め方は [docs/public-corpus.md](docs/public-corpus.md)「数え方の比較（M005）」にある
（tacitype の `stable:K` は、上のとおり IME の数え方の近似）。

## 公開例文で測る

本人の文章がまだ十分にないので、公開されている口語の例文集（Tatoeba の日本語文）を代わりのコーパスとして測る。
例文はリポジトリの**外**に取得し、本文や派生物（前処理の JSONL・ログ・誤確定一覧）はコミットしない。
`DIR` にはリポジトリの外の絶対パスを入れる（例 `~/.cache/tacitype/corpus/tatoeba`）。

```bash
DIR=$HOME/.cache/tacitype/corpus/tatoeba
scripts/fetch-tatoeba.sh --out "$DIR"
target/release/tacitype prep "$DIR/tatoeba-jpn-5000.txt" --out "$DIR/prep/corpus.jsonl"
target/release/tacitype eval --corpus "$DIR/prep/corpus.jsonl" --out "$DIR/eval"
# 比較（M002 の規則の打鍵単位と、M001 の方式＝文節単位）
target/release/tacitype eval --corpus "$DIR/prep/corpus.jsonl" --rule m002 --out "$DIR/eval-m002"
target/release/tacitype eval --corpus "$DIR/prep/corpus.jsonl" --step bunsetsu --rule m002 --out "$DIR/eval-bunsetsu"
```

- `scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input <FILE.tsv.bz2>]` は、固定した取得元
  https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2
  （Wayback Machine の 2026-11-05 のスナップショット）を `<DIR>/jpn_sentences.tsv.bz2` に取得して sha256
  `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373` を照合し、3 列目（本文）をファイル順に先頭 N 行
  （既定 5000）だけ `<DIR>/tatoeba-jpn-<N>.txt`（1 行 1 文）に書く。標準出力に `bz2_sha256`・`text_sha256`・`lines`・`text` の
  4 行を出す。2 回目以降は照合済みの bz2 を使い、取得しない。手で取得したファイルは `--input` で渡せる。
  `<DIR>` がリポジトリの作業ツリーの内側なら何も書かずに非 0 で終わる。スクリプトは tacitype を呼ばない。
- `prep` と `eval` は上のコマンドのとおり手で続ける。1 本目は既定（新規則 `rule = "m003"`・打鍵単位）、
  2 本目の `--rule m002` は M002 の規則（打鍵単位）、3 本目の `--step bunsetsu --rule m002` は M001 の方式（文節単位）との比較。
- 所要時間とメモリの目安（M003 の実測、xsmall、16 論理 CPU の機械、2026-11-28）: 既定の 1 本目は 5000 行（採用 5144 文）で
  主設定 `main_elapsed_s` 1873 秒（約 31 分）、掃引（既定の先頭 500 文）を含む全体 `elapsed_s` 2125 秒（約 35 分）、
  最大常駐メモリ 807 MB、出力 74 MB。重い同居処理のない状態で測った（eval 自身が CPU 約 620% を使う）。
  M002 の記録では、`--rule m002` の打鍵単位が全体 4665 秒（約 78 分、別の重い処理 CPU 約 640% と同居）・892 MB、
  文節単位が全体 667 秒（約 11 分、負荷は下がっていた）・472 MB。負荷のある機械では長くなる。
- 結果（入力ファイルの sha256、採用文数・除外文数、正解文節数、早期確定率、誤確定率と Wilson の 95% 区間、
  確定遅れ打鍵数、実行時間、M002 の規則・文節単位との比較）は [docs/public-corpus.md](docs/public-corpus.md) に記録する。
- **この数字の読み方**: 公開例文での値は、他人の書いた代わりのコーパスでの値であり、ユーザー本人の文章での結果でも、
  方式の最終的な結論でもない。履歴学習の効果（`learn`）は公開例文では測っていない。本人の入力ログでの測定は別の記録で、下の「本人のログで測る」にある。
- 出典: Tatoeba（https://tatoeba.org/ ）の日本語文、ライセンス CC BY 2.0 FR。例文の本文はリポジトリに同梱しない。

### 本人のログで測る

sekkai の入力ログで sekkai の既定と待つ側に振った 6 点の設定の誤確定率を区間つきで比べる手順は `nix develop -c scripts/measure-log.sh`
（import-log・prep・7 点の eval・表を 1 本で流し、書き出しはリポジトリの外）。作者が流した集計の表と判断・必要な量の見積もり・
近似の注記は [docs/author-log.md](docs/author-log.md) に記録する（公開例文の数字とは別の記録）。

## 通信について

通信するのは `scripts/fetch-assets.sh`・`scripts/fetch-tatoeba.sh`（と cargo による依存の取得）だけで、
`prep`・`sim`・`eval`・`learn`・`bench`・`import-log` の実行コードは HTTP クライアント、ソケット、外部コマンドの呼び出しを使わない。
依存の sweet-engine（sekkai `e724309`）には `simeji.rs`（外部の curl コマンドで Simeji のクラウドに問い合わせる経路）も
`Session` もない（取り込み元の sweet-ime `aff073b` にはあった）。tacitype は `Converter`・`Dictionary`・`Zenz` を直接呼ぶ。

`scripts/check-privacy.sh` が確かめるのは、上の「実コーパスで動かす」の検査 1〜5 の範囲に限る。検査 3 が `src/`・`examples/` に
ネットワークの手段と `Session`・`simeji` の参照がないことを、検査 4 が依存の木にネットワーク系のクレートがないことを、
検査 5 が依存のソースの外部コマンド起動・ソケット通信・動的ロードの箇所が
`scripts/privacy-allowlist.tsv` の箇所数と一致することを確かめる。どれも静的な照合で、マクロ展開や別名の取り込みのような
経路は拾えない。

## sweet-ime で足りなかった機能

`sweet-engine`・`sweet-zenz` は、sweet-ime `aff073b` を取り込んだフォーク sekkai の固定した rev から来る（`sekkai-rule` も同じ rev）。
`sweet-dictc` は今までどおり sweet-ime `aff073b` から作る。取り込み元の sweet-ime で足りなかった機能（表記を固定する口、文節ごとの採点、
補助候補と英語機能を切る feature）と、tacitype 側での補い方は [docs/sweet-ime-gaps.md](docs/sweet-ime-gaps.md) にまとめた。

## よくある失敗

| 症状 | 対処 |
|------|------|
| `system.dict が見つかりません … scripts/fetch-assets.sh を実行してください` | devShell の中で `scripts/fetch-assets.sh` を実行する。別の場所の資産を使うときは `TACITYPE_ASSETS=<ディレクトリ>` |
| `rustc … is older than 1.88.0` / edition 2024 のエラー | devShell の外の古い rustc を使っている。`nix develop` の中で実行する |
| `fetch-assets: error: … has sha256 …, expected …` | 取得物が固定値と合わない。キャッシュの該当ファイルは自動で取り直されるので再実行する。続くなら上流の変更を疑う（途中のファイルは残らない） |
| `cargo` が見つからない | `nix develop` に入っていない |
| `scripts/check-privacy.sh` が `git status --porcelain が空ではありません` | 出力や資産が `out/`・`assets/` の外に書かれたか、作業中の変更が残っている。表示されたパスを確かめ、派生物ならリポジトリの外へ移すか消す。コミットしない |
| `eval`・`learn` が `前処理の要約 … がありません` で止まる | 先に `tacitype prep` を実行する（`--corpus` を変えたなら同じ場所に `*.summary.json` が要る） |
| `scripts/check-privacy.sh` が `依存のソースの外部コマンド・通信・動的ロードの箇所が許可リストと一致しません` | 依存の版が変わったか、新しい依存に該当箇所がある。表示された差分（`-` は許可リストだけ、`+` は実測だけ）の箇所を読み、tacitype から届かないと確かめてから `scripts/privacy-allowlist.tsv` を直し、理由を書いてコミットする |
| `scripts/check-privacy.sh` が `Session・simeji … の参照があります` | `src/`・`examples/` で sweet-engine の `Session` を使っている。`Converter`・`Dictionary`・`Zenz` を直接呼ぶ形に戻す |
| `fetch-tatoeba: error: … has sha256 …, expected …` | 取得物が固定値と合わない。Wayback の固定 URL を使っているので通常は起きない。再実行し、続くなら取得元の変化を疑う（テキストは書かれない） |
| `fetch-tatoeba: error: --out … is inside the repository working tree …` | `--out` にリポジトリの外のディレクトリを渡す |

## 出典とライセンス

tacitype 自体のコードは MIT（`Cargo.toml`）。辞書とモデルはリポジトリに**同梱しない**。
`scripts/fetch-assets.sh` が下の固定版を取得し、`assets/` と `out/` は .gitignore の対象。

| 名前 | 版（固定） | ライセンス | 出典 |
|------|-----------|-----------|------|
| sekkai（`sekkai-rule`・`sweet-engine`・`sweet-zenz`・`sekkai-log`。sweet-ime `aff073b` を取り込んだフォーク） | rev `e7243092453fb2824968caac47c256c3d3b61d1e` | MIT | https://github.com/YuSabo90002/sekkai |
| sweet-ime（`sweet-dictc`、sekkai の取り込み元） | commit `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6） | MIT | https://github.com/frost-1256/sweet-ime |
| Mozc OSS 辞書（`src/data/dictionary_oss`） | rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`（sweet-ime README の指定） | `dictionary_oss/README.txt` の条件。IPAdic（mecab-ipadic-2.7.0-20070801）のライセンスと沖縄辞書のライセンスを含む | https://github.com/google/mozc |
| SudachiDict（raw 語彙 small・core・notcore、解析辞書 core） | 20261015 | Apache-2.0 | https://github.com/WorksApplications/SudachiDict |
| sudachi.rs | rev `5de0410b6edfd428fc510cc9763440772e9619d5`（v0.7.0） | Apache-2.0 | https://github.com/WorksApplications/sudachi.rs |
| zenz v3.1 xsmall | HF commit `a728931c8b4867a53ca33d1ff3fe7360b0f15cd5` | CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/blob/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/README.md 、同梱しない） | https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall |
| zenz v3.1 small | HF commit `344612e331bf3ba752a9bfef6633c93c6b933ebb` | CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、https://huggingface.co/Miwa-Keita/zenz-v3.1-small/blob/344612e331bf3ba752a9bfef6633c93c6b933ebb/README.md 、同梱しない） | https://huggingface.co/Miwa-Keita/zenz-v3.1-small |
| Tatoeba 日本語文（`jpn_sentences.tsv.bz2`、評価用の代わりのコーパス） | Wayback の 2026-11-05 のスナップショット、sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373` | CC BY 2.0 FR（同梱しない。`scripts/fetch-tatoeba.sh` でリポジトリの外に取得） | https://tatoeba.org/ |
| plotters | 0.3.7 | MIT | https://github.com/plotters-rs/plotters |

`system.dict` は Mozc OSS 辞書と SudachiDict から `sweet-dictc` で作る派生物なので、上の両方の条件に従う。
評価の出力（CSV・SVG・JSONL）は入力コーパスの断片を含むので、実コーパスと公開例文の出力は公開しない
（文書に載せるのは集計値だけ）。
