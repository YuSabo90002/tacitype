# Synthesis

<!-- Written by the decider role (program scope). The roadmapper slices from
     this file and each milestone's planner treats Decisions as settled. -->

## Settled

- 環境 — fcitx5 だけ。IBus・macOS・Windows・Android は作らない（CHARTER Full scope: out 1 行目、Corrections C2）
- 到達点 — 作者本人の常用 IME。インストーラー・設定画面・互換設定は作らない（CHARTER Full scope: out 2 行目、C2）
- 言語と開発環境 — Rust、Nix flake の devShell（CHARTER Constraints「言語は Rust」）
- フォークの形 — GitHub のフォーク機能を使わず、sweet-ime `aff073b`（v0.8.6）のソースだけを履歴なしで取り込んだ独立リポジトリ `YuSabo90002/sekkai`（CHARTER Constraints「フォークの作り方」、Corrections C5）
- 公開範囲 — sekkai は public（CHARTER Constraints「公開範囲」、C3）
- 管理 — 計画と記録は tacitype の `.project/` に置き、sekkai はメンバーのリポジトリとして従える（CHARTER Constraints「管理」、C3）
- 上流の取り込み — 定期的な追従はせず、必要な commit だけを手で取り込み、取り込んだ commit と理由を記録する（CHARTER Constraints「上流の取り込み」、Full scope: out 最終行）
- 推論と通信 — 推論はすべてローカル。通信は依存・辞書・モデル・公開例文の取得手順に限る。入力ログは送信しない（CHARTER Constraints、Full scope: out「外部 API による推論、入力ログの送信」）
- コミット禁止物 — 入力ログ・個人コーパス・公開例文・辞書・モデル・派生物は両リポジトリでコミットしない（CHARTER Full scope: out、tacitype M001 の裁定）
- 出典表示 — sweet-ime（MIT）、Mozc OSS 辞書、SudachiDict（Apache-2.0）、zenz（CC BY-SA 4.0）の出典とライセンスを README に、sweet-ime の著作権表示を LICENSE に残す（CHARTER Constraints、Full scope: in「フォークの土台」）
- 採点 — `ZenzReranker` は使わず、`Zenz` の採点（`prompt`・`score`）だけを呼ぶ（CHARTER Full scope: out、設計メモ「変換エンジンの構成」）
- 範囲外の機能 — 打ち間違いの補正、履歴の学習、確定キーの追加・従来方式への切り替え、流れた文節の呼び戻し、流し終わった文節の書き換え（surrounding text の書き換えを含む）は作らない（CHARTER Full scope: out）
- 範囲に入る機能 — 設計メモ「操作体系」の全部と英日の判別（ローマ字として成り立たない綴りは英語、両方に読める語は保留、英単語＋空白で左を決定）（CHARTER Full scope: in、C4）
- 外れたときの方針 — 暗黙確定のまま、設定で待つ側（閾値・保留数）に寄せる（CHARTER Full scope: in「規則の調整」、C4）
- 規則 — 決定と切り離しは tacitype M003 の新規則（preedit に入力中の文節と左の入力済み 3 文節を残し、流す時点で右の入力済み文節と閾値で決める）。既定値は閾値 3.0・hold 3（CHARTER Full scope: in「入力セッションの層」、evidence-codebase.md § 流す条件の「右に入りきった正解文節の数」は正解の文節境界で数えており、IME が知り得ない情報に依存したまま）
- 左の文脈 — 流し済みの文字列（確定ログ）を左の文脈に使い、句点類・段落末・Enter で強制的に決定・切り離す（CHARTER Full scope: in、設計メモ「左の文脈」）
- tacitype の位置づけ — シミュレーターとして残し、規則を変えたら tacitype でも測る。数字が正解の文節境界で数える近似であることを明記し続ける（CHARTER Constraints）
- 速度の目安 — 再評価 p95 50 ms は所見として扱い、止める条件にしない（CHARTER Constraints、LESSONS.md 002 行）
- 文書監査の裁定 — tacitype DOCS-AUDIT #10 fix-doc（planned: no）、#18〜#24 accept-drift（CHARTER Constraints、Corrections C6）
- 設計の出典 — 設計メモを出典とし、「作るものは検証用のオフラインシミュレーターだけ」の一文はこのプログラムで置き換える（CHARTER Constraints、Corrections C1）
- 辞書の作り方 — 辞書はリポジトリに入れず、Nix のビルドで Mozc OSS 辞書（rev 固定）と SudachiDict raw（sha256 固定）から `sweet-dictc` で `system.dict` を作る、sweet-ime の既存の経路をそのまま使う（evidence-stack.md § ビルドは CMake が cargo で静的ライブラリを作って addon に静的リンクし、Nix はワークスペース全体と辞書をまとめて作る）
- 変換エンジン — sweet-engine の converter・dict・romaji・english と sweet-zenz の `Zenz::score`、`sweet-dictc` はほぼ無変更で残し、`Converter` は tacitype と同じ `configure(false, false)`・`set_english_words(false, false)` で使う（evidence-capability-map.md § 差し替えの規模の見積もり — 残す・差し替える・作るの境界）

## Decisions

### 入力セッションの作り方

- **Decision**: sweet-ime の `sweet_engine::Session`（session.rs と session/、約 2,350 行）は改造せず、新しい暗黙確定の状態機械（文節ごとの打鍵列・決定済み／保留中・左からの流し・候補表示中・編集モード・強制確定）を書き起こし、`SweetContext.session` をそれに置き換える。継ぎ目の形（`handle`・`preedit`・`candidates`・`take_commit`・`commit_all`・`reset`・`select_candidate`・`set_left_context`・`is_active`）と C ABI（`cpp/sweet_ime.h` の関数群）・C++ の前面（engine.cpp）は保ち、足すのは区間の種類（決定済み・保留中・候補対象）と Ctrl+J・Ctrl+K などの新しい `Key` だけにする。重い判定は既存の作業スレッド＋通知＋主ループへの再投入（`LiveConversionWorker`・`onLiveReady`・`EventDispatcher::schedule`）に載せ替え、仕事の中身を `ZenzReranker` 経由の精緻化から規則の判定に替え、読みが変わっていれば結果を捨てる。旧 Session と `engine/tests/session.rs`（1,914 行）は削除し、新しい状態機械のテストを書く。fcitx5 の addon 名・入力メソッド名・設定とデータの置き場は `sekkai` に改め、sweet-ime と並べて入れても衝突しないようにする。C ABI の関数名の接頭辞 `sweet_` は上流からの手での取り込みを楽にするため残す
- **Runner-up**: 既存の Session に文節ごとの確定状態を足して改造する案 — Composing／Converting の 2 状態と `commit_all` の全確定が前提で一部だけ流す口がなく、Space 変換・Enter 確定の意味が設計メモと逆で、打ち間違いの補正・学習・simeji の通信が組み込まれているため、改造すると既存の前提と全面的に衝突する
- **Evidence**: evidence-stack.md § 差し替えの継ぎ目は `sweet_engine::Session` で、その層は約 2,350 行、`SweetContext` がそれを 1 つ持つだけ; evidence-stack.md § 現行の Session は「打つ→Space で変換→Enter で全部確定」の方式で、左から一部だけ流す口がない; evidence-stack.md § Dead ends（Session の改造の手がかりなし）; evidence-stack.md § 重い判定を主スレッドの外で回す仕組み（作業スレッド＋通知＋主ループへの再投入）がすでにある; evidence-capability-map.md § 入力セッションの層 — sweet-ime の Session は「ライブ変換＋Space で変換＋Enter で確定」の従来型で、M003 の暗黙確定の状態機械は存在しない; evidence-capability-map.md § 表示 — 編集モードのローマ字表示に要る「文節ごとの打鍵列」は sweet-ime にない
- **Confidence**: high

### M003 の規則の中心を tacitype と sekkai で共有する方法

- **Decision**: sekkai のワークスペースに共有のクレート（仮名 `sekkai-rule`）を置き、tacitype はそれを git の rev 固定で依存する。中身は tacitype `src/engine`（`Judge`・`Engine`・`logic`、約 790 行）と、`judge_and_flush` から切り出した規則の中心（判定条件の評価と左からの流し）で、「右の入力済み文節の数」と資産の置き場は呼び出し側から受け取る形にする。正解境界での数え方（`SentenceState`・`gold_done`・`KeyFeed`・記録の `Track` など）は tacitype の `src/sim` に残し、tacitype はこの数え方を渡して M001〜M003 の互換（fixture のバイト一致、`--rule m002`）を保つ。tacitype の `sweet-engine`・`sweet-zenz` の出どころは sweet-ime から sekkai に移り、同じ rev を固定する。入力ログの記録の型（serde）も同じクレートに置き、sekkai が書き、tacitype が読む
- **Runner-up**: 規則を sekkai に写して IME 向けに書き直す案（コピー） — tacitype の依存・秘匿検査・fixture は変わらないが、同じ規則が 2 箇所にあり一致を確かめる仕組みがなく、憲章の「規則を変えたら tacitype でも測る」「入力ログを tacitype で測り直して決める」を手で保つ運用になる。三案目の「sekkai が tacitype に依存する」は、sudachi（dlopen を含む）・plotters・clap を IME に持ち込み、git 側と path 側で別の sweet-engine になって `[patch]` と Nix の `outputHashes` の保守が要るため最も劣る
- **Evidence**: evidence-stack.md § tacitype の `src/engine`（判定）は正解の文節に依存せず、`Judge` という狭い口で切り出せる; evidence-stack.md § M003 の規則（`judge_and_flush`）は正解の文節と文単位の一括処理に結びついており、そのままでは IME に持ち込めない; evidence-stack.md § 「共通のクレート」を sekkai に置くと、tacitype の依存の出どころが sweet-ime から sekkai に移る; evidence-stack.md § 「sekkai 側に移す」（コピー）は依存の結合がいちばん弱いが、規則の二重管理になる; evidence-stack.md § 「tacitype から依存する」と、sekkai 側の sweet-engine と tacitype 側の sweet-engine が別の出どころの同名 crate になる; evidence-capability-map.md § 入力セッションの層 — 規則の判定部品は tacitype にあり、IME が知り得ない正解境界に結びついているのは `SentenceState` だけ; CHARTER Constraints「規則を変えたら tacitype でも測る」; CHARTER Corrections C2（「競合の製品をライブラリ利用するのも心象がアレ」— 依存先が自前の sekkai に移る点が合う）
- **Confidence**: medium

### 正解の境界なしに「右の入力済み文節」を数える方法と、その測定

- **Decision**: IME の既定の数え方は「流す候補より右のエンジン文節のうち、いちばん右（入力中）を除いた数」（`eng`）とし、閾値と同じく設定で変えられる「区切りの安定 K」（同じ区切りで K 回以上の判定を生き延びた文節だけを数える、既定 K=1 で無効）を待つ側のつまみとして足す。いちばん右を入力済みに数える案（`engall`）と、かな数・打鍵数で数える案は採らない。測定は、共有クレートへの切り出しと同じマイルストーンで tacitype の `sim`・`eval` に数え方の選択（既定は互換のため正解境界の `gold`）を足し、Tatoeba 全文の主設定で `eng` と `stable:3` を 1 本ずつ（約 31 分×2）走らせ、既存の `gold` の 5.57 % と並べる。`eng` の誤確定率の Wilson 95 % 区間が `gold` と重なれば `eng` を既定に確定し、`eng` が明らかに悪く `stable:3` が重なれば K=3 を既定にする。どちらも悪ければ hold を 4 にした `eng` を 1 本足して決め、それでも外れれば NEEDS-USER にする。測定は使い捨ての作業ツリーで行い、本文は引用しない。正解境界の数え方が隠す楽観分は 7.3 % ではなく、入力中を除いた定義で 74.4 %・位置ずれ 20.9 %（samples）として文書の注記を直す
- **Runner-up**: 区切りの安定（`stable:3`）を最初から既定にする案 — samples では正解と食い違う流しが 16/85 に減るが、早期確定と確定遅れが悪化し、誤確定率は samples の件数（1〜6 件）では `eng` と区別できない。より単純な `eng` を出発点にし、全文の測定で差が出たときだけ K を上げる
- **Evidence**: evidence-pitfalls.md § エンジンの文節で数えても、正解境界の数え方の上限にも下限にもならない; evidence-pitfalls.md § samples では数え方を変えると早期確定数は 65〜198 と大きく動くが、誤確定は 1〜6 件で区別がつかない; evidence-pitfalls.md § いちばん右のエンジン文節を「入力済み」に数えると、流しの 96 % が正解では右に 3 文節そろわないまま流れる; evidence-pitfalls.md § 区切りの安定（判定回数）を条件に足すと、正解と食い違う流しは減るが早期確定も減る; evidence-pitfalls.md § 右の読みの長さ（かな数）で数えると K に強く依存し、文節の数とは無関係な条件になる; evidence-pitfalls.md § 正解境界での数え方が隠している楽観分は、流しの約 2 割の位置ずれと約 7 割の右の文節不足に及ぶ; evidence-codebase.md § 新規則の誤確定率は 5.57 % で M002 規則より下がったが、文節単位の 2.84 % より高く、0.5 % 目標からは遠い
- **Confidence**: low

### 表示（Hyprland の input-method-v2 の制約の下で）

- **Decision**: 状態は preedit の文字列そのもので表す（決定済みは漢字かな交じり、保留中はひらがな、編集モードはカーソルのある文節だけローマ字）。全区間に `Underline` を付け、候補表示中の対象（常に先頭の文節）だけを一つの連続した `HighLight` 区間にし、そのとき preedit のカーソルをその区間の先頭に置く（input-method-v2 で強調が届く唯一の条件）。下線の区別と強調が効くのは XIM と fcitx の GTK・Qt IM モジュールの経路だけで、Hyprland の input-method-v2 では文字列とカーソル範囲しか届かないことを前提にし、範囲と候補は必ず候補窓に出す。候補窓は fcitx5 の `CommonCandidateList`（classicui、Hyprland では input popup surface）で出し、`setAuxDown` に範囲を出す。sweet-ime 独自の `sweetui`（cpp/ui.cpp）はビルドから外す。preedit に印の文字は入れない。左の文脈は自分の確定ログだけを使い、surrounding text は最初の版では左の文脈に使わず、`delete_surrounding_text` などの書き換えは一切呼ばない。表示の確認手順は、text-input-v3 のアプリ（GTK4・Qt 6・Firefox）、text-input-v1 のアプリ（Chromium）、IM モジュールのアプリ、XIM のアプリに分けて書く
- **Runner-up**: sweet-ime の現行どおり surrounding text のカーソル前を左の文脈に使い、`sweetui` の独自の候補窓を残す案 — surrounding text は任意の機能で、XIM にはなく、Qt は秘匿欄で送らず、preedit を除いた 4000 バイトまでなので確定ログより不確か。`sweetui` はテーマ・アニメーションなど設定画面と結びついた部品で、classicui が Hyprland の popup surface で同じ役を果たす
- **Evidence**: evidence-domain.md § input-method-v2 の経路では下線の指定は届かず、強調は「連続した一区間で、カーソルがその先頭にあるとき」だけ届く; evidence-domain.md § text-input-v3 の version 2 には preedit_hint があるが、Hyprland も input-method-v2 もそれを使っていない; evidence-domain.md § GTK4 のネイティブ Wayland 入力は、書式ヒントがないとき preedit 全体に一本の下線を引き、cursor_end を使わない; evidence-domain.md § Hyprland は text-input-v1 のクライアントに、preedit 全体を一つの HIGHLIGHT として渡す; evidence-domain.md § X11 と IM モジュールの経路では、区間ごとの下線と強調が届く; evidence-domain.md § 候補窓は Wayland でも出せるが、位置を決めるのは compositor と text-input のカーソル矩形; evidence-domain.md § surrounding text は読めるが、任意の機能で、preedit を除いた平文で、長さに上限がある; evidence-stack.md § C++ 側の表示は、設計メモの「下線と一区間の強調」をすでに出せる形になっている; evidence-capability-map.md § 表示 — fcitx5 側は下線と一区間の強調を出す口を持つが、エンジンの区間の種類が足りない; 設計メモ「左の文脈」（surrounding text は再開時の補助に限る、なくても動く）
- **Confidence**: high

### 入力ログの設計

- **Decision**: 置き場は `$XDG_STATE_HOME/sekkai/log/`（既定 `~/.local/state/sekkai/log/`、ディレクトリ 0700・ファイル 0600）、形式は 1 行 1 事象の JSON Lines で、日ごとのファイル `YYYY-MM-DD.jsonl`。自動削除はせず、設定 `log = off` で記録を止め、止めても既存のログには触らない（消し方を README に書く）。既定は記録する。ただし次の入力コンテキストでは記録しない: `CapabilityFlag` が `PasswordOrSensitive` を含む、`Terminal` を含む、`Disable` を含む、XIM のフロントエンド（欄の種類が伝わらないため。`log_xim = on` で記録する）、`ic->program()` が除外リスト（端末とパスワード管理ソフトの既定のリスト、設定で足せる）に当たる、`ic->program()` が分からない（`log_unknown_apps = on` で記録する）。フラグの変化（`CapabilityChangedEvent`）で記録の可否を引き直す。記録する事象は、入力コンテキストの区切り（フォーカス・Enter・移動キー・クリックによる強制確定、確定ログの無効化）、IME が受け取った打鍵（preedit に入った分だけ）、流した文節（表記・読み・打鍵・強制か否かとそのきっかけ）、候補の選び直し（前と後）、編集モードへの出入り、preedit が空のときアプリに素通りさせた BackSpace の回数（内容は残さない）。IME を通らない打鍵は記録しない。英日の判別で英語として流した語は既定で文字数だけを残す（`log_english = on` で表記を残す）。tacitype への変換は tacitype の新しいサブコマンド（仮名 `import-log`）が行い、入力コンテキストの区切りを段落の切れ目にした確定文字列のテキストをリポジトリの外に書き出し、既存の `prep`・`eval` にそのまま渡す。同時に、正解なしで数えられる代理指標（流した直後に素通りの BackSpace で消された文節の割合）をログから直接出す。最終文字列を正解にすると気づかれない誤確定が正解に混ざること、英字・数字を含む文は E5 で落ちることを、変換の出力と文書に件数とともに明記する
- **Runner-up**: ログの打鍵をそのまま tacitype の `sim` に再生する形式（打鍵列を正とする入力形式を tacitype に足す）— `sim` は正解の読みと前方一致しない打鍵列を拒み、BackSpace・編集・候補操作・英語を表せず、作者が sekkai の出力を見て打つ内容を変えるので別の設定での再生は起きなかった入力の上の測定になる。記録の既定を「止める」にする案は、憲章の「使っているときの入力ログを手元に残す」に反するので、記録してよい根拠がない場面だけを止める
- **Evidence**: evidence-pitfalls.md § tacitype の入力形式は正解文節の表記・読み・打鍵を要求し、実際の入力ログはそのどれも正解としては持たない; evidence-pitfalls.md § ログの最終文字列を正解とすると、気づかれなかった誤確定が正解に混ざり、誤確定率が楽観側に偏る; evidence-pitfalls.md § prep の文字規則は英字・数字を含む文を丸ごと落とすので、英日の判別を含む入力は評価から消える; evidence-pitfalls.md § ログの文・段落・文脈の切れ目は、フォーカス移動やアプリの切り替えで切らないと左の文脈がアプリをまたぐ; evidence-pitfalls.md § sweet-ime の fcitx5 フロントエンドは Password・Sensitive をクラウド呼び出しの判定にしか使わず、学習を止める `private` を立てない; evidence-pitfalls.md § 欄の種類の申告は任意で既定は「普通の入力」なので、申告がないことは記録してよい根拠にならない; evidence-pitfalls.md § 秘匿検査は拡張子とリポジトリの中しか見ないので、ログの置き場と名前を決めないと検査をすり抜ける; evidence-domain.md § fcitx5 はパスワード欄・秘匿欄を CapabilityFlag の Password と Sensitive で IME に伝える; evidence-domain.md § fcitx5 は既定で、パスワード欄では入力メソッドを使わずキーボード配列に切り替える; evidence-domain.md § IM モジュールとツールキットの経路によって、伝わるフラグが違う。XIM では何も伝わらない; evidence-domain.md § Wayland の input-method-v2 だけでは、どのアプリに入力しているかを知れない; evidence-capability-map.md § 入力ログ — 打鍵・確定・選び直しを記録する仕組みは sweet-ime にない。秘匿欄の検出は fcitx5 側に流用できる判定がある
- **Confidence**: medium

### 秘匿検査（sekkai の新設と tacitype の更新）

- **Decision**: sekkai には tacitype の `check-privacy.sh` を語の規則ごと流用せず、同じ 5 検査の骨組み（作業ツリー clean・追跡ファイルの拡張子・コードの語・クレート・依存ソースの許可リスト完全一致）で sekkai 用を新しく書く。追跡ファイルは `*.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log` を禁止し、`*.tsv` は上流の同梱データ（`english.tsv` など）を名指しした許可リスト以外を禁止する。コードの語は `crates/` と `cpp/` で `curl`・`simeji`・`std::net`・`TcpStream`・`UdpSocket`・HTTP クライアントのクレート名、許可リスト外の `Command::new` を禁止し、fcitx5 クレートと新しい状態機械からの `ZenzReranker`・`with_reranker`・`with_history`・`with_user_dict`・`correct_with_gain`・`UndoCommit` の参照を禁止する。ログの書き出し先が `$XDG_STATE_HOME` の下でリポジトリの外になることをテストで固定する。tacitype の検査は、検査 2 に `*.log` と `*.tsv`（`scripts/privacy-allowlist.tsv` などの名指しの許可を除く）を足し、依存の出どころが sekkai に移ったときに検査 5 の許可リストを更新する（simeji の削除で `exec_cmd 3` の行は消えるはず）。作業ツリー clean の検査は task Verify では生成物のパスに絞る（LESSONS 001）
- **Runner-up**: tacitype の `check-privacy.sh` をそのまま sekkai に写す案 — 検査 3 は `src/` に `Session`・`simeji` の語があるだけで落ちる tacitype 固有の規則で sekkai の構成に合わず、検査 2 は `.tsv`・`.log` の名前のログを見逃す
- **Evidence**: evidence-capability-map.md § 秘匿・通信 — sweet-ime には外部コマンドで通信する箇所が engine と settings にあり、tacitype の秘匿検査はそのままでは sekkai に当てはまらない; evidence-pitfalls.md § 秘匿検査は拡張子とリポジトリの中しか見ないので、ログの置き場と名前を決めないと検査をすり抜ける; evidence-codebase.md § 秘匿検査は作業ツリー clean と依存ソースの箇所数の完全一致を要求する; evidence-stack.md § 「共通のクレート」を sekkai に置くと、tacitype の依存の出どころが sweet-ime から sekkai に移る; LESSONS.md 001 行（Verify の git status を生成物に絞る）
- **Confidence**: high

### 範囲外・禁止の部分の取り外しと Nix パッケージ

- **Decision**: クレート単位で外す: `crates/tsf`・`tsf-shim`・`macos`・`android`・`installer`・`settings`・`ui` と `android/`・`macos/`・`scripts/*.ps1`・`scripts/package-linux.sh`・他環境の `.github/workflows`。workspace の members と Cargo.lock から除く。通信の経路は無条件に削除する: `engine/src/simeji.rs` とその呼び出し、ffi の `allow_cloud` 引数、`reports.rs`（issue の URL）、settings の更新確認。live 経路から `load_zenz`・`with_reranker`（`ZenzReranker`）を外す。打ち間違いの補正（`typo.rs`）・学習（`learning.rs`・`paths::with_user_data`）・利用者辞書・`UndoCommit`・アプリ別モード・テーマは、旧 Session の削除で呼び出し元がなくなるので、ほかから参照されない葉のモジュールは削除し、`Converter` が型として参照していて外せないものは呼び出しのないまま残して秘匿検査で参照を禁止する。`crates/zenz` の `ZenzReranker` のソースは上流との差分を小さくするため残し、参照だけを禁止する。Nix: `nix/package.nix` から `sweet-settings` のビルドと `--write-fcitx-themes`、`SWEET_IME_CURL` と curl の `wrapProgram`、`sweetui` を外し、CMakeLists.txt の `SWEET_SETTINGS` とテーマ関係を外す。出力の addon・入力メソッド・データの置き場は `sekkai` の名前にする。`flake.nix` の `packages.default` と devShell の骨組み、辞書のビルドは残す
- **Runner-up**: 範囲外のクレートや engine のモジュールを残してビルドから外すだけにする案 — 上流との差分は小さいが、通信するコードが追跡ファイルに残ると「実行コードが通信しない」（SC6）を検査で示しにくく、Windows・Android・macOS 向けの依存が Cargo.lock と Nix の `importCargoLock` に残る
- **Evidence**: evidence-capability-map.md § 範囲外 — 他環境・配布・設定画面・打ち間違い補正・学習の部分は、クレート単位で外せるものと engine の中に絡んでいるものに分かれる; evidence-capability-map.md § 土台の項目 — Nix flake と fcitx5 addon のビルド経路はそのまま使えるが、パッケージが settings アプリと curl に依存している; evidence-stack.md § 現行の入力セッションと fcitx5 の前面には、憲章で禁じた機能が組み込まれている; evidence-stack.md § ビルドは CMake が cargo で静的ライブラリを作って addon に静的リンクし、Nix はワークスペース全体と辞書をまとめて作る; evidence-capability-map.md § 入力セッションの層 — 非同期の再評価と通知の骨組みは fcitx5 側に既にあるが、中身は使用禁止の `ZenzReranker` 経由
- **Confidence**: medium

### sekkai リポジトリの立ち上げとメンバー登録

- **Decision**: 最初のコミットを取り込みそのものにするため、`members.py add --create`（`gh repo create --add-readme` で README の初期コミットを作る）は使わない。最初のマイルストーンの build より前の区切りで、ユーザーの承認を得てから、`gh repo create YuSabo90002/sekkai --public`（README なし）で空のリポジトリを作り、sweet-ime の `aff073b` の tree を履歴なしで書き出した（`git archive` 相当）ものを `main` の単独の最初のコミットにして push する。そのコミットの本文に取り込み元の URL（`https://github.com/frost-1256/sweet-ime`）と完全な commit SHA と版（v0.8.6）を記録し、取り込みの検証として最初のコミットの tree の SHA が上流 `aff073b` の tree の SHA と一致することを確かめる。LICENSE は上流の MIT の著作権表示を残したまま、README の書き換え（出典表示・sekkai の説明）と範囲外の取り外しは最初のマイルストーンの task で bound branch に載せる。登録は既存リポジトリとして `members.py add`（`origin/HEAD` の `main` を `Default branch` として記録、Integration は tacitype と同じ `direct`）で行い、そのあとの変更は通常の build・ship の経路でだけ `main` に入る
- **Runner-up**: `members.py add --create YuSabo90002/sekkai --visibility public` で作る案 — 手順は一つで済むが、GitHub が作る README の初期コミットが最初のコミットになり、憲章の「最初のコミットに取り込み元のリポジトリと commit を記録する」を満たさない
- **Evidence**: CHARTER Full scope: in「フォークの土台」（最初のコミットに取り込み元を記録）; CHARTER Constraints「フォークの作り方」と Corrections C5; members.py の `add --create`（`gh repo create ... --add-readme`）と `add`（既存のリポジトリを任意の既定ブランチで登録、build・ship 中は変更不可）; evidence-capability-map.md § 土台の項目 — Nix flake と fcitx5 addon のビルド経路はそのまま使えるが、パッケージが settings アプリと curl に依存している（`SI/LICENSE` と `assets/licenses/` がすでにある）; evidence-stack.md § 「sekkai 側に移す」（コピー）は依存の結合がいちばん弱いが、規則の二重管理になる（tacitype・sweet-ime ともに MIT）
- **Confidence**: medium

### sweet-zenz の左の文脈 40 文字の制限

- **Decision**: 最初の版では `MAX_CONTEXT_CHARS = 40` を変えない。tacitype の M001〜M003 の全測定がこの値の上にあり、変えると共有クレート経由で tacitype の測定値と fixture が動き、文節が流れるたびに接頭辞の KV キャッシュが外れる幅も変わる。変えるのは、本人のログを tacitype で測り直す段階で長さを振った測定が効果を示したときだけにし、そのときは憲章どおり差分と理由を sekkai に記録し、tacitype でも測る
- **Runner-up**: フォークで制限を広げる（文頭・段落の切れ目まで）案 — 設計の「左は文頭から推論に使う」に近いが、効果は一度も測られておらず、再評価の時間（p95 42 ms、21 かな以上で 78 ms）が伸びる方向で、規則の中心の移行と同時に変えると数え方の変更との切り分けができなくなる
- **Evidence**: evidence-codebase.md § 左の文脈は sweet-zenz で直近 40 文字に切られ、sweet-ime は固定・非フォークのまま; evidence-capability-map.md § 入力セッションの層 — 左の文脈を渡す口と 40 文字の切り詰めの位置; evidence-stack.md § 「共通のクレート」を sekkai に置くと、tacitype の依存の出どころが sweet-ime から sekkai に移る（40 文字を変えると tacitype の測定値も動く）; 設計メモ「変換エンジンの構成」（キャッシュの制約）; CHARTER Constraints（40 文字の制限は変えてよいが差分と理由を記録）
- **Confidence**: medium

### 規則の設定と zenz のモデルの大きさ

- **Decision**: 設定はテキストの設定ファイル `$XDG_CONFIG_HOME/sekkai/config.txt`（sweet-ime の `Options::parse` の `key = value` と `settings_stamp` による再読込を流用）に、tacitype の `SimConfig` の項目（閾値・hold・保留条件・読点の扱い）と、数え方の安定 K、入力ログの項目（`log`・`log_xim`・`log_unknown_apps`・`log_english`・除外アプリ）を足す。既定値は tacitype の既定（閾値 3.0・hold 3）。設定画面は作らない。zenz のモデルは既定を xsmall（tacitype の主設定と同じで、速度の所見もこれで取っている）とし、small は設定で選べる
- **Runner-up**: tacitype の `config/default.toml`（TOML）を IME にもそのまま読ませる案 — 形式は揃うが、sweet-ime の再読込の仕組みと既存の設定ファイルの扱いを捨てることになり、IME 側の項目（ログ・除外アプリ）は tacitype に無関係
- **Evidence**: evidence-capability-map.md § 規則の調整 — 閾値・保留数の設定の口は tacitype にあり、sweet-ime の設定ファイルの形式は使えるが項目は新しく足す; evidence-codebase.md § 時間の比較は負荷が揃っておらず、規則間の速度差は言えない（xsmall で p95 42.38 ms）; evidence-pitfalls.md § 区切りの安定（判定回数）を条件に足すと、正解と食い違う流しは減るが早期確定も減る
- **Confidence**: medium

### 英日の判別の置き場と測り方

- **Decision**: 英日の判別は sekkai の状態機械の側に置き、sweet-engine の `english` モジュールの判定関数（`covers_letters`・`is_known_word`・`split_words`）だけを呼ぶ。`refresh` の英単語処理は打ち間違いの補正と絡むので流用しない。ローマ字として成り立たない綴りは英語として流し、ローマ字としても既知の英単語としても成り立つ語は保留中の文節として右の文脈を待ち、明らかな英単語＋空白で左の保留を決定して英単語を猶予なしで流す。確認は単体テストと手順を書いた確認（SC4）で行い、tacitype の `prep`・`sim` に英語の経路を足すことはこのプログラムの必須にしない
- **Runner-up**: 英日の判別を共有クレートに入れて tacitype で測る案 — tacitype の prep は英字・数字を含む文を E5 で丸ごと落とし、sim も英語の打鍵を表せないので、測るには入力形式と sim の両方に新しい経路が要り、憲章の成功基準（SC4 は IME 上で働くこと）を超える
- **Evidence**: evidence-capability-map.md § 英日の判別 — 判別の材料は engine の english モジュールにあり、「保留して右の文脈を待つ」と「英単語＋空白で左を決定」は新しく作る; evidence-pitfalls.md § prep の文字規則は英字・数字を含む文を丸ごと落とすので、英日の判別を含む入力は評価から消える; CHARTER Program success criteria 4
- **Confidence**: medium

## For the planner

- **Wave-1 blockers**: (1) 新しい状態機械を `SweetContext.session` に差し込み、Nix flake から `sekkai` の addon をビルドして作者の Hyprland で有効にでき、作業スレッドの判定結果が主ループに戻って preedit が更新されること（非同期の判定の載せ替えが流用できるかは推論、evidence-stack.md の confidence medium）。(2) 正解境界なしの数え方 `eng`（confidence low）で、tacitype の Tatoeba 全文の `eng`・`stable:3` の測定（約 31 分×2）— 共有クレートへの切り出しと同じマイルストーンの最初の wave に置く。(3) `ic->program()` が Hyprland の input-method-v2 で入るか（evidence-domain.md confidence medium）— 入力ログのマイルストーンの wave 1 で確かめ、入らなければ `log_unknown_apps` の既定で記録が止まることを受け入れるかを判断する。(4) zenz のモデルを、コミットせずに導入済みの addon からどう読ませるか（Nix の固定ハッシュの取得か、sha256 固定の取得手順か）— 最初のマイルストーンの wave 1
- **Walking skeleton**: sekkai の最初の取り込みコミット（tree が `aff073b` と一致）→ 他環境・設定画面・通信の取り外しと `sekkai` への改名 → `nix build` で fcitx5 addon → 共有クレートに移した `Judge`・`Engine`・規則の中心（数え方 `eng` を渡す）→ 最小の状態機械: ローマ字の打鍵が末尾に入り、決定済みは漢字かな交じり・保留中はひらがなで preedit に出て、閾値に届き右に入力済み 3 文節がそろった文節から左から流れる。Space は空白、Enter は全部流して改行、句点で保留を全部決定、フォーカス移動で全部流す。BackSpace は末尾の一打鍵を消すだけ（編集モード・候補表示中は後のマイルストーン）。確認は Hyprland 上の text-input-v3 のアプリ 1 つと X11 のアプリ 1 つで、変換キーも確定キーも押さずに一文を入れる手順
- **Pitfalls → tasks**: 秘匿欄の申告がないことを記録の根拠にしない（PasswordOrSensitive・Terminal・Disable・XIM・除外アプリ・不明なアプリで止め、素通りの打鍵と英語の表記は残さない）→ 入力ログを書く task と、そのゲートの単体テスト; tacitype の検査 2 は `.tsv`・`.log` のログを見逃し、検査 3 は sekkai に使えない → sekkai の秘匿検査を新設する task と、tacitype の検査 2・検査 5 を更新する task（依存の出どころを sekkai に移す task と同じ wave）; 検査 1 の作業ツリー clean は task Verify で生成物に絞る（LESSONS 001）→ 秘匿検査を Verify に使うすべての task; 正解境界の数え方の楽観分は 7.3 % ではなく 74.4 %・位置ずれ 20.9 % → tacitype の文書の注記を直す task（数え方の測定と同じマイルストーン）; いちばん右（入力中）のエンジン文節を数えに入れない → 規則の中心の数え方を実装する task のテストで `engall` との違いを固定する; 判定は非同期なので「判定回数」は IME では打鍵数と一致しない → 区切りの安定 K は主ループに反映された判定の回数で数えることを状態機械の task の受け入れ条件に書く; Hyprland の input-method-v2 では下線の区別も複数区間の強調も届かず、強調はカーソルが区間の先頭にあるときだけ → 表示の task は文字種で状態を表し、候補表示中はカーソルを対象の先頭に置き、範囲は候補窓に必ず出し、確認手順を v3・v1・IM モジュール・XIM の経路に分ける; preedit は 4000 バイトを超えると送られない → 保留が句点まで延びる長い文の手順を表示の確認に入れる; ログの最終文字列を正解にすると誤確定が楽観側に偏り、英字を含む文は E5 で落ちる → `import-log` の task は代理指標（流した直後に消された文節の割合）と除外件数を出し、文書に偏りを書く; ログはフォーカス・Enter・移動キーで区切らないと左の文脈がアプリをまたぐ → 入力ログの事象にコンテキストの区切りを入れ、変換で段落の切れ目にする task; 互換は fixture のバイト一致で固定されている → 共有クレートへの切り出しの task の Verify は `--rule m002` の fixture 一致と M003 の samples の値の一致を必ず走らせる; INTENT の目安を止める条件にしない（LESSONS 002）→ 速度の所見を扱うすべての task; 仕様の出典番号は `M00N SCn` の接頭辞で区別する（evidence-codebase.md）→ 全 task; 旧 Session のテスト（1,914 行）は引き継げない → 状態機械の task は設計メモの操作体系の表を一行ずつテストにする
- **Milestone slicing hints**: 依存の順は「sekkai の立ち上げと骨組み」→「規則の中心の共有と数え方の測定」→「操作体系と表示」→「英日の判別」→「入力ログと秘匿検査」→「本人のログでの規則の調整」。いちばん危険なのは IME の中で暗黙確定が実際に回るか（非同期の判定・Hyprland での見え方）と、正解境界なしの数え方の質なので、最初の 2 つを先にする。最初のマイルストーンは上の Walking skeleton（立ち上げ・取り外し・Nix・共有クレートへの最小の切り出し・最小の状態機械）で、共有クレートは sekkai 側に作り、tacitype の依存の切り替えと Tatoeba の測定は次のマイルストーンにしてよい（tacitype の fixture 一致の確認が sekkai の骨組みを止めないように）。tacitype の DOCS-AUDIT #10 fix-doc（planned: no）は tacitype を触る 2 番目のマイルストーンで取り込める。操作体系（候補表示中・編集モード・強制確定）と表示（候補窓・区間の種類）は同じ状態機械を触るので一つのマイルストーンにまとめる。入力ログは本人のコーパスを貯める時間が要るので、日常に使える段階（操作体系と英日の判別の後）になったらすぐ入れ、規則の調整は十分なログが貯まった後の最後に置く。英日の判別は日常の使用に要るので入力ログより前に置く。各マイルストーンは sekkai と tacitype のどちらを触るかを明示し、両方を触るマイルストーンは秘匿検査を両方で通す

## User rulings

- None

## Still unknown

- 正解境界なしの数え方（`eng`・`stable:K`）が Tatoeba 全文で正解境界の数え方とどれだけ違うか — wave-1 spike（規則の中心の共有と数え方の測定のマイルストーン、`eng`・`stable:3` の 2 本、外れたら hold 4、それでも外れたら NEEDS-USER）
- 作業スレッドの判定と主ループへの反映の経路が、規則の判定（流す・決定）にそのまま流用できるか — wave-1 spike（最初のマイルストーン）
- zenz のモデルを、コミットせずに導入済みの addon から読ませる方法（Nix の固定ハッシュの取得か、sha256 固定の取得手順か）と、その置き場 — wave-1 spike（最初のマイルストーン）
- Hyprland の input-method-v2 で `ic->program()` にアプリ名が入るか — wave-1 spike（入力ログのマイルストーン）。入らなければ既定ではログが残らないので、その時点で `log_unknown_apps` の既定を NEEDS-USER にする
- 作者の手元の GTK4 で、cursor_end による範囲の強調が描かれるか（main ブランチしか読んでいない） — 操作体系と表示のマイルストーンの確認手順で実機確認、accept risk（範囲は候補窓に必ず出す）
- sweet-ime の `crates/fcitx5/tests/dbus_harness.py` を、新しいキー動作の自動確認に流用できるか — 操作体系と表示のマイルストーンの wave 1 で確認、使えなければ手順を書いた確認だけにする
- `Converter` が型として参照する学習・利用者辞書のモジュールを外せるか（外せなければ呼び出しなしで残し参照を禁止） — 最初のマイルストーンの取り外しの task で決める、accept risk
- 端末の中の sudo などのパスワード入力を IME 側で検出する手段（一次資料が見つからない） — accept risk（Terminal フラグ・除外アプリ・不明なアプリで記録を止める既定で覆う）
- 半角/全角による英日の反転、前の候補に戻るキー、カタカナ語・数字・記号・全角半角の扱い、未知語の登録（設計メモ「未決事項」） — 操作体系と英日の判別のマイルストーンの define で範囲を確かめる（「案」の扱いのため NEEDS-USER の候補）
- 本人のログがどれだけ貯まれば規則の調整に足りるか — 規則の調整のマイルストーンの define で決める
- 英日の判別の正解率と、誤った言語のまま流れた率を tacitype で測るか（設計メモ「検証計画」にあるが憲章の成功基準にない） — accept risk（このプログラムでは IME 上の確認だけ。測る場合は roadmap で別のマイルストーンにする）
