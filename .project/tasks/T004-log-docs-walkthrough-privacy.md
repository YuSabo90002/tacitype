---
id: T004
title: sekkai の README と手順書に入力ログの置き場・形式・止め方・消し方と手で見る確認を書き、秘匿検査で書き先と読み戻しの口を確かめる
wave: 1
deps: [T001, T003]
status: done
agent: build_T004
base: dcf0c8b52dad2e4acfdc16c80d671d55b3c42caa
member_base: b9d48f502d2f101a5ad125680e1ce85e3c3e3039
worktree: null
task_branch: null
repo: sekkai
files:
  - README.md
  - docs/walkthrough.md
  - scripts/check-privacy.sh
  - scripts/tests/check-privacy-test.sh
---

# T004 — sekkai の README と手順書に入力ログの置き場・形式・止め方・消し方と手で見る確認を書き、秘匿検査で書き先と読み戻しの口を確かめる

## Context

T001〜T003 で、sekkai は入力ログを `sekkai-log` の `Writer` だけを通して `$XDG_STATE_HOME/sekkai/log/` に書き、記録しない場面（`Password`/`Sensitive`・`Terminal`・`Disable`、XIM、除外リスト、アプリ名が分からない場面）を除き、config.txt の `log = off` で止まるようになった。このタスクはその利用者向けの文書と、作者が手で見る確認の手順（INTENT SC1〜SC3 の Surface、E20、N8）と、秘匿検査の拡張（SC5、N1、N2、program SYNTHESIS「秘匿検査」）を入れる。INTENT Scope: in「sekkai の README にログの置き場・形式・消し方・止め方を書く」「書き先が `$XDG_STATE_HOME` の下に限られることを sekkai の秘匿検査で確かめる」「ログのクレートの読む口を fcitx5・input・rule が使わないことを sekkai の秘匿検査で確かめる（N2）」。手順書 `docs/walkthrough.md` は M006・M007 の形（経路ごとの節、`setsid -f … nix shell …` の起動の行、`## 機械で確かめる部分`、`## 記録欄` の書式）を持つ。秘匿検査 `scripts/check-privacy.sh` の検査 3 は fcitx5・input・rule のクレートでファイルに書く API をすべて禁じ、許可の行を置かない（M005 N4）。この禁止はそのまま残す。

## Approach

- README.md: 「現在の状態」と「設定（config.txt）」に入力ログを足し、新しい節「入力ログ」を置く。書くこと: 置き場（`$XDG_STATE_HOME/sekkai/log/`、既定 `~/.local/state/sekkai/log/`、ディレクトリ 0700・ファイル 0600、日ごとの `YYYY-MM-DD.jsonl`、地方時の日付、時刻は UTC ミリ秒）、1 行の形（Interface contract「sekkai-log」の種類とキー。例は作った中立の文で書く）、打鍵の写し方は近似（流した文節ごとに、その読みを作った打鍵。preedit の中で消した打鍵は残らない。PLAN「計画上の解釈とリスク」）、記録しない場面（Interface contract「config.txt の記録の key と記録の可否」の (1)〜(5)、既定の除外リストの一覧と `log_exclude` での足し方）、英語の語は既定で文字数だけ（`log_english = on` で残す）、止め方（`log = off`。止めても既存のログは消えも変わりもしない。再読込は保存の後の次のキー）、消し方（`rm` で日ごとのファイルか置き場ごと消すコマンドの例。自動では消さない）、ログは送らない・リポジトリに入れない・sekkai は読み戻して変換や判定に使わない（履歴の学習をしない）・tacitype の `import-log` が読む。config.txt の key の一覧の文に 5 つの key を足す。「sekkai は config.txt を読むだけで、書きません」は残す。
- `docs/walkthrough.md`: 新しい節 `## 入力ログ` を足し、その下に `### 記録の確認（GNOME Text Editor）`・`### 記録しない場面`・`### config.txt の log` を置く。各小節に、起動の行（M006 の手順書の行をそのまま使い、入っていないときの `setsid -f … nix shell nixpkgs#… -c …` の行を必ず書く）、置き場の見方（`ls -ld`、`stat -c '%a %n'`、`wc -l`、`stat -c '%s %Y'`、`nix shell nixpkgs#jq -c jq -r .kind` で種類ごとに数える）、確認に使う文（作った中立の文）、各場面で見えるはずのもの（PLAN の Surface contract の States と Walkthrough のとおり）を書く。`### 記録しない場面` には次の起動の行を入れる: Firefox のパスワード欄 `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 firefox --new-instance --profile "$(mktemp -d)" "data:text/html,<input type=password size=40>"` と `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 nix shell nixpkgs#firefox -c firefox --new-instance --profile "$(mktemp -d)" "data:text/html,<input type=password size=40>"`、除外リストの端末 `setsid -f alacritty` と `setsid -f nix shell nixpkgs#alacritty -c alacritty`、XIM の xterm（`## XIM` の節の行をそのまま、OnTheSpot の行も）。アプリ名の分からない場面・`Sensitive`・`Disable`・欄の種類が途中で変わる場面は D-Bus の自動確認で確かめることを書く（E20）。
- 記録欄: `## 記録欄` に書式 `### YYYY-MM-DD 入力ログ <場面>`（日付・アプリ名と版・繋がった方式・場面・ok/ng・置き場とファイルの権限・打つ前と後の行数と大きさと更新時刻・種類ごとの件数・気づいた点）を足す。ログの行の中身・打った文字列は記録欄に貼らない（公開リポジトリのため。件数と権限だけ）ことを書く。起動の行は作者が最終レビューの前に 1 回走らせて記録を残すことを書く（LESSONS 006）。
- N8（judgment）— Must not: 手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換える。Detail: SC1・SC2・SC3 の根拠が、作者がその場面で見た記録を挙げているかを見る。手順書の `## 入力ログ` の初めに、D-Bus の確認と単体テストは補助の証拠で、SC1〜SC3 の証拠は作者が記録欄に残した場面ごとの記録だと書く。
- `## 機械で確かめる部分` に、T003 が dbus_harness.py に足した記録の場面（記録する・preedit が空のフォーカスの移動・記録しない capability とアプリ名・欄の種類が途中で変わる・`log = off`・IME オフ・英単語の文字数だけ）と、一時の `XDG_STATE_HOME` で作者の置き場に触れないことを書き足す。既存の節の見出しは変えない。
- 秘匿検査 `scripts/check-privacy.sh`（SC5・N1・N2）: 今の 5 検査とその禁止はすべて残し、検査 3 に次を足す（見出しの注釈に `sekkai M008 SC5・N1・N2` を書く）: (a) crates/log/src の中で、ファイルやディレクトリを作る・書く・権限を変える API（Interface contract「sekkai-log」に挙げた名前）が crates/log/src/writer.rs の外にない。(b) crates/log/src の中で環境変数を読む（`env::var`・`env::var_os`）のは crates/log/src/paths.rs だけで、その名前は `XDG_STATE_HOME` と `HOME` だけ（書き先が `$XDG_STATE_HOME`（なければ `$HOME/.local/state`）の下に限られる）。(c) fcitx5 クレート・状態機械・規則のクレートのソース（`crates/fcitx5/src`・`crates/fcitx5/cpp`・`crates/input/src`・`crates/rule/src`）に、ログの読み戻しの口（`parse_line`）、書き先を選べる口（`Writer::at(`）、JSON を読む関数（`serde_json::from_str`・`from_slice`・`from_reader`・`from_value`）の参照がない（N2）。(d) `crates/input/Cargo.toml`・`crates/rule/Cargo.toml` が `sekkai-log` に依存しない。先頭が `//` のコメント行は今の規則どおり数えない。検査 1 と 2 は今のまま（`*.jsonl`・`*.log` の追跡を拒む）。
- 自己テスト `scripts/tests/check-privacy-test.sh` に、それぞれ落ちるべき写しを足す: crates/log/src/lib.rs に `OpenOptions` を置いた写し、crates/log/src/writer.rs で `env::var("TMPDIR")` を読む写し、crates/fcitx5/src に `sekkai_log::parse_line` を置いた写し、crates/input/src に `Writer::at(` を置いた写し、crates/input/Cargo.toml に `sekkai-log` の依存を足した写し。コメントの行にだけ語を足した写しは 0 で終わることも確かめる。今の場合は変えずに通す。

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
- SC5

## Acceptance criteria

1. README.md に「入力ログ」の節があり、置き場（`~/.local/state/sekkai/log/`・0700・0600・日ごとの `YYYY-MM-DD.jsonl`）、1 行の形（`v`・`t`・`ctx`・`kind` と各種類のキー）、打鍵が近似であること、記録しない場面と既定の除外リスト、英語の語は既定で文字数だけ、`log = off` で止めても既存のログは消えも変わりもしないこと、消し方のコマンド、送らない・リポジトリに入れない・読み戻して変換に使わないことが書かれ、config.txt の key の一覧に `log`・`log_xim`・`log_unknown_apps`・`log_english`・`log_exclude` がある。
2. SC1・SC3・M008 E20（criterion SC3）: `docs/walkthrough.md` に `## 入力ログ` と、その下の `### 記録の確認（GNOME Text Editor）`・`### 記録しない場面`・`### config.txt の log` があり、`### 記録の確認（GNOME Text Editor）` と `### 記録しない場面` に Approach の起動の行（GNOME Text Editor・Firefox のパスワード欄・Alacritty・xterm の、入っていないときの `nix shell` の行を含む）、置き場の権限・行数・種類ごとの件数の見方、確認に使う文、PLAN の Surface contract の場面ごとに見えるはずのもの（記録する場面で増える種類、記録しない場面で行数も大きさも変わらないこと、どちらのリポジトリにも `*.jsonl` が増えないこと）が書かれ、D-Bus で確かめる場面（アプリ名の分からない場面・`Sensitive`・`Disable`・途中で欄が変わる場面）が名指しされ、N8 の文（自動の確認は記録の代わりにならない）がある。
3. SC2: `### config.txt の log` に、`log = off` を書いて保存し次のキーを押した後に行数・大きさ・更新時刻・権限が変わらないことの見方、`log = on`・`true`・`false` での戻り方、不正な値の警告、設定の要約の行の `log_exclude` の見方が書かれている。
4. SC5・N1・N2: `scripts/check-privacy.sh` の検査 3 に Approach の (a)〜(d) があり、注釈に `sekkai M008` があり、`CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が全部 ok で通る（T001〜T003 の着地した木で、crates/log の書き込みの API が writer.rs だけ、環境変数は paths.rs の `XDG_STATE_HOME`・`HOME` だけ、fcitx5・input・rule に `parse_line`・`Writer::at(`・JSON を読む関数・書き込みの API がない）。
5. SC5: `scripts/tests/check-privacy-test.sh` が Approach の 5 つの落ちる場合とコメントの行の場合を含めて、すべて期待どおりで通る。
6. `## 記録欄` に書式 `### YYYY-MM-DD 入力ログ <場面>` と、ログの中身を貼らないことの注意があり、M006・M007 の既存の見出し（`## text-input-v3（GTK4・Qt 6・Firefox）`・`## text-input-v1（Chromium）`・`## IM モジュール`・`## XIM`・`## config.txt`・`## 候補窓`・`## 英日の判別`・`## 機械で確かめる部分`・`## 記録欄`）がそのまま残り、`## 機械で確かめる部分` に記録の D-Bus の場面が書き足されている。

## Verify

```bash
grep -qxF '## 入力ログ' docs/walkthrough.md && grep -qxF '### 記録の確認（GNOME Text Editor）' docs/walkthrough.md && grep -qxF '### 記録しない場面' docs/walkthrough.md && grep -qxF '### config.txt の log' docs/walkthrough.md && grep -qF 'setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor' docs/walkthrough.md && grep -qF 'nix shell nixpkgs#firefox -c firefox --new-instance --profile "$(mktemp -d)" "data:text/html,<input type=password size=40>"' docs/walkthrough.md && grep -qF 'setsid -f nix shell nixpkgs#alacritty -c alacritty' docs/walkthrough.md && grep -qF "setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12" docs/walkthrough.md && grep -qF 'YYYY-MM-DD 入力ログ' docs/walkthrough.md && ( for h in '## text-input-v3（GTK4・Qt 6・Firefox）' '## text-input-v1（Chromium）' '## IM モジュール' '## XIM' '## config.txt' '## 候補窓' '## 英日の判別' '## 機械で確かめる部分' '## 記録欄'; do grep -qxF "$h" docs/walkthrough.md || exit 1; done ) && grep -qF '.local/state/sekkai/log' README.md && grep -qF 'log_exclude' README.md && grep -qF 'log_english' README.md && grep -q 'sekkai M008' scripts/check-privacy.sh && grep -q 'parse_line' scripts/check-privacy.sh && grep -q 'parse_line' scripts/tests/check-privacy-test.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh'
```

Heavy: no

## Log

- 2026-11-30 — created by planner
- 2026-11-30 — build_T004: README.md: 対象・現在の状態に入力ログを足し「まだできないもの」から外した。config.txt の key の一覧に 5 つの key を足した（「読むだけで、書きません」は残す）。新しい節「## 入力ログ」（置き場・0700/0600・日ごとの YYYY-MM-DD.jsonl・地方時・UTC ミリ秒・警告、1 行の形の表と作った中立の文「雨が降る」の例、keys が近似であること、英語は既定で文字数だけ、記録しない場面 (1)〜(5) と config.rs の実際の DEFAULT_LOG_EXCLUDE 全体（rxvt・terminology・contour・blackbox・ptyxis・keepass2・kwalletmanager・proton-pass などを含む）、key の表、止め方、rm の消し方、送らない・入れない・読み戻さない・import-log が読む）。docs/walkthrough.md: 「## 入力ログ」（N8 の文、ログの中身を貼らない注意、fcitx5 の再起動の行、置き場の見方 ls -ld/stat/wc -l/jq -r .kind で件数だけ、確認に使う文の表）と 3 小節（GNOME Text Editor の記録の確認、記録しない場面＝Firefox のパスワード欄・Alacritty・XIM xterm と OnTheSpot の行・D-Bus で確かめる場面の名指し、config.txt の log＝off/on/true/false/maybe と log_exclude の見え方）。「## 機械で確かめる部分」に入力ログの D-Bus の場面（L1〜L7）と N8 の文、「## 記録欄」に書式「### YYYY-MM-DD 入力ログ <場面>」（件数・権限・差だけ）を足した。既存の見出しは変えていない。scripts/check-privacy.sh: 検査 3 に (a)〜(d)（注釈 sekkai M008 SC5・N1・N2）。scripts/tests/check-privacy-test.sh: 落ちる 5 場合とコメントの行の場合（.rs と Cargo.toml の # 行）を足した。
- 2026-11-30 — Verify (task command, run in the sidecar): exit 0. check-privacy（generated）すべて ok（新しい 4 行を含む）、check-privacy-test 39 件すべて期待どおり。Log at scratchpad t004-verify.log.
- 2026-11-30 — orchestrator Verify (isolate gsd-path-task/tacitype-T004): pass, exit 0; output tail:
  ```
  check-privacy-test: ok   許可リストに理由の空の行を足す（exit 1、NG deps: 許可リスト）
  check-privacy-test: ok   tsv の許可リストに * の行を足す（exit 1、NG index: 許可リスト）
  check-privacy-test: 39 件すべて期待どおり
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T004' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は sekkai-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
