# Intent — sekkai M008 input-log-privacy

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: sekkai の入力ログ置き場（XDG_STATE_HOME の sekkai/log）, sekkai の設定ファイル config.txt, tacitype の import-log・prep・eval コマンド

## Summary

プログラム sekkai（`.project/CHARTER.md`、`.project/ROADMAP.md` の M008）の 8 番目のマイルストーン。sekkai が、打鍵・流した文節・選び直しなどの入力ログを、リポジトリの外の手元（`$XDG_STATE_HOME/sekkai/log/`）にだけ、記録してはいけない場面を除いて残す。config.txt で止められる。tacitype の新しいサブコマンド `import-log` がログを確定文字列のテキストに変え、既存の `prep`・`eval` で指標を出す。ログは M009（ログを使った規則の調整）の入力になる。

## Problem

今の sekkai は何も記録しないので、作者が日常で打った結果、どこで誤って流れたか、どれだけ直したかが分からない。tacitype は公開コーパス（Tatoeba）でしか規則を測れず、作者の実際の入力で規則を調整する手段がない（evidence-codebase.md）。

## Users

作者本人 1 名（Rust・IME の知識がある技術者）。sekkai を自分の fcitx5（Hyprland の Wayland と XWayland）で日常に使い、tacitype をローカルで走らせる。リポジトリは 2 つとも公開。

## Success criteria

1. 導入済みの sekkai で手順を書いた確認に沿って打つと、sekkai の入力ログ置き場に 0700 のディレクトリと 0600 の日ごとの JSON Lines ができ、区切り・打鍵・流した文節・選び直し・編集モードの出入り・素通りの BackSpace の回数が記録される。ログはどちらのリポジトリの中にもできない。
2. sekkai の設定ファイル config.txt に `log = off` を書くと、再読込の後は記録が止まり、既存のログは消えも変わりもしない。
3. パスワード欄・秘匿欄・端末・除外リストのアプリ・XIM のアプリ・アプリ名が分からない場面で打っても、手順を書いた確認と単体テストの両方で、その打鍵も表記もログに残らない。欄の種類が途中で変わると記録の可否が引き直される。
4. tacitype の import-log コマンドがログからリポジトリの外にテキストを書き出し、それを tacitype の prep・eval コマンドに渡すと指標が出る。import-log は代理指標と、E5 で落ちた件数を出力する。
5. ログの書き出し先がリポジトリの外になることをテストが固定し、sekkai と tacitype の秘匿検査が、入力ログ・辞書・モデル・派生物が追跡されていないことと実行コードが通信しないことを示して両方通る。

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | boundary | held-out | 日ごとのファイルは、事象の時刻の地方時の日付で `YYYY-MM-DD.jsonl` とする。日付をまたいで打ち続けても、事象はその時刻の日のファイルに入る。時刻は UTC のミリ秒で記録する。 |
| E2 | SC1 | encoding | held-out | 1 行は 1 つの JSON オブジェクト（UTF-8、改行で終わる）で、形式の版（`v`）・時刻・入力コンテキストの番号・事象の種類を持つ。記録の型（serde）は新しいログのクレート（仮名 `sekkai-log`）にあり、sekkai が書いた行を tacitype が同じ型で読み戻せる（往復のテスト）。表記は打ったとおりで、NFC などに正規化しない。 |
| E3 | SC1 | empty | held-out | ログ置き場がなければ 0700 で作り、ファイルは 0600 で作る。既にあるディレクトリやファイルがグループ・他人に読める権限なら、書かずに一度だけ警告する（警告に打った内容は入れない）。 |
| E4 | SC1 | concurrency | held-out | 複数の入力コンテキストの事象が 1 つのファイルに混ざっても、行は途中で混ざらない（1 行を 1 回の追記で書く）。fcitx5 が書きかけで落ちて最後の行が壊れていても、tacitype の import-log はその行を飛ばして件数を出す。 |
| E5 | SC1 | ordering | criterion SC1 | 同じ入力コンテキストの事象は起きた順に並ぶ。入力コンテキストの区切り（フォーカス・Enter・移動キー・クリックでの強制確定、確定ログの無効化）は、preedit が空でも記録する（ユーザーの裁定「区切りを記録する」）。流す動きと左の文脈の扱いは変えない。 |
| E6 | SC2 | idempotency | held-out | `log = off` の後は新しい行が増えず、既存のファイルの中身・大きさ・更新時刻・権限が変わらない。`log = on` に戻すと、その日のファイルに追記を続ける。 |
| E7 | SC2 | boundary | criterion SC2 | 設定の再読込は、config.txt の更新時刻が変わった後の最初のキーで起きる（M005 からの動き）。そのキーから新しい設定で記録の可否を決める。値は `on`/`off` と `true`/`false` の両方を受け付ける（ユーザーの裁定「両方を受け付ける」）。 |
| E8 | SC3 | encoding | held-out | 欄の種類は fcitx5 の capability flags で見る。`Password`・`Sensitive` のどちらか 1 つ（`testAny`。`test(PasswordOrSensitive)` は両方が立つときしか真にならない）、`Terminal`、`Disable` のどれかがあれば記録しない。 |
| E9 | SC3 | ordering | held-out | 欄の種類が途中で変わったとき（`CapabilityChangedEvent`）、記録の可否をその時点で引き直す。記録しない側に変わったら、そのコンテキストでまだ書いていない分（流す前の打鍵など）は捨てる。記録する側に変わった後の事象だけを書く。 |
| E10 | SC3 | empty | criterion SC3 | `InputContext::program()` が空のとき（アプリ名が分からない）は記録しない。`log_unknown_apps = on` で記録する。XIM のフロントエンドは記録しない。`log_xim = on` で記録する。 |
| E11 | SC3 | precision | criterion SC3 | 除外リストは `program()` のパスを除いた名前で、大文字小文字を区別せずに完全一致で比べる。既定は端末（foot・kitty・alacritty・wezterm・konsole・gnome-terminal・xterm・ghostty など）とパスワード管理ソフト（keepassxc・bitwarden・1password など）。config.txt の `log_exclude` で足せる（既定は消せない）。設定の要約の行に除外リストを出す。 |
| E12 | SC1 | encoding | held-out | 英語として流した語（M007）は、既定で文字数だけを残し、表記も打鍵も残さない。そのため打鍵はそのコンテキストで流すまで手元に貯め、流した文節と一緒に書く。`log_english = on` で表記と打鍵を残す。 |
| E13 | SC4 | encoding | criterion SC4 | import-log は、入力コンテキストの区切りごとに 1 行（prep の段落）のテキストを書く。文字数だけの英語の語の所では行を切る（前後の日本語をつなげない）。 |
| E14 | SC4 | boundary | criterion SC4 | 代理指標は「流した直後（その文節を流した後、別の事象が入る前）に素通りの BackSpace で消された文節の割合」。BackSpace の回数が文節の文字数以上なら「消された」、1 以上で文字数未満なら「一部消された」として、両方を出す。 |
| E15 | SC4 | encoding | criterion SC4 | E5 で落ちた文の件数は、理由ごとに全部出す（英字・数字を含む文、全角空白、記号などを分ける。ユーザーの裁定「理由ごとに全部出す」）。最終文字列を正解にする偏りを出力と文書に書く。 |
| E16 | SC4 | empty | criterion SC4 | ログ置き場にファイルがない、または全部の行が記録しない種類のときは、import-log はテキストを書かずに理由を言って 0 以外で終わる。 |
| E17 | SC4 | boundary | held-out | import-log の既定の書き出し先は `~/.cache/tacitype/log/` の下。git のリポジトリの中を指す `--out` は拒む（ユーザーの裁定「既定を外にし、中は拒む」）。文書の手順は prep・eval にもリポジトリの外の `--out` を渡す。 |
| E18 | SC5 | boundary | held-out | ログ置き場は `$XDG_STATE_HOME` が絶対パスならその下、そうでなければ `$HOME/.local/state` の下（sweet-engine の paths.rs と同じ規則）。解決した置き場の祖先に `.git` があるとき（git のリポジトリの中）は書かない。両方をテストで固定する。 |
| E19 | SC1 | adjacency | criterion SC1 | 素通りの BackSpace は回数だけを記録し、消えた内容は残さない。IME がオフのときや Ctrl・Alt 付きのキーなど、IME を通らない打鍵は記録しない。 |
| E20 | SC3 | empty | criterion SC3 | 手順を書いた確認の場面は、パスワード欄（Firefox の `data:` URL のパスワード入力）、端末（除外リストの端末）、XIM（xterm）、アプリ名の分からない場面（D-Bus の自動確認の空のアプリ名）。秘匿欄・`Disable` と途中で欄が変わる場面は D-Bus の自動確認で確かめる。起動の行は M006 の手順書の形（`setsid -f … nix shell …`）。 |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC5 | ログやその派生物を送る・通信する | criterion SC5 | 両方の秘匿検査の通信の検査で確かめる（憲章の拒否）。 |
| N2 | SC5 | sekkai がログを読み戻して変換や判定に使う（履歴の学習） | criterion SC5 | ログのクレートの読む口を fcitx5・input・rule が使わないことを sekkai の秘匿検査で確かめる（憲章の拒否「履歴の学習」）。 |
| N3 | SC3 | 記録しない場面の打鍵や表記を、一時ファイルや貯めた分も含めて手元のディスクに書く | criterion SC3 | E9 の捨てる動きと、記録しない場面の D-Bus の自動確認でファイルが増えないことで確かめる。 |
| N4 | SC2 | `log = off` で既存のログを消す・切り詰める・書き換える | criterion SC2 | E6 のテストで確かめる。 |
| N5 | SC1 | ログが書けないとき（ディスクが一杯、権限）に入力を止める・遅らせる・変える | judgment | 書き込みの失敗が入力の経路に伝わらず、警告だけになっているかを見る。 |
| N6 | SC1 | 打った内容を fcitx5 のログ（stderr）や警告に出す | judgment | 警告と設定の要約の行に打った内容が入る経路がないかを見る。 |
| N7 | SC4 | ログから作ったテキストや指標をリポジトリの中に書く | criterion SC4 | E17 のテストと文書の手順で確かめる。 |
| N8 | SC1 | 手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換える | judgment | SC1・SC2・SC3 の根拠が、作者がその場面で見た記録を挙げているかを見る。 |

## Scope: in

ROADMAP M008 の Scope: in のとおり。加えて次のユーザーの裁定。

- ログを書くコードと記録の型は新しいログのクレート（仮名 `sekkai-log`）に置く。書き込みを許すのはこのクレートだけにし、sekkai の秘匿検査で書き先が `$XDG_STATE_HOME` の下に限られることを確かめる。fcitx5・input・rule のクレートの書き込みの禁止はそのまま残す（ユーザーの裁定「新しいクレート」）。
- tacitype は記録の型をこのクレートから読み、sekkai の固定する rev を M008 の sekkai まで上げる（ユーザーの裁定「ログのクレートに置き版を上げる」）。上げても tacitype の fixture と samples の値は変わらないことを確かめる。
- fcitx5 のアドオンから Rust へ、アプリ名・フロントエンド・欄の種類・フォーカスの切れ目を渡す口を足す（E5、E8〜E10）。
- config.txt の新しいキー `log`・`log_xim`・`log_unknown_apps`・`log_english`・`log_exclude`（E7、E10〜E12）。
- sekkai の README にログの置き場・形式・消し方・止め方を書く。tacitype の README に import-log の手順を書く。
- 文書の点検の裁定: #1 は fix-doc（tacitype README の秘匿検査 `index` の説明に `*.log` と許可リスト外の `*.tsv` の拒否を書き足す）、#2 は fix-code（`scripts/sample-run.sh` の確かめる出力に `out/eval/run.json` を足す）（ユーザーの裁定「(1) fix-doc、(2) fix-code」）。

## Scope: out (vetoes)

ROADMAP M008 の Scope: out のとおり。主なものは次のとおり。

- 入力ログの送信、外部 API による推論 — 憲章の拒否
- 入力ログ・個人コーパス・派生物のコミット — 憲章の拒否
- ログを読み戻して変換に使うこと（履歴の学習）— 憲章の拒否
- ログの打鍵を tacitype の `sim` にそのまま再生する入力形式 — program SYNTHESIS「入力ログの設計」の次点
- 規則の既定値の変更 — M009
- ログの自動削除 — ROADMAP（消し方は README に書く）
- 流す動き・左の文脈の扱い・M004〜M007 の操作体系の変更 — 区切りは記録するだけ（E5）

## Constraints

- 憲章の制約をすべて引き継ぐ（`.project/CHARTER.md` § Constraints）。推論はローカルだけ、辞書・モデル・派生物・入力ログはコミットしない、Rust と Nix、速度の目安は所見。
- 決定は program SYNTHESIS（`.project/SYNTHESIS.md`）の「入力ログの設計」のとおり。
- 自動の確認は作者の動いている fcitx5 とデスクトップに触れない（private D-Bus と一時の `XDG_STATE_HOME`・`XDG_CONFIG_HOME` だけ）。自動の確認で作者の本物のログ置き場に書かない。
- ログの中身・確定文字列・コーパスの文を返答や成果物に引かない（件数と sha256 だけ）。
- sekkai と tacitype の両方の秘匿検査を通す。
- 出典番号は `sekkai M008 SCn/En/Nn` と書く。

## Current state (brownfield only)

- **What exists**（evidence-codebase.md、tacitype 1c7e1be、sekkai main bd24d27）:
  - tacitype のサブコマンドは bench・prep・sim・eval・learn で、`import-log` もログを読むコードもない。`prep` はファイルかディレクトリを取り、空でない 1 行を 1 段落にし、段落末で sim が全部流して左の文脈を消す。E5 は英字・数字のほか全角空白（sekkai の Space が入れる U+3000）や `，` でも文を落とす。`eval` は `<corpus>.summary.json` がないと走らない。既定の出力はリポジトリの中の `out/`（gitignore）。
  - tacitype は sekkai の `sekkai-rule`・`sweet-engine`・`sweet-zenz` を dfb66bd に固定している（sekkai main は bd24d27）。sweet-engine の paths.rs に `$XDG_STATE_HOME` の関数はない。
  - sekkai の config.txt は `crates/fcitx5/src/config.rs` が読み、真偽は `true`/`false` だけ。更新時刻が変わった後の最初のキーで読み直す。`Settings` は `Copy`。
  - fcitx5 のアドオン（engine.cpp）は `program()`・`frontendName()`・`CapabilityChangedEvent` を使わず、Preedit のフラグだけを見る。C の口にコンテキストの情報を渡す関数はない。
  - 流す文字列はすべて `crates/input/src/lib.rs` の `emit()` を通るが、きっかけは記録しない。打鍵は文節ごとに分けて持っていない。preedit が空のときの BackSpace は状態機械が false を返す。
  - preedit が空のときのフォーカスの移動は Rust に届かない（`deactivate`・`reset` は preedit があるときだけ `sweet_commit_all` を呼ぶ）。
  - sekkai の秘匿検査の検査 3 は fcitx5・input・rule のクレートでファイルに書く関数をすべて禁じ、許可の行を置かない。sweet-engine は範囲の外。
  - D-Bus の自動確認は private な fcitx5 でアプリ名（`sekkai-harness`）と capability flags を設定できる。
  - tacitype の秘匿検査は出力の書き先を確かめていない。コードの検査は `Session` と `hyper` を含む名前で落ちる。
- **Must not break**: M004〜M007 の動作（暗黙確定、config.txt の既存のキー、句読点、操作体系と表示、候補窓、英日の判別）、既存のテストと D-Bus の自動確認、両方のリポジトリの秘匿検査、tacitype の fixture と samples の値。
- **Doc-vs-code rulings**（DOCS-AUDIT.md の User rulings）:
  - #1 fix-doc、#2 fix-code — "(1) fix-doc、(2) fix-code (recommended)"
  - #3〜#7 accept-drift — "すべて accept-drift (recommended)"（以前の監査の accept-drift と同じ記述）
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

ROADMAP M008 の Risks のとおり。加えて次のもの。

- Hyprland の input-method-v2 で `program()` が空なら、既定（`log_unknown_apps` 無効）では作者の主な環境でログが残らない。計画の最初に作者の機で確かめ、空ならその時点で `log_unknown_apps` の既定を NEEDS-USER としてユーザーに裁定してもらう（ROADMAP）。
- 打鍵を文節ごとに持っていないので、流した文節の「打鍵」は近似になるおそれがある。plan で写し方を決める。
- tacitype の rev を上げると M007 の `judge_spelled` も入る。既定は `judge` と同じで数字は動かない見込み（M007 で確認）だが、fixture と samples で確かめる。
- fcitx5 が `deactivate` をフォーカスが外れるたびに呼ぶかは確かめていない（evidence-codebase.md）。

## Open questions

- None

## Corrections

- C1 2026-11-30: （define の確認で）書く場所 — "新しいクレート (recommended)"；型の共有 — "ログのクレートに置き版を上げる (recommended)"；値の書き方 — "両方を受け付ける (recommended)"；E5 の件数 — "理由ごとに全部出す (recommended)"；書き出し先 — "既定を外にし、中は拒む (recommended)"；空のフォーカス — "区切りを記録する (recommended)"；文書 2 件 — "(1) fix-doc、(2) fix-code (recommended)"；未確認 5 件 — "すべて accept-drift (recommended)"
- C2 2026-11-30: "承認 / 端と禁止は推奨どおり"
- C3 2026-11-30: （計画の確認で）"承認して build 開始"
