# tacitype

エンジン主導の暗黙確定型日本語入力を、IME を作る前にオフラインで数字で確かめるための
シミュレーター（Rust）。

## 背景

SKK 系の「前から組み上げ、次の入力を始めれば前が確定する（暗黙の確定）」操作感と、
ニューラルかな漢字変換（zenz）の文脈理解を両立させる入力方式を考えている。仕組みは二層:

- **決定**: エンジンが確信した文節を、ひらがなから漢字に変える。迷う文節はひらがなのまま保留する。
- **切り離し**: 決定済みの文節は、後ろに N 文節（既定 3）入力された時点で preedit の左端から流れる（確定する）。

この方式が実用になるか（誤確定をほぼゼロに保ったまま、どれだけ早く流せるか）は
作ってみるまで分からない。tacitype は、自分の書いた文章を正解として打鍵を再現し、
早期確定率・誤確定率などの指標を出す。変換は [sweet-ime](https://github.com/frost-1256/sweet-ime)
の `sweet-engine`（辞書による下書き）と `sweet-zenz`（zenz v3.1 による採点）をそのまま使う。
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
サンプルでは、`eval` が xsmall で 1 分前後かかる（主設定のほかに比較用の設定点（最大 26）を回すため）。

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

`git status --porcelain` が空であること、`git ls-files` に辞書・モデル・コーパスの派生物
（`*.jsonl` など）・`assets/`・`out/` のファイルがないこと、実行コード（`src/`・`examples/`）と
依存の木にネットワークの手段がないことを確かめ、どれかに当たれば非 0 で終わる。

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
  CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される。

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
target/release/tacitype sim [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/sim]
```

文節を一つずつ入力していき、各ステップで決定と切り離しの規則を適用する。`--out` に
`log.jsonl`（文節ログ）・`gold.jsonl`（正解文節ごとの結果）・`steps.jsonl`（ステップごとの再評価時間など）・
`run.json`（設定・モデル・CPU・件数）を書く。`--model` は設定ファイルの `model` を上書きする。

### `tacitype eval` — 指標表・追加比較・グラフ・誤確定一覧

```bash
target/release/tacitype eval [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/eval]
```

正解側の文節を単位に、表記は NFC 後の完全一致で正誤を判定する。`--out` に次を書く
（CSV の値は丸めない。丸めは画面の表とグラフだけ）:

| ファイル | 中身 |
|---------|------|
| `metrics.csv` | 指標表（早期確定率、誤確定率 2 通り、rule-of-three の上限、文末の正解率、平均 preedit 長、再評価時間 p95、除外文数） |
| `exclusions.csv` | 除外の理由別件数と合計 |
| `misdecisions.csv` | 誤確定した文節の一覧（入力順） |
| `log.jsonl`・`gold.jsonl`・`steps.jsonl` | 主設定の実行の記録（sim と同じ形） |
| `hold.csv` | 保留数 1・2・3 別の流れた誤り率・平均 preedit 長・猶予中に検出できた誤り・猶予後に流れた誤り |
| `comma.csv` | 読点の扱い 2 通り（`plain`・`period`）の比較 |
| `boundary.csv` | 区切りの正解率（下書きのみ／zenz 検証あり） |
| `candidates.csv` | 候補一覧に正解が含まれる率 |
| `extended.csv`・`extended-words.csv` | 延長された保留の割合と語一覧 |
| `tradeoff.csv`・`tradeoff.svg` | 閾値 0〜8 nats（0.5 刻み 17 点）のトレードオフ曲線 |
| `right-context.csv`・`right-context.svg` | 右の文脈 0〜3 の文末の正解率 |

前処理の要約（`corpus.summary.json`）がなければ非 0 で止まる。設定点ごとの進捗
（例 `eval: tradeoff 7/17`）が標準エラーに出る。small は xsmall の数倍遅い。

### `tacitype learn` — 履歴学習

```bash
target/release/tacitype learn [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/learn]
```

時系列の前半（正解文節数の累計が半分に達した文まで）で危険語と即決定語の集合を作り、後半の文だけで
学習あり／なしの指標を比べる。`--out` に `compare.csv`（`learn_off`・`learn_on` の 2 行、列は `metrics.csv` と同じ）と
`sets.json`（分割位置・件数・危険語・即決定語）を書く。

## 設定と既定値

設定ファイルは `config/default.toml`（確信の閾値 `threshold_nats`、同音語保留の「有力」線引き `strong_nats`、
保留数 `hold`、右の文脈 `right_context`、読点の扱い `comma`、保留条件 4 種の ON/OFF、候補数、学習のしきい値、モデル）。
既定値の根拠（サンプルで測った margin の分布、閾値の掃引、再評価時間）は
[docs/calibration.md](docs/calibration.md) にある。再現は
`cargo run --release --example calibrate -- samples --out out/calibration`。
主設定のモデルは xsmall（small は左文脈 40 文字で p95 が 50 ms を超えたため）。

## 通信について

通信するのは `scripts/fetch-assets.sh`（と cargo による依存の取得）だけで、`prep`・`sim`・`eval`・`learn`・`bench` の
実行コードにはネットワークアクセスがない（HTTP クライアント、ソケット、外部コマンドの呼び出しを使わない）。
依存の sweet-engine には `simeji.rs`（外部の curl コマンドで Simeji のクラウドに問い合わせる）があるが、
呼び出し元は `Session` だけで、tacitype は `Session` を使わない（`Converter`・`Dictionary`・`Zenz` を直接呼ぶ）。
`scripts/check-privacy.sh` がこれを静的に確かめる。

## sweet-ime で足りなかった機能

sweet-ime はフォークせず、固定 commit のまま使っている。足りなかった機能（表記を固定する口、文節ごとの採点、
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

## 出典とライセンス

tacitype 自体のコードは MIT（`Cargo.toml`）。辞書とモデルはリポジトリに**同梱しない**。
`scripts/fetch-assets.sh` が下の固定版を取得し、`assets/` と `out/` は .gitignore の対象。

| 名前 | 版（固定） | ライセンス | 出典 |
|------|-----------|-----------|------|
| sweet-ime（`sweet-engine`・`sweet-zenz`・`sweet-dictc`） | commit `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6） | MIT | https://github.com/frost-1256/sweet-ime |
| Mozc OSS 辞書（`src/data/dictionary_oss`） | rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`（sweet-ime README の指定） | `dictionary_oss/README.txt` の条件。IPAdic（mecab-ipadic-2.7.0-20070801）のライセンスと沖縄辞書のライセンスを含む | https://github.com/google/mozc |
| SudachiDict（raw 語彙 small・core・notcore、解析辞書 core） | 20261015 | Apache-2.0 | https://github.com/WorksApplications/SudachiDict |
| sudachi.rs | rev `5de0410b6edfd428fc510cc9763440772e9619d5`（v0.7.0） | Apache-2.0 | https://github.com/WorksApplications/sudachi.rs |
| zenz v3.1 xsmall | HF commit `a728931c8b4867a53ca33d1ff3fe7360b0f15cd5` | CC BY-SA 4.0（同梱しない） | https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall |
| zenz v3.1 small | HF commit `344612e331bf3ba752a9bfef6633c93c6b933ebb` | CC BY-SA 4.0（同梱しない） | https://huggingface.co/Miwa-Keita/zenz-v3.1-small |
| plotters | 0.3.7 | MIT | https://github.com/plotters-rs/plotters |

`system.dict` は Mozc OSS 辞書と SudachiDict から `sweet-dictc` で作る派生物なので、上の両方の条件に従う。
評価の出力（CSV・SVG・JSONL）は入力コーパスの断片を含むので、実コーパスの出力は公開しない。
