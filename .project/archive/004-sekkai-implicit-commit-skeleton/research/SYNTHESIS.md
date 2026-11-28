# Synthesis — M001 sekkai-implicit-commit-skeleton

<!-- Milestone mode: Settled-only. Program decisions live in .project/SYNTHESIS.md; this file records which of them M001 was planned against. -->

## Settled

- 入力セッション — 旧 `sweet_engine::Session` を新しい暗黙確定の状態機械に差し替え、`SweetContext.session` の継ぎ目・C ABI（接頭辞 `sweet_`）・getter の形・C++ の前面（`engine.cpp`）を保つ。重い判定は既存の作業スレッド＋通知＋主ループへの再投入に載せ替え、読みが変わっていれば結果を捨てる。旧 `Session` とそのテストは削除する（program SYNTHESIS § 入力セッションの作り方）
- 規則の共有 — sekkai のワークスペースに共有クレート（仮名 `sekkai-rule`）を置き、`Judge`・`Engine`・`logic` と規則の中心を入れる。「右の入力済み文節の数」は呼び出し側から受け取る。tacitype の依存の切り替えは ROADMAP M002（program SYNTHESIS § M003 の規則の中心を tacitype と sekkai で共有する方法、ROADMAP M001 Scope: in）
- 数え方 — IME は `eng`（流す候補より右のエンジン文節のうち、いちばん右の入力中を除いた数）を渡す。`engall` との違いはテストで固定する。測定と既定の決定は M002（program SYNTHESIS § 正解の境界なしに「右の入力済み文節」を数える方法と、その測定、INTENT E5）
- 表示 — 状態は文字種で表す（決定済みは漢字かな交じり、保留中はひらがな）。M001 では全区間に下線を付けて preedit を出し、印の文字は入れない。候補窓と強調は M003（program SYNTHESIS § 表示、INTENT SC4）
- 左の文脈 — 自分の確定ログ（流し済みの文字列）だけを使い、surrounding text は読まず、書き換えない。sweet-zenz の 40 文字の制限は変えない（program SYNTHESIS § 表示、§ sweet-zenz の左の文脈 40 文字の制限）
- 取り外し — 他環境・インストーラー・設定画面・ui のクレートを外し、simeji・`allow_cloud`・`reports.rs`・更新確認を削除する。`sweetui` をビルドから外す。`ZenzReranker` を活きた経路から外す。打ち間違い・学習・利用者辞書・`UndoCommit` は呼び出し元をなくし、外せない型は参照を禁止して残す。`nix/package.nix` から settings・curl・テーマを外す（program SYNTHESIS § 範囲外・禁止の部分の取り外しと Nix パッケージ）
- 改名 — addon 名・入力メソッド名・設定とデータの置き場を `sekkai` にし、sweet-ime と衝突させない（ROADMAP M001 Scope: in「改名と Nix」、INTENT E3・N6）
- 秘匿検査 — sekkai に 5 検査の `scripts/check-privacy.sh` を新設する。tacitype の検査の更新は M002（program SYNTHESIS § 秘匿検査（sekkai の新設と tacitype の更新））
- 設定と既定 — 閾値 3.0・hold 3・モデル xsmall。設定ファイルの規則の項目は M002（program SYNTHESIS § 規則の設定と zenz のモデルの大きさ、ROADMAP M002）
- リポジトリ — `YuSabo90002/sekkai` はユーザーの承認（「sekkai を作成して登録」）の後に作成済み。最初のコミット `e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe` は親なしで、tree `37ff47ba54b9b2f72735555f460f06c08749ea3c` が上流 `aff073b` と一致する。`.project/MEMBERS.md` に main・direct で登録済み（program SYNTHESIS § sekkai リポジトリの立ち上げとメンバー登録、STATE Log）
- tacitype — M001 では tacitype のコードも文書も変えない。DOCS-AUDIT #10 は M002 で扱う（ユーザーの選択「入れない（M002 で直す）」）（INTENT Scope: out）
- 速度 — 再評価 p95 50 ms は所見として扱い、止める条件にしない（CHARTER Constraints、LESSONS.md 002 行）

## For the planner

- **Wave-1 blockers**:
  - (1) 次の一連が通るか。
    - 新しい状態機械を `SweetContext.session` に差し込む。
    - `nix build` で `sekkai` の addon ができ、作者の Hyprland で有効にできる。
    - 作業スレッドの判定結果が主ループに戻り、preedit が更新される（流用できるかは推論、program evidence-stack.md の confidence medium）。
  - (2) zenz のモデルを、コミットせずに導入済みの addon から読ませる経路（Nix の固定ハッシュの取得か、sha256 固定の取得手順か）。
- **Walking skeleton**: program SYNTHESIS § For the planner の Walking skeleton のとおり。
  - 取り込みコミット（作成済み）→ 取り外しと改名 → `nix build` → 共有クレートへの最小の切り出し（`eng` を渡す）→ 最小の状態機械。
  - 確認は、Hyprland 上の text-input-v3 のアプリ 1 つと X11 のアプリ 1 つで、手順に沿って一文を入れる。
- **Pitfalls → tasks**:
  - 秘匿検査の検査 1（作業ツリー clean）は、task Verify では生成物に絞る（LESSONS 001）。
  - 旧 Session のテスト（1,914 行）は引き継げない。状態機械の task は、M001 の範囲のキー動作を 1 つずつテストにする（INTENT SC6・E5〜E8）。
  - 判定は非同期なので、テストは判定の完了を待ってから状態を確かめる。
  - 仕様の出典番号は `sekkai M001 SCn` の接頭辞で区別する。
  - INTENT の目安を止める条件にしない（LESSONS 002）。
  - Hyprland では下線の区別が届かないので、状態は文字種で表す。
  - preedit が 4000 バイトを超えると送られないので、長い文を手順に入れる。

## User rulings

- 文書監査 #10 を M001 に入れるか → 「入れない（M002 で直す）」

## Still unknown

- 作業スレッドの経路の流用の可否 — wave-1 spike
- zenz のモデルの読ませ方 — wave-1 spike
- 数え方 `eng` の質 — accept risk（M002 の Tatoeba の測定で既定を決める）
