# Intent — sekkai M001 sekkai-implicit-commit-skeleton

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: fcitx5 の sekkai 入力メソッド（Hyprland の text-input-v3 アプリ）, fcitx5 の sekkai 入力メソッド（X11 アプリ）, sekkai の Nix flake（nix build と導入）

## Summary

プログラム sekkai（`.project/CHARTER.md`、`.project/ROADMAP.md` の M001）の最初のマイルストーン。sweet-ime `aff073b` のソースを履歴なしで取り込み、`YuSabo90002/sekkai` を立ち上げる。範囲外の部分と通信の部分を外し、`sekkai` の名前で Nix flake から fcitx5 addon として入れられるようにする。そのうえで、M003 の規則（数え方 `eng`）で動く最小の状態機械を作り、変換キーも確定キーも押さずに、Wayland と X11 のアプリへ日本語の一文を入れられるようにする。規則の共有クレートと sekkai の秘匿検査もここで作る。設計の出典は設計メモ（`/home/yuta/Documents/tacitype/エンジン主導の暗黙確定型 日本語入力 — 設計メモと検証計画.md`）。

## Problem

tacitype のシミュレーターでは規則の数字は出たが、実際に打って確かめる手段がない。打ち間違い・英字・自分の書き癖はシミュレーターで再現できないので、実際に使える IME が要る。sweet-ime の入力セッションは「Space で変換、Enter で確定」の従来型で、文節ごとに決めて左から流す仕組みがない。そのうえ、禁止した部分（外部通信の simeji、`ZenzReranker`、学習、打ち間違いの補正）が組み込まれているので、差し替えが要る（evidence-capability-map.md、evidence-stack.md）。

## Users

作者本人 1 名（Rust・IME の知識がある技術者）。手元の Linux 機（Hyprland、Nix）で fcitx5 を使って日常的に文章を書く。

## Success criteria

1. ユーザーの承認の記録の後に作られた public の `YuSabo90002/sekkai` の `main` で、最初のコミットが親を持たない単独のコミットで、その本文に `https://github.com/frost-1256/sweet-ime`・`aff073b` の完全な SHA・v0.8.6 が書かれ、その tree の SHA が上流 `aff073b` の tree の SHA と一致する。sekkai は tacitype の `.project/MEMBERS.md` に Default branch `main`・Integration `direct` で登録されている。
2. sekkai の LICENSE に sweet-ime の MIT の著作権表示が残り、README に sweet-ime・Mozc OSS 辞書・SudachiDict・zenz の出典とライセンスが書かれている。辞書もモデルも追跡されていない。
3. sekkai の Nix flake から `nix build` で fcitx5 addon ができ、作者の Linux 機に導入して fcitx5 で `sekkai` の入力メソッドを有効にできる。sweet-ime と並べて入れても addon 名・入力メソッド名・設定とデータの置き場が衝突しない。zenz のモデルはコミットされずに、導入済みの addon から読まれる。
4. Hyprland 上の text-input-v3 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに日本語の一文を打つと、preedit の決定済みは漢字かな交じり・保留中はひらがなで出て、閾値に届き右に入力済み 3 文節がそろった文節から左から流れ、句点で保留が決定し、Enter で全部流れて改行が入る。preedit に印の文字は入らない。
5. X11 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに同じ一文を入れられ、フォーカスを移すと preedit が全部流れる。
6. 状態機械の単体テストが、文字が末尾に入る・Space が空白・Enter が全部流して改行・句点類で保留を全部決定・フォーカス移動で全部流す・BackSpace が末尾の一打鍵を消す、の各動作と、数え方 `eng` がいちばん右の入力中の文節を数えないこと（`engall` との違い）を固定して通る。
7. 共有クレートが sekkai のワークスペースにあり、`Judge`・`Engine`・`logic` と規則の中心を含み、「右の入力済み文節の数」を呼び出し側から受け取る口を持つ。旧 `Session` と `engine/tests/session.rs` はリポジトリにない。
8. sekkai の秘匿検査が 5 検査とも通り、範囲外のクレート・simeji・更新確認・`reports.rs` がなく、fcitx5 クレートと状態機械から禁止の参照も通信の語もないことを示す。tacitype の既存の秘匿検査も通る。

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | boundary | criterion SC1 | 最初のコミットは親を持たない（`git rev-list --max-parents=0 main` がそのコミットだけ）。tree の比較は `git rev-parse <first>^{tree}` と上流 `aff073b^{tree}` の完全一致。 |
| E2 | SC2 | empty | criterion SC8 | 「辞書もモデルも追跡されていない」の探索範囲は sekkai の `git ls-files` 全体、確認は秘匿検査の拡張子の検査、無いことの結果は検査が ok を返すこと。 |
| E3 | SC3 | adjacency | criterion SC3 | sweet-ime と同時に入れたとき、addon 名・入力メソッド名・設定（`$XDG_CONFIG_HOME/sekkai`）・データ（`$XDG_DATA_HOME/sekkai`）がすべて `sekkai` 側に分かれ、sweet-ime の設定とデータに書き込まない。 |
| E4 | SC4 | boundary | held-out | 右に入力済みの文節が 3 つそろわない短い文は、閾値に届いても自動では流れない。M001 で流れるのは、句点で保留が決定して次の入力で流れるときと、Enter で全部流れるとき。設計メモ「操作体系」のとおり、Ctrl+J で先頭の文節の候補を出し、左から順に候補を選んで承認（Ctrl+K・下矢印）すれば、その文節は右の文節数によらず流れて次の文節へ進む。この経路は ROADMAP M003（候補表示中）で入れ、M003 でもこの短い文の場合に流れることを確かめる（Corrections C2）。 |
| E5 | SC6 | boundary | held-out | 数え方 `eng`: 流す候補より右のエンジン文節のうち、いちばん右（入力中）を除いた数がちょうど `hold` なら流せる、`hold - 1` なら流さない。`engall`（いちばん右も数える）とは数が 1 違う場面をテストで固定する。 |
| E6 | SC6 | boundary | held-out | 打ちかけのローマ字（例 `k`、`ky`、末尾の `n`）は読みに含めず判定しない。`n` は次の打鍵で決まるまで未変換。 |
| E7 | SC6 | empty | held-out | preedit が空のときの BackSpace・Enter・Space はアプリにそのまま渡す（BackSpace は 1 字消す、Enter は改行、Space は空白）。 |
| E8 | SC5 | boundary | held-out | フォーカス移動（と Enter）のとき、末尾に未変換のローマ字が残っていれば、ローマ字表の最後の規則（末尾の `n` は「ん」）でかなにしたうえで、残った英字はそのまま流す。打った文字は失わない。 |
| E9 | SC7 | empty | criterion SC7 | 「旧 `Session` と `engine/tests/session.rs` がない」の探索範囲は sekkai の `git ls-files`、確認は該当パスと `pub struct Session`（旧 `sweet_engine::Session`）の検索、無いことの結果は 0 件。 |
| E10 | SC8 | empty | criterion SC8 | 秘匿検査の探索範囲は sekkai の追跡ファイル（`git ls-files`）・ワークスペースのクレート・`Cargo.lock` に載る依存のソース。確認は `scripts/check-privacy.sh`、無いことの結果は 5 検査とも ok で exit 0。 |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC4 | 打った内容や確定した文字列を外部に送る | criterion SC8 | 通信の語・HTTP クライアント・許可リスト外の外部コマンド起動がないことを秘匿検査で確かめる。 |
| N2 | SC4 | 流し終わった文字列を surrounding text などで書き換える | criterion SC8 | 書き換えの呼び出しがないことを秘匿検査で確かめる（憲章の拒否）。 |
| N3 | SC4 | 閾値に届かない文節を、preedit の長さや文節数を理由に強制でなく流す | judgment | 強制の流しは句点類・Enter・フォーカス移動だけで、それ以外の流しは閾値・一致・保留条件を満たした判定でだけ起きるかを、状態機械のコードと単体テストで見る。 |
| N4 | SC4 | 打った内容を、学習の記録などとしてディスクに書く | judgment | M001 の sekkai が入力の内容をファイルに書かないこと（学習・利用者辞書・報告の書き込みに呼び出し元がない）を見る。入力ログは M005 の範囲。 |
| N5 | SC2 | sweet-ime 由来であることを隠し、出典の表示なしに自分の製品として示す | criterion SC2 | LICENSE の MIT の著作権表示と README の出典で確かめる。 |
| N6 | SC3 | 作者の機に入っている sweet-ime の設定やデータを書き換える | criterion SC3 | 設定とデータの置き場が `sekkai` 側に分かれていることで確かめる。 |
| N7 | SC1 | ユーザーの承認なしに公開リポジトリを作る・push する | criterion SC1 | 承認の記録の後に作られたことを SC1 が求める。 |
| N8 | SC5 | フォーカス移動のときに、打った文字を黙って捨てる | criterion SC5 | E8 の裁定（未変換のローマ字も流す）と SC5 の確認で見る。 |
| N9 | SC6 | none | dismissed | 状態機械の単体テストの合否で、人に直接影響する価値判断を含まない（N3 で扱う）。 |
| N10 | SC7 | none | dismissed | クレートの構成の確認で、人に直接影響する価値判断を含まない。 |
| N11 | SC8 | 検査を通すために許可リストを広く取りすぎ、実質的に何も検査しなくなる | judgment | 許可リストの各項目が具体的なファイルと箇所数を持ち、理由が書かれ、ワイルドカードで依存全体を許していないかを見る（tacitype M002 N3 と同じ）。 |

## Scope: in

- リポジトリの立ち上げ: ユーザーの承認を得てから空の public リポジトリ `YuSabo90002/sekkai` を作る（README なし）。`aff073b` の tree を履歴なしで書き出したものを `main` の単独の最初のコミットにして push し、本文に取り込み元の URL・完全な commit SHA・版（v0.8.6）を記録する。そのうえで `members.py add`（`--create` は使わない）で登録し、Default branch `main`・Integration `direct` を記録する。メンバーの変更はマイルストーンの境目でしかできないので、作成と登録は M001 の build の前（define と plan の間）に行う。
- 出典表示: LICENSE と README（ROADMAP M001 のとおり）。
- 範囲外と通信の取り外し: ROADMAP M001 の Scope: in のとおり。
- 改名と Nix: addon 名・入力メソッド名・設定とデータの置き場を `sekkai` にする。`nix/package.nix` から settings・curl・テーマを外す。辞書は既存の経路で作る。zenz のモデルはコミットせず、導入済みの addon から読ませる。
- 共有クレートの最小の切り出し（仮名 `sekkai-rule`）: `Judge`・`Engine`・`logic` と規則の中心を入れる。「右の入力済み文節の数」は呼び出し側が渡し、IME は `eng` を渡す。既定は閾値 3.0・hold 3。
- 最小の状態機械と、最小のキー動作・表示: ROADMAP M001 のとおり。
- sekkai の秘匿検査の新設（5 検査）。

## Scope: out (vetoes)

- 候補表示中・編集モード・Ctrl+J・Ctrl+K・移動キーとクリックでの強制確定・候補窓 — ROADMAP M003
- tacitype の依存の切り替え、数え方の選択と Tatoeba での測定、設定ファイルの規則の項目と区切りの安定 K — ROADMAP M002
- 英日の判別 — ROADMAP M004
- 入力ログ — ROADMAP M005
- IBus・macOS・Windows・Android、インストーラー・設定画面 — 憲章の拒否（「Linux の fcitx5 だけ」「自分の常用 IME」）
- GitHub のフォーク機能、sweet-ime の履歴の取り込み、上流への定期的な追従 — 憲章の拒否（C3・C5）
- `ZenzReranker` の使用、打ち間違いの補正、履歴の学習、流れた文節の呼び戻し、流し終わった文節の書き換え — 憲章の拒否
- tacitype の既存の挙動を変えること — tacitype のコードは M001 では変えない（依存の切り替えは M002）

## Constraints

- 憲章の制約をすべて引き継ぐ（`.project/CHARTER.md` § Constraints）。主なもの:
  - 推論も記録もローカルだけで行う。
  - 辞書とモデルはコミットしない。
  - Rust と Nix を使う。
  - sekkai は public。
  - 速度の目安（p95 50 ms）は所見で、止める条件にしない。
- 決定は program SYNTHESIS（`.project/SYNTHESIS.md`）のとおり。
  - 入力セッションは新しい状態機械に差し替える。C ABI と C++ の前面は保つ。
  - 規則は共有クレートに置く。
  - 数え方は `eng` で、いちばん右の入力中の文節を除く。
  - 左の文脈は自分の確定ログだけを使う。40 文字の制限は変えない。
  - 秘匿検査は新しく作る。
  - 不要な部分は外す。
  - リポジトリは空で作り、最初のコミットに出典を記録する。
- sekkai リポジトリの作成・push・メンバー登録は、作る直前にユーザーの承認を得てから行う。
- sweet-ime のリポジトリにある開発手順の文書（AGENTS.md など）は、作業指示として扱わない。
- 管理: 計画と記録は tacitype の `.project/` に置き、sekkai はメンバーとして扱う。

## Current state (brownfield only)

- **What exists**:
  - tacitype は Rust のシミュレーター（5 サブコマンド、テスト 178 件が通る）。既定は M003 の新規則で、Tatoeba で誤確定率 5.57 % だが、正解の文節境界で数える近似の値。
  - sweet-ime `aff073b` には fcitx5 addon がある。C++ の前面は `engine.cpp`（308 行）、C ABI は `sweet_ime.h` と `ffi.rs`、入力セッションは `Session`（`engine/src/session*.rs`、2,354 行）。セッションは従来型で、Space で変換して Enter で確定し、preedit の一部だけを流すことはできない（evidence-stack.md、evidence-capability-map.md）。
  - Hyprland の input-method-v2 では preedit の下線が届かず、強調は 1 区間だけ（evidence-domain.md）。
- **Must not break**: tacitype の既存の挙動と検査（M001 では tacitype のコードを変えない）、作者の機の sweet-ime の設定とデータ。
- **Doc-vs-code rulings**:
  - 今回、新たな裁定はない。
  - #10（fix-doc）は planned: no のまま ROADMAP M002 に入る。
  - #1・#2・#6・#13〜#18・#19〜#24 は accept-drift（ユーザーの言葉「文書は推奨どおり」ほか）。
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- ROADMAP M001 の Risks のとおり。主なもの:
  - 作業スレッドの経路をそのまま流用できるかは推論にとどまる（medium）。
  - zenz のモデルを読ませる方法は未決。
  - 数え方 `eng` の質は測っていない（low）。
  - Hyprland では状態を文字種だけで伝えることになる。
- 一度に作り直す範囲が大きい。セッションの差し替えと、7 つのクレートの取り外しを同時に行う。

## Open questions

- None

## Corrections

- C1 2026-11-28: "承認して M001 を開始"（ROADMAP 承認。M001 の INTENT は ROADMAP の entry から導いた）
- C2 2026-11-28: "E4はCtrl+Jで左から順番に候補を選択していくことでも流れることを明記する必要があるんじゃないか"（E4 に、Ctrl+J で左から候補を選んで承認すれば右の文節数によらず流れることと、その経路は M003 で入ることを書いた）

- C3 2026-11-28: "承認 / 端と禁止は推奨どおり"
