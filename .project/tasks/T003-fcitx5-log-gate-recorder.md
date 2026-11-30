---
id: T003
title: fcitx5 のアドオンからアプリ名・フロントエンド・欄の種類・フォーカスの切れ目を受け取り、記録の可否を決めて状態機械の事象を sekkai-log で書く
wave: 1
deps: [T001, T002]
status: done
agent: build_T003
base: b68f570129c8ea140a4d6110c078d02174396779
member_base: 7425f8ec5bd46151561be7f2fcea59ca2b3cc721
worktree: null
task_branch: null
repo: sekkai
files:
  - Cargo.lock
  - crates/fcitx5/Cargo.toml
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/src/ffi.rs
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/src/logging.rs
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/cpp/sweet_ime.h
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/log_gate.rs
  - crates/fcitx5/tests/log_recorder.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
---

# T003 — fcitx5 のアドオンからアプリ名・フロントエンド・欄の種類・フォーカスの切れ目を受け取り、記録の可否を決めて状態機械の事象を sekkai-log で書く

## Context

T001 がログのクレート `sekkai-log`（記録の型と `Writer`）を、T002 が状態機械の事象の口 `take_log_events` を入れた。このタスクは fcitx5 の層をつなぐ: 入力コンテキストごとに記録の可否を決め（INTENT SC3、E8〜E11、SYNTHESIS「欄の種類」「アプリ名」）、状態機械の事象を `sekkai_log::Record` にして書く（SC1、E5、E12）、config.txt に記録の key を足す（SC2、E6、E7）。今の C++（`crates/fcitx5/cpp/engine.cpp`）は `program()`・`frontendName()`・`CapabilityChangedEvent` を使わず、Preedit のフラグだけを見る。`deactivate`・`reset` は preedit があるときだけ `sweet_commit_all` を呼ぶので、preedit が空のフォーカスの移動は Rust に届かない（evidence-codebase）。fcitx5 5.1.19 のフラグは `Password`（1<<3）・`Terminal`（1<<32）・`Sensitive`（1<<36）・`Disable`（1<<40）で、`Flags::test(PasswordOrSensitive)` は両方が立つときしか真にならないので `testAny` の意味で見る（E8）。作者の Hyprland では `program()` に Wayland の app_id が入ることを確かめてある（SYNTHESIS「アプリ名」、2026-11-30）ので、`log_unknown_apps` の既定は off のまま。fcitx5 クレートは自分でファイルに書かない（sekkai の秘匿検査 3、M005 N4。書くのは `sekkai-log` だけ）。

## Approach

- C の口（`crates/fcitx5/cpp/sweet_ime.h`・`crates/fcitx5/src/ffi.rs`）を足す。形はこのタスクの中で決めてよいが、次を満たす: (a) 入力コンテキストの情報（アプリ名の UTF-8 文字列・フロントエンドの名前・capability flags の 64 ビット）を Rust に渡す関数。C++ はコンテキストを作ったとき・`activate`・毎回の `keyEvent` の前・`CapabilityChangedEvent` で呼ぶ。(b) フォーカスが外れた（`deactivate`）とクリックなどの `reset` を知らせる関数。C++ は preedit が空でも毎回呼ぶ。Rust の側は、preedit があるときだけ今までどおり `commit_all`・`reset` で流し（その流しと `Boundary(CommitAll)` を `focus`・`click` に読み替える）、空のときは状態機械を呼ばずに区切りだけを記録する（確定ログを消さない。流す動きと左の文脈を変えない、E5）。IME のオフ（`Input::Toggle` と `sweet_set_open(false)`）の `commit_all` は `ime_off` に読み替える。既存の C の関数は残す（シグネチャを変えない）。
- `CapabilityChangedEvent`: `SweetEngine` のコンストラクタで `instance_->watchEvent(fcitx::EventType::InputContextCapabilityChanged, fcitx::EventWatcherPhase::Default, …)` を登録し（戻りの handler をメンバーに持つ）、その入力コンテキストの状態（`propertyFor`）に (a) を呼ぶ。sekkai がその入力コンテキストのエンジンでないときは何もしない。
- 記録の可否と書き込みは新しいモジュール `crates/fcitx5/src/logging.rs`（`pub mod logging`。テストから使えるように公開する）に置く: 可否を決める純粋な関数（Interface contract「config.txt の記録の key と記録の可否」の (1)〜(5)）と、入力コンテキストごとの記録係（`ctx` の番号、開いているか、下の skip の印）。記録係は `sekkai_input::LogEvent` の列と、そのときの読み替え（focus・click・ime_off）を受け取り、`sekkai_log::Record` にして `Writer` に渡す。テストが一時ディレクトリの `sekkai_log::Writer::at` を渡せる形にする。製品の経路はプロセスに 1 つの `Writer::at_default()`（`Mutex` で包み、最初に書くときに作る）。
- 事象の写し: `Flush` → `Event::Flush`（`chars` は `surface` の文字数、`forced` は `trigger.forced()`、`FlushTrigger` → `Trigger` は同じ名前、`CommitAll` は読み替え）、`Reselect` → `Event::Reselect`、`EditEnter`・`EditEnd`・`EditCancel` → `Event::Edit`、`PassBackspace` → `Event::Backspace`、`Boundary(Enter|Move|CommitAll)` → `Cause::Enter|Move|`読み替え。`t` は書く時の UTC ミリ秒、`ctx` はプロセスの開始時刻（UTC ミリ秒）× 1000 + 通し番号（`SweetContext` を作るときに決める）。状態機械の事象は、状態を変えるすべての呼び出し（`process_key`・`apply_live`・`select_candidate`・`commit_all`・`reset`・`set_open`・新しいフォーカスとクリックの関数）の後に必ず取り出す（記録しない間も取り出して捨てる。たまり続けない）。
- E12（held-out）: `english = true` の `Flush` は、`log_english` が off なら `surface`・`reading`・`keys` を null にし `chars` だけを残す。`Reselect` の `english = true` も off なら `before`・`after` を null。状態機械は打鍵を流すまで自分の中に持つので、英語の打鍵が流す前にどこかへ書かれることはない。
- E9（held-out）・N3: 記録しない側に変わったら、その後の事象はすべて捨てる（ファイルにも一時の場所にも書かない）。記録する側に戻ったときは `Event::Boundary { cause: Cause::Gate }` を 1 行書き、そのときに状態機械の preedit が空でなければ（`is_active`）、preedit が一度空になるまでの `Flush`・`Reselect`・`Edit` を書かない（記録しない間に打った打鍵が後の流しに混ざらないように。区切りと `Backspace` は書いてよい）。
- E6（held-out）・E7: config.txt の再読込は今までどおり、更新時刻が変わった後の最初のキー（コンテキストごと、`reload_config`）。記録の key（`log`・`log_xim`・`log_unknown_apps`・`log_english`・`log_exclude`）はプロセス全体で最後に読んだものを使い（どのコンテキストが読んでも共有する）、`paths::modified(config_file())` が最後に読んだときと違う間（まだ誰も読み直していない間、プロセスの最初のキーの前を含む）は、どのコンテキストの事象も書かない。`log = off` の間は `Writer` を作らず、置き場とファイルに触れない（作らない・開かない・権限を見ない）。既存のログを消す・切り詰める・書き換える経路を作らない（N4）。
- config.rs: Interface contract の 5 つの key を `KEYS` の後ろに足し、`Settings` に記録の設定を足す（`log_exclude` は `Vec<String>` なので `Settings` は `Copy` でなくなってよい。`lib.rs` の使い方を合わせる）。真偽の 4 つは `on`/`off`/`true`/`false`、今の 11 個の key の受け付ける値は変えない。`DEFAULT_LOG_EXCLUDE` を公開する。設定の要約の 1 行に 5 つの key が出て、`log_exclude` は除外リスト全体（N6: アプリ名だけで打った内容は入らない）。
- N5（judgment）— Must not: ログが書けないとき（ディスクが一杯、権限）に入力を止める・遅らせる・変える。Detail: 書き込みの失敗が入力の経路に伝わらず、警告だけになっているかを見る。`Writer::append` の `Err` は捨て（警告は `sekkai-log` が 1 回だけ出す）、`process_key` などの戻り値・流れる文字列・preedit は書き込みの成否に依らない。書き込みは panic しない（`ffi.rs` の `guard` の中でも、記録の失敗で入力の結果を既定値に落とさない）。
- N6（judgment）— Must not: 打った内容を fcitx5 のログ（stderr）や警告に出す。Detail: 警告と設定の要約の行に打った内容が入る経路がないかを見る。fcitx5 の層が stderr に出すのは、今の資産の読み込みの行・設定の要約と警告（key と値とアプリ名だけ）・`sekkai-log` の警告（置き場のパスと理由だけ）だけ。事象や記録を `eprintln!`・`FCITX_LOG` に出さない。
- D-Bus の確認（`crates/fcitx5/tests/run-dbus-harness.sh`・`crates/fcitx5/tests/dbus_harness.py`）: run-dbus-harness.sh は `XDG_STATE_HOME` を一時ディレクトリ（`$tmp/state`）にし、`HOME` も一時ディレクトリにする（変えると私的な fcitx5 が起動しないなら、理由を Log に書き、`XDG_STATE_HOME` の一時ディレクトリと、置き場がその下であることの確認で代える）。作者の本物の置き場を解決しない。今の場面を壊さずに、記録の場面を足す（合否はモデルに依らない形。文は作った中立の文）: (1) 記録する: 打って Enter・候補の選び直し・素通りの BackSpace をした後、置き場が 0700、日ごとのファイルが 0600 で、`boundary`・`flush`・`reselect`・`backspace` の行があり、同じ `ctx` の `flush` の `surface` をつなぐと受け取った確定文字列と同じ。(2) `FocusOut` を preedit が空でしたときに `boundary` の `focus` が 1 行増え、確定ログの扱いが変わらない（次の判定の左の文脈を見る今の場面を壊さない）。(3) 記録しない: `Password` だけ・`Sensitive` だけ・`Terminal`・`Disable` の capability、アプリ名 `kitty` と `/usr/bin/Alacritty`、空のアプリ名の各入力コンテキストで打っても、ファイルの大きさと行数が変わらず新しいファイルもない。`log_unknown_apps = on` で空のアプリ名でも書く。(4) 欄の種類が途中で変わる: 打っている途中で `SetCapability` に `Password` を足し、打ち続けて Enter しても何も増えず、`Password` を外した後は `gate` の区切りの後に新しく打った分だけが増える（外す前の打鍵を含む文字列が `flush` に出ない）。(5) `log = off` を書いて 1 キーの後、打って Enter・FocusOut しても、ファイルのバイト・大きさ・更新時刻・権限が変わらず、`log = on` に戻すと同じファイルに足される。(6) IME をオフにして打った英字・Ctrl つきのキーは記録されない（E19）。(7) 英単語＋Space の `flush` は `surface`・`keys` が null で `chars` が文字数（`log_english` が off のとき）。XIM は D-Bus では作れないので手で見る確認（T004 の手順書）に任せる。
- テスト: `crates/fcitx5/tests/log_gate.rs`（可否の純粋な関数、E8・E10・E11）と `crates/fcitx5/tests/log_recorder.rs`（記録係と一時ディレクトリの `Writer::at`、E6・E9・E12・事象の写し）は資産なしで走る。環境変数を変えるテストは cargo の既定の並列実行で競合しない形にする（PLAN 共通の前提）。`crates/fcitx5/tests/config_txt.rs` は新しい key の解析・既定・警告・要約の行を足して直す（`Settings` の比べ方が変わる分も直す）。
- crate の文書の注釈（lib.rs の `//!`）の「This crate writes no files」を、「このクレートは自分ではファイルに書かず、入力ログは `sekkai-log` を通る（sekkai M008）」に直す。`sekkai-log` の読み戻しの口（`parse_line`）と `Writer::at` を製品のコードで使わない（N2、T004 の秘匿検査が確かめる）。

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

- 【sekkai-input の記録の事象（T002 が定義し、T003 が使う）】
- `sekkai-input`（lib `sekkai_input`）の crate root から次を公開する。`sekkai-input` は `sekkai-log` に依存せず、ファイル・通信・プロセスの入出力をしない。既存の公開名（`InputMachine` の既存のメソッド、`Key`・`Mode`・`SpanKind`・`Preedit`・`Candidates`・`JudgeTicket`・`InputConfig`・`Comma`・`Punct` ほか）は名前・シグネチャ・振る舞いを変えない:

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogEvent {
    Flush(FlushPiece),
    /// A candidate other than item 0 (the judged surface) was flushed; emitted right
    /// before that Flush.
    Reselect { before: String, after: String, english: bool },
    EditEnter,
    EditEnd,
    EditCancel,
    /// BackSpace in normal input with an empty preedit (the application gets it).
    PassBackspace,
    Boundary(BoundaryCause),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlushPiece {
    pub surface: String,
    pub reading: String,
    pub keys: String,
    pub english: bool,
    pub trigger: FlushTrigger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlushTrigger { Judgment, Period, Punct, EnglishSpace, Enter, Move, CommitAll, Approve, Candidate, Limit }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryCause { Enter, Move, CommitAll }

impl InputMachine {
    /// The events since the last call, in the order they happened (drains).
    pub fn take_log_events(&mut self) -> Vec<LogEvent>;
}
```

- 不変条件: ある期間の `Flush` の `surface` を順につなぐと、同じ期間の `take_commit` の戻りを順につないだものと同じ。事象は起きた順で、`take_log_events` は取り出した分を消す（2 回続けて呼ぶと 2 回目は空）
- piece: 1 回の流しの読みを、判定済みの文節の終わりのうちきれいな打鍵の切れ目（その左右の打鍵をそれぞれだけで組むと読みになる位置）で分けた 1 つ。表の 1 行が文節の境をまたぐときは、またいだ文節どうしを 1 つの piece にする。英語の語（打鍵のとおりの綴りで流れた語、英語の綴りの候補で流れた語、綴りに決まった両方に読める語）は 1 つの piece で `english = true`、その後ろに一緒に流れた U+0020 はその piece の `surface` に入る。英語の語の前に一緒に流れた日本語は、その前の別の piece
- `surface`: その piece として本文に流れた文字列。`reading`: その piece の読み（状態機械の読みのとおり。U+3000・句読点を含む）。英語の piece の `reading` は打鍵のとおりの綴り（後ろの空白を含まない）。`keys`: その piece の読みを作った打鍵（打った順、印字できる ASCII と U+3000）。最後の打ちかけのローマ字（`kitt|e` の 2 つ目の `t`）は次の piece の `keys` と重なってよい。打鍵に対応しない仮名（流しで表の 1 行が切れた後に残った仮名）の分は入らない。preedit の中の BackSpace で消した打鍵は入らない
- `trigger`: 判定による流し → `Judgment`、句点の後の打鍵での句点までの流し → `Period`、前の文節のない句読点のすぐの流し（打鍵の時と判定の時の両方）→ `Punct`、英単語＋Space（その前の日本語の piece も）→ `EnglishSpace`、Enter（普段の入力と候補表示中）→ `Enter`、移動キーと普段の入力の Escape（編集モードで左端を越えた Left を含む）→ `Move`、`commit_all`・`reset` → `CommitAll`、普段の入力の Ctrl+K → `Approve`、候補表示中の Ctrl+K・Down・文字・Space での選んだ候補の流し → `Candidate`、preedit の上限 → `Limit`
- `Reselect`: 候補表示中に流した候補が 1 番目（判定の表記）でないとき、その `Flush` の直前に 1 つ。`before` は 1 番目の候補の表記、`after` は流した候補の表記、`english` はどちらかが英語の綴りなら真
- `EditEnter`: 編集モードに入ったとき。`EditEnd`: Escape 以外で編集モードを終えたとき（`commit_all` で流したときも、流す事象の前に）。`EditCancel`: Escape で BackSpace の直前に戻したとき
- `Boundary`: 普段の入力と候補表示中の Enter ごとに `Boundary(Enter)`（preedit が空でも。流す事象の後）、移動キー・普段の入力の Escape ごとに `Boundary(Move)`（preedit が空でも。流す事象の後）、`commit_all`・`reset` の呼び出しごとに `Boundary(CommitAll)`（preedit が空でも。流す事象の後）。1 つのキーや呼び出しで出る区切りは 1 つだけ（移動キーの中の `commit_all` は `Move` だけを出す）。編集モードの Enter（何も流さず食べる）は区切りを出さない
- `PassBackspace`: 普段の入力で preedit が空のときの BackSpace（`handle` が false を返す）ごとに 1 つ。消えた内容は持たない

- 【config.txt の記録の key と記録の可否（T003 が定義し、T004 が文書に書く）】
- config.txt（`$XDG_CONFIG_HOME/sekkai/config.txt`）の新しい key と既定: `log`（既定 `on`）、`log_xim`（既定 `off`）、`log_unknown_apps`（既定 `off`）、`log_english`（既定 `off`）、`log_exclude`（既定は空）。`sweet_fcitx5::config::KEYS` の今の 11 個の後ろにこの順で足す。4 つの真偽の key は `on`・`off`・`true`・`false` を受け付け、設定の要約の 1 行には `on`/`off` で出す。不正な値はその key だけ既定に戻して 1 行の警告（今の規則のまま。打った内容を含まない）。今の 11 個の key の値の書き方と既定は変えない
- `log_exclude`: カンマ区切りのアプリ名（前後の空白を除き、空の項目は無視）。既定の除外リストに足すだけで、既定は消せない。同じ key が 2 回あれば後の行が勝つ（今の規則）。設定の要約の 1 行の `log_exclude = …` には、既定と足した分を合わせた除外リスト全体をカンマ区切りで出す
- 既定の除外リスト `sweet_fcitx5::config::DEFAULT_LOG_EXCLUDE: &[&str]` は少なくとも次を含む（比べるときは小文字にする）: 端末 `foot`・`footclient`・`kitty`・`alacritty`・`wezterm`・`wezterm-gui`・`org.wezfurlong.wezterm`・`konsole`・`org.kde.konsole`・`gnome-terminal`・`gnome-terminal-server`・`org.gnome.terminal`・`org.gnome.console`・`kgx`・`xterm`・`uxterm`・`urxvt`・`ghostty`・`com.mitchellh.ghostty`・`xfce4-terminal`・`tilix`・`com.gexperts.tilix`・`terminator`、パスワード管理ソフト `keepassxc`・`org.keepassxc.keepassxc`・`keepass`・`bitwarden`・`1password`・`seahorse`・`org.gnome.seahorse.application`・`kwalletmanager5`・`enpass`
- 記録の可否（入力コンテキストごと。どれか 1 つに当たれば記録しない）: (1) `log` が off。(2) capability flags に `Password`（1<<3）・`Sensitive`（1<<36）・`Terminal`（1<<32）・`Disable`（1<<40）のどれか 1 つでも立っている（`testAny` の意味。`PasswordOrSensitive` の両方が要る `test` ではない）。(3) フロントエンドの名前（`InputContext::frontendName()`）が `xim` で `log_xim` が off。(4) アプリ名（`InputContext::program()`）が空で `log_unknown_apps` が off。(5) アプリ名の最後の `/` より後ろを小文字にしたものが、除外リスト（既定と `log_exclude`、小文字にしたもの）のどれかと完全に一致する。欄の種類・アプリ名・フロントエンドが変わったとき（`CapabilityChangedEvent` と各キー）に引き直す
- 記録の先は `sekkai_log::Writer::at_default()`（プロセスに 1 つ）だけ。fcitx5 の層は自分でファイルに書かない

## Intent coverage

- SC1
- SC2
- SC3

## Acceptance criteria

1. `crates/fcitx5/cpp/engine.cpp` が、アプリ名（`program()`）・フロントエンドの名前（`frontendName()`）・capability flags（64 ビット）を、コンテキストを作ったとき・`activate`・毎回の `keyEvent` の前・`InputContextCapabilityChanged` の event watcher で Rust に渡し、`deactivate`・`reset` で preedit が空でも新しいフォーカス・クリックの関数を呼ぶ。preedit が空のフォーカスの移動とクリックで、流れる文字列と確定ログ（次の判定の左の文脈）が今までと同じ。既存の C の関数のシグネチャは変わらない。
2. SC2・M008 E7（criterion SC2）: `crates/fcitx5/tests/config_txt.rs` が、`log`・`log_xim`・`log_unknown_apps`・`log_english` が `on`・`off`・`true`・`false` を受け付け（ユーザーの裁定「両方を受け付ける」）、不正な値はその key だけ既定に戻して警告が 1 行、`log_exclude` がカンマ区切りで既定に足され、設定の要約の 1 行に 5 つの key と除外リスト全体が出ることを固定して通る。今の 11 個の key のテストは変えた振る舞いなしで通る。再読込が更新時刻の変わった後の最初のキーで起き、そのキーから新しい値で記録の可否が決まることは D-Bus の場面 (5) で確かめる。
3. SC3・M008 E8（held-out）: `crates/fcitx5/tests/log_gate.rs` が、裁定（INTENT E8）「欄の種類は fcitx5 の capability flags で見る。`Password`・`Sensitive` のどちらか 1 つ（`testAny`。`test(PasswordOrSensitive)` は両方が立つときしか真にならない）、`Terminal`、`Disable` のどれかがあれば記録しない」を固定して通る: `Password` だけ（1<<3）・`Sensitive` だけ（1<<36）・両方・`Terminal`（1<<32）・`Disable`（1<<40）・それらとほかのフラグ（Preedit など）の組み合わせは記録しない、どれもないときは（ほかの条件に当たらなければ）記録する。
4. SC3・M008 E10・E11（criterion SC3）: `crates/fcitx5/tests/log_gate.rs` が、空のアプリ名は `log_unknown_apps = off` で記録せず on で記録する、フロントエンド `xim` は `log_xim = off` で記録せず on で記録する、アプリ名は最後の `/` より後ろを大文字小文字を区別せずに完全一致で比べる（`/usr/bin/Alacritty`・`Kitty`・`org.keepassxc.KeePassXC`・`com.mitchellh.ghostty` は記録しない、`kittyx` や `my-foot` は除外に当たらない）、`log_exclude` で足した名前も除外し、既定の名前は `log_exclude` を書いても消えない、`DEFAULT_LOG_EXCLUDE` が Interface contract の名前をすべて含む、を固定して通る。
5. SC1・M008 E12（held-out）: `crates/fcitx5/tests/log_recorder.rs` が、裁定（INTENT E12）「英語として流した語（M007）は、既定で文字数だけを残し、表記も打鍵も残さない。そのため打鍵はそのコンテキストで流すまで手元に貯め、流した文節と一緒に書く。`log_english = on` で表記と打鍵を残す」を固定して通る: `english = true` の `Flush` は `log_english = off` で書いた行の `surface`・`reading`・`keys` が null、`chars` が文字数、`english` が真。on では 3 つが残る。英語の綴りを含む `Reselect` は off で前後が null。流す前の事象では何も書かれない（英語の語を打っただけ・preedit に残っている間はファイルが増えない）。
6. SC2・M008 E6（held-out）: `crates/fcitx5/tests/log_recorder.rs` が、裁定（INTENT E6）「`log = off` の後は新しい行が増えず、既存のファイルの中身・大きさ・更新時刻・権限が変わらない。`log = on` に戻すと、その日のファイルに追記を続ける」を固定して通る: 既存の日ごとのファイルがある一時ディレクトリで、off の間にどの事象を渡してもファイルのバイト・大きさ・更新時刻・権限が同じで、新しいファイルもディレクトリもできない。on に戻すと同じ日のファイルの後ろに足され、前の行は変わらない。
7. SC3・M008 E9（held-out）: `crates/fcitx5/tests/log_recorder.rs` が、裁定（INTENT E9）「欄の種類が途中で変わったとき（`CapabilityChangedEvent`）、記録の可否をその時点で引き直す。記録しない側に変わったら、そのコンテキストでまだ書いていない分（流す前の打鍵など）は捨てる。記録する側に変わった後の事象だけを書く」を固定して通る: 記録しない側に変わった後に渡した事象（`Flush` を含む）は書かれない。記録する側に戻ると `gate` の区切りが 1 行書かれ、そのとき preedit が空でなければ、preedit が一度空になるまでの `Flush`・`Reselect`・`Edit` は書かれず、その後の事象は書かれる。
8. SC1・M008 E5・E19（criterion SC1）: `crates/fcitx5/tests/log_recorder.rs` が、記録係が状態機械の事象を渡された順に、Interface contract の対応（`FlushTrigger`・`BoundaryCause` の名前、`CommitAll` の `focus`・`click`・`ime_off` への読み替え、`forced = trigger.forced()`、`chars`、同じ入力コンテキストで同じ `ctx`、別の入力コンテキストで別の `ctx`）で書くことを固定して通る。preedit が空のフォーカスの移動とクリックは状態機械を呼ばずに `boundary`（`focus`・`click`）を 1 行書く。
9. SC1・SC2・SC3（自動の補助、M008 E20）: 私的な fcitx5 の D-Bus の確認（一時の `XDG_STATE_HOME`）で、Approach の場面 (1)〜(7) と今の場面がすべて ok で終わる。作者の本物の置き場を解決しない（run-dbus-harness.sh が `XDG_STATE_HOME` を一時ディレクトリにし、置き場がその下であることを確かめる）。
10. fcitx5 クレートのソースにファイルへの書き込みの API がなく、`parse_line`・`Writer::at(` を使わない。`crates/fcitx5/Cargo.toml` の依存に `sekkai-log` があり、`crates/input/Cargo.toml`・`crates/rule/Cargo.toml` にはない。`crates/rule`・`crates/engine`・`crates/zenz` に差分がない。ワークスペース全体のテストと keysym・worker のテストが通り、`nix build` の出力が `scripts/check-nix-output.sh` を通り、`CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が ok で終わる。

## Verify

```bash
export XDG_STATE_HOME="$(mktemp -d)" && git add -A && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && grep -q 'sekkai-log' crates/fcitx5/Cargo.toml && ! grep -q 'sekkai-log' crates/input/Cargo.toml && ! grep -q 'sekkai-log' crates/rule/Cargo.toml && grep -q 'InputContextCapabilityChanged' crates/fcitx5/cpp/engine.cpp && grep -q 'XDG_STATE_HOME' crates/fcitx5/tests/run-dbus-harness.sh && test -s crates/fcitx5/src/logging.rs && test -s crates/fcitx5/tests/log_gate.rs && test -s crates/fcitx5/tests/log_recorder.rs && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && cargo test --locked --release -p sweet-fcitx5 --test log_gate --test log_recorder --test config_txt --test keysym --test worker && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh"; s=$?; git reset -q; test "$s" -eq 0
```

Heavy: yes

## Log

- 2026-11-30 — created by planner
- 2026-11-30 — build_T003: C ABI added (`sweet_context_set_info(ctx, program, frontend, u64 caps)`, `bool sweet_focus_out`, `bool sweet_click`; existing functions unchanged). New `crates/fcitx5/src/logging.rs` (pub): `should_record`/`is_excluded` (gate (1)〜(5), CAP_* consts), `ContextInfo`, `Recorder` (ctx, allowed, skip; `decide`/`set_allowed`/`record`/`boundary`), `Sink` trait (impl for `sekkai_log::Writer` and `Vec<Record>`), `map_event`, `next_ctx`, `now_ms`. lib.rs drains `take_log_events` after every state-changing call; the product sink is one process `Writer::at_default()` in a Mutex, created on the first record, writing only while config.txt mtime equals the last read; log keys are process-wide (last read wins); logging runs under its own catch_unwind (N5). config.rs: 5 keys after the 11, `LogSettings`, `DEFAULT_LOG_EXCLUDE` (contract names plus rxvt, terminology, contour, blackbox, ptyxis, keepass2, kwalletmanager, proton-pass), `Settings` no longer Copy; summary shows `log_exclude` as the whole list joined by `,` (no space). engine.cpp: info is sent on InputContextCreated (watcher; calling frontendName() from the property constructor crashed fcitx5 — pure virtual in InputContext's constructor), activate, before each key, InputContextCapabilityChanged watcher, and before deactivate/reset. Finding: fcitx5 5.1.19 switches the IM away for Password/Disable in InputContextCapabilityAboutToChange (ReservedFirst, Instance::shouldSwitchIM) and calls deactivate with an InputContextSwitchInputMethodEvent of reason CapabilityChanged before the flags change; deactivate/reset treat that reason as not loggable (flags | Disable) so the switch's flush is not written (N3). Finding: the D-Bus frontend masks Disable unless the client sends SetSupportedCapability; the harness's extra contexts declare it. With Password/Disable, fcitx5 itself makes sekkai not current (keys never reach it). Harness: run-dbus-harness.sh sets XDG_STATE_HOME=$tmp/state and HOME=$tmp/home (the private fcitx5 starts fine) and checks the log dir is under $tmp; DEFAULT_LINE check extended for the log keys; scenes L1〜L7 cover Approach (1)〜(7).
- 2026-11-30 — Verify (task command, run in the sidecar): exit 0. Workspace tests ok (61 test results ok), log_gate 8/8, log_recorder 14/14, config_txt 20/20, keysym, worker ok; check-nix-output ok; D-Bus harness ALL PASSED (including the new log scenes); check-privacy すべて ok. Log at scratchpad t003-verify.log.
- 2026-11-30 — orchestrator Verify (isolate gsd-path-task/tacitype-T003): pass, exit 0; output tail:
  ```
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/config_txt.rs (target/release/deps/config_txt-5b3d93ca357eaa61)
       Running tests/keysym.rs (target/release/deps/keysym-67201b450dc9f884)
       Running tests/log_gate.rs (target/release/deps/log_gate-22251a4632b9c8d7)
       Running tests/log_recorder.rs (target/release/deps/log_recorder-bbf7261ffa5588cb)
       Running tests/worker.rs (target/release/deps/worker-8c4d339b298ae3a2)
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
