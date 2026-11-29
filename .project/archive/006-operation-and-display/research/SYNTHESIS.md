# Synthesis

<!-- Written by the plan phase in milestone mode. The planner treats Settled as settled. -->
<!-- Scope: milestone M006 operation-and-display（program sekkai。coordinator tacitype、member sekkai）。program の決定は `.project/SYNTHESIS.md` にあり、ここでは引用だけする。ROADMAP M006 の Open questions は None なので research と decide は走らせていない。 -->

## Settled

- 入力セッションの作り方 — sekkai の状態機械（`crates/input` の `InputMachine`）を fcitx5 addon（`crates/fcitx5`）の `SweetContext` に載せ、判定は作業スレッドで行い主ループで preedit を更新する。M006 はこの状態機械に候補表示中と編集モードを足す（program SYNTHESIS「入力セッションの作り方」、evidence-codebase.md § The input machine knows only four keys）
- 表示 — 状態は preedit の文字列で表す（決定済みは漢字かな交じり、保留中はひらがな、編集モードはカーソルのある文節だけローマ字）。全区間に `Underline`、候補表示中の対象（常に先頭の文節）だけを一つの連続した `HighLight` 区間にし、カーソルをその区間の先頭に置く。範囲と候補は必ず fcitx5 の `CommonCandidateList`（classicui）の候補窓に出し、`setAuxDown` に範囲を出す。独自の候補窓（sweetui）は使わない。印の文字は入れない。surrounding text は使わず書き換えない。確認手順は text-input-v3（GTK4・Qt 6・Firefox）・text-input-v1（Chromium）・IM モジュール・XIM に分ける（program SYNTHESIS「表示（Hyprland の input-method-v2 の制約の下で）」、INTENT SC2〜SC8、E13〜E16、E19、E20）
- 秘匿検査 — sekkai の `scripts/check-privacy.sh`（5 検査、surrounding text の書き換えの禁止を含む）と tacitype の `scripts/check-privacy.sh` を両方通す。許可リストの各行は具体的なファイル・版・箇所数・理由を持つ（program SYNTHESIS「秘匿検査（sekkai の新設と tacitype の更新）」、INTENT SC8、SC9、E15）
- 規則の設定 — 設定は `$XDG_CONFIG_HOME/sekkai/config.txt` の `key = value`。M006 は `comma = attach|period`（既定 `attach`）を足す。不正な値はその key だけ既定に戻してログに 1 行（program SYNTHESIS「規則の設定と zenz のモデルの大きさ」、INTENT E8、M005 E6）
- 範囲外の部分 — 英日の判別と半角/全角による英日の反転（M007）、入力ログ（M008）、カタカナ語・数字・記号・全角半角の扱いと未知語の登録（ユーザーの裁定「どちらも入れない」）、学習・呼び戻し・流し終わった文節の書き換え・確定キー・設定画面（CHARTER Full scope: out、INTENT Scope: out）
- キーの裁定 — 変換キーは Ctrl+J と同じ役、半角/全角は IME のオン/オフの切り替えのまま、無変換は IME オフのまま、候補表示中の上矢印は前の候補、Space は全角の空白を preedit に入れる今のまま、Esc は入る前の状態にそのまま戻す、選び直しはその入力中だけ `reselected` に使う（INTENT Constraints「キーの裁定」、E4、E7、E10、Corrections C1、C2）
- 規則のクレートは変えない — tacitype が rev dfb66bd で固定する `crates/rule`・`crates/engine`・`crates/zenz` の規則の振る舞いは変えず、tacitype の product code も変えない。M006 の sekkai の変更は `crates/input` と `crates/fcitx5`（とその tests・docs・scripts）に限る（INTENT Scope: out、program SYNTHESIS「M003 の規則の中心を tacitype と sekkai で共有する方法」）
- 自動の確認 — 作者の動いている fcitx5 とデスクトップに触れず、private D-Bus の自動確認（`crates/fcitx5/tests/run-dbus-harness.sh`）だけを使う。GUI の経路は作者が手で見る（CHARTER Constraints、INTENT Constraints、N6）
- 速度の目安 — 所見として扱い、止める条件にしない（CHARTER Constraints、LESSONS 002）
- DOCS-AUDIT — #25〜#29 は fix-doc で M006 に取り込む。#1・#2・#6・#13〜#24 は accept-drift のまま（INTENT Current state「Doc-vs-code rulings」）
- 出典番号 — `sekkai M006 SCn/En/Nn` と書く（INTENT Constraints）
- 成功基準 — ROADMAP M006 の Success criteria 1〜8 に、文書の修正の SC9 を足した 9 つ（INTENT Success criteria）

## For the planner

- **Walking skeleton**: `InputMachine` に候補表示中の状態を足し、普段の入力中の Ctrl+J（変換）で先頭の文節の候補（同じ範囲の別表記と、エンジンの `SegmentView.candidates` の区切りの違う候補）を出す。keysym 層が Ctrl+J・Ctrl+K・矢印・Esc を IME で受け、fcitx5 の `CommonCandidateList` に候補と `setAuxDown` の範囲を出し、先頭の文節だけを `HighLight` にしてカーソルをその先頭に置く。Ctrl+K で承認して流す。これを private D-Bus の自動確認で 1 場面確かめる。
- **Wave-1 blockers**: 区切りの違う候補を混ぜる方法が `resize` の境界固定の再変換（`FixedSpan`）と `SegmentView.candidates` で足りるか（ROADMAP M006 Risks）と、`dbus_harness.py` が候補窓の信号を受けて自動確認に流用できるか（同）。どちらも wave 1 で確かめる。
