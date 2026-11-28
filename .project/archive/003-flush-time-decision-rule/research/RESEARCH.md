# Research Handoff

Phase: research
Status: complete
Intent: `.project/intent/INTENT.md`

## Dispatch

- `domain` — skipped → none — 外部の事実（取得元・ライセンス・先行事例）を要する RESEARCH 質問がない。規則の中身はユーザーが define で示した設計（INTENT Corrections C1〜C7）で決まっている
- `stack` — dispatched → `.project/research/evidence-stack.md` — 既存の src/sim の上で、エンジン文節と正解文節の文字位置の対応づけ（E1・E2）と、新規則での `hold`・`right_context`・同音語保留の設定の扱いを、移行の手間と互換（`--rule m002`）を含めて調べる
- `pitfalls` — dispatched → `.project/research/evidence-pitfalls.md` — 新規則で preedit が長くなることによる判定回数・再評価時間・主設定の所要時間の悪化を、既存の測定記録と samples で見積もる。区切りのずれの頻度も samples で数える
- `similar` — skipped → none — 比較対象の IME は M001 の設計メモで整理済みで、M003 に割り当てる RESEARCH 質問がない

## Question assignments

- `` [RESEARCH] エンジン文節と正解文節の区切りがずれる場合に、E1・E2 の数え方を実装する方法（文字位置の対応づけ）と、samples でのずれの頻度。 `` → `stack`, `pitfalls`
- `` [RESEARCH] 新規則での判定回数・preedit 長・所要時間の見積もりと、Tatoeba 主設定が現実的な時間で完走するか。 `` → `pitfalls`
- `` [RESEARCH] 新規則での `hold` と `right_context` の関係（新規則では右の文脈が常に `hold` 以上あるため、`right_context` と同音語保留の `right_available < 1` が実質意味を持たなくなる。設定の扱いと文書化の方法）。 `` → `stack`
