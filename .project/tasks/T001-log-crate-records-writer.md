---
id: T001
title: ログのクレート sekkai-log を作り、記録の型・置き場の解決・0700/0600 の書き込み・読み戻しの口を入れる
wave: 1
deps: []
status: done
agent: build_T001
base: 76438476266179833ec94e70979ffd24ba70ebe4
member_base: bd24d274713f623d7829196019eecdefc63da3f9
worktree: null
task_branch: null
repo: sekkai
files:
  - Cargo.toml
  - Cargo.lock
  - crates/log/Cargo.toml
  - crates/log/src/lib.rs
  - crates/log/src/paths.rs
  - crates/log/src/writer.rs
  - crates/log/tests/record.rs
  - crates/log/tests/writer.rs
  - crates/log/tests/paths.rs
---

# T001 — ログのクレート sekkai-log を作り、記録の型・置き場の解決・0700/0600 の書き込み・読み戻しの口を入れる

## Context

sekkai M008（INTENT SC1・SC5、SYNTHESIS「入力ログの設計」「書く場所と型」「ログ置き場の場所」）は、sekkai が入力ログを `$XDG_STATE_HOME/sekkai/log/`（ディレクトリ 0700・ファイル 0600）に、1 行 1 事象の JSON Lines を日ごとのファイル `YYYY-MM-DD.jsonl` で残す。ユーザーの裁定（INTENT Corrections C1「新しいクレート」「ログのクレートに置き版を上げる」）により、ログを書くコードと記録の型（serde）は新しいログのクレートに置き、書き込みを許すのはこのクレートだけにする（fcitx5・input・rule のクレートの書き込みの禁止はそのまま）。tacitype は wave 2 でこのクレートを公開した rev から読み、同じ型でログを読み戻す。公開の後はこのクレートを変えられないので、記録の形・置き場の解決・書き込み・読み戻しの口をこのタスクですべてそろえる。置き場の規則は sweet-engine の `crates/engine/src/paths.rs` の `xdg_dir` と同じ（`$VAR` が絶対パスならその下、そうでなければ `$HOME/<fallback>`）だが、`crates/engine` は変えない（tacitype が固定するクレートの振る舞いを変えないため）。

## Approach

- 形は Interface contract「sekkai-log」のとおり。モジュールの分け方（lib.rs・paths.rs・writer.rs）も contract の一部（T004 の秘匿検査が writer.rs と paths.rs を名指しする）。
- E2（held-out）: `Record` は `#[serde(flatten)]` と内部タグ `kind` で 1 つの平らな JSON オブジェクトになる。`to_line` は `serde_json::to_string` に `\n` を足すだけでよい（serde_json は文字列の中の改行を逃がす）。正規化（NFC など）をしない。`parse_line` は `v` を先に確かめてもよいし、読んだ後に確かめてもよい。
- E1（held-out）: 日付は事象の時刻 `t` の地方時（`libc::tzset` の後の `libc::localtime_r`）。`Writer::append` は `rec.t` からファイル名を決める（今の時刻ではない）。テストは `TZ` を子プロセスの環境で渡すか、テストバイナリの中で環境を変える `#[test]` を 1 つにまとめる（cargo の既定の並列実行で競合しない形。PLAN 共通の前提）。
- E3（held-out）: 作るときの権限は `std::os::unix::fs::DirBuilderExt::mode(0o700)` と `OpenOptionsExt::mode(0o600)`（umask で狭くなるのはよいが広くならない）。既にある置き場とファイルの権限は `metadata().permissions().mode() & 0o077` で見て、ビットがあれば書かずに `Permissions`。権限を直さない（作者の判断に任せる）。警告は Writer ごとに最初の 1 回だけで、記録の中身（`surface`・`keys` など）を含めない（N6）。
- E4 の書き手の側: 1 行を 1 回の `write`（`write_all` が 1 回で済む大きさ。1 行は数 KB に収まる）で `O_APPEND` のファイルに足す。行の途中で別の書き込みが混ざらないこと。読み手の側の held-out（壊れた最後の行を飛ばす）は tacitype の T005。
- E18（held-out）: `log_dir` は環境変数だけで決まり、ディレクトリを作らない。`inside_git_repo` は祖先をたどって `.git` を探すだけで、`git` コマンドを起動しない（`Command::new` は秘匿検査で禁止）。`Writer::append` は書く前に毎回 `inside_git_repo(dir)` を見る（作った後に誰かが `.git` を置いた場合も書かない）。
- テストはすべて一時ディレクトリ（`std::env::temp_dir()` の下。リポジトリの外）で、作者の本物のログ置き場を解決・作成しない。`log_dir` の `HOME` の場面のテストは `HOME` も一時ディレクトリにし、解決したパスを比べるだけで書かない。`inside_git_repo` の真の場面は、一時ディレクトリの中に `.git` という空のディレクトリを作って試す。
- 依存は serde（derive）・serde_json・libc だけ。chrono・time などの新しい crate を足さない（sekkai と tacitype の両方の秘匿検査の検査 5 の許可リストと Cargo.lock を動かさないため）。`unsafe` は libc の呼び出しだけに閉じ込め、注釈を書く。
- crate の文書の注釈（lib.rs の `//!`）に、置き場・形式・書き込みを許すのはこのクレートだけであること・読み戻しの口は tacitype のためで sekkai は使わないこと（N2）を `sekkai M008` の出典番号つきで書く。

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
- SC5

## Acceptance criteria

1. sekkai のワークスペースに crates/log（package `sekkai-log`）があり、通常の依存が `libc`・`serde`・`serde_json` の 3 つだけで、Cargo.lock の `name = ` の行が 33（新しい外部の crate がない）。`crates/rule`・`crates/engine`・`crates/zenz` に差分がない。
2. SC1・M008 E2（held-out）: `crates/log/tests/record.rs` が、裁定（INTENT E2）「1 行は 1 つの JSON オブジェクト（UTF-8、改行で終わる）で、形式の版（`v`）・時刻・入力コンテキストの番号・事象の種類を持つ。記録の型（serde）は新しいログのクレートにあり、sekkai が書いた行を tacitype が同じ型で読み戻せる（往復のテスト）。表記は打ったとおりで、NFC などに正規化しない」を固定して通る: すべての `Event` の形（`Flush` の null の場合を含む）で `parse_line(&to_line(&r)) == r`、`to_line` の結果が `\n` で終わりほかに改行を含まない（`surface` に改行があっても）、キーの名前と値の書き方が Interface contract の例のとおり、NFD の仮名・半角カナ・U+3000 を含む文字列がバイトのまま戻る、`v` が 2 の行は `ParseError::Version(2)`、途中で切れた行は `ParseError::Json`。
3. SC1・M008 E1（held-out）: `crates/log/tests/writer.rs` が、裁定（INTENT E1）「日ごとのファイルは、事象の時刻の地方時の日付で `YYYY-MM-DD.jsonl` とする。日付をまたいで打ち続けても、事象はその時刻の日のファイルに入る。時刻は UTC のミリ秒で記録する」を固定して通る: `TZ=Asia/Tokyo` で 2026-11-30T14:59:59.999Z の `t` は `2026-11-30.jsonl`、1 ミリ秒後は `2026-12-01.jsonl` に入り、`TZ=UTC` では同じ 2 つが両方 `2026-11-30.jsonl` に入る。書いた行の `t` は渡した値のまま。
4. SC1・M008 E3（held-out）: `crates/log/tests/writer.rs` が、裁定（INTENT E3）「ログ置き場がなければ 0700 で作り、ファイルは 0600 で作る。既にあるディレクトリやファイルがグループ・他人に読める権限なら、書かずに一度だけ警告する（警告に打った内容は入れない）」を固定して通る: ない置き場（親も含む）を `append` が 0700 で作り、日ごとのファイルが 0600。既にある置き場が 0755、または既にある日ごとのファイルが 0644 なら `Err(WriteError::Permissions)` で何も足さず権限も変えない。同じ Writer の 2 回目の拒否では警告を出さない（警告が 1 回だけであることは、警告を数える口か子プロセスの stderr で確かめる）。警告の文に記録の `surface`・`keys` の文字列が含まれない。
5. SC5・M008 E18（held-out）: `crates/log/tests/paths.rs` が、裁定（INTENT E18）「ログ置き場は `$XDG_STATE_HOME` が絶対パスならその下、そうでなければ `$HOME/.local/state` の下（sweet-engine の paths.rs と同じ規則）。解決した置き場の祖先に `.git` があるとき（git のリポジトリの中）は書かない。両方をテストで固定する」を固定して通る: `XDG_STATE_HOME=/abs` → `/abs/sekkai/log`、`XDG_STATE_HOME` が相対・空・なし → `$HOME/.local/state/sekkai/log`、両方なし → `None`。祖先に `.git` のある一時ディレクトリの下の置き場への `append` は `Err(WriteError::InsideGit)` で、ファイルもディレクトリも作らない。`inside_git_repo` は存在しないパスでも祖先を見て答える。
6. 2 つの Writer（または 2 つのスレッド）が同じファイルに交互に大量に `append` しても、すべての行が `parse_line` で読め、行の数が書いた数と同じ（E4 の書き手の側）。ワークスペース全体のテストが通り、`CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が ok で終わる（crates/log の語は今の検査 3 の禁止の語に当たらない）。

## Verify

```bash
export XDG_STATE_HOME="$(mktemp -d)" && test -s crates/log/tests/record.rs && test -s crates/log/tests/writer.rs && test -s crates/log/tests/paths.rs && test -s crates/log/src/writer.rs && test -s crates/log/src/paths.rs && grep -q '"crates/log"' Cargo.toml && test "$(grep -c '^name = ' Cargo.lock)" = 33 && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'test "$(cargo tree --locked --offline -p sekkai-log -e normal --depth 1 --prefix none | sed 1d | cut -d" " -f1 | sort -u | tr "\n" " ")" = "libc serde serde_json " && cargo test --locked --release -p sekkai-log --test record --test writer --test paths && cargo test --workspace --locked --release && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh'
```

Heavy: no

## Log

- 2026-11-30 — created by planner
- 2026-11-30 — build_T001: implemented crates/log (sekkai-log: lib.rs types/to_line/parse_line/ParseError, paths.rs log_dir/inside_git_repo, writer.rs Writer/WriteError/file_name_for), workspace member added, Cargo.lock +1 package (name lines 33, deps libc/serde/serde_json only). Notes: the `libc` crate (0.2.191) does not declare `tzset` for this target, so writer.rs declares the C library's `tzset` itself (`unsafe extern "C" { safe fn tzset(); }`) and then calls `libc::localtime_r` — same behaviour as the Approach. Writer has one extra accessor `warnings(&self) -> &[String]` (the AC4 "警告を数える口"; holds at most the one printed line). Child-process tests were avoided (Command::new is banned in crates/ by check 3); env/TZ-touching tests serialize on a per-binary Mutex. The Asia/Tokyo test sets TZDIR to /usr/share/zoneinfo or /etc/zoneinfo when unset (Nix glibc has no default database) and fails if none exists; a POSIX `JST-9` case is also checked. Verify (task command, run in the sidecar): exit 0 — sekkai-log record 7/7, writer 6/6, paths 4/4; workspace tests all ok; check-privacy (generated) すべて ok. Log at scratchpad t001-verify.log.
- 2026-11-30 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
       Running unittests src/bin/sweet-zenz-pack.rs (target/release/deps/sweet_zenz_pack-e56aed490224f104)
       Running tests/tokenizer.rs (target/release/deps/tokenizer-982c5b933cb0be32)
     Doc-tests sekkai_input
     Doc-tests sekkai_log
     Doc-tests sekkai_rule
     Doc-tests sweet_engine
     Doc-tests sweet_fcitx5
     Doc-tests sweet_zenz
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
