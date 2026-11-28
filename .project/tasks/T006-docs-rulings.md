---
id: T006
title: README と docs/sweet-ime-gaps.md を裁定と M002 の動作どおりに直し、check-docs.sh で固定する
wave: 2
deps: [T001, T002, T003, T004]
status: done
agent: build_T006
base: c1165114acb7b7c2d54907636d0637cb4b94b994
worktree: null
task_branch: null
files:
  - README.md
  - docs/sweet-ime-gaps.md
  - scripts/check-docs.sh
---

# T006 — README と docs/sweet-ime-gaps.md を裁定と M002 の動作どおりに直し、check-docs.sh で固定する

## Context

SC6：文書監査の fix-doc の裁定を反映する — `docs/sweet-ime-gaps.md` のパスを crates/engine/src/converter/lattice.rs（#7）、行番号を `converter.rs` L200–203（`set_english_words`）・L214–217（`configure`）に直す（#8）。README の zenz v3.1 のライセンス記述に、固定した HF commit のモデルカードを出典として書く（#5、SYNTHESIS § zenz のライセンスの出典）。README の「打鍵を再現する」（README.md の 背景 の節）は SC1 の動作（1 打鍵ずつ preedit を伸ばし、読みが変わった打鍵の後に判定する）と一致する説明にし、文節単位の選択肢（`step = "bunsetsu"`・`--step bunsetsu`、SC3）も書く。`scripts/check-docs.sh` が ok を返す。SC7 の後半：README と `docs/sweet-ime-gaps.md` の検査の説明（#3・#4・#9）は、T002 が広げた check-privacy.sh の実際の検査範囲と一致させる。SC4：公開例文を取得・変換して `prep`・`eval` に渡す手順を README のコマンドとして書く（スクリプトは tacitype を呼ばない）。SC8：既存の検査（project verify）がすべて通る。

## Approach

- README の変える箇所：背景の「打鍵を再現する」の説明、`tacitype sim`・`eval`・`learn` の節（`--step keystroke|bunsetsu`・`--romaji`、打鍵単位の `steps.jsonl` のフィールド、eval の `--sweep-limit N`（既定 500）、打鍵単位の `metrics.csv` の新しい列、途中で止めた実行で `metrics.csv`・`run.json` が残らないこと、`run.json` の所要時間と `sweep`）、設定と既定値の節（`step` のキー、保留は正解文節の数で数える近似であること）、新しい「公開例文で測る」の節、通信について の節、出典とライセンス の表、よくある失敗 の表。
- 公開例文の節：`scripts/fetch-tatoeba.sh --out <リポジトリ外のディレクトリ>` → `target/release/tacitype prep <DIR>/tatoeba-jpn-5000.txt --out <DIR>/prep/corpus.jsonl` → `target/release/tacitype eval --corpus <DIR>/prep/corpus.jsonl --out <DIR>/eval`（と `--step bunsetsu` の比較）の手順、所要時間の目安（主設定 5000 行で 20 分前後、掃引 500 文で約 10 分・メモ約 1 GB、いずれも見込み）、Tatoeba の出典・CC BY 2.0 FR・取得 URL（Wayback の固定 URL）と sha256・本文を同梱しないこと、結果は docs/public-corpus.md へのリンク。docs/public-corpus.md の数字は README に写さない（T005 と独立に書ける。値の重複でずれないため）。
- 判断の禁止（INTENT N2、judgment）：「公開例文での数字が、ユーザー本人の文章での結果や方式の最終結論として書かれる」ことをしない。README の公開例文の節で、他人の書いた代わりのコーパスでの値であること、学習効果は測っていないこと、本人の文章での測定は未了であることを明記する。
- 通信について・秘匿検査の説明（README と `docs/sweet-ime-gaps.md` の両方）：check-privacy.sh の検査 1〜5 を Interface contract の範囲どおりに書く。`src/`・`examples/` に `Session`・`simeji` の参照がないことを検査 3 が確かめること、依存（`Cargo.lock` のクレートのうち実行時に入るものと build スクリプト）のソースの外部コマンド起動・ソケット・動的ロードの箇所を `scripts/privacy-allowlist.tsv`（クレート・ファイル・箇所数・理由）と照合し、増えても減っても落ちること、許可リストの更新は理由を書いたコミットで行うこと、静的な照合なのでマクロ展開・別名の取り込みのような経路は拾えないこと。「依存の木にネットワークの手段がない」のような検査範囲より広い言い方は残さない。通信するスクリプトに `scripts/fetch-tatoeba.sh` を足す。
- 出典の表の zenz v3.1 の行は「CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、xsmall は https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/blob/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/README.md 、small は https://huggingface.co/Miwa-Keita/zenz-v3.1-small/blob/344612e331bf3ba752a9bfef6633c93c6b933ebb/README.md 、同梱しない）」にする。モデルカードに書かれていない基盤モデルや学習データには触れない。Tatoeba の行（CC BY 2.0 FR、同梱しない）を足す。
- `docs/sweet-ime-gaps.md`：L19 付近の crates/engine/src/lattice.rs を crates/engine/src/converter/lattice.rs に、L50 付近の crates/engine/src/converter.rs L19–43 を L200–203（`set_english_words`）・L214–217（`configure`）に直す（sweet-ime `aff073b` のソースで行番号を確かめる）。L64 付近の検査の説明を上の範囲に合わせる。
- `scripts/check-docs.sh` に、新しく必須になる記述の照合を足す：README の `scripts/fetch-tatoeba.sh`・docs/public-corpus.md・`--step bunsetsu`・`--sweep-limit`・`scripts/privacy-allowlist.tsv`・`CC BY 2.0 FR`・2 つのモデルカード URL、`docs/sweet-ime-gaps.md` の crates/engine/src/converter/lattice.rs・`L200–203`・`L214–217`。古い誤記（crates/engine/src/lattice.rs、`converter.rs` の `L19–43`）が残っていれば NG にする否定の照合も足す（そのファイルだけを見る。LESSONS.md）。docs/public-corpus.md の存在は検査しない（T005 と並行して landing できるように）。出力の形 `check-docs: NG …`／`check-docs: ok` は保つ。
- README のサンプル実行ブロック（`<!-- sample-run:begin -->`〜`<!-- sample-run:end -->`）は samples で打鍵単位の既定のまま通ることを確かめ、必要なら目安の時間の記述を直す。ブロックのコマンドを増やす場合は `scripts/sample-run.sh` の期待する出力の一覧と矛盾させない（このタスクは sample-run.sh を変えない）。
- SC8：最後に project verify のコマンドを走らせ、終わった後に作業ツリーに生成物が出ないことを `CHECK_PRIVACY_SCOPE=generated` で確かめる（task Verify はパッチを未コミットで運ぶので、全体の `git status --porcelain` の空確認は ship で行う）。

## Interface contract

- 【step の設定と CLI（T001 が定義）】
- `src/sim/config.rs`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Step { #[default] Keystroke, Bunsetsu }`（`crate::sim::Step` として公開）
- `src/sim/config.rs`: `SimConfig` に `#[serde(default)] pub step: Step` を足す（TOML のトップレベルのキー `step = "keystroke" | "bunsetsu"`、省略時は keystroke）。`config/default.toml` は `step = "keystroke"` を書く
- `src/cli.rs`: `SimArgs`・`EvalArgs`・`LearnArgs` のそれぞれに `#[arg(long, value_enum)] pub step: Option<crate::sim::Step>`（設定ファイルの `step` を上書きする）と `#[arg(long, default_value = "config/romaji.tsv")] pub romaji: std::path::PathBuf` を足す
- コマンド: `tacitype sim|eval|learn [--step keystroke|bunsetsu] [--romaji config/romaji.tsv] …`（既存の引数と既定値はそのまま）

- 【eval の出力と掃引上限（T004 が定義）】
- `src/cli.rs`: `EvalArgs` に `#[arg(long, default_value_t = 500, value_parser = clap::value_parser!(u64).range(1..))] pub sweep_limit: u64` を足す。コマンド: `tacitype eval [--corpus …] [--config …] [--model …] [--step …] [--romaji …] [--sweep-limit N] [--out out/eval]`
- `src/eval/metrics.rs`: `pub const METRICS_HEADER_KEYSTROKE: &str`＝`METRICS_HEADER` の後に `,step,lag_keys_mean,lag_keys_median,lag_keys_p95,forced_flush_share,mean_preedit_kana,mean_preedit_keys`。打鍵単位の `metrics.csv`（eval）と `compare.csv`（learn）はこのヘッダーで、`step` の値は `keystroke`。文節単位はヘッダー・列とも `METRICS_HEADER`（M001）のまま
- 列の定義: `lag_keys_mean`・`lag_keys_median`・`lag_keys_p95` は全正解文節（強制で流れたものを含む）の `chars_flushed_step - complete_step` の平均（f64）・nearest-rank 中央値・nearest-rank p95。`forced_flush_share` は `forced_flushed / gold_bunsetsu`。`mean_preedit_kana`・`mean_preedit_keys` は全打鍵ステップの `preedit_chars`・`preedit_keys` の平均。打鍵単位の既存の `mean_preedit_chars`・`reeval_p95_ms` は `judged == Some(false)` の行を除いて数える。分母 0 は空欄
- `src/eval/metrics.rs`: `pub fn wilson_95(k: u64, n: u64) -> Option<(f64, f64)>`（Wilson の 95% 区間、z = 1.959963984540054。`n == 0` なら `None`。下限・上限は 0..=1 に収める）
- eval の `run.json`: sim の `run.json` のキー（`config`・`model`・`cpu`・`sentences`・`steps`）に加え、`"elapsed_s"`（eval 全体の経過秒、f64）、`"main_elapsed_s"`（主設定の実行の経過秒、f64）、`"sweep": {"limit": N, "sentences": 掃引に使った文数}`。`metrics.csv` と `run.json` は eval の最後に一時名から改名して書く
- eval の標準出力の要約: `掃引: 先頭 {sentences} 文（上限 {limit}）` の行と `誤確定率の 95% 区間（Wilson）: {lo} – {hi}` の行（百分率、小数 2 桁。早期確定 0 件なら `-`）。標準エラー: 主設定の進捗 `eval: main {i}/{n} 文`（100 文ごとと最後）

- 【公開例文の取得・変換スクリプト（T003 が定義）】
- コマンド: `scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input <FILE.tsv.bz2>]`（devShell の中で実行。`--lines` の既定は 5000、N ≥ 1）
- 取得元（固定）: `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`、期待する sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373`（環境変数 `TACITYPE_TATOEBA_SHA256` はテスト専用の置き換え）
- 出力: `<DIR>/jpn_sentences.tsv.bz2`（`--input` のないとき取得したもの）と `<DIR>/tatoeba-jpn-<N>.txt`（3 列目をファイル順に先頭 N 行、1 行 1 文、UTF-8、LF）。`<DIR>` がリポジトリの作業ツリーの内側なら非 0 で何も書かない
- 標準出力（この順の 4 行）: `bz2_sha256 <64 桁の16進>`、`text_sha256 <64 桁の16進>`、`lines <書いた行数>`、`text <テキストの絶対パス>`
- 失敗: sha256 不一致、3 列でない行・2 列目が `jpn` でない行（行番号を示す）、`--out` がない・リポジトリ内、`--lines` が 1 未満は非 0 で、テキストを書かない（前回のテキストは消さない）

- 【秘匿検査の入口と許可リスト（T002 が定義）】
- 入口: `scripts/check-privacy.sh`（引数なし、devShell の中で実行）。各検査が標準エラーに `check-privacy: ok <説明>` か `check-privacy: NG <説明>` を出し、最後に `check-privacy: すべて ok`（終了コード 0）か `check-privacy: 失敗`（終了コード 1）
- 検査: 1 `tree`（作業ツリー、`CHECK_PRIVACY_SCOPE=all|generated` は M001 のまま）、2 `index`（`git ls-files`）、3 `code`（`src/`・`examples/` に `std::net|TcpStream|UdpSocket|reqwest|ureq|hyper|isahc|Command::new` と `\bSession\b`・`\bsimeji\b` がない。コメント行は除く）、4 `crates`（`cargo tree --locked -e normal` にネットワーク系クレートがない）、5 `deps`（依存ソースの外部コマンド・通信・動的ロードの箇所が許可リストと完全一致）
- 環境変数: `CHECK_PRIVACY_ONLY`（`tree`・`index`・`code`・`crates`・`deps` のカンマ区切り、既定は全部）、`CHECK_PRIVACY_ROOT`（検査 3 を走らせるディレクトリ、既定はリポジトリ）、`CHECK_PRIVACY_ALLOWLIST`（許可リストのパス、既定 `scripts/privacy-allowlist.tsv`）
- 許可リスト `scripts/privacy-allowlist.tsv`: UTF-8、タブ区切り、`#` で始まる行はコメント。列は `role`（`lib`・`proc-macro`・`build`）・`crate`・`version`・`path`（`manifest_path` のディレクトリからの相対パス）・`pattern`（`exec_cmd`・`socket`・`exec_libc`・`dlopen`）・`count`・`reason`。1 行 1 ファイル 1 パターン、ワイルドカードなし、`reason` は空にしない。照合は `reason` を除く 6 列の完全一致。許可リストの更新は理由を書いたコミットで行う

## Intent coverage

- SC4
- SC6
- SC7
- SC8

## Acceptance criteria

1. (SC6) `docs/sweet-ime-gaps.md` のパスが crates/engine/src/converter/lattice.rs、行番号が `converter.rs` L200–203（`set_english_words`）・L214–217（`configure`）になり（#7・#8）、README の zenz v3.1 xsmall・small の行が固定 HF commit のモデルカード URL を出典にしたライセンス記述になる（#5）。README の「打鍵を再現する」の説明が SC1 の動作（1 打鍵ずつ preedit を伸ばし、未変換のローマ字は渡さず、読みが変わった打鍵の後に判定と決定・流しを行う）と一致し、文節単位の選択肢（`step = "bunsetsu"`・`--step bunsetsu`）が書かれる。`scripts/check-docs.sh` が ok を返す。
2. `scripts/check-docs.sh` が Approach の新しい必須の記述を照合し、古い誤記（crates/engine/src/lattice.rs、`converter.rs` の `L19–43`）が残ると NG で非 0 になる。
3. (SC4) README に公開例文を取得・変換して `prep`・`eval` に渡す手順がコマンドとして書かれ（`scripts/fetch-tatoeba.sh --out <リポジトリ外>` から）、Tatoeba の出典・CC BY 2.0 FR・本文を同梱しないこと・docs/public-corpus.md へのリンクと、代わりのコーパスでの値で学習効果と本人の文章は未測定であること（N2）が書かれる。
4. (SC7) README と `docs/sweet-ime-gaps.md` の秘匿検査の説明が、check-privacy.sh の実際の検査範囲（`Session`・`simeji` の不使用、依存のソースの外部コマンド・通信・動的ロードの箇所と `scripts/privacy-allowlist.tsv` の照合、静的照合の限界）と一致し、検査範囲より広い言い方が残らない（#3・#4・#9）。
5. (SC8) project verify のコマンド（`scripts/fetch-assets.sh`、`cargo test --release -- --include-ignored --test-threads=1`、`scripts/sample-run.sh`、`scripts/check-docs.sh`、`scripts/check-privacy.sh`）がすべて通り、実行後に生成物・例文・`out/` のファイルが作業ツリーの変更にも `git ls-files` にも現れない。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -s docs/sweet-ime-gaps.md && grep -q "scripts/fetch-tatoeba.sh" README.md && scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T006: README を更新（背景に打鍵単位の再現の説明（1 打鍵ずつ読みを伸ばし、打ちかけのローマ字は渡さず、読みが変わった打鍵の後だけ判定、`judged`）と `step = "bunsetsu"`・`--step bunsetsu`；sim・eval・learn に `--step`・`--romaji`、打鍵単位の steps.jsonl／gold.jsonl のフィールド、eval の `--sweep-limit`（既定 500）と掃引の文数、metrics.csv の打鍵の 7 列、run.json の `elapsed_s`・`main_elapsed_s`・`sweep`、途中で止めた実行の扱い；設定に `step` と保留を正解文節の数で数える近似；新しい節「公開例文で測る」（fetch-tatoeba.sh → prep → eval／--step bunsetsu、Wayback URL・sha256、所要時間の見込み、docs/public-corpus.md へのリンク、N2 の注意、CC BY 2.0 FR・同梱しない）；check-privacy の説明を検査 1〜5 の実際の範囲と静的照合の限界に置き換え、「依存の木にネットワークの手段がない」を削除；通信についてに fetch-tatoeba.sh；出典表の zenz 2 行に固定 commit のモデルカード URL、Tatoeba 行；よくある失敗に 4 行。サンプルの eval の目安を 2〜3 分に直した（T001 の観測 2m17s）。sample-run ブロックは変えていない。docs/sweet-ime-gaps.md: converter/lattice.rs（#7）、converter.rs L200–203（set_english_words）・L214–217（configure）（#8、~/.cargo/git/checkouts の sweet-ime aff073b で確認）、検査の説明を検査 3〜5 の範囲に（#9）。scripts/check-docs.sh: 必須の照合を足した（`step = "bunsetsu"`・--step bunsetsu・--sweep-limit・fetch-tatoeba.sh・docs/public-corpus.md・CC BY 2.0 FR・privacy-allowlist.tsv・モデルカード URL 2 つ、gaps 側は converter/lattice.rs・L200–203・L214–217・privacy-allowlist.tsv）。否定の照合 `reject` も足した（gaps: crates/engine/src/lattice.rs・L19–43・「依存の木にネットワークの手段」、README: 「依存の木にネットワークの手段」）。docs/public-corpus.md の存在は検査しない。スクラッチのコピーで否定の照合を試した: 古いパスあり → NG で exit 1、L19–43 あり → NG で exit 1、--sweep-limit なし → NG で exit 1。
- 2026-11-28 — build_T006 Verify（task の Verify そのまま）: EXIT 0。テスト 24 件の test result: ok、FAILED なし。`sample-run: ok — sim・eval・learn の出力 22 件がそろいました`、`check-docs: ok`、check-privacy（CHECK_PRIVACY_SCOPE=generated）は検査 1〜5 が ok で「許可リストと一致（11 件）」、`check-privacy: すべて ok`。サイドカーでの扱い: Verify は generated スコープを使う（contract どおり）。git status に出るのは task ファイル・README.md・docs/sweet-ime-gaps.md・scripts/check-docs.sh だけで、生成物はない。厳格な全体の空確認は ship で行う。
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
  eval: tradeoff 7/17
  eval: tradeoff 8/17
  eval: tradeoff 9/17
  eval: tradeoff 10/17
  eval: tradeoff 11/17
  eval: tradeoff 12/17
  eval: tradeoff 13/17
  eval: tradeoff 14/17
  eval: tradeoff 15/17
  eval: tradeoff 16/17
  eval: tradeoff 17/17
  sample-run: ok — sim・eval・learn の出力 22 件がそろいました
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
