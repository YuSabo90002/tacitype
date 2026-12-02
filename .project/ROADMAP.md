# Roadmap — sekkai（エンジン主導の暗黙確定型 日本語入力 IME）

<!-- Written and owned by /gsd-path-roadmap. Rolling-wave: milestone-granularity
     scope for EVERY milestone; waves and tasks are planned only for the active
     milestone. Never edit a shipped entry except its Status, Archive, and
     Integrated fields; never edit an abandoned entry at all. Lives at
     .project/ top
     level and persists across milestones; it never archives. -->

## Milestones

### M001 — commit-rule-simulator

Goal: tacitype のオフラインシミュレーターで、エンジン主導の暗黙確定（決定と切り離しの規則）を文節単位で測る（プログラム sekkai より前の単独マイルストーン。番号をブランチとアーカイブにそろえるため、出荷済みの記録として載せる）。
Depends on: []
Surfaces: tacitype の CLI（bench・prep・sim・eval・learn）
Status: shipped
Archive: .project/archive/001-commit-rule-simulator
Integrated: 28f6ad02d6d58e16c59ecafbc495253891428661

Scope: in
- archive 001 の INTENT.md のとおり

Scope: out
- archive 001 の INTENT.md のとおり

Success criteria
1. archive 001 の FINAL.md のとおり（出荷済み）

Risks
- None（出荷済み）

Open questions
- None

### M002 — keystroke-sim-public-corpus

Goal: tacitype のシミュレーターを打鍵単位にし、公開例文（Tatoeba）で規則を測る（プログラム sekkai より前の単独マイルストーン。出荷済みの記録として載せる）。
Depends on: [M001]
Surfaces: tacitype の CLI（sim・eval・learn）と評価出力、README と docs/
Status: shipped
Archive: .project/archive/002-keystroke-sim-public-corpus
Integrated: 476a1f649ed2d33d1c67a746dcf45f3bbe73a43f

Scope: in
- archive 002 の INTENT.md のとおり

Scope: out
- archive 002 の INTENT.md のとおり

Success criteria
1. archive 002 の FINAL.md のとおり（出荷済み）

Risks
- None（出荷済み）

Open questions
- None

### M003 — flush-time-decision-rule

Goal: 流す時点で決める規則（M003 の新規則）を tacitype の既定にし、公開例文で測り直す（プログラム sekkai より前の単独マイルストーン。出荷済みの記録として載せる）。
Depends on: [M002]
Surfaces: tacitype の CLI（sim・eval・learn の規則の選択）と評価出力、README と docs/
Status: shipped
Archive: .project/archive/003-flush-time-decision-rule
Integrated: ee34e31a814d5c133dec673063de1b8b3bfb0def

Scope: in
- archive 003 の INTENT.md のとおり

Scope: out
- archive 003 の INTENT.md のとおり

Success criteria
1. archive 003 の FINAL.md のとおり（出荷済み）

Risks
- None（出荷済み）

Open questions
- None

### M004 — sekkai-implicit-commit-skeleton

Goal: sweet-ime `aff073b` から履歴なしで取り込んだ `YuSabo90002/sekkai` を立ち上げ、範囲外と通信の部分を外して `sekkai` の名前で Nix flake から fcitx5 addon を入れ、M003 の規則（数え方 `eng`）の最小の状態機械で、変換キーも確定キーも押さずに Wayland と X11 のアプリへ日本語の一文を入れられるようにする。
Depends on: [M003]
Surfaces: fcitx5 の sekkai 入力メソッド（Hyprland の text-input-v3 アプリ）, fcitx5 の sekkai 入力メソッド（X11 アプリ）, sekkai の Nix flake（nix build と導入）
Status: shipped
Archive: .project/archive/004-sekkai-implicit-commit-skeleton
Integrated: d27ddb12adbcc0a6e47ba74565eef814041ebbf3

Scope: in
- リポジトリの立ち上げ: ユーザーの承認を得てから `gh repo create YuSabo90002/sekkai --public`（README なし）で空のリポジトリを作り、`aff073b` の tree を履歴なしで書き出したものを `main` の単独の最初のコミットにして push する。本文に取り込み元の URL・完全な commit SHA・版（v0.8.6）を記録する。`members.py add`（`--create` は使わない）で既存リポジトリとして登録し、Default branch `main`・Integration `direct` を記録する（SYNTHESIS「sekkai リポジトリの立ち上げとメンバー登録」）
- 出典表示: LICENSE に sweet-ime の MIT の著作権表示を残し、README に sekkai の説明と、sweet-ime（MIT）・Mozc OSS 辞書・SudachiDict（Apache-2.0）・zenz（CC BY-SA 4.0）の出典とライセンスを書く
- 範囲外と通信の取り外し: `crates/tsf`・`tsf-shim`・`macos`・`android`・`installer`・`settings`・`ui`、`android/`・`macos/`・他環境のスクリプトと workflow をクレート単位で外し、simeji・`allow_cloud`・`reports.rs`・更新確認を無条件に削除し、`sweetui` をビルドから外す。打ち間違いの補正・学習・利用者辞書・`UndoCommit` は呼び出し元をなくし、外せない型は参照を禁止して残す（SYNTHESIS「範囲外・禁止の部分の取り外しと Nix パッケージ」）
- 改名と Nix: addon 名・入力メソッド名・設定とデータの置き場を `sekkai` にして sweet-ime と並べて入れても衝突しないようにし、`nix/package.nix` から settings・curl・テーマを外す。辞書は既存の経路（Mozc OSS rev 固定・SudachiDict sha256 固定・`sweet-dictc`）で Nix のビルドが作り、zenz のモデル（既定 xsmall）はコミットせずに導入済みの addon から読ませる経路を最初に決めて作る
- 共有クレートの最小の切り出し: sekkai のワークスペースに規則の共有クレート（仮名 `sekkai-rule`）を置き、tacitype `src/engine` の `Judge`・`Engine`・`logic` と `judge_and_flush` から切り出した規則の中心（判定条件の評価と左からの流し）を移す。「右の入力済み文節の数」は呼び出し側から受け取り、IME は `eng`（流す候補より右のエンジン文節のうち、いちばん右の入力中を除いた数）を渡す。既定は閾値 3.0・hold 3
- 最小の状態機械: 旧 `sweet_engine::Session` と `engine/tests/session.rs` を削除し、文節ごとの打鍵列と決定済み・保留中の状態を持つ暗黙確定の状態機械を `SweetContext.session` に差し込む。継ぎ目の形と C ABI（接頭辞 `sweet_` は残す）と C++ の前面は保ち、重い判定は既存の作業スレッド＋通知＋主ループへの再投入に載せ替え、読みが変わっていれば結果を捨てる。`Zenz` の採点（`prompt`・`score`）だけを呼び、`Converter` は `configure(false, false)`・`set_english_words(false, false)` で使う
- 最小のキー動作と表示: ローマ字は末尾に入り、決定済みは漢字かな交じり・保留中はひらがなで、全区間に下線を付けた preedit に出す。閾値に届き右に入力済み 3 文節がそろった文節から左から流す。Space は空白、Enter は全部流して改行、句点類で保留を全部決定、フォーカス移動で全部流す、BackSpace は末尾の一打鍵を消す。左の文脈は自分の確定ログ（流し済みの文字列）だけを使い、sweet-zenz の 40 文字の制限は変えない
- sekkai の秘匿検査の新設: 作業ツリー clean・追跡ファイルの拡張子（`*.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log` 禁止、`*.tsv` は名指しの許可リストのみ）・コードの語（通信の語と HTTP クライアント、許可リスト外の `Command::new`、`ZenzReranker`・`with_reranker`・`with_history`・`with_user_dict`・`correct_with_gain`・`UndoCommit` の参照、surrounding text の書き換え）・クレート・依存ソースの許可リスト完全一致の 5 検査（SYNTHESIS「秘匿検査」）

Scope: out
- 候補表示中・編集モード・Ctrl+J・Ctrl+K・移動キーとクリックでの強制確定・候補窓 — M006
- tacitype の依存の切り替え、数え方の選択と Tatoeba での測定、設定ファイルの規則の項目と区切りの安定 K — M005
- 英日の判別 — M007
- 入力ログ — M008
- IBus・macOS・Windows・Android、インストーラー・設定画面 — 憲章の拒否
- GitHub のフォーク機能、sweet-ime の履歴の取り込み、上流への定期的な追従 — 憲章の拒否（C5）
- `ZenzReranker` の使用、打ち間違いの補正、履歴の学習、流れた文節の呼び戻し、流し終わった文節の書き換え — 憲章の拒否

Success criteria
1. ユーザーの承認の記録の後に作られた public の `YuSabo90002/sekkai` の `main` で、最初のコミットが親を持たない単独のコミットで、その本文に `https://github.com/frost-1256/sweet-ime`・`aff073b` の完全な SHA・v0.8.6 が書かれ、その tree の SHA が上流 `aff073b` の tree の SHA と一致する。sekkai は tacitype の `.project/MEMBERS.md` に Default branch `main`・Integration `direct` で登録されている。
2. sekkai の LICENSE に sweet-ime の MIT の著作権表示が残り、README に sweet-ime・Mozc OSS 辞書・SudachiDict・zenz の出典とライセンスが書かれている。辞書もモデルも追跡されていない。
3. sekkai の Nix flake から `nix build` で fcitx5 addon ができ、作者の Linux 機に導入して fcitx5 で `sekkai` の入力メソッドを有効にできる。sweet-ime と並べて入れても addon 名・入力メソッド名・設定とデータの置き場が衝突しない。zenz のモデルはコミットされずに、導入済みの addon から読まれる。
4. Hyprland 上の text-input-v3 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに日本語の一文を打つと、preedit の決定済みは漢字かな交じり・保留中はひらがなで出て、閾値に届き右に入力済み 3 文節がそろった文節から左から流れ、句点で保留が決定し、Enter で全部流れて改行が入る。preedit に印の文字は入らない。
5. X11 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに同じ一文を入れられ、フォーカスを移すと preedit が全部流れる。
6. 状態機械の単体テストが、文字が末尾に入る・Space が空白・Enter が全部流して改行・句点類で保留を全部決定・フォーカス移動で全部流す・BackSpace が末尾の一打鍵を消す、の各動作と、数え方 `eng` がいちばん右の入力中の文節を数えないこと（`engall` との違い）を固定して通る。
7. 共有クレートが sekkai のワークスペースにあり、`Judge`・`Engine`・`logic` と規則の中心を含み、「右の入力済み文節の数」を呼び出し側から受け取る口を持つ。旧 `Session` と `engine/tests/session.rs` はリポジトリにない。
8. sekkai の秘匿検査が 5 検査とも通り、範囲外のクレート・simeji・更新確認・`reports.rs` がなく、fcitx5 クレートと状態機械から禁止の参照も通信の語もないことを示す。tacitype の既存の秘匿検査も通る。

Risks
- sekkai リポジトリの作成と最初の push は、ユーザーの承認を得てからでないと実行できない。承認が得られないと立ち上げ以降のすべてが止まる
- 作業スレッドの判定と主ループへの反映の経路が規則の判定にそのまま流用できるかは推論（evidence-stack.md confidence medium）。流用できなければ非同期の載せ替えを書き起こす分だけ規模が増える
- zenz のモデルをコミットせずに導入済みの addon から読ませる方法（Nix の固定ハッシュの取得か、sha256 固定の取得手順か）が未決で、取り方によっては Nix のビルドが通信を要する
- `Converter` が型として参照する学習・利用者辞書のモジュールを外せない場合は呼び出しなしで残すので、上流との差分と秘匿検査の禁止語が増える（accept risk）
- 数え方 `eng` の質は測られていない（confidence low）。M004 の流れ方は M005 の測定で既定が変わりうる
- Hyprland の input-method-v2 では下線の区別が届かず、状態は文字種だけで伝わる（区別の確認は M006）
- 再評価の速度（p95 50 ms の目安）は所見として記録し、止める条件にしない（LESSONS 002）

Open questions
- None

### M005 — shared-rule-core-counting

Goal: tacitype が sekkai の共有クレートを rev 固定で使うように切り替えて M001〜M003 の互換を保ったまま、正解境界なしの数え方（`eng`・`stable:K`）を tacitype の Tatoeba 全文で測り、その結果で sekkai の既定の数え方と設定ファイルの規則の項目を決める。
Depends on: [M004]
Surfaces: tacitype の sim・eval コマンド, sekkai の設定ファイル config.txt
Status: shipped
Archive: .project/archive/005-shared-rule-core-counting
Integrated: b1530a0afee683b7fdb50ab35c8cab45698081f0

Scope: in
- tacitype の依存の切り替え: tacitype が sekkai の共有クレートを git の rev 固定で依存し、`sweet-engine`・`sweet-zenz` の出どころを sweet-ime から sekkai の同じ rev に移す。正解境界での数え方（`SentenceState`・`gold_done`・`KeyFeed`・`Track`）は tacitype の `src/sim` に残して共有クレートに渡す
- 互換の確認: `--rule m002` の fixture のバイト一致と、M003 の samples の値の一致を保つ
- 数え方の選択: tacitype の `sim`・`eval` に数え方の選択（既定は互換のため正解境界の `gold`、ほかに `eng` と `stable:K`）を足し、区切りの安定 K（同じ区切りで K 回以上の判定を生き延びた文節だけを数える）を共有クレートに入れる
- 数え方の測定と既定の決定: Tatoeba 全文の主設定で `eng` と `stable:3` を 1 本ずつ使い捨ての作業ツリーで走らせ、`gold` の 5.57 % と誤確定率の Wilson 95 % 区間で比べる。`eng` が重なれば `eng`、`eng` が明らかに悪く `stable:3` が重なれば K=3 を既定にし、どちらも悪ければ hold 4 の `eng` を 1 本足し、それでも外れれば NEEDS-USER にする。本文は引用しない
- sekkai の設定ファイル: `$XDG_CONFIG_HOME/sekkai/config.txt`（`key = value`。読み込みと再読込の仕組みは M004 で `settings_stamp`・`Options::parse` が消えたので、上流 e9c02ca からの手での取り込みか書き起こしかを research と decide で決める）に、閾値・hold・保留条件・読点の扱い・区切りの安定 K・zenz のモデル（既定 xsmall、small を選べる）を足し、既定値を測定の結果に合わせる。K は主ループに反映された判定の回数で数える
- 句読点の数え方: 文節を流すとき、読点「、」と句点は前の文節に付けて一緒に流し、単独の文節として右の入力済み文節の数に入れない。`gold`・`eng`・`stable:K` のどの数え方でも同じに扱い、同じ Tatoeba の測定の中でこの扱いで数える
- 文書の注記: 正解境界の数え方が隠す楽観分を 7.3 % ではなく、入力中を除いた定義で右の文節不足 74.4 %・位置ずれ 20.9 %（samples）と直し、数字が正解の文節境界で数える近似であることの明記を保つ。tacitype DOCS-AUDIT #10 fix-doc（README の文節単位の samples の eval 所要時間を実測に合わせる、planned: no）を取り込む
- tacitype の秘匿検査の更新: 検査 2 に `*.log` と `*.tsv`（`scripts/privacy-allowlist.tsv` などの名指しの許可を除く）を足し、依存の出どころが sekkai に移ったことに合わせて検査 5 の許可リストを更新する

Scope: out
- 入力ログの記録の型と `import-log` — M008
- 英日の判別を tacitype で測ること — このプログラムでは IME 上の確認だけ（SYNTHESIS「英日の判別の置き場と測り方」）
- sweet-zenz の左の文脈 40 文字の制限の変更 — M009 で効果が示されたときだけ
- 設定画面 — 憲章の拒否

Success criteria
1. tacitype の依存が sekkai の共有クレートと `sweet-engine`・`sweet-zenz` を同じ sekkai の rev に固定し、tacitype の sim・eval コマンドで `--rule m002` の fixture がバイト一致し、M003 の samples の値が切り替え前と一致する。
2. tacitype の sim・eval コマンドが数え方 `gold`・`eng`・`stable:K` を受け取り、既定が `gold` で、出力にどの数え方で数えたかが出る。
3. Tatoeba 全文の主設定での `eng` と `stable:3`（必要なら hold 4 の `eng`）の誤確定率と Wilson 95 % 区間が、`gold` の 5.57 % と並べて記録され、決めた既定の数え方とその理由が手順どおりに記録されている。外れた場合は NEEDS-USER の裁定が記録されている。
4. sekkai の設定ファイル config.txt に閾値・hold・保留条件・読点の扱い・区切りの安定 K・zenz のモデルを書くと、手順を書いた確認で、導入済みの sekkai が再読込してその値で流れ方が変わる。書かないときは測定で決めた既定値で動く。K が主ループに反映された判定の回数で数えられることを単体テストが固定する。
5. tacitype の文書が楽観分を 74.4 %・位置ずれ 20.9 % と書き、近似であることを明記し、README の文節単位の samples の eval 所要時間が実測に合っている。DOCS-AUDIT #10 の行に取り込んだ task の id が入っている。
6. tacitype の秘匿検査（`*.log`・`*.tsv` を足した検査 2 と更新した検査 5）と sekkai の秘匿検査が両方通る。
7. sekkai と tacitype の単体テストが、「、」だけの文節が右の入力済み文節の数に入らないことと、前の文節が流れたときに「、」が一緒に流れて preedit に単独で残らないことを、`gold`・`eng`・`stable:K` のそれぞれで固定して通り、成功基準 3 の測定の記録がこの扱いで数えたことを示す。

Risks
- `eng` も `stable:3` も hold 4 の `eng` も `gold` と区間が重ならなければ、既定の数え方が NEEDS-USER になり、M006 以降の流れ方が決まらない
- Tatoeba 全文の測定は 1 本約 31 分で、負荷のかかった機械では伸びる。時間は所見として扱い、止める条件にしない（LESSONS 002）
- 依存の出どころの切り替えで Cargo.lock と Nix の `outputHashes` が変わり、fixture のバイト一致が崩れると互換の確認だけで手戻りになる
- sekkai と tacitype の両方を触るので、どちらかの秘匿検査が落ちると出荷できない

Open questions
- [RESEARCH] `stable:K` の正確な定義（M004 の捨てコードの定義をそのまま仕様にするか）と、IME の「主ループに反映された判定の回数」を tacitype の「読みが伸びた打鍵ごとの判定の回数」と同じものとして扱ってよいか
- [RESEARCH] 出力にどの数え方で数えたかを出す場所と形（run.json の欄か、metrics.csv の列か）を、M001・M002 の fixture のバイト一致を崩さずにどう決めるか
- [RESEARCH] hold 4 の予備の測定に備えて `decision.hold` の範囲の検査（1..=3）を広げることを、この milestone の範囲に入れるか
- [RESEARCH] config.txt の読み込みと再読込の仕組み（M004 で消えた `settings_stamp`・`Options::parse` を上流 e9c02ca から手で取り込むか、新しく書き起こすか）
- [RESEARCH] config.txt で zenz の small を選べるようにする方法（Nix で small も導入するか、利用者が置いたモデルを探すか）
- [RESEARCH] `tacitype::engine` を sekkai の共有クレートの再公開として残すか、参照を共有クレートに書き換えるか
- [RESEARCH] 出どころを sekkai に移す範囲（Cargo.toml の 2 クレートだけか、`fetch-assets.sh` の sweet-dictc と、文書・check-docs が名指しする sweet-ime の commit も移すか）
- [RESEARCH] sekkai の変更の push を tacitype の rev 固定より前に置く順序と、オフラインの task Verify の前に sekkai の rev をネットワークで 1 回だけ取得する段階

### M006 — operation-and-display

Goal: 設計メモ「操作体系」の表の全部（普段の入力・候補表示中・編集モード・強制確定の場面）と「表示」の節（決定済みと保留中の区別・候補窓・編集モードのローマ字表示）を sekkai の状態機械に載せ、Wayland・IM モジュール・XIM の各経路で表どおりに動き、表どおりに見えるようにする。
Depends on: [M005]
Surfaces: fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ）, fcitx5 の sekkai 入力メソッド（text-input-v1 アプリ）, fcitx5 の sekkai 入力メソッド（IM モジュールのアプリ）, fcitx5 の sekkai 入力メソッド（XIM のアプリ）, fcitx5 の候補窓
Status: shipped
Archive: .project/archive/006-operation-and-display
Integrated: f2cf8d22bd381bef465b0f354d59865ff75802c9

Scope: in
- 普段の入力中: 文字は末尾、Space は空白、Enter は全部流して改行、BackSpace は末尾が読みなら一打鍵消し・末尾が変換結果ならローマ字に戻して編集モードへ・preedit が空ならアプリに渡す、Ctrl+J と変換キーで先頭の文節の候補を出す、矢印・Home・End・Tab などは全部流してからアプリに渡す
- 候補表示中（対象は常に先頭）: Ctrl+J と変換キーで次の候補、Ctrl+K と下矢印で承認して流し次の文節へ、左右で文節を縮める・伸ばす、BackSpace でローマ字に戻して編集モードへ、文字と Space で選んだ候補を承認して末尾に入る、Enter で採用して全部流して改行、Esc で選択を取り消す。候補には区切りの違う候補も混ぜる
- 編集モード中: 文字はカーソルの位置に入る、BackSpace はカーソルの左の一打鍵を消す、左右でカーソル移動し文節の端を越えると隣の文節へ移り抜けた文節を変換し直す、Enter で普段の入力に戻る（何も送らない）、Ctrl+J と変換キーで編集を終えて先頭の候補を出す、Esc で編集を取り消す、先頭を左に越えたら全部流してアプリに渡し、末尾を右に越えたら普段の入力に戻る
- 強制確定の場面: Enter、Ctrl+K で先頭を承認してその場で流す、移動キー・フォーカス移動・クリックで全部決定して流し確定ログ（左の文脈）を無効にする、読点は特別扱いせず設定で句点と同じにできる
- 表示: 状態を preedit の文字列で表し（決定済みは漢字かな交じり、保留中はひらがな、編集モードはカーソルのある文節だけローマ字）、全区間に `Underline`、候補表示中の対象だけを一つの連続した `HighLight` 区間にしてカーソルをその先頭に置く。候補窓は fcitx5 の `CommonCandidateList`（classicui）で出し、`setAuxDown` に範囲を出す。印の文字と色は使わない
- 確認の仕組み: 操作体系の表を一行ずつ状態機械の単体テストにし、`crates/fcitx5/tests/dbus_harness.py` を新しいキー動作の自動確認に流用できるかを確かめ、使えなければ手順を書いた確認だけにする。確認手順は text-input-v3（GTK4・Qt 6・Firefox）・text-input-v1（Chromium）・IM モジュール・XIM の経路に分けて書き、保留が句点まで延びる長い文（preedit 4000 バイトの上限）を含める

Scope: out
- 英日の判別と「明らかな英単語＋空白」の強制決定 — M007
- 入力ログ — M008
- 流れた文節の呼び戻し、流し終わった文節の書き換え（surrounding text の書き換えを含む） — 憲章の拒否
- 確定キーの追加、従来の確定方式への切り替え — 憲章の拒否
- 打つ前に区切りや言語を宣言する操作 — 設計メモが最後の手段として保留

Success criteria
1. 状態機械の単体テストが、設計メモ「操作体系」の普段の入力中・候補表示中・編集モード中の表と強制確定の場面の表を一行ずつ固定して通る。
2. text-input-v3 のアプリで、手順を書いた確認に沿って、普段の入力・候補表示中・編集モード・強制確定の場面の各キーが表どおりに動き、候補表示中は fcitx5 の候補窓に範囲と候補が出る。
3. text-input-v1 のアプリで、手順を書いた確認に沿って、同じ各キーが表どおりに動き、候補窓に範囲と候補が出る。
4. IM モジュールのアプリで、手順を書いた確認に沿って、決定済み（漢字かな交じり・下線）と保留中（ひらがな・下線）が区別して見え、候補表示中は先頭の文節だけが強調される。
5. XIM のアプリで、手順を書いた確認に沿って、各キーが表どおりに動き、区間ごとの下線と先頭の強調が見え、候補窓が出る。
6. fcitx5 の候補窓に、候補表示中の範囲（`setAuxDown`）と、同じ範囲の別表記と区切りの違う候補が出る。sekkai 独自の候補窓は使われていない。
7. どの経路の確認でも、編集モードではカーソルのある文節だけがローマ字で出て、preedit に印の文字も色も入らない。保留が句点まで延びる長い文でも preedit が表示される。
8. 移動キー・フォーカス移動・クリックの後、確定ログ（左の文脈）が無効になることを単体テストが固定し、sekkai の秘匿検査が surrounding text の書き換えがないことを示して通る。

Risks
- 作者の手元の GTK4 で cursor_end による範囲の強調が描かれるかは main ブランチしか読んでいない（accept risk、範囲は候補窓に必ず出す）
- `dbus_harness.py` が流用できなければ自動確認がなく、手順を書いた確認だけで操作体系の全部を確かめることになる
- 操作体系の表の「案」の行（半角/全角による英日の反転）と、設計メモ「未決事項」のキー（前の候補に戻るキー）・カタカナ語・数字・記号・全角半角の扱い・未知語の登録は、範囲に入るかが決まっていない。define で NEEDS-USER として裁定する
- 区切りの違う候補を混ぜる方法が `resize` の境界固定の再変換で足りるかは未確認で、足りなければ候補の列挙を作る規模が増える

Open questions
- None

### M007 — english-japanese-detection

Goal: 英日の判別を sekkai の状態機械に入れ、ローマ字として成り立たない英単語＋空白は英語のまま流れ、英語とも日本語とも読める語は保留され、明らかな英単語＋空白で左の保留が決定するようにする。
Depends on: [M006]
Surfaces: fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ）, fcitx5 の sekkai 入力メソッド（X11 アプリ）
Status: shipped
Archive: .project/archive/007-english-japanese-detection
Integrated: 1c7e1be64ebfa96032a7e9a418962dc203d346b5

Scope: in
- 判別の置き場: sekkai の状態機械の側に置き、sweet-engine の `english` モジュールの判定関数（`covers_letters`・`is_known_word`・`split_words`）だけを呼ぶ。`refresh` の英単語処理は打ち間違いの補正と絡むので流用しない
- ローマ字として成り立たない綴りは英語として流す
- ローマ字としても既知の英単語としても成り立つ語（made・kite など）は保留中の文節として右の文脈を待つ
- 明らかな英単語＋空白で左の保留を決定し、英単語は猶予なしで流す（設計メモ「強制的に決定・切り離す場面」）
- 確認は単体テストと手順を書いた確認で行う

Scope: out
- 英日の判別の正解率と誤った言語のまま流れた率を tacitype で測ること — このプログラムの成功基準にない（SYNTHESIS「英日の判別の置き場と測り方」、accept risk）
- 打ち間違いの補正 — 憲章の拒否
- 大文字始まりなどで打つ前に言語を宣言する操作 — 設計メモが最後の手段として保留

Success criteria
1. 単体テストが、ローマ字として成り立たない英単語が英語として流れること、両方に読める語が保留中の文節になって右の文脈で決まること、明らかな英単語＋空白で左の保留が決定し英単語が猶予なしで流れることを固定して通る。
2. text-input-v3 のアプリで、手順を書いた確認に沿って、日本語の途中に英単語＋空白を打つと英単語がそのまま英語として流れ、その左の保留が決定する。
3. X11 のアプリで、手順を書いた確認に沿って、英語とも日本語とも読める語が保留中の文節（ひらがなと英字のどちらにも確定していない状態）として残り、右の文脈を打つと決まる。
4. sekkai の秘匿検査が通り、判別の経路から打ち間違いの補正の関数（`correct_with_gain` など）が参照されていない。

Risks
- 「明らかな英単語」の線引き（SCOWL 35 の語表と同梱綴り）が日本語のローマ字と重なる語で誤判定し、日常の入力で英語が誤って流れる
- 英日の判別は tacitype で測らないので、誤りの率は IME 上の確認と M009 のログの代理指標でしか見えない
- 半角/全角による英日の反転は M006 の define の裁定しだいで、この範囲に入る可能性がある

Open questions
- None

### M008 — input-log-privacy

Goal: 打鍵・確定・選び直しの入力ログをリポジトリの外の手元にだけ、記録してはいけない場面を除いて残し、設定で止められるようにし、tacitype でログから `prep`・`eval` を走らせて指標が出るようにする。
Depends on: [M007]
Surfaces: sekkai の入力ログ置き場（XDG_STATE_HOME の sekkai/log）, sekkai の設定ファイル config.txt, tacitype の import-log・prep・eval コマンド
Status: shipped
Archive: .project/archive/008-input-log-privacy
Integrated: 3c8381131c5c7abc085390cebd88b0e264a6831d

Scope: in
- 置き場と形式: `$XDG_STATE_HOME/sekkai/log/`（既定 `~/.local/state/sekkai/log/`、ディレクトリ 0700・ファイル 0600）に 1 行 1 事象の JSON Lines を日ごとのファイルで書く。自動削除はせず、消し方を README に書く。記録の型（serde）は共有クレートに置き、sekkai が書き tacitype が読む
- 記録の可否: 既定は記録し、`log = off` で止め、止めても既存のログには触らない。`PasswordOrSensitive`・`Terminal`・`Disable` を含む入力コンテキスト、XIM のフロントエンド（`log_xim = on` で記録）、除外リスト（端末とパスワード管理ソフトの既定、設定で足せる）に当たる `InputContext::program()`、分からない `InputContext::program()`（`log_unknown_apps = on` で記録）では記録しない。`CapabilityChangedEvent` で可否を引き直す
- 記録する事象: 入力コンテキストの区切り（フォーカス・Enter・移動キー・クリックでの強制確定、確定ログの無効化）、preedit に入った打鍵、流した文節（表記・読み・打鍵・強制か否かとそのきっかけ）、候補の選び直し（前と後）、編集モードへの出入り、preedit が空のとき素通りさせた BackSpace の回数（内容は残さない）。IME を通らない打鍵は記録せず、英語として流した語は既定で文字数だけを残す（`log_english = on` で表記を残す）
- tacitype への変換: tacitype の新しいサブコマンド（仮名 `import-log`）が、入力コンテキストの区切りを段落の切れ目にした確定文字列のテキストをリポジトリの外に書き出し、既存の `prep`・`eval` にそのまま渡す。代理指標（流した直後に素通りの BackSpace で消された文節の割合）をログから直接出し、最終文字列を正解にする偏りと英字・数字を含む文が E5 で落ちる件数を出力と文書に明記する
- 秘匿検査の拡張: ログの書き出し先が `$XDG_STATE_HOME` の下でリポジトリの外になることをテストで固定し、sekkai と tacitype の両方の秘匿検査を通す
- 計画の最初に、Hyprland の input-method-v2 で `InputContext::program()` にアプリ名が入るかを確かめる

Scope: out
- 入力ログの送信、外部 API による推論 — 憲章の拒否
- 入力ログ・個人コーパス・派生物のコミット — 憲章の拒否
- ログの打鍵を tacitype の `sim` にそのまま再生する入力形式 — SYNTHESIS「入力ログの設計」の次点で採らない
- 規則の既定値の変更 — M009

Success criteria
1. 導入済みの sekkai で手順を書いた確認に沿って打つと、sekkai の入力ログ置き場に 0700 のディレクトリと 0600 の日ごとの JSON Lines ができ、区切り・打鍵・流した文節・選び直し・編集モードの出入り・素通りの BackSpace の回数が記録される。ログはどちらのリポジトリの中にもできない。
2. sekkai の設定ファイル config.txt に `log = off` を書くと、再読込の後は記録が止まり、既存のログは消えも変わりもしない。
3. パスワード欄・秘匿欄・端末・除外リストのアプリ・XIM のアプリ・アプリ名が分からない場面で打っても、手順を書いた確認と単体テストの両方で、その打鍵も表記もログに残らない。欄の種類が途中で変わると記録の可否が引き直される。
4. tacitype の import-log コマンドがログからリポジトリの外にテキストを書き出し、それを tacitype の prep・eval コマンドに渡すと指標が出る。import-log は代理指標と、E5 で落ちた件数を出力する。
5. ログの書き出し先がリポジトリの外になることをテストが固定し、sekkai と tacitype の秘匿検査が、入力ログ・辞書・モデル・派生物が追跡されていないことと実行コードが通信しないことを示して両方通る。

Risks
- Hyprland の input-method-v2 で `InputContext::program()` にアプリ名が入らなければ、既定（`log_unknown_apps` 無効）では作者の主な環境でログが残らない。その場合は `log_unknown_apps` の既定を NEEDS-USER として裁定する
- 端末の中の sudo などのパスワード入力を IME 側で検出する手段は一次資料がない（accept risk、Terminal フラグ・除外アプリ・不明なアプリで止める既定で覆う）
- ログの最終文字列を正解にすると気づかれない誤確定が正解に混ざり、誤確定率が楽観側に偏る。英字・数字を含む文は評価から消える
- sekkai と tacitype の両方を触るので、どちらかの秘匿検査が落ちると出荷できない

Open questions
- None

### M009 — rule-tuning-from-log

Goal: 貯まった本人の入力ログを tacitype で測り直し、誤確定が多ければ暗黙確定のまま設定で待つ側（閾値・保留数・区切りの安定 K）に寄せた既定値を sekkai に入れ、その判断と数字を記録する。
Depends on: [M008]
Surfaces: tacitype の import-log・prep・eval コマンド, sekkai の設定ファイル config.txt
Status: shipped
Archive: .project/archive/009-rule-tuning-from-log
Integrated: null

Scope: in
- 本人のログからの測定: `import-log`・`prep`・`eval` で本人のコーパスの指標と代理指標を出し、閾値・hold・区切りの安定 K を待つ側に振った測定を使い捨ての作業ツリーで行う。本文は引用しない
- 既定値の調整: 測定で誤確定が多ければ、暗黙確定のまま待つ側の既定値を sekkai の設定に入れ、tacitype でも同じ設定で測る。多くなければ変えない判断とその数字を記録する
- 左の文脈の長さ: sweet-zenz の 40 文字の制限は、長さを振った測定が効果を示したときだけ変え、変える場合は差分と理由を sekkai に記録し、tacitype でも測る
- 数字が正解の文節境界で数える近似であることと、ログの最終文字列を正解にする偏りを文書に明記する

Scope: out
- 確定キーの追加、従来の確定方式への切り替え — 憲章の拒否（C4）
- 履歴の学習 — 憲章の拒否
- 入力ログ・個人コーパス・派生物のコミット — 憲章の拒否

Success criteria
1. 本人の入力ログから tacitype の import-log・prep・eval コマンドで本人のコーパスの誤確定率・早期確定・確定遅れ・代理指標が出て、待つ側に振った設定ごとの数字と、近似であることの注記とともに記録されている。
2. 記録に、既定値を変えたか変えなかったかの判断とその根拠の数字があり、変えた場合は sekkai の設定ファイル config.txt の既定値がその値になり、書かないときに手順を書いた確認でその値で流れる。どの設定でも確定キーは増えていない。
3. 左の文脈の 40 文字の制限を変えた場合は sekkai に差分と理由が記録され、tacitype でも測られている。変えなかった場合はそのことが記録されている。
4. sekkai と tacitype の秘匿検査が両方通り、本人のログもその派生物も追跡されていない。

Risks
- ログが少なすぎると誤確定率の区間が広く、待つ側に寄せる判断ができない
- 本人のログは作者が sekkai の出力を見て打った入力なので、別の設定での再生は起きなかった入力の上の測定になる
- 待つ側に寄せても誤確定が目標から遠いままなら、憲章の範囲（暗黙確定のまま）では打つ手が尽きる

Open questions
- [RESEARCH] 本人の入力ログがどれだけ貯まれば、待つ側に振った設定どうしの誤確定率の差を区間の上で言えるか（必要な文数・流した文節数と、その判断の手順）
