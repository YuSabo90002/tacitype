# Evidence — stack

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: stack
Questions assigned: sweet-ime の fcitx5 addon（crates/fcitx5）と入力セッションの層の作り。どこを差し替えれば M003 の規則と設計メモの操作体系を載せられるか、差し替えの規模はどれくらいか。; M003 の規則のコード（tacitype `src/sim`）を sekkai と共有する方法。sekkai 側に移す、共通のクレートにする、tacitype から依存する、のどれにするか。

## Finding: fcitx5 addon は薄い C++ の前面と、約 25 個の C 関数で包んだ Rust の静的ライブラリの二層でできている

- **Claim**: `crates/fcitx5` は C++ の `cpp/engine.cpp`（308 行、`fcitx::InputMethodEngineV2` を継承した `SweetEngine`）と Rust の `sweet-fcitx5`（`crate-type = ["staticlib", "rlib"]`、`src/lib.rs` 426 行・`src/ffi.rs` 350 行・`src/keysym.rs`）からなる。境界は `cpp/sweet_ime.h` の C ABI（`sweet_process_key`・`sweet_commit_text`・`sweet_preedit_text`・`sweet_preedit_span`・`sweet_candidate*`・`sweet_select_candidate`・`sweet_commit_all`・`sweet_reset`・`sweet_set_left_context`・`sweet_apply_live` など）で、入力文脈ごとに `SweetContext` を 1 つ持つ。キーは `SweetEngine::keyEvent`（engine.cpp:86-124）で押下だけを取り、X keysym・Unicode・修飾を `sweet_process_key` に渡し、戻り値の `SWEET_RESULT_CONSUMED` で `filterAndAccept` し、`updateUI` が getter から commit・preedit・候補を読む。Rust 側は `SweetContext::process_key`（lib.rs）→ `translate`（keymap で `Key` に変換）→ `Session::handle(conv, key)` → `snapshot()`（`Session::take_commit`・`preedit`・`candidates` を CString に写す）の順。
- **Source**: ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/fcitx5/cpp/engine.cpp:58-124, 240-297；crates/fcitx5/cpp/sweet_ime.h；crates/fcitx5/src/lib.rs（`SweetContext`・`process_key`・`snapshot`）；crates/fcitx5/src/ffi.rs；crates/fcitx5/Cargo.toml
- **Confidence**: high
- **Why it matters here**: C ABI と C++ の前面は「キーを渡して、確定文字列・preedit・候補を読む」だけの汎用の形なので、憲章の「入力セッションの層」を差し替えても境界は大きく変えずに済む。

## Finding: 差し替えの継ぎ目は `sweet_engine::Session` で、その層は約 2,350 行、`SweetContext` がそれを 1 つ持つだけ

- **Claim**: `SweetContext` のフィールドは `session: Session`・`keymap`・`open`・`live`・`snap` だけで、Rust 側が Session に求めるのは `handle(conv, key) -> bool`・`preedit() -> Preedit{text, caret, spans}`・`candidates() -> Option<CandidateList>`・`take_commit()`・`commit_all()`・`reset()`・`select_candidate()`・`set_left_context()`・`is_active()`・`live_request()`/`apply_live()` に限られる。Session 本体は `crates/engine/src/session.rs`（1,094 行）と `session/{conversion.rs 508, live.rs 451, options.rs 246, url.rs}`、合計 2,354 行。Session の使い手は fcitx5・tsf・android・macos の各前面と engine の examples・`engine/tests/session.rs`（1,914 行、関数 90 個）。
- **Source**: crates/fcitx5/src/lib.rs（`pub struct SweetContext`）；crates/engine/src/session.rs:373-760；`cat crates/engine/src/session.rs crates/engine/src/session/*.rs | wc -l` → 2354；`grep -rln 'Session\b' --include=*.rs crates`
- **Confidence**: high
- **Why it matters here**: M003 の規則と設計メモの操作体系は、同じ getter の形を返す新しいセッション型を書いて `SweetContext.session` を置き換えるのが最小の継ぎ目。既存の `engine/tests/session.rs` は旧方式（Space で変換・Enter で確定）の振る舞いを固定するテストなので、引き継げずに書き直しになる。

## Finding: 現行の Session は「打つ→Space で変換→Enter で全部確定」の方式で、左から一部だけ流す口がない

- **Claim**: `Session::commit_all` は preedit 全体を commit に入れて reset する（session.rs:478-482）。`handle_composing` では `Space` が変換開始（`start_conversion`）、`Enter` がライブ変換の表記を丸ごと確定、preedit が空のときの `Space` は全角空白 `U+3000` を commit する（session.rs:885-960）。`Preedit` の区間属性は `Input`・`Converted`・`Focused` の 3 種で、変換前は全体が 1 つの `Input` 区間（session.rs:484-516）。文節の一部だけを確定して preedit に残りを置く状態は Composing／Converting のどちらにもない。
- **Source**: crates/engine/src/session.rs:60-78, 478-516, 885-960
- **Confidence**: high
- **Why it matters here**: 設計メモは「Space は常に空白、Enter は改行、変換と確定のために押すキーはない」「決定済みは漢字かな交じり・保留中はひらがな、どちらも下線」「先頭から流す」。既存の状態機械を改造するより、状態（文節ごとの保留・決定・流し、候補表示中、編集モード）を新しく持つセッションを書くほうが既存の前提と衝突しない。

## Finding: 現行の入力セッションと fcitx5 の前面には、憲章で禁じた機能が組み込まれている

- **Claim**: (1) `converter()` が `sweet_zenz::ZenzReranker` を `with_reranker` で付け、ライブ変換を `LIVE`（`LiveConversionWorker`）で精緻化する（fcitx5/src/lib.rs `converter`・`load_zenz`・`request_live_refinement`）。(2) `paths::with_user_data` で利用者の履歴（`UserHistory`）と利用者辞書を読み込む（engine/src/paths.rs:144-152）。(3) `Session::refresh` が打ち間違いの補正 `typo::correct_with_gain` を呼ぶ（session/live.rs:90-140）。(4) `simeji` は `curl` を起動して `https://cloud.simeji.me/...` に問い合わせ（engine/src/simeji.rs:4-8, 48-70）、fcitx5 の前面は `allow_cloud` を渡す（既定は `simeji_cloud: false`、session/options.rs:66）。
- **Source**: crates/fcitx5/src/lib.rs；crates/engine/src/paths.rs:144-152；crates/engine/src/session/live.rs:90-140；crates/engine/src/simeji.rs:1-70；crates/engine/src/session/options.rs:21, 66；crates/fcitx5/cpp/engine.cpp:114, 180-195
- **Confidence**: high
- **Why it matters here**: 憲章の禁止「`ZenzReranker` の使用」「履歴の学習」「打ち間違いの補正」「外部 API による推論」と、成功基準 6「実行コードが通信しない」に当たる。Session を差し替えれば (2)(3)(4) は呼び出し元ごと外れるが、`converter()` の作り方と `sweet_process_key` の `allow_cloud` 引数・`simeji.rs` 自体は fcitx5 crate と engine 側で別に外す必要がある（tacitype の秘匿検査も simeji.rs の `exec_cmd` 3 箇所を許可リストで追っている）。

## Finding: C++ 側の表示は、設計メモの「下線と一区間の強調」をすでに出せる形になっている

- **Claim**: `updateUI` は各区間に `TextFormatFlag::Underline` を付け、`SWEET_SPAN_FOCUSED` だけ `HighLight` を足す。アプリが `CapabilityFlag::Preedit` を持てば `setClientPreedit`、なければ `setPreedit`。候補は `CommonCandidateList`（縦並び、番号ラベル、`setGlobalCursorIndex`、候補のクリックは `SweetCandidateWord::select` → `sweet_select_candidate`）と `setAuxDown` の「n / 合計」で出す（engine.cpp:228-297）。決定済み（漢字かな交じり）と保留中（ひらがな）の区別、編集モードのローマ字は preedit の文字列そのもので表すので、Rust 側が文字列と区間を返せば C++ の変更は要らない。
- **Source**: crates/fcitx5/cpp/engine.cpp:240-297；crates/fcitx5/cpp/sweet_ime.h（`SWEET_SPAN_*`）；設計メモ「表示」の節
- **Confidence**: high
- **Why it matters here**: 憲章の「表示」の項目は主に新セッションの `preedit()` と `candidates()` の作り方で決まり、C++ の表示コードの書き換えはほぼ不要。Wayland で装飾がどこまで届くかは domain 側の質問。

## Finding: キーの入口は keymap 経由で、Ctrl の組み合わせは既定では素通しになる

- **Claim**: `translate` は keysym を仮想キーに写して `Keymap::lookup(chord, composing)` を引き、当たらなければ Ctrl/Alt 付きは `None`（アプリへ）、ASCII 文字は `Key::Char`、Shift+英字は `Key::ShiftedLetter` にする。keymap には `When::Composing`/`Idle` の別がある（keymap.rs:361-376）が、既定表では Ctrl の組み合わせは束ねていない（keymap.rs:482 のテスト「Ctrl chords are not bound by default」）。`Key` には `Left`・`Right`・`ShrinkSegment`・`ExtendSegment`・`Escape`・`Backspace`・`Enter`・`Tab`・`Home`・`End` などがある（session.rs:23-57）。未入力時は `allows` が `Char`・`ShiftedLetter`・`Space` しか通さない。フォーカス移動と reset は `deactivate`/`reset` で `sweet_commit_all` を呼ぶ（engine.cpp:131-149）。左の文脈は未入力のときだけ surrounding text のカーソル前を渡す（engine.cpp:111-113, 197-209）。
- **Source**: crates/fcitx5/src/lib.rs（`translate`・`allows`）；crates/engine/src/keymap.rs:361-376, 482-483；crates/engine/src/session.rs:23-57；crates/fcitx5/cpp/engine.cpp:111-149, 197-209
- **Confidence**: high
- **Why it matters here**: 設計メモの Ctrl+J・Ctrl+K は keymap の既定表に足すか `translate` で直接拾う必要がある。設計メモは「流し済みの文字列を左の文脈に使う」「移動キーで確定ログを無効にする」なので、左の文脈を surrounding text から取る現行の作りも新セッション側で持ち直すことになる。フォーカス移動で全部流す動作は現行の `deactivate` と同じ。

## Finding: 重い判定を主スレッドの外で回す仕組み（作業スレッド＋通知＋主ループへの再投入）がすでにある

- **Claim**: `LiveConversionWorker::submit_with_debounce` が作業スレッドで変換し、結果を `LiveShared` に置いて C の通知関数を呼ぶ。C++ 側の `onLiveReady` は `EventDispatcher::schedule` で fcitx5 の主ループに戻し、`applyLive` が入力文脈を UUID で引き直してから `sweet_apply_live` → `updateUI` を呼ぶ（engine.cpp:51-56, 171-195；fcitx5/src/lib.rs `request_live_refinement`・`apply_live`；engine/src/live.rs:29-135）。tacitype の新規則の判定は 1 回で `Zenz::score` を複数回呼び、Tatoeba の主設定で `reeval_p95_ms` 42.38、21 かな以上で p95 78.15 ms（evidence-codebase.md「時間の比較」）。
- **Source**: crates/fcitx5/cpp/engine.cpp:51-56, 171-195；crates/fcitx5/src/lib.rs；crates/engine/src/live.rs:29-135；/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/research/evidence-codebase.md
- **Confidence**: medium
- **Why it matters here**: 打鍵ごとの再評価を同期で回すと入力が詰まりうる。既存の非同期の経路は精緻化の結果を「読みが変わっていなければ当てる」形で、規則の判定結果（流す・決定）を当てる経路に作り替えれば流用できる見込み（流用できるかは推論）。

## Finding: ビルドは CMake が cargo で静的ライブラリを作って addon に静的リンクし、Nix はワークスペース全体と辞書をまとめて作る

- **Claim**: CMakeLists.txt の `sweet_rust` が `cargo build --release --locked -p sweet-fcitx5` で `libsweet_fcitx5.a` を作り、`sweetime.so`（engine.cpp）に `--exclude-libs,ALL` でリンクする。Cairo/Pango/Wayland があれば独自の候補窓 addon `sweetui`（cpp/ui.cpp 2,115 行）も作る。nix/package.nix は `rustPlatform.importCargoLock { lockFile = ../Cargo.lock; }`、`src` にワークスペースの `crates` 全体を含め、ビルド中に Mozc OSS 辞書（fetchFromGitHub、rev 固定）と SudachiDict raw（fetchurl、sha256 固定）から `sweet-dictc` で `system.dict` を作って `$out/share/sweet-ime/` に入れ、GUI の `sweet-settings`（eframe）も作る。ワークスペースは tsf・tsf-shim・installer（Windows）・android・macos を含み、各 crate の行数は tsf 5,982・settings 5,740・android 1,116・installer 1,171・tsf-shim 701・macos 363。
- **Source**: crates/fcitx5/CMakeLists.txt；nix/package.nix；flake.nix；Cargo.toml（`members`）；`find crates/<c> -name '*.rs' -o -name '*.cpp' -o -name '*.h' | xargs cat | wc -l`
- **Confidence**: high
- **Why it matters here**: 憲章の「Nix flake で addon をビルド・導入」は取り込んだままで満たせる土台がある。辞書はリポジトリに入れずに Nix の取得で作るので「辞書をコミットしない」とも合う。fcitx5 以外の環境は禁止なので、Windows・Android・macOS の crate を外すとワークスペースと Cargo.lock が変わる。

## Finding: tacitype の `src/engine`（判定）は正解の文節に依存せず、`Judge` という狭い口で切り出せる

- **Claim**: `src/engine/mod.rs`（452 行）と `logic.rs`（340 行）は `Judge` トレイト（`judge(&Request) -> Response`、`draft(reading)`）と実装 `Engine` を持ち、依存は `sweet_engine::{Conversion, Converter, Dictionary}`・`sweet_zenz::Zenz`・`crate::assets::{Assets, Model}` だけ。`Engine::load` は `Converter::new` に `configure(false, false)`・`set_english_words(false, false)` をかけ、`Zenz::load`/`prompt`/`score` だけを呼ぶ（`ZenzReranker` を使わない）。`Assets` は `TACITYPE_ASSETS`・`./assets` から `system.dict` と HF 形式のモデルディレクトリを探す tacitype 固有の作り。一方 sweet-ime の `Zenz::load` は `.swz` の 1 ファイルと HF ディレクトリの両方を読める（zenz/src/lib.rs:47-68）。
- **Source**: /home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/mod.rs:1-27, 83-87, 144-166；src/assets.rs；~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/zenz/src/lib.rs:47-68
- **Confidence**: high
- **Why it matters here**: 共有できるのは判定（`Engine`＋`logic`）がいちばん素直で、設計メモの「`ZenzReranker` を使わず `Zenz` の採点だけを呼ぶ」もすでに満たしている。資産の探し方（`Assets`）は IME 側の場所（sweet-ime の `paths::data_dir`）に合わせる口を足す必要がある。

## Finding: M003 の規則（`judge_and_flush`）は正解の文節と文単位の一括処理に結びついており、そのままでは IME に持ち込めない

- **Claim**: `judge_and_flush`（src/sim/mod.rs:570-720、約 150 行）は非公開関数で、`SentenceState`（`sent: &Sentence`、`gold_ends`、`gold_done`、`right_done(end)`）を通して正解の文節境界で右の入りきった数を数え、流す条件 `right_done(tr.end) >= hold` に使う（mod.rs:300-330, 700-713）。`right_reading = completed` の切り位置も `gold_ends` から取る（mod.rs:584-593）。公開されている入口は `run`/`run_with_progress(judge, &[Sentence], cfg, learned, progress)` だけで、打鍵は `KeyFeed` が正解の `keys` から作り、正解の読みと前方一致しない打鍵は誤りにする（src/sim/keystroke.rs:1-14, 56-71）。「preedit は 2 文にまたがらない」（mod.rs:49-50）。記録（`Track`・`SegmentRecord`・`FlushRecord`・`HistoryEntry`）が規則の処理と同じ関数に混ざっている。規則の設定は `SimConfig`（`Decision`・`Conditions`・`Rule`・`RightReading`、serde/toml、src/sim/config.rs）。
- **Source**: /home/yuta/Documents/tacitype/tacitype-gsd-path/src/sim/mod.rs:1-58, 270-370, 570-720, 762-800；src/sim/keystroke.rs:1-14；src/sim/config.rs
- **Confidence**: high
- **Why it matters here**: どの共有方法でも、規則の中心（判定条件の評価と左からの流し）を「右の入りきった数」を外から受け取る形に切り出す作業が先に要る。数え方の置き換え自体は pitfalls の質問であり、ここでは「切り出す境界が `right_done` と `gold_done` の 2 箇所に集まっている」ことが移行の手間を決める。

## Finding: 「tacitype から依存する」と、sekkai 側の sweet-engine と tacitype 側の sweet-engine が別の出どころの同名 crate になる

- **Claim**: tacitype は `sweet-engine`・`sweet-zenz` を `git = "https://github.com/frost-1256/sweet-ime", rev = "aff073b…"` で取り、ほかに `sudachi`（git）・`plotters`・`clap`・`toml` などに依存する（Cargo.toml:18-31）。sekkai は同じ crate をワークスペース内の path で持つ（crates/fcitx5/Cargo.toml の `path = "../engine"`）。tacitype の `Engine` は git 側の `Converter` 型を抱えるので、そのままでは sekkai の path 側の型と混ざらない。cargo の `[patch."https://github.com/frost-1256/sweet-ime"]` で git の出どころを sekkai のローカル path に差し替えることはできる。さらに sekkai の Nix ビルドは `importCargoLock` を使い、Cargo.lock に git 依存があると `outputHashes` の指定（または `allowBuiltinFetchGit`）が要る。tacitype を通して `sudachi`（`libloading` の dlopen を含む）が IME の依存に入る。
- **Source**: /home/yuta/Documents/tacitype/tacitype-gsd-path/Cargo.toml:18-31；crates/fcitx5/Cargo.toml（aff073b）；https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html（「[patch."https://github.com/your/repository"] my-library = { path = … }」）；/nix/store/0j3mwnl5n7xfl45ar8nn4z08iq5l34qq-source/pkgs/build-support/rust/import-cargo-lock.nix:20, 34, 177-193；scripts/privacy-allowlist.tsv（libloading・sudachi の dlopen 行）
- **Confidence**: medium
- **Why it matters here**: 「tacitype から依存する」は、IME に検証用の重い依存（形態素解析・作図・CLI）を持ち込み、二重の sweet-engine か `[patch]` の運用と Nix の `outputHashes` の保守を要する。tacitype 側で規則を機能（feature）ごとに分ければ軽くできるが、その作業も要る。

## Finding: 「共通のクレート」を sekkai に置くと、tacitype の依存の出どころが sweet-ime から sekkai に移る

- **Claim**: 規則と判定を sekkai のワークスペース内の crate（sekkai の `sweet-engine`/`sweet-zenz` に path 依存）にし、tacitype がそれを git rev 固定で取ると、tacitype の `sweet-engine`/`sweet-zenz` も sekkai 経由になる。tacitype の秘匿検査 5 は依存ソースの外部コマンド・ソケット・動的ロードの箇所を crate・版・パスで完全一致させており（`sweet-engine 0.8.6 src/simeji.rs exec_cmd 3` の行がある）、出どころや中身が変われば許可リストの更新が要る。M001〜M003 の互換は fixture とのバイト一致で固定されている。sekkai は aff073b のソースをそのまま取り込むので、エンジン側を変えるまでは結果は同じはずだが、sekkai で `MAX_CONTEXT_CHARS = 40`（zenz/src/lib.rs:25）などを変えると tacitype の測定値も動く。
- **Source**: /home/yuta/Documents/tacitype/tacitype-gsd-path/scripts/privacy-allowlist.tsv；scripts/check-privacy.sh:25-26, 242-254；.project/research/evidence-codebase.md「Conventions」；~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/zenz/src/lib.rs:25；CHARTER.md Constraints（「規則を変えたら tacitype でも測る」「40 文字の制限を変える場合は差分と理由を記録」）
- **Confidence**: high
- **Why it matters here**: 憲章は「規則を変えたら tacitype でも測る」を求めるので、同じ規則コードを両方が使う形はこれを機械的に保証する。ユーザーの「競合の製品をライブラリ利用するのも心象がアレ」に照らすと、tacitype の依存先が sweet-ime から自前の sekkai に移る点もこの案の性質になる。代わりに、sekkai のエンジン変更が tacitype の互換テストと秘匿検査に波及する。

## Finding: 「sekkai 側に移す」（コピー）は依存の結合がいちばん弱いが、規則の二重管理になる

- **Claim**: tacitype の規則と判定（src/engine 792 行、規則の中心は約 150 行＋`SimConfig`）を sekkai に写して IME 向けに書き直すと、tacitype の Cargo.toml・Cargo.lock・秘匿検査・fixture は一切変わらない。代わりに、同じ規則が 2 箇所にあり、どちらかを直したとき他方に反映されたかを確かめる仕組みがない。tacitype・sweet-ime はどちらも MIT（tacitype Cargo.toml `license = "MIT"`、sweet-ime Cargo.toml `[workspace.package] license = "MIT"`、LICENSE）で、どの案でもライセンスの衝突はなく、写す場合は tacitype の著作権表示を残せばよい。
- **Source**: /home/yuta/Documents/tacitype/tacitype-gsd-path/Cargo.toml:1-8；~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/Cargo.toml、LICENSE；src/engine/mod.rs・logic.rs・src/sim/mod.rs:570-720 の行数
- **Confidence**: high
- **Why it matters here**: 憲章の「入力ログを tacitype で測り直して規則を調整する」は、IME で動く規則と tacitype で測る規則が同じであることが前提。コピー案はその一致を手で保つ運用になる。

## Assigned questions — answers

- sweet-ime の fcitx5 addon（crates/fcitx5）と入力セッションの層の作り。どこを差し替えれば M003 の規則と設計メモの操作体系を載せられるか、差し替えの規模はどれくらいか。 → 二層構成（C++ の engine.cpp 308 行が keyEvent を `sweet_process_key` に渡し、getter で commit・preedit・候補を読んで下線・HighLight・CommonCandidateList で出す／Rust の SweetContext が keymap で Key にして `sweet_engine::Session` に渡す）で、継ぎ目は `SweetContext.session` の Session（engine/src/session*.rs 合計 2,354 行、旧方式の Space 変換・Enter 全確定で一部だけ流す口がなく、ZenzReranker・履歴学習・打ち間違い補正・simeji の通信を含む）。これを同じ getter の形を返す新しいセッション（文節ごとの保留・決定・流し、候補表示中、編集モード）に置き換え、fcitx5/src/lib.rs（426 行）の converter 作成と Ctrl+J/K の入口、ffi.rs の `allow_cloud`、simeji.rs を直すのが主な作業で、C++ の表示はほぼそのまま使え、非同期の判定は LiveConversionWorker と onLiveReady の経路を流用できる見込み。旧 Session のテスト（engine/tests/session.rs 1,914 行）は書き直しになり、Windows・Android・macOS の crate（合計約 9,300 行）を外すとワークスペースと Cargo.lock が変わる（出典: crates/fcitx5/cpp/engine.cpp、src/lib.rs、engine/src/session.rs、nix/package.nix）。
- M003 の規則のコード（tacitype `src/sim`）を sekkai と共有する方法。sekkai 側に移す、共通のクレートにする、tacitype から依存する、のどれにするか。 → 決めずに材料だけ示す。どの案でも、まず規則の中心（src/sim/mod.rs:570-720 の約 150 行、非公開で `SentenceState` の gold_ends・gold_done・right_done と KeyFeed に結びつき、記録と混ざっている）を「右の入りきった数を外から受け取る」形に切り出す作業が要り、正解の文節に依存しない src/engine（Judge と Engine、792 行、ZenzReranker を使わない）はそのまま共有の候補になる。移す案は tacitype の依存・秘匿検査・fixture を変えないが規則が二重管理になる。共通のクレート（sekkai 側に置き tacitype が git rev で取る）は IME と測定で同じ規則を保証し tacitype の依存先が sweet-ime から sekkai に移るが、秘匿検査 5 の許可リストの更新が要り、sekkai のエンジン変更（40 文字の制限など）が tacitype の測定に波及する。tacitype から依存する案は sudachi・plotters・clap を IME に持ち込み、git 側と path 側の sweet-engine が別の crate になって `[patch]` が要り、Nix の importCargoLock には `outputHashes` が要る。ライセンスはどれも MIT どうしで支障はない（出典: tacitype Cargo.toml・src/sim/mod.rs・src/engine/mod.rs、scripts/privacy-allowlist.tsv、cargo の overriding-dependencies の文書、nixpkgs の import-cargo-lock.nix）。

## Dead ends

- sweet-ime の `Session` に文節ごとの確定状態を足して改造する案の手がかり — Composing／Converting の 2 状態と `commit_all` の全確定が前提で、一部だけ流す状態を差し込める既存の口は見つからなかった（session.rs:373-516）。
- fcitx5 addon の C++ 側に規則を書く案 — engine.cpp は表示とキーの中継だけで、状態は Rust 側にしかない。C++ に移す材料は見当たらない。
- tacitype の公開 API から規則だけを呼ぶ経路 — `judge_and_flush`・`judge_and_apply`・`SentenceState` は非公開で、`run` は `&[Sentence]`（正解の文節つき）しか受け取らないため、外から逐次に呼ぶ口はない。
