# Research Handoff

Phase: research
Status: complete
Intent: `.project/CHARTER.md`

## Dispatch

- `domain` — dispatched → `.project/research/evidence-domain.md` — fcitx5 と Wayland（text-input・input-method）の preedit 装飾・候補窓・surrounding text の能力、入力ログで記録してはいけない場面の検出という外部の仕様の事実が必要
- `stack` — dispatched → `.project/research/evidence-stack.md` — sweet-ime（aff073b）の fcitx5 addon と入力セッション層の構造、M003 の規則のコード（tacitype `src/sim`）を sekkai と共有する方法を、移行の手間とともに調べる
- `pitfalls` — dispatched → `.project/research/evidence-pitfalls.md` — 実際の入力で正解の境界なしに「右の入力済み文節」を数えるときの誤り方、入力ログの形式・変換と秘匿の落とし穴を、tacitype の既存コードと記録の上で見積もる
- `similar` — skipped → none — 比較対象の IME（SKK・sekka・Meltype・Mozkey）は設計メモで整理済みで、割り当てる RESEARCH 質問がない
- `capability-map` — dispatched → `.project/research/evidence-capability-map.md` — sweet-ime にすでにあるものと、sekkai で新しく作る・差し替えるものの対応表を、憲章の範囲の各項目について作る

## Question assignments

- `` [RESEARCH] sweet-ime の fcitx5 addon（crates/fcitx5）と入力セッションの層の作り。どこを差し替えれば M003 の規則と設計メモの操作体系を載せられるか、差し替えの規模はどれくらいか。 `` → `stack`, `capability-map`
- `` [RESEARCH] M003 の規則のコード（tacitype `src/sim`）を sekkai と共有する方法。sekkai 側に移す、共通のクレートにする、tacitype から依存する、のどれにするか。 `` → `stack`
- `` [RESEARCH] fcitx5 と Wayland の text-input・input-method で、preedit の下線・一区間の強調・候補窓・surrounding text がどこまで使えるか。 `` → `domain`
- `` [RESEARCH] 実際の入力では、流す条件の「右の入力済み文節」を正解の境界なしにどう数えるか（エンジンの区切り、判定回数など）。 `` → `pitfalls`
- `` [RESEARCH] 入力ログの形式と、tacitype の入力形式への変換。パスワード欄など、記録してはいけない場面の検出。 `` → `domain`, `pitfalls`
