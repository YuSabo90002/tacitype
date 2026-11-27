---
id: T002
title: コーパス前処理（読み・文節・打鍵列・除外）とサンプルコーパスを作る
wave: 1
deps: [T001]
status: done
agent: build_T002
base: a14b50bf600a3e960f69dee19ee7089bc5be5f50
worktree: null
task_branch: null
files:
  - src/corpus
  - config/romaji.tsv
  - samples
  - tests/prep_romaji.rs
  - tests/prep_filter.rs
  - tests/prep_cli.rs
---

# T002 — コーパス前処理（読み・文節・打鍵列・除外）とサンプルコーパスを作る

## Context

SC3 の前処理を作る。テキスト（リポジトリ外のパス、複数ファイル・ディレクトリ可）を読み、1行1文の JSONL を出す。正解文節は sudachi.rs（`sudachi` クレート、rev `5de0410b…`、解析用辞書は `Assets::sudachi_dict()`）の Mode A の形態素を、品詞で 接頭／自立／付属 に分けてまとめる（SYNTHESIS § 正解文節のまとめ方）。付属：助詞、助動詞、接尾辞、補助記号（句読点・閉じ括弧。句点は前の文節に付く）。接頭：接頭辞と開き括弧で、次の自立語とまとめる。名詞の連続、数の表現、体言＋形式的な する・できる・なさる・いたす、お／ご〜する はまとめる。動詞・形容詞の 非自立可能 と 形状詞-助動詞語幹 は、直前が動詞・形容詞の連用形か接続助詞 て／で のときだけ前に付ける。構文に依存する規程 4 は実装しない。読みは `reading_form()`（カタカナ）をひらがなに直す。打鍵列は Mozc 互換 TSV のローマ字表 `config/romaji.tsv`（既定は Mozc 既定表に準じる）を逆引きして最長一致で作り、「ん」は子音の前で `n`、母音・や行・な行の前と末尾で `nn`、「っ」は次の子音を重ね、続かなければ `xtu`、「ー」は `-`（SYNTHESIS § かな→ローマ字の打鍵列）。sweet-engine には かな→ローマ字 がないので tacitype 側で書き、`sweet_engine::romaji::parse_rules` と `Table::to_hiragana` で往復を検査する。この作業は wave 1 の検証も兼ねる：`reading_form` の忠実さ（助詞の は／へ／を、長音）を確かめて Log に記録する。

## Approach

- 文の区切り：行の中で、句点類「。」「？」「！」の直後（すぐ後に続く閉じ括弧類は前の文に含める）と行末で文を区切る。改行ごとに段落が変わり（INTENT § Constraints：段落の切れ目はすべての改行）、空行は文を作らない（E6）。
- 除外（E5）：ひらがな・カタカナ・漢字・長音符・々・和文の句読点と括弧類（、。？！…「」『』（）・）以外の文字（英字・数字・URL・絵文字・全角英数字・空白などを含む）を含む文は、解析の前に文ごと除外し、理由 `disallowed_char` に数える。表にないかなや読みの取れない形態素などで除外するときも、snake_case の理由名で数える。除外は黙って落とさず、必ず要約と標準出力に出す。
- `context_break`：同じ段落で直前の文が除外されたとき true にする（シミュレーターはそこで左文脈を無効にする）。
- 入力の順（E7 の前提）：引数の順、ディレクトリは再帰的に辿って各階層をファイル名（バイト列）の昇順、ファイル内は先頭から。名前が `.` で始まるファイル・ディレクトリは飛ばす。UTF-8 でないファイルはファイル名を示してエラーにしてよい。空ファイルと全文が除外されたファイルはエラーにせず、`files` に載せて続行する（E6）。
- `samples/` は自作の短文だけで、個人の文章・既存の著作物の引き写しを含まない。2 ファイル以上と、サブディレクトリを1つ以上（ディレクトリ入力と順序の確認用）。採用される文が 80 文以上、正解文節が 400 以上。段落を複数持ち、「？」「！」、読点、括弧類、設計メモの例（記者が取材した記事を読んだ。）のような同音語の多い文、「食べている」「飛んで行った」を含む。除外の各分類（英字、数字、URL、絵文字、全角英数字）を最低1文ずつ含む。
- 出力は決定的にする（同じ入力から同じバイト列）。JSONL と要約の形は Interface contract のとおり。
- 文節まとめの規則は純粋な関数にし、品詞列から文節を作る部分は sudachi なしでテストできる形にする（例：品詞と表記の列を与えるテスト）。sudachi を使うテストは `#[ignore = "needs assets"]`。

## Interface contract

- 【資産・モデル・CPU 情報（T001 が `src/assets.rs`・`src/bench.rs` で定義）】
- `src/assets.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Model { Xsmall, Small }`
- `src/assets.rs`: `impl Model { pub fn name(self) -> &'static str; pub fn readme_mean_ms(self) -> f64; }`（`name` は `"xsmall"`／`"small"`、`readme_mean_ms` は 3.4／12.4）
- `src/assets.rs`: `#[derive(Clone, Debug)] pub struct Assets { pub root: std::path::PathBuf }`
- `src/assets.rs`: `impl Assets { pub fn locate() -> anyhow::Result<Assets>; pub fn system_dict(&self) -> std::path::PathBuf; pub fn zenz_dir(&self, m: Model) -> std::path::PathBuf; pub fn sudachi_dict(&self) -> std::path::PathBuf; }`。`locate` は環境変数 `TACITYPE_ASSETS`、なければカレントディレクトリの `assets`、なければ `env!("CARGO_MANIFEST_DIR")` の下の `assets` の順に探し、`system.dict` がなければ `scripts/fetch-assets.sh` の実行を案内するエラーを返す。パスは `<root>/system.dict`、`<root>/zenz-v3.1-xsmall`・`<root>/zenz-v3.1-small`（`config.json`・`vocab.json`・`merges.txt`・`model.safetensors` を持つ HF ディレクトリ）、`<root>/sudachi/system_core.dic`
- `src/bench.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct CpuInfo { pub cpu: String, pub avx2: bool, pub fma: bool, pub threads: usize }`、`impl CpuInfo { pub fn detect() -> CpuInfo }`（`threads` は `std::thread::available_parallelism`）

- 【prep コマンド（T001 が引数を定義、T002 が実装）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct PrepArgs { #[arg(required = true)] pub inputs: Vec<std::path::PathBuf>, #[arg(long, default_value = "out/prep/corpus.jsonl")] pub out: std::path::PathBuf, #[arg(long, default_value = "config/romaji.tsv")] pub romaji: std::path::PathBuf }`
- `src/corpus/mod.rs`: `pub fn run_cli(args: &crate::cli::PrepArgs) -> anyhow::Result<()>`（T001 は「未実装」のエラーを返す仮実装、T002 が実装）
- コマンド: `tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]`。`<INPUT>` はファイルかディレクトリで、リポジトリ外のパスでよい

- 【コーパス（T002 が `src/corpus/` で定義）】
- `src/corpus/mod.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct GoldBunsetsu { pub surface: String, pub reading: String, pub keys: String }`（`surface` は NFC の表記、`reading` はひらがなの読みで句読点・括弧・長音符はそのまま、`keys` はローマ字の打鍵列）
- `src/corpus/mod.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct Sentence { pub file: String, pub index: u64, pub paragraph: u64, pub context_break: bool, pub text: String, pub bunsetsu: Vec<GoldBunsetsu> }`。`index` は採用した文の入力順の通し番号（0 始まり、除外した文は数えない）。`paragraph` は全ファイル通しの段落番号（0 始まり、空でない行ごとに 1 増え、ファイルが変わっても増える）。`context_break` は同じ段落で直前の文が除外されたとき true
- `src/corpus/mod.rs`: `#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)] pub struct PrepSummary { pub files: Vec<String>, pub sentences: u64, pub excluded_total: u64, pub excluded_by_reason: std::collections::BTreeMap<String, u64> }`。E5 による除外の理由名は `disallowed_char`。ほかの理由名も snake_case
- `src/corpus/mod.rs`: `pub struct Prepared { pub sentences: Vec<Sentence>, pub summary: PrepSummary }`、`pub fn prepare(inputs: &[std::path::PathBuf], assets: &crate::assets::Assets, romaji_table: &std::path::Path) -> anyhow::Result<Prepared>`
- `src/corpus/mod.rs`: `pub fn read_jsonl(path: &std::path::Path) -> anyhow::Result<Vec<Sentence>>`、`pub fn summary_path(jsonl: &std::path::Path) -> std::path::PathBuf`（`X.jsonl` → `X.summary.json`）、`pub fn read_summary(path: &std::path::Path) -> anyhow::Result<PrepSummary>`
- ファイル: JSONL は1行に `Sentence` 1件を serde_json で書き（キーはフィールド名どおり）、入力順に並べる。要約は `summary_path(<JSONL>)` に `PrepSummary` の JSON
- 文内の位置: 各文の `bunsetsu[*].reading` を連結した読みの UTF-8 バイト位置を、文内の位置として使う

## Intent coverage

- SC3

## Acceptance criteria

1. (SC3) `tacitype prep <INPUT>...` が、ファイルとディレクトリ（リポジトリ外のパスを含む）を読み、Interface contract「コーパス」の形の JSONL と要約ファイルを書く。各文は入力順の位置（`index`）、段落番号（改行ごとに変わる）、正解文節の列（表記・ひらがなの読み・ローマ字の打鍵列）を持つ。除外した文の件数を合計と理由別に標準出力に表示する。
2. 正解文節は Mode A の形態素を SYNTHESIS の規則でまとめたもので、テストで「食べている」「飛んで行った」がそれぞれ1文節、句点は前の文節に付き、開き括弧は次の文節に付くことを確かめる。読みは `reading_form()` をひらがなにしたもの。
3. (E4) `tests/prep_romaji.rs` が既定表で かんい→`kanni`、さんま→`sanma`、こんや→`konnya`、ほん（末尾）→`honn`、きって→`kitte`、あっ（末尾）→`axtu`、らーめん→`ra-menn` を確かめる。その他の綴りは既定表（Mozc 既定ローマ字表に準じる）の定義に従い、表は `--romaji` の設定ファイルで差し替えられる（差し替えた表で結果が変わるテストを含む）。
4. サンプルの全正解文節について、`keys` を `sweet_engine::romaji::parse_rules`（同じ `config/romaji.tsv`）と `Table::to_hiragana` に通すと `reading` に戻る（往復テスト）。
5. (E5) `tests/prep_filter.rs` が、ひらがな・カタカナ・漢字・長音符・々・和文の句読点と括弧類（、。？！…「」『』（）・）以外の文字（英字・数字・URL・絵文字・全角英数字）を含む文が文ごと除外され、理由 `disallowed_char` の件数に数えられること、許された文字だけの文は残ることを確かめる。
6. (E6) `tests/prep_cli.rs` が、空行が文を作らず段落の区切りとしてだけ扱われること、空ファイルと全文が除外されたファイルがエラーにならず件数に計上されて処理が続くことを、`tacitype prep` の実行で確かめる。リポジトリ外（一時ディレクトリ）の入力と、ディレクトリ入力の順序（ファイル名の昇順）も確かめる。
7. `samples/` が上の Approach の条件（自作、2 ファイル以上とサブディレクトリ、80 文以上・正解文節 400 以上、除外の各分類を含む）を満たし、`tacitype prep samples` が通る。同じ入力で2回実行した出力がバイト単位で同じ。
8. Log に、サンプルでの `reading_form` の忠実さ（は／へ／を、長音）の確認結果と、除外の理由別の件数を書く。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/prep_romaji.rs && test -f tests/prep_filter.rs && test -f tests/prep_cli.rs && scripts/fetch-assets.sh && cargo test --locked --release --test prep_romaji --test prep_filter && cargo test --locked --release --test prep_cli -- --include-ignored --test-threads=1 && o=out/prep && cargo run --locked --release -- prep samples --out "$o/corpus.jsonl" && test -s "$o/corpus.jsonl" && test -s "$o/corpus.summary.json" && test -s config/romaji.tsv'
```

Heavy: yes

## Log

- 2026-11-27 — created by planner
- 2026-11-27 — build_T002 implementation: `src/corpus/` に `mod.rs`（型・`prepare`／`prepare_files`・入力の列挙・文の区切り・除外・JSONL と要約の読み書き・`run_cli`）、`analyzer.rs`（sudachi Mode A。`Config::new(None, None, Some(sudachi_dict))`、`reading_form` をひらがなに、補助記号は表記を読みに、入力プラグインが「…」を展開して作る空表記の形態素は捨てる）、`bunsetsu.rs`（品詞列だけで動く純粋な文節まとめ）、`romaji.rs`（`sweet_engine::romaji::parse_rules` で同じ TSV を読み、逆引き＋ん／っ規則で打鍵列、`Table::to_hiragana` で往復）、`text.rs`（E5 文字集合・文区切り・かな変換）。`config/romaji.tsv` は sweet-engine aff073b の組み込み表（Mozc 既定表に準じる）と同じ行＋全角丸括弧 `(`→（、`)`→）。`samples/` は自作の3ファイル（`01-asa.txt`・`02-shigoto.txt`・`sub/03-kisetsu.txt`）。除外の理由名は `disallowed_char`・`no_reading`・`unmapped_kana`・`romaji_mismatch`・`surface_mismatch`（要約には 0 件も含めて常に全部載せる）。文節の打鍵列は文節ごとに独立に作り、文節末の ん／っ は末尾扱い（`nn`／`xtu`）。逆引きで同じ出力の入力が複数あるときは短い方、次に表の先の行（し→`si`、ち→`ti`、を→`wo`）。
- 2026-11-27 — build_T002 reading_form 確認（samples、90 文・480 文節）: 助詞 は／へ／を は表記どおり（は 34/34 → `は`・`ha`、へ 4/4 → `へ`・`he`、を 50/50 → `を`・`wo`。ワ／エ／オにはならない）。長音は `ー` のまま（スーパー→すーぱー、コーヒー→こーひー、ラーメン→らーめん、メール→めーる、打鍵は `-`）。辞書の読みが話し言葉とずれる例：私→わたくし、何を→なんを、その後→ご、明日→あす（いずれも reading_form のまま採用）。文節まとめの観察：うれし｜そうに・楽し｜そうに（形容詞語幹＋形状詞-助動詞語幹は規則上「連用形の後」に当たらず分かれる）、塗り｜分けた・入れ｜替える（後ろが非自立可能でない複合動詞は Mode A で分かれる）、読み始めた・過ぎそうに・食べている・飛んで行った は1文節。「…」は sudachi が3形態素（2つは空表記）に分けるので空表記を捨てて対処。文区切りは契約どおり「？」」の直後で切るので「「今日は雨が降るかな？」と父が聞いた。」は2文になる。
- 2026-11-27 — build_T002 除外の理由別件数（samples）: disallowed_char 5（英字 English・数字 3時・URL・絵文字・全角英字 ＰＣ）、no_reading 0、unmapped_kana 0、romaji_mismatch 0、surface_mismatch 0、合計 5。context_break が true の文 4。
- 2026-11-27 — build_T002 Verify（base a14b50b＋本パッチを commit したスクラッチ clone で、タスクの Verify をそのまま実行）: pass。prep_filter 4/4、prep_romaji 7/7、prep_cli 10/10（--include-ignored）、`tacitype prep samples` → 入力ファイル 3、採用 90 文（正解文節 480）、除外 5（disallowed_char 5）。`cargo clippy --all-targets` で本タスクのファイルに警告なし。
- 2026-11-27 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
     Compiling regex v1.13.2
     Compiling clap v4.6.10
     Compiling sweet-zenz v0.8.6 (https://github.com/frost-1256/sweet-ime?rev=aff073b69154d25b11965e54181141508e1abb9c#aff073b6)
     Compiling serde_spanned v0.6.9
     Compiling toml_datetime v0.6.11
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t002-verify)
      Finished `release` profile [optimized] target(s) in 10.57s
       Running tests/prep_filter.rs (target/release/deps/prep_filter-8d8c78e402c7d635)
       Running tests/prep_romaji.rs (target/release/deps/prep_romaji-3d2ab150c24f4baa)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t002-verify)
      Finished `release` profile [optimized] target(s) in 0.80s
       Running tests/prep_cli.rs (target/release/deps/prep_cli-cad33e0155f6f913)
     Compiling bitflags v2.13.2
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t002-verify)
      Finished `release` profile [optimized] target(s) in 3.65s
       Running `target/release/tacitype prep samples --out out/prep/corpus.jsonl`
  ```
