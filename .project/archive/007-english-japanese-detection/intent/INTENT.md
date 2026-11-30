# Intent — sekkai M007 english-japanese-detection

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: fcitx5 の sekkai 入力メソッド（text-input-v3 アプリ）, fcitx5 の sekkai 入力メソッド（X11 アプリ）

## Summary

プログラム sekkai（`.project/CHARTER.md`、`.project/ROADMAP.md` の M007）の 7 番目のマイルストーン。英日の判別を sekkai の状態機械に入れる。ローマ字として成り立たない英単語＋空白は英語のまま流れ、英語とも日本語とも読める語は保留されて右の文脈で決まり、明らかな英単語＋空白で左の保留が決定する。判別は sweet-engine の `english` モジュールの判定関数（`covers_letters`・`is_known_word`・`split_words`）だけを使い、打ち間違いの補正と学習は使わない。

設計の出典は設計メモ（`/home/yuta/Documents/tacitype/エンジン主導の暗黙確定型 日本語入力 — 設計メモと検証計画.md`）の英日の判別と「強制的に決定・切り離す場面」の節。

## Problem

今の sekkai は英語を判別しない。ローマ字にならない英字は小文字のまま読みに残り、判定は英語の候補を切っている（`set_english_words(false, false)`）ので英語の文節には仮名の候補しか出ない。Space はどこでも全角の空白を preedit に入れる（evidence-codebase.md）。このため、日本語の中に英単語を混ぜると、英語として流す手段がない。

## Users

作者本人 1 名（Rust・IME の知識がある技術者）。sekkai を自分の fcitx5（Hyprland の Wayland と XWayland）で日常に使い、日本語の中に英単語（製品名・コマンド名など）を混ぜて打つ。

## Success criteria

1. 単体テストが、ローマ字として成り立たない英単語が英語として流れること、両方に読める語が保留中の文節になって右の文脈で決まること、明らかな英単語＋空白で左の保留が決定し英単語が猶予なしで流れることを固定して通る。
2. text-input-v3 のアプリで、手順を書いた確認に沿って、日本語の途中に英単語＋空白を打つと英単語がそのまま英語として流れ、その左の保留が決定する。
3. X11 のアプリで、手順を書いた確認に沿って、英語とも日本語とも読める語が保留中の文節（ひらがなと英字のどちらにも確定していない状態）として残り、右の文脈を打つと決まる。
4. sekkai の秘匿検査が通り、判別の経路から打ち間違いの補正の関数（`correct_with_gain` など）が参照されていない（調べる範囲と合格の条件は E11）。

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | encoding | held-out | 語の分類は 3 つ。(a) ローマ字の変換の後に英字が残る綴りは英語（語の表になくてもよい。the・is・of など 3 文字以下の語や表にない固有名詞も含む。ユーザーの裁定「英語として流す」）。(b) 語の表にあり（`is_known_word`）、ローマ字でも英字を残さず読める語（made・kite・time、hello → へっぉ のような小さい仮名の行を含む）は「両方に読める語」。(c) それ以外は日本語。分類は打鍵（`keys`）の英字の並びで行い、大文字小文字を区別しない。 |
| E2 | SC1 | boundary | held-out | 英単語は一つの文節として扱う（Corrections C4「本来は英単語部分は一つの文節として扱いたいよね」）。英字の並びのうち、末尾の英単語（ローマ字の後に英字が残る部分、または語の表の語。`split_words` などで切り出す）だけを英語の文節にし、その前のローマ字で読める部分（例 `kyouhatest` の `kyouha`）は日本語の文節のまま残す。ただし、英字が残る前に読めた部分が 2 仮名以下なら、英字の並び全体を英語の文節にする（`is`・`of`・`it`・`and`・`kak`。Corrections C5「読める部分が 2 仮名以下なら全体を英語」）。語の表の語を切り出せないときは、英字の残る最初の位置を含む最小の末尾を英語にする（`kyouhaxyz` → きょうは＋`xyz`）。英単語の直後の Space で判別し、英語なら英単語の後ろに半角の空白（U+0020）を付けて、その場で英単語の文節ごと流す（ユーザーの裁定「半角の空白を付けて英単語ごと流す」）。両方に読める語の後の Space は全角で preedit に入れ、判定で英語の綴りに決まったときだけ半角にして流す（C4「全角で入れ、英語に決まったら半角にする」）。句点・Enter の直前の英単語は、空白を付けずに英語として流す。 |
| E3 | SC1 | empty | criterion SC1 | 英単語でない場面の Space（日本語の後、preedit が空のとき）は M006 のまま（全角の空白を preedit に入れる、preedit が空ならアプリに渡す）。 |
| E4 | SC1 | adjacency | criterion SC1 | 英語と判別した英単語＋Space は、句点と同じに、その左の保留中の文節をすべて決定して流し、続けて英単語と半角の空白を流す（設計メモ「強制的に決定・切り離す場面」）。英単語の右に何も残らない。 |
| E5 | SC1 | encoding | held-out | 英語として流すときは、打鍵のとおりの大文字小文字で出す（Test・GitHub）。大文字で始まることは判別に使わない（ユーザーの裁定「打ったとおりに戻す、意味は持たせない」。設計メモが保留する「打つ前に言語を宣言する操作」に当たらないように）。 |
| E6 | SC1 | ordering | held-out | 両方に読める語は、英語の綴りも判定の候補に入れたうえで保留中の文節として右の文脈を待ち、流す条件がそろったときの判定で英語か日本語かが決まる（ユーザーの裁定「hello 型は推奨どおり」。sweet-ime と同じく英語の綴りを判定の候補に入れる）。保留中の表示は、判定の 1 番目の表記（英字か仮名か）。 |
| E7 | SC1 | encoding | criterion SC1 | 英語の文節（英語と判別した語、両方に読める語）で Ctrl+J を押すと、候補窓に英語の綴りと仮名の候補を並べる（ユーザーの裁定「英語の綴りと仮名の候補を並べる」）。英語の綴りの候補は打鍵のとおりの大文字小文字。 |
| E8 | SC1 | idempotency | criterion SC1 | 編集モード（M006）で英単語の打鍵を直したときは、編集を終えた後の読みにもう一度同じ分類（E1）を当てる。流れた英単語は呼び戻さない（憲章の拒否）。 |
| E9 | SC1 | ordering | criterion SC1 | 英語として流した文字列（半角の空白を含む）は、日本語と同じに確定ログ（左の文脈）に入る（ユーザーの裁定「含める」）。 |
| E10 | SC2 | empty | criterion SC2 | 手順を書いた確認のアプリは、text-input-v3 は GNOME Text Editor（GTK4）、X11 は IM モジュールの mousepad（ユーザーの裁定「IM モジュールだけ」）。起動の行は M006 の手順書の形（`setsid -f … nix shell …`）。 |
| E11 | SC4 | empty | criterion SC4 | 補正の関数がないことの調べる範囲は、sekkai の追跡されているファイルのうち `crates/input`・`crates/rule`・`crates/fcitx5`。調べ方は `scripts/check-privacy.sh` の検査（`correct_with_gain`・`with_history`・`with_user_dict` など）。合格は、その検査が ok のとき。 |
| E12 | SC1 | boundary | criterion SC1 | 半角/全角は IME のオン/オフの切り替えのまま（ユーザーの裁定「IME の切替のまま」）。英日の反転のキーは作らない。誤判別の直し方は候補窓（E7）。 |
| E13 | SC1 | precision | criterion SC1 | 英字を含む 1 文字（a・I）や、ローマ字で読み切れる短い語（ka・no）は日本語（E1 の (c)）。 |
| E14 | SC3 | concurrency | criterion SC3 | 両方に読める語が保留中の間に右の文脈を打つと、流す条件がそろうまで保留のまま表示が変わってよい（M003 の新規則と同じ）。決まった後は書き換えない。 |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC4 | 判別の経路から打ち間違いの補正（`correct_with_gain` など）を呼ぶ | criterion SC4 | E11 の検査で確かめる。 |
| N2 | SC1 | 判別の直し方を学習して次の入力に持ち越す（Meltype のような学習） | criterion SC4 | 憲章の拒否「履歴の学習」。秘匿検査の書き込みの検査で確かめる。 |
| N3 | SC1 | 大文字始まり・Shift などで打つ前に言語を宣言させる | judgment | 判別の分岐に大文字小文字や修飾キーの状態が入っていないかを見る（E5）。 |
| N4 | SC1 | 英語・日本語の判別のまま、打った文字や英字を黙って失う | judgment | 英単語＋Space・句点・Enter・強制確定のどれでも、打鍵の英字がすべて英字か仮名のどちらかで本文か preedit に残るかを見る。 |
| N5 | SC2 | 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換える | judgment | SC2・SC3 の根拠が、そのアプリで作者が見た記録を挙げているかを見る。 |
| N6 | SC3 | none | dismissed | 保留の見え方の確認で、人に直接影響する価値判断は N4 と N5 で足りる。 |

## Scope: in

ROADMAP M007 の Scope: in のとおり。加えて次のユーザーの裁定。

- 英単語の後の Space は半角の空白を付けて英単語ごと流す（E2）。
- 打鍵の大文字小文字を戻す（E5）。
- 両方に読める語の判定に英語の綴りを候補として入れ、英語の文節の候補窓に英語の綴りと仮名の候補を並べる（E6、E7）。判定の側の英語の候補は sekkai の状態機械から使うときだけ有効にし、tacitype が固定する `crates/rule` の既定の振る舞いは変えない（tacitype の数字を動かさないため）。
- 確認の手順書（text-input-v3 は GNOME Text Editor、X11 は mousepad）。

## Scope: out (vetoes)

ROADMAP M007 の Scope: out のとおり。主なものは次のとおり。

- 英日の判別の正解率を tacitype で測ること — program SYNTHESIS「英日の判別の置き場と測り方」
- 打ち間違いの補正、履歴の学習 — 憲章の拒否
- 大文字始まりなどで打つ前に言語を宣言する操作 — 設計メモが最後の手段として保留
- 半角/全角による英日の反転 — ユーザーの裁定「IME の切替のまま」
- XIM の経路での確認 — ユーザーの裁定「IM モジュールだけ」
- 入力ログ — M008
- 流れた文節の呼び戻し、流し終わった文節の書き換え — 憲章の拒否
- tacitype の product code の変更と sekkai の rev の固定し直し

## Constraints

- 憲章の制約をすべて引き継ぐ（`.project/CHARTER.md` § Constraints）。推論はローカルだけ、辞書・モデル・派生物はコミットしない、Rust と Nix、速度の目安は所見。
- 決定は program SYNTHESIS（`.project/SYNTHESIS.md`）のとおり。
- M006 の操作体系と表示の裁定（候補表示中・編集モード・Esc・E6 の承認で流す）を壊さない。
- 自動の確認は作者の動いている fcitx5 とデスクトップに触れない（private D-Bus だけ）。
- sekkai の秘匿検査を通す。
- 出典番号は `sekkai M007 SCn/En/Nn` と書く。

## Current state (brownfield only)

- **What exists**（evidence-codebase.md、sekkai main 765494c、tacitype f2cf8d2）:
  - `covers_letters`（english.rs:517）・`is_known_word`（:58）・`split_words`（:293）は `pub` だが、english.rs の外から呼ばれていない。`sekkai-input` はすでに `sweet-engine` に依存している。
  - sweet-ime の `refresh` の英語の処理と `correct_with_gain`・typo.rs は M004 で消えた。秘匿検査（check-privacy.sh:332）はその名前を禁じている。
  - 語の表は 38,135 語で、4 文字以上だけ。1,700 語はローマ字でも読み切れる（made・kite・time、小さい仮名の行で hello など 429 語）。
  - ローマ字の処理は打鍵を小文字にし、読めない英字を読みに残す（romaji.rs:261, 330-332）。大文字小文字は `keys` にだけ残る。
  - Space は全角の空白（lib.rs:152 ほか）。強制決定の口は句点の経路（`period_end`・`flush_prefix`）と、空で渡している `instant`（rule.rs:76-95）。
  - 判定は英語の候補を切っている（rule/src/engine.rs:149-150）。
  - 半角/全角は IME の切り替え（keysym.rs:48-50）。
  - D-Bus の自動確認は ASCII を打てる（`type_text`）。
- **Must not break**: M004〜M006 の動作（暗黙確定、config.txt、句読点、操作体系と表示、候補窓の位置）、既存のテストと D-Bus の自動確認、両方のリポジトリの秘匿検査、tacitype の fixture と samples の値。
- **Doc-vs-code rulings**:
  - 新しいずれはない（DOCS-AUDIT の修正の列は #1・#2・#6・#13〜#24 の accept-drift だけ）。
  - #10・#25〜#29 は直った。
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

ROADMAP M007 の Risks のとおり。加えて次の 2 つ。

- 英語の候補を判定に入れると、両方に読める語以外の日本語の判定も変わるおそれがある。sekkai の状態機械から使うときだけ有効にし、両方に読める語の範囲に限るかを plan で決める。
- 実物のモデルで英字を含む読みをどう判定するかは確かめていない（evidence-codebase.md § Blocked areas）。wave 1 で確かめる。

## Open questions

- None

## Corrections

- C1 2026-11-29: "IME の切替のまま (recommended)"；"半角の空白を付けて英単語ごと流す (recommended)"；"打ったとおりに戻す、意味は持たせない (recommended)"；"英語として流す (recommended)"
- C2 2026-11-29: "英語の綴りと仮名の候補を並べる (recommended)"；"IM モジュールだけ"；"含める (recommended)"；hello 型について "meltypeとかMozkeyとかsweet-imeとかってどうやって実装してんの?" への回答の後 "hello 型は推奨どおり"
- C3 2026-11-29: "承認 / 端と禁止は推奨どおり"
- C4 2026-11-29: （計画の確認で）英単語の範囲 — "本来は英単語部分は一つの文節として扱いたいよね"；両方に読める語の後の Space — "全角で入れ、英語に決まったら半角にする (recommended)"；計画 — "承認して build 開始 (recommended)"（この 2 つを計画に入れてから始める）
- C5 2026-11-29: （build 中、T002 の問いを受けて）語の表にない短い英単語 — "読める部分が 2 仮名以下なら全体を英語 (recommended)"（is・of・it・and は英語。単独の kak を Enter で流すと かk でなく kak になる）
