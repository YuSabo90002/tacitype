# Evidence — capability-map

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: capability-map
Questions assigned: sweet-ime の fcitx5 addon（crates/fcitx5）と入力セッションの層の作り。どこを差し替えれば M003 の規則と設計メモの操作体系を載せられるか、差し替えの規模はどれくらいか。

調べ方: sweet-ime は `~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b`（以下 `SI/`）、tacitype は `/home/yuta/Documents/tacitype/tacitype-gsd-path`（以下 `TT/`）を静的に読んだ。ビルド・実行はしていない。行数は `wc -l` の値。CHARTER の `## Full scope: in` の 7 項目それぞれについて、既にあるもの・差し替えるもの・新しく作るものを対応づけ、最後に範囲外の機能を挙げる。

## Finding: 土台の項目 — Nix flake と fcitx5 addon のビルド経路はそのまま使えるが、パッケージが settings アプリと curl に依存している

- **Claim**: `SI/flake.nix` は `packages.default`（`nix/package.nix` の callPackage）と devShell を持ち、`nix/package.nix` は `cmakeDir = "../crates/fcitx5"` で addon（`sweetime.so`、任意で `sweetui.so`）を作り、Mozc OSS 辞書（rev 固定）と SudachiDict raw 3 種（sha256 固定）から `sweet-dictc` でビルド時に `system.dict` を生成する（辞書をコミットしない形がすでに成り立っている）。一方で postBuild は `sweet-settings`・`sweet-zenz-pack` も作り、postInstall は `sweet-settings --write-fcitx-themes` を実行し、`SWEET_IME_CURL` と `wrapProgram … curl` を組み込む。`crates/fcitx5/CMakeLists.txt` も `SWEET_SETTINGS` のパスとアイコンの導入を持つ。workspace（`SI/Cargo.toml`）は 12 クレートを members に持つ。
- **Source**: SI/flake.nix；SI/nix/package.nix（cmakeDir・postBuild・postInstall・preConfigure）；SI/crates/fcitx5/CMakeLists.txt；SI/Cargo.toml `members`
- **Confidence**: high
- **Why it matters here**: 土台の項目（flake で addon をビルド・導入）は既存の経路でほぼ満たせるが、settings（範囲外）と curl（通信、SC6）を外すには package.nix・CMakeLists.txt・workspace members の 3 か所を書き換える必要がある。出典表示は `SI/LICENSE` と `assets/licenses/` がすでにあり、README と LICENSE に残せば足りる。

## Finding: 入力セッションの層 — sweet-ime の Session は「ライブ変換＋Space で変換＋Enter で確定」の従来型で、M003 の暗黙確定の状態機械は存在しない

- **Claim**: `SI/crates/engine/src/session.rs` の `Session` は `Composing`（before/composer/after/raw と `live: Option<LiveConversion>`、読み全体に対する 1 つの surface）と `Converting`（Space/Down で始まる文節列、`focus` と `window`）の 2 状態だけを持つ。`handle_composing` では `Key::Space | Key::Down => start_conversion`、`Key::Enter` が表示中の surface を丸ごと commit する。preedit から左端の文節だけを流す処理、文節ごとの決定・保留の状態、流す時点の閾値と右の入力済み文節数による判定はどこにもない。セッション層は session.rs 1094 行＋session/conversion.rs 508＋session/live.rs 451＋session/options.rs 246＋session/url.rs 55 の計約 2350 行。
- **Source**: SI/crates/engine/src/session.rs（`struct Composing`、`struct Session`、`handle_composing` の `Key::Space | Key::Down`・`Key::Enter` 分岐、`preedit()`）；SI/crates/engine/src/session/conversion.rs（`start_conversion`・`handle_converting`・`commit_conversion`）
- **Confidence**: high
- **Why it matters here**: 「決定と切り離しの規則」の項目は Session の改修では載らず、新しい状態機械（打鍵列を正とし、文節ごとに決定済み／保留中を持ち、左から流す）として書き起こすのが実態に合う。差し替えの中心はここで、規模はセッション層 2350 行の置き換えに相当する。

## Finding: 入力セッションの層 — 規則の判定部品は tacitype にあり、IME が知り得ない正解境界に結びついているのは `SentenceState` だけ

- **Claim**: tacitype の判定は `TT/src/engine/mod.rs` の `trait Judge { fn judge(&mut self, req: &Request) -> Response; fn draft(..) }` と、その実装 `Engine`（`Converter` と `Zenz` を持ち、`Zenz::prompt(reading, left_context)`・`Zenz::score` だけを呼ぶ、452 行）および `TT/src/engine/logic.rs`（340 行、`margin`・`agree`・`cut_points_at` など純粋関数）に分かれている。M003 の規則本体 `judge_and_flush`（`TT/src/sim/mod.rs:570`）は `SentenceState` の `right_done`（`gold_ends`・`gold_done` を使う、:300-330）に依存し、`KeyFeed`（`TT/src/sim/keystroke.rs`）は正解の読みと前方一致しない打鍵を誤りにする。`Request` は `left_context`・`reading`・`cut` を受け取るので、正解なしで呼べる。
- **Source**: TT/src/engine/mod.rs:30-86, 133, 235-246；TT/src/engine/logic.rs；TT/src/sim/mod.rs:1-60, 300-330, 570, 722；TT/src/sim/keystroke.rs:55-71；TT/.project/research/evidence-codebase.md「右に入りきった正解文節の数」
- **Confidence**: high
- **Why it matters here**: `Judge`/`Engine`/`logic` はそのまま IME 側へ持ち込める（共有の形は stack 次元の質問）。新しく作るのは、`right_done` を正解境界なしで数える部分（pitfalls 次元の質問）と、`judge_and_flush` を `SentenceState` から切り離して IME の状態機械から呼べる形にする部分。

## Finding: 入力セッションの層 — 非同期の再評価と通知の骨組みは fcitx5 側に既にあるが、中身は使用禁止の `ZenzReranker` 経由

- **Claim**: `SI/crates/fcitx5/src/lib.rs` は `static LIVE: LiveConversionWorker` に `(reading, left_context)` を投げ、ワーカースレッドの結果を `LiveShared.result` に入れて notify コールバックを呼び、`engine.cpp` の `onLiveReady` が `EventDispatcher::schedule` で主スレッドに戻して `sweet_apply_live`→`updateUI` する。ワーカーの中身は `Converter::refine_live`→`convert_best`（`SI/crates/engine/src/live.rs:139`）で、`converter()` は `load_zenz()` が返す `sweet_zenz::ZenzReranker` を `with_reranker` で組み込んでいる。`LiveConversionWorker` は最新の要求だけを残す。
- **Source**: SI/crates/fcitx5/src/lib.rs（`converter()`・`load_zenz()`・`request_live_refinement`・`apply_live`）；SI/crates/fcitx5/cpp/engine.cpp（`onLiveReady`・`applyLive`）；SI/crates/engine/src/live.rs:1-30, 139-145；SI/crates/zenz/src/lib.rs:299-320
- **Confidence**: high
- **Why it matters here**: 再評価（p95 42 ms 程度、evidence-codebase）を主スレッドで回さない仕組みは流用でき、差し替えるのはワーカーに渡す仕事（`ZenzReranker` ではなく tacitype の `Judge` を呼ぶ）と、`apply_live` の代わりに文節列と流しの結果を反映する関数。CHARTER の拒否「`ZenzReranker` の使用」を守るには `load_zenz` と `with_reranker` を外す必要がある。

## Finding: 入力セッションの層 — 左の文脈を渡す口と 40 文字の切り詰めの位置

- **Claim**: `engine.cpp` の `setLeftContext` は、preedit が空のときだけ surrounding text のカーソル前を `sweet_set_left_context` で渡し、`Session::handle_key` は 1 打鍵で commit した分を `left_context` に追記する。`Zenz::prompt` が左の文脈を `MAX_CONTEXT_CHARS = 40` で切る（`SI/crates/zenz/src/lib.rs:25`）。
- **Source**: SI/crates/fcitx5/cpp/engine.cpp（`keyEvent` 内 `if (!sweet_is_active(ctx)) setLeftContext(...)`、`setLeftContext`）；SI/crates/engine/src/session.rs（`set_left_context`、`handle_key` 末尾の `left_context.push_str`）；SI/crates/zenz/src/lib.rs:25
- **Confidence**: high
- **Why it matters here**: 「流し済みの文字列を左の文脈に使う」は、自分で流した文字列を左の文脈に積む既存の形で満たせる。surrounding text は読むだけで書き換えに使っていない（流した文節の書き換えの拒否に反しない）。移動キー・フォーカス移動で確定ログ（左の文脈）を無効にする処理は新しく作る。40 文字の制限を変える場合は CHARTER の Constraints に従い差分と理由を記録する。

## Finding: 表示 — fcitx5 側は下線と一区間の強調を出す口を持つが、エンジンの区間の種類が足りない

- **Claim**: `SpanAttr` は `Input`・`Converted`・`Focused` の 3 種（`SI/crates/engine/src/session.rs`）で、`engine.cpp` の `updateUI` は全区間に `TextFormatFlag::Underline` を付け、`Focused` にだけ `HighLight` を足し、`Preedit` 能力があれば `setClientPreedit`、なければ `setPreedit` に出す。ライブ変換中の `preedit()` は読み全体を 1 つの `Input` 区間として返し、文節の区切りも決定済み／保留中の区別も持たない。候補窓は `fcitx::CommonCandidateList`（縦、番号ラベル、`setAuxDown` に「n / 総数」）で出し、描画は classicui または任意の `sweetui` addon（`cpp/ui.cpp` 2115 行、Cairo/Pango、wlr-layer-shell・input-method-v2 popup・XCB）。preedit には印の文字を入れていない。
- **Source**: SI/crates/engine/src/session.rs（`enum SpanAttr`・`fn preedit`）；SI/crates/fcitx5/cpp/engine.cpp（`updateUI`）；SI/crates/fcitx5/cpp/ui.cpp:1-60, 989-1110；SI/crates/fcitx5/CMakeLists.txt（`sweetui` の条件付きビルド）
- **Confidence**: high
- **Why it matters here**: 「決定済みは漢字かな交じりに下線、保留中はひらがなに下線、色なし」は既存の Underline 出力で表せるので、新しく作るのはエンジン側で文節ごとに区間を分けて返すこと（決定済みと保留中は文字種で区別、両方 Underline、候補表示中の対象だけ HighLight）。C++ 側の変更は小さい。Wayland でどこまで効くかは domain 次元の質問。

## Finding: 表示 — 編集モードのローマ字表示に要る「文節ごとの打鍵列」は sweet-ime にない

- **Claim**: `Composing.raw` は合成全体の打鍵を 1 本の文字列で持ち、`Session::typed_input` はそれを読み全体に対して返すだけで、文節と打鍵の対応は保持しない。`Composing::backspace`・`Key::Left/Right`（カーソルを before/after に移す）は読みの単位で動き、変換結果を読みに戻すのは `handle_converting` の `Key::Escape | Key::Backspace`（全文節をかなに戻す）だけ。
- **Source**: SI/crates/engine/src/session.rs（`struct Composing` の `raw`、`typed_input`、`handle_composing` の `Key::Backspace`・`Key::Left`・`Key::Right`）；SI/crates/engine/src/session/conversion.rs（`handle_converting` の `Key::Escape | Key::Backspace`）
- **Confidence**: high
- **Why it matters here**: 設計メモの「IME が正として持つのは打鍵（ローマ字）の列で、表示はそこから計算する」と「カーソルのある文節だけローマ字」は、文節ごとに打鍵列を持つデータ構造を新しく作る必要がある。ローマ字→かなの `romaji::Composer` と `display_romaji` は部品として使える。

## Finding: 操作体系 — 候補・伸縮・候補選択の部品はあるが、キーの意味の大半は設計メモと逆で、Ctrl+J/Ctrl+K の動作は存在しない

- **Claim**: 既定のキー表（`SI/crates/engine/src/keymap.rs` の `impl Default for Keymap`）は Space→`Key::Space`（変換・次候補）、Enter→`Key::Enter`（確定）、Shift+左右→`ShrinkSegment`/`ExtendSegment`、F6〜F10→字種変換、Ctrl+BackSpace→`UndoCommit` で、Ctrl+J・Ctrl+K は割り当てがない（`translate` は Ctrl 付きの未登録キーをアプリに返す）。`Key` 列挙に「先頭の文節の候補を出す」「先頭を承認して流す」に当たる値はない。候補表示中の処理（`handle_converting`）は `focus` の文節を対象にし、Space/Down/Tab で次候補、Enter で全文節を commit、Esc で候補窓を閉じ、`resize` は境界を固定して `conv.convert(&kana, &bounds, 1)` で再変換する。普段の入力中の Space は preedit が空なら全角空白を commit、そうでなければ変換を始める。キー表は `keymap.txt` で利用者が変えられる。
- **Source**: SI/crates/engine/src/keymap.rs:300-345, 137-158；SI/crates/fcitx5/src/lib.rs（`translate`）；SI/crates/engine/src/session.rs（`enum Key`、`handle_composing` の `Key::Space if empty`）；SI/crates/engine/src/session/conversion.rs:313-356, 357-420
- **Confidence**: high
- **Why it matters here**: 「操作体系の全部」は、Key の追加（Ctrl+J・Ctrl+K など）と、普段の入力・候補表示中・編集モードの 3 状態のキー処理の書き直しになる。流用できるのは候補の列挙（`special_candidates`・`expand`）、`resize` の境界固定の再変換、候補窓の表示経路。強制確定の場面のうち「フォーカス移動」は `engine.cpp` の `deactivate`・`reset` が `sweet_commit_all` を呼ぶ形で既にある。矢印・Home・End・Tab を「全部流してからアプリに渡す」は、今は preedit 内のカーソル移動として消費しているので変える。

## Finding: 英日の判別 — 判別の材料は engine の english モジュールにあり、「保留して右の文脈を待つ」と「英単語＋空白で左を決定」は新しく作る

- **Claim**: `SI/crates/engine/src/english.rs`（701 行）は英単語一覧（`english_words.txt`、SCOWL 35）と同梱綴り（`english.tsv`、技術用語）を持ち、`covers_letters`（ローマ字にならず残った英字が既知の英単語で覆われるか）・`split_words`・`is_known_word`・`canonical_spelling` を提供する。`typo::has_unresolved_romaji` は読みに英字が残るかだけを見る。セッションでは `refresh` がライブ変換の表示を英単語に差し替え（`live_english`）、Shift 始まりの語は `literal` として扱い `end_shift_word` で日本語に戻る。Shift なしの英語は表示を英単語にするだけで、左の保留の決定や英単語だけを流す処理はなく、「made」「kite」のような両方に読める語を保留する仕組みもない。
- **Source**: SI/crates/engine/src/english.rs:1-22, 505-600；SI/crates/engine/src/typo.rs:291-293；SI/crates/engine/src/session/live.rs:90-200（`refresh`）；SI/crates/engine/src/session.rs（`end_shift_word`、`Key::Space if self.comp.literal`）
- **Confidence**: high
- **Why it matters here**: 「ローマ字として成り立たない綴りは英語」は `covers_letters`/英字の残りで判定できる材料がある。両方に読める語の保留と、英単語＋空白での強制決定は規則側に新しく作る。`refresh` の英単語処理は typo 補正（範囲外）と絡み合っているので、関数ごと流用するより判定関数だけを呼ぶ方が切り出しやすい。

## Finding: 入力ログ — 打鍵・確定・選び直しを記録する仕組みは sweet-ime にない。秘匿欄の検出は fcitx5 側に流用できる判定がある

- **Claim**: sweet-ime の手元の記録は、学習履歴（`paths::history_file`→`UserHistory`）、ユーザー辞書、変換の報告（`reports.rs`、読みと望む表記を Mozc の evaluation.tsv 形式で保存し、設定アプリから GitHub issue に送る）だけで、打鍵列のログはない。`engine.cpp` の `allowCloud` は `CapabilityFlag::Password` と `CapabilityFlag::Sensitive` を見て判定しているが、使い道は simeji の通信の可否だけ。`Session.private`（学習しない）はあるが、fcitx5 側からは設定されていない（`crates/fcitx5` に `private` の代入がない）。tacitype の `prep` は文章のテキストファイルを入力にし、文分割・Sudachi で正解文節（surface・reading・keys）を作る。
- **Source**: SI/crates/engine/src/paths.rs:129-152；SI/crates/engine/src/reports.rs:1-30；SI/crates/fcitx5/cpp/engine.cpp（`allowCloud`）；SI/crates/engine/src/session.rs（`pub private: bool`）；`grep -rn private SI/crates/fcitx5`；TT/src/corpus/mod.rs:1-40
- **Confidence**: high
- **Why it matters here**: 入力ログは全部新しく作る（記録先・停止の設定・形式・tacitype 形式への変換）。パスワード欄の除外は `allowCloud` と同じフラグ判定で始められる（十分かは domain 次元）。確定した文字列をテキストとして書き出せば `prep` にそのまま渡せる形になり、打鍵列は `eval` 側の比較材料として別に持つ設計が考えられる（推論）。

## Finding: 規則の調整 — 閾値・保留数の設定の口は tacitype にあり、sweet-ime の設定ファイルの形式は使えるが項目は新しく足す

- **Claim**: tacitype の `SimConfig`（`TT/src/sim/config.rs`、`Decision`・`Conditions`・`Rule`・`RightReading`）と `config/default.toml` が閾値 3.0・hold 3 などを持つ。sweet-ime の `Options::parse`（`SI/crates/engine/src/session/options.rs`）は `$XDG_CONFIG_HOME/sweet-ime/config.txt` の `key = value` を読み、未知のキーを無視し、fcitx5 側は `settings_stamp` で変更を検出して再読込する。sweet-ime の Options に閾値・保留数の項目はない。
- **Source**: TT/src/sim/config.rs:14-149；SI/crates/engine/src/session/options.rs:1-130；SI/crates/fcitx5/src/lib.rs（`settings_stamp`・`reload_settings_if_changed`）
- **Confidence**: high
- **Why it matters here**: 「設定で待つ側に寄せる」は、設定ファイルの再読込の仕組みを流用し、tacitype の規則の設定項目を IME 側の設定に足せば満たせる。設定画面は範囲外なので、テキストの設定ファイルだけで足りる。

## Finding: 秘匿・通信 — sweet-ime には外部コマンドで通信する箇所が engine と settings にあり、tacitype の秘匿検査はそのままでは sekkai に当てはまらない

- **Claim**: `SI/crates/engine/src/simeji.rs` は `https://cloud.simeji.me/...` に `curl` を `Command::new` で起動して顔文字を取りに行き（`Options.simeji_cloud`、既定 false）、`Session::request_simeji` と fcitx5 の `process_key`・`apply_live` から呼ばれる。`SI/crates/settings/src/update.rs` は GitHub の更新確認に curl を使う。`reports.rs` は issue の URL を持つ。tacitype の `scripts/check-privacy.sh` 検査 3 は `src/` に `Session` と `simeji` の語があるだけで落ち、検査 5 は依存ソースの外部コマンド箇所を `privacy-allowlist.tsv` と完全一致で照合する。
- **Source**: SI/crates/engine/src/simeji.rs:1-64；SI/crates/engine/src/session/options.rs（`simeji_cloud`・`update_check`）；SI/crates/fcitx5/src/lib.rs（`process_key` の `cloud_reading`・`request_simeji`）；SI/crates/settings/src/update.rs:3, 69；TT/scripts/check-privacy.sh:1-40
- **Confidence**: high
- **Why it matters here**: 成功条件 6（実行コードが通信しない）のために、sekkai では simeji.rs とその呼び出し・settings の更新確認を削除し、sekkai 用の秘匿検査（検査 3 の語の規則を sekkai の構成に合わせる）を新しく用意する必要がある。Session を残すと tacitype の検査 3 の規則とは両立しない。

## Finding: 範囲外 — 他環境・配布・設定画面・打ち間違い補正・学習の部分は、クレート単位で外せるものと engine の中に絡んでいるものに分かれる

- **Claim**: クレート単位で外せるもの: `crates/tsf`・`crates/tsf-shim`（Windows TSF）、`crates/macos` と `macos/`、`crates/android` と `android/`、`crates/installer`（GUI インストーラー）、`crates/settings`（eframe の設定アプリ、約 5700 行）と `crates/ui`（eframe 共有）、`scripts/*.ps1`・`scripts/package-linux.sh`、`.github/workflows/{windows,macos,release-eligibility}.yml`。任意で外せるもの: `cpp/ui.cpp`（`sweetui`、テーマ・アニメーション・`gaming_mode`、classicui で代替できる）、`sweet_ui_load_theme`。engine の中に絡んでいるもの: `typo.rs`（385 行）と `refresh` 内の `live_typo`・`typo_suggestion`、`learning.rs`（271 行）と `commit_conversion`・`learn_selected_typo` の `conv.learn`、`user_dict.rs`、`reports.rs`・`ReportCommit`、`UndoCommit`（確定の取り消し。流れた文節の呼び戻しに当たる）、`simeji.rs`、`special.rs`・`number.rs`・`app_modes.rs`・`theme.rs`（日付・顔文字・電卓・アプリ別モード・テーマ）。`Converter` は `with_history`・`with_user_dict`・`configure(rerank, learning)` で学習と並べ替えを切れ、tacitype はすでに `configure(false, false)`・`set_english_words(false, false)` で切って使っている。
- **Source**: SI/Cargo.toml `members`；SI/crates/{settings,ui,installer,tsf,tsf-shim,android,macos}/Cargo.toml；SI/crates/engine/src/lib.rs；SI/crates/engine/src/keymap.rs:137-158, 336-345；SI/crates/engine/src/session/conversion.rs:290-311；SI/crates/engine/src/converter.rs:179-229；TT/src/engine/mod.rs:1-10
- **Confidence**: high
- **Why it matters here**: クレート単位のものは workspace と package.nix から外すだけで済む。engine 内の補正・学習・呼び戻しはセッション層に組み込まれているので、セッション層を書き直すと同時に呼ばなくなる。`Converter` の下書き（`convert`・`segment_candidates`）と `Zenz::score` は残す部分の中心で、tacitype と同じ切り方で使える。

## Finding: 差し替えの規模の見積もり — 残す・差し替える・作るの境界

- **Claim**: 残す（ほぼ無変更）: `crates/engine` の converter（`converter.rs` 391＋lattice 1162＋extras 821＋rerank 710）・`dict.rs`・`romaji.rs`・`english.rs`・`width.rs`、`crates/zenz`（`Zenz::score`・`prompt`、`ZenzReranker` は呼ばない）、`crates/dictc`、`nix/`・`flake.nix` の骨組み、`engine.cpp` の入力文脈・候補窓・preedit 出力（308 行）。差し替える: `crates/fcitx5/src/lib.rs`（426 行、`SweetContext` の中身・`converter()`・live 経路）と `ffi.rs`（350 行、関数の形はほぼ流用、区間・状態の取得を足す）、engine のセッション層（約 2350 行）、`keymap.rs` の既定表と `Key`。作る: 暗黙確定の状態機械（文節ごとの打鍵列・決定／保留・流し・強制確定・編集モード・候補表示中）、正解境界なしの `right_done`、tacitype の `Judge`/`logic` の取り込み、英日の保留規則、入力ログと変換、sekkai 用の秘匿検査。tacitype 側で使える既存コードは `src/engine`（約 790 行）と `src/sim` の規則部分（`judge_and_flush` 周辺）。
- **Source**: 上の各所見の行数（`wc -l SI/crates/fcitx5/src/*.rs SI/crates/fcitx5/cpp/* SI/crates/engine/src/*.rs SI/crates/engine/src/session/*.rs SI/crates/engine/src/converter/*.rs`、`wc -l TT/src/**/*.rs`）
- **Confidence**: medium
- **Why it matters here**: 差し替えの中心は Rust 側のセッション層と fcitx5 クレートの Rust 部分（合わせて約 3100 行の置き換え）で、C++ の frontend と変換エンジンは残せる。新しく作る部分の大きさは、tacitype の規則コードの持ち込み方（stack 次元）に左右されるので、行数の見積もりは目安にとどまる。

## Assigned questions — answers

- sweet-ime の fcitx5 addon（crates/fcitx5）と入力セッションの層の作り。どこを差し替えれば M003 の規則と設計メモの操作体系を載せられるか、差し替えの規模はどれくらいか。 → 差し替えるのは Rust 側の 2 層で、engine のセッション層（SI/crates/engine/src/session.rs と session/、約 2350 行、ライブ変換＋Space 変換＋Enter 確定の従来型）と fcitx5 クレートの Rust 部分（src/lib.rs 426 行の SweetContext・converter()・ZenzReranker 経由の live 経路、ffi.rs 350 行）を、tacitype の Judge/Engine/logic（TT/src/engine）を呼ぶ暗黙確定の状態機械に置き換える。keymap.rs の既定表と Key 列挙も書き換える（Space・Enter の意味が逆で、Ctrl+J・Ctrl+K の動作がない）。残せるのは C++ frontend の engine.cpp（308 行、preedit の Underline/HighLight 出力・候補窓・surrounding text の読み取り・フォーカス喪失時の commit・ワーカー結果の主スレッドへの受け渡し）、変換エンジン（converter・dict・romaji・english）、sweet-zenz の Zenz::score、dictc、Nix flake の骨組み。新しく作るのは文節ごとの打鍵列と決定／保留の状態、正解境界なしの right_done、編集モード、英日の保留と英単語＋空白の強制決定、入力ログ、sekkai 用の秘匿検査。範囲外として外すのは tsf・tsf-shim・macos・android・installer・settings・ui の各クレート（workspace と nix/package.nix からも外す）、任意で sweetui（cpp/ui.cpp 2115 行）、engine 内の typo・learning・user_dict・reports・UndoCommit・simeji（通信）・special など。規模は Rust 約 3100 行の置き換えが中心で、C++ の変更は小さい（各所見の出典を参照）。

## Dead ends

- `crates/fcitx5/tests/dbus_harness.py` を読んで、表示の確認に使えるかを見ようとした — 冒頭の能力フラグ（PREEDIT・FORMATTED_PREEDIT・SURROUNDING_TEXT）の定義までしか確かめていない。新しいキー動作の確認に流用できるかは未確認。
- fcitx5 側の UndoCommit の扱い — `crates/fcitx5` に `take_undo` の呼び出しがなく、アプリ側の文字を消す処理は見当たらない（TSF 側 `tsf/src/service/document.rs:175` にだけある）。どのみち流れた文節の呼び戻しの拒否で外すので、それ以上は追っていない。
- ビルド・実行による確認 — 制約（静的に読むだけ）により行っていない。行数と構造はソースの読みだけによる。
