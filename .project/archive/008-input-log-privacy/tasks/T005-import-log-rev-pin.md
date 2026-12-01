---
id: T005
title: 公開した sekkai の rev に 4 クレートを固定し、tacitype import-log でログをリポジトリの外のテキストと代理指標にして prep・eval に渡す
wave: 2
deps: [T001]
status: done
agent: build_T005
base: 1df3969724f00c08c4f31844fedf7de1cb46928f
worktree: null
task_branch: null
files:
  - Cargo.toml
  - Cargo.lock
  - src/cli.rs
  - src/main.rs
  - src/lib.rs
  - src/import_log.rs
  - tests/import_log.rs
  - tests/import_log_cli.rs
  - README.md
  - scripts/sample-run.sh
  - scripts/check-docs.sh
  - scripts/privacy-allowlist.tsv
---

# T005 — 公開した sekkai の rev に 4 クレートを固定し、tacitype import-log でログをリポジトリの外のテキストと代理指標にして prep・eval に渡す

## Context

wave 1 で sekkai に入力ログ（`sekkai-log` の記録の型と書き込み、fcitx5 の層の記録）が入り、wave 1 の review の後にオーケストレーターが sekkai の bound branch を 1 回だけ origin に公開した（PLAN Dependency notes）。このタスクは tacitype の側を作る（INTENT SC4・SC5、SYNTHESIS「import-log」「tacitype の依存」、Corrections C1「ログのクレートに置き版を上げる」「既定を外にし、中は拒む」「理由ごとに全部出す」）。tacitype は今 `sekkai-rule`・`sweet-engine`・`sweet-zenz` を sekkai の dfb66bd に固定している。公開した rev に上げると M007 の `Judge::judge_spelled`（既定は `judge` を呼ぶだけ）も入るが、`crates/rule`・`crates/engine`・`crates/zenz` は M008 で変えていないので、fixture と samples の値は変わらない見込みで、それを確かめる（INTENT Risks）。新しいサブコマンド `import-log` は、ログ置き場の JSON Lines を `sekkai_log::parse_line` で読み、入力コンテキストの区切りを段落の切れ目にした確定文字列のテキストをリポジトリの外に書き、既存の `prep`・`eval` にそのまま渡せるようにする（`prep` は空でない 1 行を 1 段落にし、段落末で左の文脈を消す。evidence-codebase）。正解なしで数えられる代理指標と、E5（`src/corpus/text.rs` の `is_allowed_char`）で落ちる文の件数を理由ごとに出し、最終文字列を正解にする偏りを出力と README に書く。DOCS-AUDIT の #1（README の秘匿検査 `index` の説明に `*.log` と許可リスト外の `*.tsv` の拒否を書き足す、fix-doc）と #2（`scripts/sample-run.sh` の確かめる出力に out/eval/run.json を足す、fix-code）も取り込む。

## Approach

- rev（下の「rev の固定の形」）: 固定する rev は、このタスクの Log にオーケストレーターが書いた `published sekkai rev: …` の 40 桁（wave 1 の後に公開した sekkai の bound branch の tip）。dispatch の時に Log になければ、`git ls-remote https://github.com/YuSabo90002/sekkai` で bound branch（`refs/heads/gsd-path/tacitype-M008`）を 1 回だけ確かめて Log に書く。見つからない、または dfb66bd のままなら止めて NEEDS-ORCHESTRATOR で知らせる。Cargo.toml の 3 行の rev を替え、`sekkai-log` の 1 行を足したあと、ネットワークありの `nix develop -c cargo fetch` を 1 回だけ実行して Cargo.lock を更新し、出力を Log に書く（以後はすべて `CARGO_NET_OFFLINE=true`）。Cargo.lock の差分は sekkai のパッケージの `source` の行と、`sekkai-log` の 1 項目（依存は libc・serde・serde_json で、どれもすでにある版）と、それを使う `tacitype` の依存の並びだけになるはず。それ以外が変わるなら Log に書く。
- rev の固定の形（このタスクだけが書く）:
  - Cargo.toml の `[dependencies]` の sekkai の行を次の 4 行にする（この順・この 1 行ずつの書式）。URL は 4 行とも完全に同じ文字列 `https://github.com/YuSabo90002/sekkai`（`.git` を付けない）、rev は 4 行とも同じ 40 桁の小文字の 16 進で、wave 1 の後に公開した sekkai の bound branch の commit（`dfb66bd871aa767620ce422e3573b4bc5e11c463` ではない）:

```toml
sekkai-rule = { git = "https://github.com/YuSabo90002/sekkai", rev = "REV" }
sweet-engine = { git = "https://github.com/YuSabo90002/sekkai", rev = "REV" }
sweet-zenz = { git = "https://github.com/YuSabo90002/sekkai", rev = "REV" }
sekkai-log = { git = "https://github.com/YuSabo90002/sekkai", rev = "REV" }
```

  - Cargo.lock の 4 パッケージの `source` は `git+https://github.com/YuSabo90002/sekkai?rev=REV#REV`。`cargo tree -d` に `sweet-`・`sekkai-` で始まる重複は出ない。Cargo.lock の `name = ` の行は 101 から 102 になる（`sekkai-log` だけが増える）
- import-log の CLI（`src/cli.rs`・`src/main.rs`）: `Command::ImportLog(ImportLogArgs)`（サブコマンド名 `import-log`）。引数は `--log-dir <DIR>`（省略時は `sekkai_log::log_dir()`。`None` ならエラー）と `--out <DIR>`（省略時は `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log`。空の値は無いものとみなす。scripts/fetch-assets.sh と同じ規則）。help は日本語。`--out` が git のリポジトリの中（`sekkai_log::inside_git_repo`、相対なら今の作業ディレクトリに対して）なら `sim::UsageError` と同じ扱いで終了コード 2、出力先に何も作らない（E17）。`git` コマンドを起動しない（秘匿検査 3 が `Command::new` を禁じる）。
- 読み込み（`src/import_log.rs`）: `--log-dir` の直下の `*.jsonl` をバイトの名前順に読み、各行を `sekkai_log::parse_line` で読む。読めない行（途中で切れた行・JSON でない行・版の違う行）は飛ばして数える（E4）。ファイルが 1 つもない、または文字を作る `flush`（`surface` が null でない）が 1 つもないときは、理由を 1 行出して 0 以外（1）で終わり、何も書かない（E16）。
- 段落（E13）: `ctx` ごとに、行の順に `flush` の `surface` をつなぐ。`boundary` で段落を閉じる。`surface` が null の `flush`（文字数だけの英語）で段落を閉じる（前後の日本語をつなげない）。`backspace` はその段落の今の文字列の末尾を 1 文字消す（段落の先頭より前は消さない）。段落の中の改行（`\n`・`\r`）は段落の切れ目として扱う。最後に閉じていない段落も出す。空の段落は出さない。段落の並びは、その段落の最初の事象が読まれた順。文字列を正規化しない（prep が NFC にする）。書くのは `--out/log.txt`（段落ごとに 1 行、UTF-8、`\n` で終わる）と `--out/import-summary.json`。どちらも `output::write_atomic` で書く。
- 代理指標（E14）: 同じ `ctx` で、`flush` の行の直後に（間にその `ctx` のほかの事象がなく）続く `backspace` の行の数 n を数える。n がその `flush` の `chars` 以上なら「消された」、1 以上で `chars` 未満なら「一部消された」。分母は `flush` の行の数（文字数だけの英語を含む）。件数と割合を両方出す。
- E5 の件数（E15）: `log.txt` の各行を NFC にしてから `corpus::text::split_sentences` で文に分け、`is_allowed_char` に通らない文字のある文を「E5 で落ちる文」として数え、理由ごとに数える: `latin_digit`（ASCII と全角の英字・数字）、`ascii_space`（U+0020）、`ideographic_space`（U+3000）、`symbol`（それ以外の通らない文字。`，`・`．`・`〜`・`：`・ASCII の記号など）。1 つの文は、含む理由のそれぞれに 1 回ずつ数え（理由の合計は落ちる文の数以上になりうる）、4 つの理由は 0 件でも出す（ユーザーの裁定「理由ごとに全部出す」）。これは prep と同じ規則での予測で、prep の実際の除外（`no_reading` など）は prep の summary を見ることを出力と README に書く。
- 出力: 標準出力に日本語で、読んだファイルと行の数、飛ばした行の数、段落の数、流した文節の数、消された・一部消された文節の数と割合、文字数だけの英語の数、E5 で落ちる文の数と理由ごとの件数、偏りの注意（「最終文字列を正解にすると、気づかれずに流れた誤確定が正解に混ざり、誤確定率は楽観側に偏る。英字・数字・空白・記号を含む文は E5 で落ちる」）を出す。`import-summary.json` は同じ値を持つ（キーの名前は `files`・`lines`・`skipped_lines`・`paragraphs`・`flushes`・`erased`・`partly_erased`・`erased_rate`・`partly_erased_rate`・`english_length_only`・`e5_sentences`・`e5_dropped`・`e5_by_reason`・`bias_note`）。ログの中身（文字列）を標準出力・標準エラーに出さない（件数だけ）。
- README.md: 「各コマンド」に `tacitype import-log` の節を足す（見出しは今の各コマンドの節と同じ `###` の書き方で、`tacitype import-log` を含む）。書くこと: 手順（`import-log` → `prep <out>/log.txt --out <外>` → `eval --corpus … --out <外>`。prep・eval にもリポジトリの外の `--out` を渡す、E17）、既定の読み先と書き先、リポジトリの中の `--out` は拒むこと、段落の作り方、代理指標の定義、E5 の理由、最終文字列を正解にする偏り、ログの例（「ログの例」と書いた見出しか段落の下に、作った中立の文で、`boundary`・`flush`・`backspace` と文字数だけの英語の `flush` を含む 5〜8 行の JSON Lines。PLAN の Surface contract の Walkthrough がこれを写して使う）、ログを消す・止める方法は sekkai の README にあること。DOCS-AUDIT #1: 秘匿検査の節の `index` の項目に、`*.log` も拒むこと（許可できない）と、追跡する `*.tsv` は `scripts/privacy-tsv-allowlist.tsv` に名指ししたもの（と 2 つの許可リスト自身）だけであることを書き足す（scripts/check-privacy.sh の注釈の 2 のとおり）。
- DOCS-AUDIT #2: `scripts/sample-run.sh` の `expected` に out/eval/run.json を足す（README の「`out/sim/`・`out/eval/`・`out/learn/` の出力一式」の文はそのまま正しくなる）。
- `scripts/check-docs.sh` に、README の import-log の節（見出しの `tacitype import-log`、`--out`、代理指標の語、偏りの注意の語）と #1 の `*.log` の文がないと落ちる `need` の行を足す。注釈に `sekkai M008` を足す。
- 秘匿検査: tacitype の `scripts/check-privacy.sh` は変えない（検査 2 が `*.jsonl`・`*.log` の追跡を、検査 3 が通信と `Command::new` を拒む）。rev を上げた後の検査 5（依存のソースの許可リスト）の実測が `scripts/privacy-allowlist.tsv` と一致しないときは、差分の箇所のソースを読み、tacitype から届かない理由を書いた行に直す（理由を Log に書く）。届く箇所が出たら止めて NEEDS-ORCHESTRATOR で知らせる。src/ に `Session` の語と `hyper` を含む名前を置かない。
- テスト（すべて一時ディレクトリ、リポジトリの外。作者の本物のログ置き場とキャッシュを読まない。子プロセスの環境で `XDG_STATE_HOME`・`XDG_CACHE_HOME`・`TACITYPE_CACHE` を一時ディレクトリにする）: `tests/import_log.rs` は E4 と段落・代理指標・E5 を、`sekkai_log::Writer::at` と `sekkai_log::to_line` で作ったログに `CARGO_BIN_EXE_tacitype` の `import-log` を走らせて確かめる。`tests/import_log_cli.rs` は E16・E17 と既定の読み先・書き先、help を確かめ、import-log → prep → eval の通し（資産が要るので `#[ignore = "needs assets"]`）を持つ。ログの文は作った中立の文だけ。`*.jsonl` のファイルを追跡しない（テストの中で作る）。

## Interface contract

- 【sekkai-log（T001 が定義し、T003・T004・T005 が使う）】
- sekkai のワークスペースの新しいメンバー crates/log（package `sekkai-log`、lib `sekkai_log`、version・edition・license は workspace から）。ワークスペースの Cargo.toml の `members` に `"crates/log"` を足す。通常の依存は `serde`（features `derive`）・`serde_json`・`libc` の 3 つだけで、どれも sekkai の Cargo.lock にすでにある版（serde 1.0.229、serde_json 1.0.154、libc 0.2.191）に解決する。Cargo.lock に新しい外部の crate を足さない（sekkai の Cargo.lock の `name = ` の行は 32 から 33 になる）。通信・外部コマンド・動的ロードをしない。
- ソースの分け方: crates/log/src/lib.rs（記録の型・`to_line`・`parse_line`・`ParseError`、ほかのモジュールの再公開）、crates/log/src/paths.rs（`log_dir`・`inside_git_repo`）、crates/log/src/writer.rs（`Writer`・`WriteError`・`file_name_for`）。ファイルやディレクトリを作る・書く・権限を変える API（`OpenOptions`・`DirBuilder`・`File::create`・`fs::write`・`fs::create_dir`・`fs::create_dir_all`・`fs::set_permissions`・`fs::rename`・`fs::remove_file`・`fs::copy`）は writer.rs にだけ置く。環境変数を読むのは paths.rs だけで、読む名前は `XDG_STATE_HOME` と `HOME` だけ。crate root から `Record`・`Event`・`Cause`・`Trigger`・`EditAction`・`FORMAT_VERSION`・`to_line`・`parse_line`・`ParseError`・`log_dir`・`inside_git_repo`・`Writer`・`WriteError`・`file_name_for` が見える
- 記録の型（crate root）:

```rust
pub const FORMAT_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Record {
    /// Format version, FORMAT_VERSION.
    pub v: u32,
    /// Event time: UTC milliseconds since the Unix epoch.
    pub t: u64,
    /// Input context number (see below).
    pub ctx: u64,
    #[serde(flatten)]
    pub event: Event,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// An input context boundary (paragraph end for import-log).
    Boundary { cause: Cause },
    /// One flushed piece. surface/reading/keys are None only for an English piece
    /// recorded as its length (log_english = off).
    Flush {
        surface: Option<String>,
        reading: Option<String>,
        keys: Option<String>,
        /// Characters (Unicode scalar values) of the flushed surface, always set.
        chars: u32,
        english: bool,
        forced: bool,
        trigger: Trigger,
    },
    /// A candidate other than the judged one was flushed. None when either side is
    /// an English spelling and log_english = off.
    Reselect { before: Option<String>, after: Option<String>, english: bool },
    Edit { action: EditAction },
    /// One BackSpace passed to the application with an empty preedit (no content).
    Backspace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause { Focus, Click, ImeOff, Enter, Move, Gate }

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger { Judgment, Period, Punct, EnglishSpace, Enter, Move, Focus, Click, ImeOff, Approve, Candidate, Limit }

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditAction { Enter, End, Cancel }
```

- `impl Trigger { pub fn forced(self) -> bool }`: `Enter`・`Move`・`Focus`・`Click`・`ImeOff`・`Approve`・`Candidate`・`Limit` で真、`Judgment`・`Period`・`Punct`・`EnglishSpace` で偽。`Event::Flush` の `forced` は書く側が `trigger.forced()` を入れる
- JSON の 1 行の形（キーの名前と値の書き方はこのとおり。キーの順は問わない）: `{"v":1,"t":1796000000000,"ctx":1796000000000001,"kind":"boundary","cause":"focus"}`、`{"v":1,"t":…,"ctx":…,"kind":"flush","surface":"今日は","reading":"きょうは","keys":"kyouha","chars":3,"english":false,"forced":false,"trigger":"judgment"}`、英語で文字数だけのとき `"surface":null,"reading":null,"keys":null,"chars":5,"english":true`、`{"v":1,"t":…,"ctx":…,"kind":"reselect","before":"…","after":"…","english":false}`、`{"v":1,"t":…,"ctx":…,"kind":"edit","action":"enter"}`、`{"v":1,"t":…,"ctx":…,"kind":"backspace"}`。文字列は打ったとおり・流したとおりで、NFC などに正規化しない
- `ctx`: 書く側（fcitx5）がプロセスの開始時刻（UTC ミリ秒）× 1000 + プロセスの中の入力コンテキストの通し番号（1 から）で作る。同じ値の行は同じ入力コンテキストの事象で、ファイルの中で起きた順に並ぶ
- `pub fn to_line(rec: &Record) -> String`: JSON のオブジェクト 1 つと末尾の `\n` 1 つ。ほかに改行を含まない（文字列の中の改行は JSON の `\n` に逃がす）。UTF-8
- `#[derive(Debug)] pub enum ParseError { Json(serde_json::Error), Version(u32) }`（`std::fmt::Display` と `std::error::Error` を実装）と `pub fn parse_line(line: &str) -> Result<Record, ParseError>`: 末尾の `\n`（と `\r\n`）はあってもなくてもよい。JSON として読めない・型に合わない行（書きかけで途中で切れた行を含む）は `Json`、`v` が `FORMAT_VERSION` でない行は `Version(v)`。読み戻しの口はこの 1 つだけ（tacitype が使う。sekkai の fcitx5・input・rule は使わない。N2）
- `pub fn log_dir() -> Option<std::path::PathBuf>`: `XDG_STATE_HOME` が絶対パスなら `$XDG_STATE_HOME/sekkai/log`、そうでない（ない・空・相対）なら `HOME` があれば `$HOME/.local/state/sekkai/log`、どちらもなければ `None`（sweet-engine の paths.rs の `xdg_dir` と同じ規則）
- `pub fn inside_git_repo(path: &std::path::Path) -> bool`: `path` を（相対なら今の作業ディレクトリに対して）絶対パスにし、それ自身かどれかの祖先に `.git` という名前の項目（ディレクトリでもファイルでもよい）があれば真。`path` が存在しなくてもよい（存在する祖先だけを見る）
- `pub fn file_name_for(t_ms: u64) -> String`: 時刻 `t_ms`（UTC ミリ秒）の地方時の日付で `YYYY-MM-DD.jsonl`（`libc::tzset` の後の `libc::localtime_r`。`TZ` に従う）
- `pub struct Writer`（`Send`）と `#[derive(Debug, PartialEq, Eq)] pub enum WriteError { NoDir, InsideGit, Permissions, Io(std::io::ErrorKind) }`:
  - `pub fn at_default() -> Writer`: 書き先は `log_dir()`（`None` なら何も書かない Writer）。sekkai の製品のコード（fcitx5 の層）はこれだけを使う
  - `pub fn at(dir: std::path::PathBuf) -> Writer`: 書き先を `dir` にする（テストと tacitype のテスト用）
  - `pub fn dir(&self) -> Option<&std::path::Path>`
  - `pub fn append(&mut self, rec: &Record) -> Result<(), WriteError>`: `dir/file_name_for(rec.t)` に `to_line(rec)` を 1 回の書き込み（`O_APPEND`、1 回の `write` で 1 行全部）で足す。置き場がなければ、ない階層をすべて 0700 で作る。ファイルがなければ 0600 で作る。書かない場合: 書き先がない（`NoDir`）、`inside_git_repo(dir)` が真（`InsideGit`）、既にある置き場か日ごとのファイルの権限にグループ・他人のビット（`mode & 0o077 != 0`）がある（`Permissions`。権限は変えない）、入出力の失敗（`Io`）。書かなかったときは、その Writer で最初の 1 回だけ、`sekkai: 入力ログ:` で始まる 1 行を stderr に出す（置き場のパスと理由だけで、記録の中身を含めない）。panic しない


## Intent coverage

- SC1
- SC4
- SC5

## Acceptance criteria

1. Cargo.toml の Approach「rev の固定の形」の 4 行の rev が、4 行とも同じで、`dfb66bd871aa767620ce422e3573b4bc5e11c463` ではない 40 桁の rev（このタスクの Log の `published sekkai rev:` と同じ、origin の sekkai の bound branch の commit で、T001 の着地を含む）になり、URL は 4 行とも完全に同じ文字列。Cargo.lock の `name = ` の行が 102 で、`cargo tree -d` に `sweet-`・`sekkai-` で始まる重複がない。ネットワークでの `cargo fetch` は実装中の 1 回だけで、Verify は `CARGO_NET_OFFLINE=true` で通る。
2. 固定の後、`tests/sim_keystroke_compat.rs`・`tests/sim_bunsetsu_compat.rs`・`tests/m003_samples_values.rs`・`tests/sim_flush_samples.rs` が `--include-ignored` で変えずに通る（fixture のバイト一致と samples の値が変わらない。INTENT Scope: in）。
3. SC4・M008 E13（criterion SC4）: `tests/import_log.rs` が、裁定（INTENT E13）「import-log は、入力コンテキストの区切りごとに 1 行（prep の段落）のテキストを書く。文字数だけの英語の語の所では行を切る（前後の日本語をつなげない）」を固定して通る: 2 つの `ctx` が交互に混ざったログから、`ctx` ごとに区切りまでの `flush` の `surface` をつないだ行が `log.txt` に出て、`ctx` の違う文字列が 1 行に混ざらない。文字数だけの英語の `flush` の前後が別の行になる。素通りの `backspace` が段落の末尾を消す。閉じていない最後の段落も出る。
4. SC4・M008 E14（criterion SC4）: `tests/import_log.rs` が、代理指標「流した直後（その文節を流した後、別の事象が入る前）に素通りの BackSpace で消された文節の割合。BackSpace の回数が文節の文字数以上なら『消された』、1 以上で文字数未満なら『一部消された』」を固定して通る: `chars` 3 の `flush` の直後に `backspace` 3 つで「消された」1、2 つで「一部消された」1、間に別の事象（`flush`・`boundary`）がある `backspace` は数えない、別の `ctx` の事象が間に入っても同じ `ctx` の直後として数える。`import-summary.json` の `erased`・`partly_erased`・`flushes` と割合、標準出力の同じ値。
5. SC4・M008 E15（criterion SC4）: `tests/import_log.rs` が、E5 で落ちる文の件数を理由ごとに全部出すこと（ユーザーの裁定「理由ごとに全部出す」）を固定して通る: 英字・数字を含む文は `latin_digit`、U+0020 は `ascii_space`、U+3000 は `ideographic_space`、`，` は `symbol` に数えられ、2 つの理由を含む文は両方に 1 回ずつ数えられ、0 件の理由も `import-summary.json` の `e5_by_reason` に 0 で出る。標準出力と `bias_note` に最終文字列を正解にする偏りの注意がある。README の import-log の節に同じ注意と代理指標の定義がある。
6. SC4・M008 E16（criterion SC4）: `tests/import_log_cli.rs` が、ログ置き場がない・`*.jsonl` がない・すべての行が文字を作らない（`boundary`・`backspace`・文字数だけの英語だけ）のそれぞれで、import-log が理由を 1 行出して 0 以外で終わり、出力先に何も作らないことを固定して通る。
7. SC4・M008 E17（held-out）: `tests/import_log_cli.rs` が、裁定（INTENT E17）「import-log の既定の書き出し先は `~/.cache/tacitype/log/` の下。git のリポジトリの中を指す `--out` は拒む（ユーザーの裁定『既定を外にし、中は拒む』）。文書の手順は prep・eval にもリポジトリの外の `--out` を渡す」を固定して通る: `--out` を省くと `TACITYPE_CACHE`・`XDG_CACHE_HOME`・`HOME` の規則の `…/tacitype/log/log.txt` に書く（子プロセスの環境を一時ディレクトリにして確かめる）。リポジトリの中（`out/log`、相対と絶対の両方）と、`.git` のある一時ディレクトリの中を指す `--out` は終了コード 2 で何も作らない。README の import-log の節の prep・eval のコマンドがどれもリポジトリの外の `--out` を渡す（テストが README のその節を読んで確かめる）。
8. SC1・M008 E4（held-out）: `tests/import_log.rs` が、裁定（INTENT E4）「複数の入力コンテキストの事象が 1 つのファイルに混ざっても、行は途中で混ざらない（1 行を 1 回の追記で書く）。fcitx5 が書きかけで落ちて最後の行が壊れていても、tacitype の import-log はその行を飛ばして件数を出す」を固定して通る: 複数のスレッドが別々の `sekkai_log::Writer::at`（同じ一時ディレクトリ）で別々の `ctx` の記録を同時に大量に足した日ごとのファイルの、すべての行が `sekkai_log::parse_line` で読め、import-log の段落が `ctx` ごとに正しい。最後に途中で切れた行を足すと、import-log はそれを飛ばし、`skipped_lines` 1 を出して 0 で終わる。
9. SC4（自動の補助、資産が要る）: `tests/import_log_cli.rs` の ignored のテストが、作ったログ → `import-log` → `prep <out>/log.txt --out <一時>` → `eval --corpus … --out <一時>` を通し、`metrics.csv` に `main` の行が出ることを確かめて `--include-ignored` で通る。README の import-log の節に「ログの例」の行があり、それが `parse_line` で全部読める（テストが確かめる）。
10. DOCS-AUDIT #1・#2: README の秘匿検査の `index` の項目に `*.log` と `scripts/privacy-tsv-allowlist.tsv` の規則があり、`scripts/sample-run.sh` の確かめる出力に out/eval/run.json があり、`scripts/sample-run.sh` と `scripts/check-docs.sh` が通る。
11. SC5: 資産なしの `cargo test --locked --release` が全部通り、`tests/check_privacy.rs` が `--include-ignored` で通り、`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` が ok で終わる（ログ・派生物の追跡がなく、src/ に通信と外部コマンドがなく、検査 5 の許可リストが新しい rev でも実測と一致する）。

## Verify

```bash
export XDG_STATE_HOME="$(mktemp -d)" && test "$(grep -cE '^(sekkai-rule|sweet-engine|sweet-zenz|sekkai-log) = \{ git = "https://github.com/YuSabo90002/sekkai", rev = "[0-9a-f]{40}" \}$' Cargo.toml)" = 4 && test "$(grep -E '^(sekkai-rule|sweet-engine|sweet-zenz|sekkai-log) = \{ git = ' Cargo.toml | sed -E 's/.*rev = "([0-9a-f]{40})".*/\1/' | sort -u | grep -vc '^dfb66bd871aa767620ce422e3573b4bc5e11c463$')" = 1 && test "$(grep -c '^name = ' Cargo.lock)" = 102 && test -s src/import_log.rs && test -s tests/import_log.rs && test -s tests/import_log_cli.rs && grep -q 'out/eval/run[.]json' scripts/sample-run.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo test --locked --release && cargo test --locked --release --test import_log --test import_log_cli --test sim_keystroke_compat --test sim_bunsetsu_compat --test m003_samples_values --test sim_flush_samples --test check_privacy -- --include-ignored --test-threads=1 && ! cargo tree --locked -d -e normal | grep -qE "^(sweet-|sekkai-)" && scripts/sample-run.sh && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-30 — created by planner
- 2026-11-30 — orchestrator — published sekkai rev: e7243092453fb2824968caac47c256c3d3b61d1e (origin refs/heads/gsd-path/tacitype-M008, user approval "このまま push する")
- 2026-11-30 — build_T005 (coder) — implementation: Cargo.toml の sekkai 3 行を rev e7243092453fb2824968caac47c256c3d3b61d1e に替え、`sekkai-log` の 1 行を足した（4 行とも同じ URL・同じ rev）。ネットワークありの `nix develop -c cargo fetch` を 1 回だけ実行: 出力 "Updating git repository `https://github.com/YuSabo90002/sekkai`" / "Locking 4 packages to latest Rust 1.88 compatible versions" / "Adding sekkai-log v0.8.6 (…?rev=e7243092…#e7243092)"、sekkai-rule・sweet-engine・sweet-zenz も同じ rev に。Cargo.lock の差分は 3 つの `source` の行と `sekkai-log` の 1 項目（依存 libc・serde・serde_json）と tacitype の依存の `sekkai-log` の 1 行だけ（`name = ` 101 → 102）。以後は CARGO_NET_OFFLINE=true。秘匿検査 5 は新しい rev でも許可リストと一致（10 件）したので scripts/privacy-allowlist.tsv は変えていない。src/import_log.rs（新規。`import`・`run_cli`・`default_out`・`ImportSummary`・`BIAS_NOTE`）、src/cli.rs（`Command::ImportLog(ImportLogArgs)`、`--log-dir`・`--out`）、src/main.rs、src/lib.rs（`pub mod import_log`）。リポジトリの中の `--out` は `sekkai_log::inside_git_repo` で見て `sim::UsageError`（終了コード 2）、出力を作る前に拒む。tests/import_log.rs（E13・E14・E15・E4、README の偏りの注意と代理指標の定義）と tests/import_log_cli.rs（E16・E17 の既定の読み先と書き先・リポジトリの中の拒否・help・README の手順の `--out`・README のログの例の読み戻し、ignored の import-log → prep → eval の通し）。README: `### \`tacitype import-log\`` の節（手順・既定・拒否・段落・代理指標・E5 の理由・偏り・ログの例 6 行）、DOCS-AUDIT #1（`index` に `*.log` と `scripts/privacy-tsv-allowlist.tsv` の規則）、出典の表と「通信について」の sekkai rev を e7243092 に更新。scripts/sample-run.sh の `expected` に out/eval/run.json（#2）。scripts/check-docs.sh に M008 の `need` と import-log のコマンド、rev の `need` を新しい rev に替え旧 rev を `reject`。注意: docs/sweet-ime-gaps.md（このタスクの files の外）に旧 rev `dfb66bd` の記述が 2 か所残る（11・75 行）。check-docs.sh はそのファイルの rev を検査しないので落ちない。
- 2026-11-30 — build_T005 (coder) — Verify（task の Verify そのまま、primary worktree、XDG_STATE_HOME=mktemp -d、CARGO_NET_OFFLINE=true）: pass, EXIT=0。`cargo test --locked --release` 全部 ok。`--include-ignored` で import_log 5/5、import_log_cli 7/7（import_log_then_prep_then_eval を含む）、sim_keystroke_compat・sim_bunsetsu_compat・m003_samples_values・sim_flush_samples・check_privacy が ok（fixture と samples の値は変わらない）。`cargo tree -d` に sweet-・sekkai- の重複なし。sample-run: ok（23 件）、check-docs: ok、check-privacy（generated）: すべて ok。ログの sha256 0b59cdfcef50ad81777647d3aeed1b554e190dd3d198bbe6a329b8d33ab92d0a
- 2026-11-30 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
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
  sample-run: ok — sim・eval・learn の出力 23 件がそろいました
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
