---
id: T004
title: SweetContext.session を新しい状態機械に替え、判定を作業スレッドから主ループに戻し、実物の addon の確認と手順書を作る
wave: 1
deps: [T001, T002, T003]
status: done
agent: build_T004
base: 97338dd5b9046a7fed6a43bff5bd93ed02251f0d
member_base: 0913fa727eb54332586deaa4e7956e7ebfc1960e
worktree: null
task_branch: null
repo: sekkai
files:
  - Cargo.lock
  - crates/fcitx5/Cargo.toml
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/src/ffi.rs
  - crates/fcitx5/src/keysym.rs
  - crates/fcitx5/src/worker.rs
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/cpp/sweet_ime.h
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
  - docs/walkthrough.md
  - README.md
---

# T004 — SweetContext.session を新しい状態機械に替え、判定を作業スレッドから主ループに戻し、実物の addon の確認と手順書を作る

## Context

SYNTHESIS の wave-1 の未知 (1): 新しい状態機械を `SweetContext.session` に差し込み、`nix build` で作った `sekkai` の addon で、作業スレッドの判定結果が主ループに戻って preedit が更新されるか（流用できるかは推論、confidence medium）。継ぎ目（`SweetContext` が状態を 1 つ持ち、C++ の前面が getter で確定文字列・preedit・候補を読む）と C ABI（接頭辞 `sweet_`）と C++ の前面（`engine.cpp`）は保ち、重い判定を既存の作業スレッド＋通知＋主ループへの再投入（`LiveConversionWorker` の形・`onLiveReady`・`EventDispatcher::schedule`・`applyLive`）に載せ替える。仕事の中身は `ZenzReranker` 経由の精緻化から、T002 の `sekkai_rule::Engine`（`Judge`）による判定に替え、T003 の `InputMachine::apply_judgment` で当てる（読みが変わっていれば捨てる）。SYNTHESIS「表示」により、状態は文字種で表し（決定済みは漢字かな交じり、保留中はひらがな）、全区間に下線を付け、印の文字を入れない。左の文脈は自分の確定ログだけで、surrounding text は読まず書き換えない。モデルは T001 が addon の出力に入れたものを読む（SC3「導入済みの addon から読まれる」）。作者の機での確認は人が見て確かめる手順（`docs/walkthrough.md`）にし、機械で確かめられる部分は、作った addon を私的な fcitx5 に D-Bus から動かす確認（`crates/fcitx5/tests/run-dbus-harness.sh`、sweet-ime の既存の仕組み）で示す。

## Approach

- `SweetContext`（`crates/fcitx5/src/lib.rs`）: フィールド `session` を `sekkai_input::InputMachine`（`RuleConfig::default()`）にし、`snapshot()` は `take_commit()`・`preedit()` を CString に写す。区間の属性は C ABI の `SWEET_SPAN_INPUT`（0）にする（全区間に下線、強調なし。候補表示中の強調は M003）。候補は M001 では出さない（`sweet_candidate_count` は 0）。`sweet_engine::Session`・`simeji`・`keymap`・`live`・`Options`・`paths::load_options`・`paths::load_keymap`・`paths::apply_romaji_table`・`settings_stamp` の再読込を使わない（T005 がそれらを削除するので、このタスクの後に fcitx5 クレートから参照が残っていてはいけない）。
- キーの対応（`translate`、`keysym.rs`）: Ctrl・Alt・Super の付いたキーはアプリに渡す。空白を除く ASCII の印字可能文字は `Key::Char`、空白は `Key::Space`、Return・KP_Enter は `Key::Enter`、BackSpace は `Key::Backspace`。それ以外のキー（矢印・Home・End・Tab・Delete など）は、preedit が空ならアプリに渡し、空でなければ IME が受け取って何もしない（流さず、アプリにも渡さず、打った文字を失わない。「全部流してからアプリに渡す」は M003）。IME の入り切り（全角/半角キーなどで直接入力に切り替える `open`）を残すかは実装が決め、残すなら `sweet_engine::keymap` を使わずにキーを直接見る。
- C ABI（`crates/fcitx5/cpp/sweet_ime.h`・`crates/fcitx5/src/ffi.rs`）: `sweet_process_key` と `sweet_apply_live` の引数 `allow_cloud` を外し、`SweetUiTheme`・`sweet_ui_load_theme` を外す（`sweetui` は T001 が外した）。ほかの関数は名前・引数・意味を保つ（`sweet_` の接頭辞を残す）。これ以外の関数の追加・変更が要るなら止めて NEEDS-ORCHESTRATOR で知らせる。
- C++ の前面（`crates/fcitx5/cpp/engine.cpp`）: `allowCloud` と `setLeftContext`（surrounding text の読み取り）を外す（SYNTHESIS「左の文脈」）。`sweet_process_key` がキーを受け取らなかった（`SWEET_RESULT_CONSUMED` がない）ときも、確定文字列があれば先に `updateUI` で `commitString` してからキーをアプリに渡す（preedit が空でない Enter は全部流してから Return がアプリに届く、計画の解釈）。`deactivate`・`reset` は今の形（`sweet_is_active` なら `sweet_commit_all` → `updateUI`）のまま。`deleteSurroundingText` などの書き換えを呼ばない（N2）。preedit の書式は全区間 `Underline`、`HighLight` は使わない。
- 作業スレッド（`crates/fcitx5/src/worker.rs`）: sweet-engine の `LiveConversionWorker`（`crates/engine/src/live.rs`）と同じ形（プロセスに 1 本、最新の依頼だけを残す、`catch_unwind`、結果を共有の場所に置いて通知関数を呼ぶ）で、`J: sekkai_rule::Judge + Send` を持つ判定の作業スレッドを書く（`LiveConversionWorker` は `&'static Converter` と `refine_live` に固定されているので、そのままは使わない）。`process_key` の後と `apply_live` の後に `judge_ticket()` があれば依頼し、作業スレッドは `judge(&ticket.request())` の結果を `(JudgeTicket, Response)` として `LiveShared` に置いて通知する。主ループ側の `sweet_apply_live` は結果を取り出して `apply_judgment` に当て、`true` なら `snapshot()` して `true` を返す（C++ の `applyLive` が `updateUI` する）。判定の失敗（`Err`）は捨て、次の打鍵で依頼し直す（入力は止めない）。複数の入力文脈は 1 本の作業スレッドと 1 つの `Engine` を共有する。
- 資産の読み込み: `sweet_init` で Interface contract「Nix の出力の配置」の「辞書の探し順」「モデルの探し順」のとおりに system.dict とモデルを探し、`sekkai_rule::Engine::load` で 1 度だけ読む。読めたら標準エラーに 1 行 `sekkai: zenz model loaded from <モデルのパス>`（と辞書のパス）を書き、見つからなければ `sekkai: system.dict not found` か `sekkai: zenz model not found` を書いて `false` を返す（C++ は既存の警告を出し、キーを素通しする）。このときの出力に打った内容を含めない。
- judgment の禁止 N4（INTENT Prohibitions、judgment）: Must not「打った内容を、学習の記録などとしてディスクに書く」。Detail「M001 の sekkai が入力の内容をファイルに書かないこと（学習・利用者辞書・報告の書き込みに呼び出し元がない）を見る」。fcitx5 クレートはファイルを書かない（`std::fs::write`・`File::create`・`OpenOptions`・`create_dir` を使わない）。`with_history`・`with_user_dict`・`paths::with_user_data`・`reports`・`UndoCommit`・`correct_with_gain`・`ZenzReranker`・`with_reranker` を参照しない。標準エラーに打った内容を書かない。
- テスト `crates/fcitx5/tests/worker.rs`（資産なし）: `Send` な模擬の `Judge`（少し待ってから決まった区切りで返す）を作業スレッドに持たせ、`InputMachine` に打鍵を入れて依頼し、通知を待ってから結果を当てると preedit が更新され、規則どおりの流しが `take_commit` に出ること、依頼の後に読みを変えると古い結果の `apply_judgment` が `false` になること、続けて 2 つ依頼すると最新の依頼の結果だけが届くことを固定する。テストのために作業スレッドを `static` でなく作れる形（例 `JudgeWorker::new(judge)`）にしてよい。
- D-Bus の確認（`crates/fcitx5/tests/run-dbus-harness.sh`・`crates/fcitx5/tests/dbus_harness.py`）: 既存の仕組み（私的な D-Bus と XDG の置き場、Wayland・X11 を外した fcitx5、`ProcessKeyEvent`・`CommitString`・`UpdateFormattedPreedit` の信号）を sekkai 向けに書き直す。プロファイルの `DefaultIM` と項目を `sekkai` にする。判定は非同期なので、各打鍵の後は preedit の更新が止まるまで待ってから確かめる。確かめるのは決まって起きることだけ: (1) fcitx5 のログに `sekkai: zenz model loaded from <引数の出力>/share/sekkai/zenz-v3.1-xsmall` がある、(2) preedit が空のときの Space・Return・BackSpace は `ProcessKeyEvent` が食べない（E7）、(3) 短い文（2〜3 文節）を打って待つと preedit に印の文字がなく、英字は末尾の打ちかけだけで、何も流れない（E4）、(4) `.` を打って待ってから次の文字を打つと「。」で終わる確定文字列が届き、新しい preedit が残る、(5) preedit があるときの Return は確定文字列が届いたうえで食べられない、(6) `n` だけを打って `FocusOut` すると確定文字列が「ん」、`k` だけを打って `FocusOut` すると `k`（E8）。長めの文を打ったときに強制でなく流れた回数は、実物のモデルの出力に依るので合否にせず、出力に所見として出す。
- 判定 1 回の時間は所見として Log に書く（p95 50 ms の目安は止める条件にしない、LESSONS 002）。
- 手順書 `docs/walkthrough.md`（日本語、PLAN.md の Surface contract の 3 つの walkthrough をそのまま実行できる形）: 「導入」（作者の NixOS で sekkai の flake を input にして fcitx5 の addon に `packages.<system>.sekkai` を足す設定例と、`nix profile install` の例、fcitx5 の再起動、`fcitx5-configtool` か `~/.config/fcitx5/profile` での有効化、sweet-ime と並べたときに `~/.config/sweet-ime`・`~/.local/share/sweet-ime` が変わらないことを確かめるコマンド）、「Hyprland（text-input-v3）」（名指しするアプリと起動方法、確認に使う一文とそのローマ字の打鍵列、短い文、句点、Enter、長い文、見えるはずのもの）、「X11」（名指しするアプリと環境変数、同じ一文、フォーカス移動と末尾の `n`・`k`）、「機械で確かめる部分」（`nix build` と `check-nix-output.sh` と `run-dbus-harness.sh` のコマンド）、「よくある失敗」、「記録欄」（日付・環境の版・アプリ・結果・気づいた点を作者が書く書式）。人が見て確かめる項目と機械で確かめる項目を分けて書く。README.md から手順書へリンクする。
- 仕様参照は `sekkai M001 SC4`・`sekkai M001 E8` などの接頭辞で書く。

## Interface contract

- 【Nix の出力の配置（T001 が定義、T004 が使う）】
- `nix build .#default`（`packages.<system>.default` = `packages.<system>.sekkai`）の出力 `$out` は次を持つ: `$out/lib/fcitx5/sekkai.so`、`$out/share/fcitx5/addon/sekkai.conf`（`[Addon]` に `Name=sekkai`・`Library=sekkai`・`Category=InputMethod`）、`$out/share/fcitx5/inputmethod/sekkai.conf`（`[InputMethod]` に `Name=sekkai`・`Addon=sekkai`・`LangCode=ja`。入力メソッドの一意名は `sekkai`）、`$out/share/sekkai/system.dict`、`$out/share/sekkai/zenz-v3.1-xsmall/{config.json,vocab.json,merges.txt,model.safetensors}`（Hugging Face 形式のディレクトリ、`sweet_zenz::Zenz::load` がそのまま読める）、`$out/share/sekkai/licenses/`（少なくとも `sweet-ime.txt`・`dictionary-oss.txt`・`sudachidict.txt`・`zenz.txt`）。`$out/bin` はなく、`$out` の下のどの相対パスにも `sweet-ime`・`sweetime`・`sweetui`・`sweet-settings`・`SweetIME` を含まない（出典表示の `$out/share/sekkai/licenses/sweet-ime.txt` だけは除く。衝突の検査の対象は導入名）
- CMake は `cargo build --release --locked -p sweet-fcitx5` に環境変数 `SEKKAI_DATADIR`（Nix では `$out/share/sekkai`）を渡し、Rust 側はコンパイル時に `option_env!("SEKKAI_DATADIR")` で読む
- 辞書の探し順（最初に開けたもの）: 環境変数 `SEKKAI_DICT` → `$SEKKAI_DATADIR/system.dict` → `sweet_engine::paths::data_dir()/system.dict` → `$XDG_DATA_DIRS` の各 `<dir>/sekkai/system.dict`
- モデルの探し順（最初に `Zenz::load` できたもの、T004 が実装）: 環境変数 `SEKKAI_ZENZ`（ディレクトリか `.swz`）→ `$SEKKAI_DATADIR/zenz-v3.1-xsmall` → `sweet_engine::paths::data_dir()/zenz-v3.1-xsmall`
- 検査: `bash scripts/check-nix-output.sh "$out"` が上の配置・名前・closure に curl がないこと・`model.safetensors` の sha256 を確かめ、合えば exit 0
- 【利用者の置き場（T001 が定義、T004・T005 が使う）】
- `sweet_engine::paths::config_dir()` は `$XDG_CONFIG_HOME/sekkai`（`XDG_CONFIG_HOME` が未設定か相対なら `$HOME/.config/sekkai`）、`sweet_engine::paths::data_dir()` は `$XDG_DATA_HOME/sekkai`（同じく `$HOME/.local/share/sekkai`）を返す。`sweet-ime` の名前のディレクトリは読みも書きもしない
- 【判定の型（sekkai-rule、T002 が定義、T003・T004 が使う）】
- クレート `crates/rule`（package `sekkai-rule`、lib `sekkai_rule`、`version`・`edition`・`license` は workspace から）。依存は `sweet-engine`（path `../engine`）・`sweet-zenz`（path `../zenz`）・`anyhow`・`serde`（derive）
- crate root から公開する型（tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/mod.rs` と同じフィールド・同じ derive）: `SpanCandidate { pub start: usize, pub end: usize, pub surface: String }`、`FixedSpan { pub end: usize, pub surface: Option<String> }`、`Request<'a> { pub left_context: &'a str, pub reading: &'a str, pub fixed: &'a [FixedSpan], pub right_context: usize, pub detect: bool, pub cut: Option<usize> }`、`SegmentView { pub start: usize, pub end: usize, pub reading: String, pub surface: String, pub margin: f64, pub agree: bool, pub homophone_gap: f64, pub unknown: bool, pub candidates: Vec<SpanCandidate>, pub unconstrained_differs: Option<bool> }`、`Response { pub segments: Vec<SegmentView>, pub draft: Vec<SpanCandidate>, pub fallback_used: bool, pub surviving_candidates: usize, pub memo: bool, pub elapsed: std::time::Duration }`
- `pub trait Judge { fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response>; fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>>; }`。`Response.segments` は `req.reading` を左から隙間なく覆い、`start`・`end` は `req.reading` のバイト位置
- `pub struct EngineOptions { pub nbest: usize, pub segment_k: usize }`（`Default` は 10・5）、`pub struct EngineStats`（tacitype と同じフィールド）、`pub struct Engine`、`impl Judge for Engine`、`Engine: Send`
- `Engine::load(dict: &std::path::Path, model: &std::path::Path, opts: EngineOptions) -> anyhow::Result<Engine>`: `Dictionary::open(dict)`・`Converter::new`・`configure(false, false)`・`set_english_words(false, false)`・`Zenz::load(model)`（`model` は Hugging Face 形式のディレクトリか `.swz`）
- `sekkai_rule::logic`: tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/logic.rs` の公開関数と `Cand` を同じ名前・同じシグネチャで置く
- 【状態機械 sekkai-input の口（T003 が定義、T004 が使う）】
- クレート `crates/input`（package `sekkai-input`、lib `sekkai_input`、`version`・`edition`・`license` は workspace から）。依存は `sekkai-rule`（path `../rule`）と `sweet-engine`（path `../engine`、`romaji` だけを使う）
- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Key { Char(char), Space, Enter, Backspace }`。`Char` は空白を除く ASCII の印字可能文字（英字・数字・記号）
- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SpanKind { Decided, Pending, Romaji }`（決定済みの表記・保留中のひらがな・未変換のローマ字。空白は直前の区間か `Pending` に含める）
- `#[derive(Clone, Debug, Default, PartialEq, Eq)] pub struct Preedit { pub text: String, pub caret: usize, pub spans: Vec<(usize, usize, SpanKind)> }`: `text` に印の文字を入れない。`spans` は `text` のバイト位置 `(start, end, kind)` で左から隙間なく覆う（`text` が空なら空）。`caret` は `text.len()`
- `#[derive(Clone, Debug, PartialEq, Eq)] pub struct JudgeTicket { pub generation: u64, pub reading: String, pub left_context: String, pub right_context: usize }` と `impl JudgeTicket { pub fn request(&self) -> sekkai_rule::Request<'_> }`（`Request { left_context: &self.left_context, reading: &self.reading, fixed: &[], right_context: self.right_context, detect: false, cut: Some(self.reading.len()) }`）。`reading` は空でない（打ちかけのローマ字を含まない）
- `pub struct InputMachine`（`Send`）と `impl InputMachine`:
- `pub fn new(cfg: sekkai_rule::RuleConfig) -> InputMachine`
- `pub fn handle(&mut self, key: Key) -> bool`: `true` は IME が受け取った、`false` はキーをアプリに渡す。preedit が空のときの `Space`・`Enter`・`Backspace` は何もせず `false`。preedit が空でないときの `Enter` は全部を流したうえで `false`（改行はアプリが受け取った Return で入る）。それ以外は `true`
- `pub fn take_commit(&mut self) -> String`: 前回の呼び出しから流した文字列を、流した順につないで返し、空にする
- `pub fn preedit(&self) -> Preedit`
- `pub fn commit_all(&mut self)`: フォーカス移動のとき。未変換のローマ字は最後の規則でかなにし（末尾の `n` は「ん」）、残った英字はそのまま、全部を流す（`take_commit` に積む）。確定ログ（左の文脈）を空にする
- `pub fn reset(&mut self)`
- `pub fn is_active(&self) -> bool`: preedit が空でない
- `pub fn judge_ticket(&self) -> Option<JudgeTicket>`: 読みが空でなく、いまの読みに当たった判定がないとき `Some`。`generation` は読みが変わるたびに増える
- `pub fn apply_judgment(&mut self, ticket: &JudgeTicket, resp: &sekkai_rule::Response) -> bool`: `ticket.generation` がいまの値と違えば何もせず `false`（古い結果を捨てる）。同じなら判定を当て、規則（数え方 `eng`、`flush_count`）で先頭から流し、`true`。流した文字列は `take_commit` で取り出す

## Intent coverage

- SC3
- SC4
- SC5

## Acceptance criteria

1. SC3: `sh crates/fcitx5/tests/run-dbus-harness.sh "$out"`（`$out` は `nix build` の出力）が、私的な fcitx5 に `sekkai` の addon を読み込ませ、fcitx5 のログに `sekkai: zenz model loaded from $out/share/sekkai/zenz-v3.1-xsmall` の行が出る（モデルはリポジトリでなく導入済みの addon の出力から読まれる）ことを確かめて exit 0 で終わる
2. SC3: `docs/walkthrough.md` に「導入」の節があり、作者の機に入れる手順（NixOS の設定例か `nix profile install`）、fcitx5 で `sekkai` を有効にする手順、sweet-ime と並べたときに `~/.config/sweet-ime`・`~/.local/share/sweet-ime` が変わらないことを確かめるコマンド（E3・N6）と記録欄があり、PLAN.md の Surface contract「sekkai の Nix flake（nix build と導入）」の walkthrough をそのまま実行できる。README.md から手順書へリンクがある
3. SC4: `SweetContext` の状態が `sekkai_input::InputMachine` で、`crates/fcitx5/tests/worker.rs` が、模擬の判定器を持つ作業スレッドに依頼した判定の結果が通知の後に `apply_judgment` で当たって preedit が更新され規則どおりに流れること、読みを変えた後の古い結果が捨てられること（`false`）、続けた依頼では最新の結果だけが届くことを固定して通る。C++ の `onLiveReady` → `EventDispatcher::schedule` → `applyLive` → `sweet_apply_live` → `updateUI` の経路で結果が主ループに戻る
4. SC4: D-Bus の確認が、preedit が空の Space・Return・BackSpace を食べないこと（E7）、短い文では何も流れず preedit に印の文字がないこと（E4）、句点の後の次の打鍵で「。」で終わる確定文字列が届くこと、preedit がある Return で確定文字列が届いたうえで Return が食べられないことを、作った addon で確かめて通る。`docs/walkthrough.md` に PLAN.md の Surface contract「fcitx5 の sekkai 入力メソッド（Hyprland の text-input-v3 アプリ）」の walkthrough を実行できる節（名指しするアプリ・一文とローマ字・短い文・長い文・記録欄）がある
5. SC5・E8: D-Bus の確認が、`n` だけを打って `FocusOut` すると「ん」、`k` だけを打って `FocusOut` すると `k` が確定文字列として届き preedit が空になることを確かめて通る。`docs/walkthrough.md` に Surface contract「fcitx5 の sekkai 入力メソッド（X11 アプリ）」の walkthrough を実行できる節（名指しするアプリと環境変数・同じ一文・フォーカス移動）がある
6. `sweet_ime.h`・`ffi.rs` から `allow_cloud` と `sweet_ui_load_theme`・`SweetUiTheme` がなくなり、ほかの `sweet_` の関数は残る。`crates/fcitx5/cpp/engine.cpp` に `allowCloud`・`surroundingText`・`setLeftContext`・`deleteSurroundingText` がない。`crates/fcitx5/src` に `Session`・`simeji`・`keymap`・`LiveConversionWorker`・`load_options`・`with_user_data`・`with_history`・`with_user_dict`・`ZenzReranker`・`with_reranker`・`correct_with_gain`・`UndoCommit` の参照がない（コメントを除く）
7. N4: `crates/fcitx5/src` に `std::fs::write`・`File::create`・`OpenOptions`・`create_dir` がなく、標準エラーへの出力は資産の読み込みの結果の行だけで打った内容を含まない

## Verify

```bash
git add -A && out="$(nix build --no-link --print-out-paths .#default)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml && sh crates/fcitx5/tests/run-dbus-harness.sh '$out'" && git reset -q
```
<!-- 初回は固定出力の取得に通信が要る（T001 と同じ）。D-Bus の確認は devShell の dbus・python3（dbus-python・pygobject3）・fcitx5 で、Wayland・X11 の表示なしで動く。 -->

Heavy: yes

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T004 implementation: SweetContext.session を `sekkai_input::InputMachine`（RuleConfig::default()）に替えた。新設 `crates/fcitx5/src/worker.rs` の `JudgeWorker::new(judge)`（1 本の thread、未着手の依頼は最新だけ残す、catch_unwind、Err は捨てる）をプロセスで 1 つ（`OnceLock`、1 つの `sekkai_rule::Engine`）共有。`process_key`・`apply_live` の後に `judge_ticket()` を依頼（同じ generation は再依頼しない）、結果は `LiveShared` に `(JudgeTicket, Response)` で置いて notify、`sweet_apply_live` が `apply_judgment` に当てる。`keysym.rs` は `translate`（Ctrl/Alt はアプリへ、ASCII 印字可能は Char、Space/Return/KP_Enter/BackSpace、他は preedit 空なら Pass・空でなければ Swallow、Zenkaku_Hankaku 系で入り切り・Henkan で入・Muhenkan で切、keymap は使わない）。資産は Interface contract の探し順で探し、stderr に `sekkai: zenz model loaded from <model> (system.dict: <dict>)` か `sekkai: system.dict not found` / `sekkai: zenz model not found` の 1 行だけ。C ABI: `allow_cloud`・`SweetUiTheme`・`sweet_ui_load_theme` を外した。`sweet_set_left_context` は AC6（他の sweet_ 関数は残る）と SYNTHESIS「左の文脈」を両立させるため ABI に残して引数を無視する。`sweet_select_candidate` は false を返す。engine.cpp: allowCloud・setLeftContext・utf8.h を外し、未消費のキーでも確定文字列があれば先に updateUI。preedit 書式は全区間 Underline（HighLight なし）に加えて `DontCommit`: 初回の D-Bus 確認で FocusOut 時に fcitx5 自身が client preedit を commit し（ClientUnfocusCommit がない場合のサーバー側 commit）、`n`→「nん」・`k`→「kk」と二重に届いたため。DontCommit で fcitx5 側の commit を止め、deactivate の `sweet_commit_all` だけが流す（E8・N8）。Cargo: fcitx5 の依存を sweet-engine・sekkai-rule・sekkai-input にし sweet-zenz を外した、dev-dep anyhow（Cargo.lock はオフラインで更新）。D-Bus 確認は DefaultIM/項目 `sekkai`、SEKKAI_DICT/SEKKAI_ZENZ を unset、私的な XDG と dbus-run-session、各打鍵の後は preedit の更新が 0.6 s 止まるまで待つ。docs/walkthrough.md（導入・Hyprland・X11・機械で確かめる部分・よくある失敗・記録欄）を新設し、README から link。
- 2026-11-28 — build_T004 Verify (exact task command): pass, exit 0. out=/nix/store/i7kgksx5hz0hyvn4hb9ar6vdqvpmnp0g-sekkai-0.1.0。cargo test: unit 1 + tests/worker.rs 4 passed。run-dbus-harness: ALL PASSED（model loaded from $out/share/sekkai/zenz-v3.1-xsmall; 空 preedit の space/Return/BackSpace 未消費; 短い文 kyouhaame → preedit「今日はあめ」、流れなし、印なし、全区間下線; `.` の後の打鍵で「今日は雨。」が流れ preedit「と」が残る; preedit ありの Return で commit が届き未消費; FocusOut で n→「ん」、k→「k」）。git index clean after.
- 2026-11-28 — build_T004 findings (pass/fail ではない): 長い文（harness の LONG）で Enter 前に自動で流れた回数 5（['私は明日の朝は6時に','起きて','駅まで','歩いて','授業に']）。打鍵から最後の preedit 更新までの時間（D-Bus 込み、102 打鍵）は median 0 ms、p95 25 ms。判定 1 回の時間はこの上限内（p95 50 ms の目安は止める条件にしない、LESSONS 002）。
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T004): pass, exit 0; output tail:
  ```
  ok   after period: commit ends with 。: True
  ok   after period: new preedit remains: True
       committed: '今日は雨。', preedit: 'と'
  ok   Return with preedit: commit arrives: True
  ok   Return with preedit: not eaten: False
  ok   Return with preedit: preedit cleared: ''
  ok   focus out after 'n': commit: 'ん'
  ok   focus out after 'n': preedit empty: ''
  ok   focus out after 'k': commit: 'k'
  ok   focus out after 'k': preedit empty: ''
       finding: long sentence flushed 5 time(s) before Enter: ['私は明日の朝は6時に', '起きて', '駅まで', '歩いて', '授業に']
       finding: committed in total '私は明日の朝は6時に起きて駅まで歩いて授業に間に合うものだろうかと思います'
       finding: keystroke -> last preedit update over 102 keys: median 0 ms, p95 15 ms (includes D-Bus)
  ALL PASSED
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T004' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T004' is dirty
      Finished `release` profile [optimized + debuginfo] target(s) in 0.02s
       Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-22ee83e4d62df899)
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
     Doc-tests sweet_fcitx5
  ```
