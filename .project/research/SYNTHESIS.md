# Synthesis

<!-- Written by the plan phase in milestone mode. The planner treats Settled as settled. -->
<!-- Scope: milestone M007 english-japanese-detection（program sekkai。coordinator tacitype、member sekkai）。program の決定は `.project/SYNTHESIS.md` にあり、ここでは引用だけする。ROADMAP M007 の Open questions は None なので research と decide は走らせていない。 -->

## Settled

- 英日の判別の置き場 — sekkai の状態機械（`crates/input`）の側に置き、sweet-engine の `english` モジュールの判定関数（`covers_letters`・`is_known_word`・`split_words`）だけを呼ぶ。`refresh` の英単語処理と打ち間違いの補正は使わない。tacitype の `prep`・`sim` に英語の経路は足さない（program SYNTHESIS「英日の判別の置き場と測り方」、INTENT Scope: out）
- 語の分類 — ローマ字の後に英字が残る綴りは英語、語の表にありローマ字でも読める語は両方に読める語、それ以外は日本語。打鍵の英字で、大文字小文字を区別せずに分類する（INTENT E1、E13、Corrections C1）
- 英単語＋Space — 英語なら半角の空白を付けて英単語ごとその場で流し、左の保留をすべて決定して流す。句点・Enter の直前の英単語は空白なしで流す。英単語でない場面の Space は M006 のまま（INTENT E2、E3、E4、C1）
- 大文字小文字 — 打鍵のとおりに戻し、判別には使わない（INTENT E5、N3、C1）
- 両方に読める語 — 英語の綴りも判定の候補に入れて保留し、流す条件がそろったときの判定で決める。保留中は判定の 1 番目の表記を出す（INTENT E6、E14、C2）
- 判定の英語の候補 — sekkai の状態機械から使うときだけ有効にし、tacitype が rev dfb66bd で固定する `crates/rule` の既定の振る舞いは変えない（INTENT Scope: in、Risks）
- 候補窓 — 英語の文節の候補に英語の綴り（打鍵のとおりの大文字小文字）と仮名の候補を並べる。誤判別の直し方は候補窓（INTENT E7、E12、C2）
- 左の文脈 — 英語として流した文字列も確定ログに入る（INTENT E9、C2）
- 半角/全角は IME のオン/オフの切り替えのまま、英日の反転のキーは作らない（INTENT E12、C1）
- 編集モード — 編集を終えた後の読みに同じ分類を当て直す。流れた英単語は呼び戻さない（INTENT E8、CHARTER Full scope: out）
- 秘匿検査 — sekkai の `scripts/check-privacy.sh` を通し、`crates/input`・`crates/rule`・`crates/fcitx5` から補正・学習の関数を参照しない（INTENT SC4、E11、N1、N2）
- 確認 — 単体テストと private D-Bus の自動確認、作者が手で見る確認（text-input-v3 は GNOME Text Editor、X11 は IM モジュールの mousepad。起動の行は `setsid -f … nix shell …`）。作者の動いている fcitx5 には触れない（INTENT E10、N5、Corrections C2、LESSONS 006）
- 範囲外 — 学習、補正、言語の宣言、半角/全角の反転、XIM の確認、入力ログ、tacitype の product code と rev の固定し直し（INTENT Scope: out）
- 速度の目安 — 所見として扱い、止める条件にしない（CHARTER Constraints、LESSONS 002）
- 成功基準 — ROADMAP M007 の Success criteria 1〜4（INTENT Success criteria）
- 出典番号 — `sekkai M007 SCn/En/Nn`（INTENT Constraints）

## For the planner

- **Walking skeleton**: `InputMachine` で英字が残る英単語＋Space を判別し、左の保留を決定して流してから、英単語（打鍵のとおりの大文字小文字）と半角の空白を流す。これを単体テストと private D-Bus の自動確認で 1 場面確かめる。
- **Wave-1 blockers**: 判定の英語の候補を sekkai から使うときだけ有効にする方法（`crates/rule` の既定を変えずに）と、実物のモデルが両方に読める語（made・kite・hello）を右の文脈でどう判定するか（INTENT Risks）。wave 1 で確かめる。
