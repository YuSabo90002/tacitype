# Research Handoff

Phase: research
Status: complete
Intent: `.project/intent/INTENT.md`

## Dispatch

- `domain` — dispatched → `.project/research/evidence-domain.md` — 確信度の既定値（zenz の対数確率差・同音語の「有力」線引き）と、形態素から文節へのまとめ方の規則という領域知識が必要
- `stack` — dispatched → `.project/research/evidence-stack.md` — sweet-ime aff073b の API、モデル・辞書の入手元、Rust の Sudachi とグラフ出力の選定が必要
- `pitfalls` — dispatched → `.project/research/evidence-pitfalls.md` — 左文脈 40 文字切り詰めと KV キャッシュによる再評価時間の劣化リスクを調べる
- `similar` — skipped → none — 比較対象（Meltype、Mozkey、SKK/sekka）は設計メモで既に整理済みで、割り当てる RESEARCH 質問がない

## Question assignments

- `` [RESEARCH] sweet-ime `aff073b` の `sweet-engine`・`sweet-zenz`・`sweet-dictc` の実際の API と、外部クレートからの使い方（境界固定の再変換、上位複数経路、segments の取り方）。 `` → `stack`
- `[RESEARCH] zenz v3.1 xsmall・small の入手元・ファイル形式と、Mozc OSS 辞書の指定リビジョン。` → `stack`
- `[RESEARCH] 確信の閾値と同音語保留の「有力」線引きの既定値（zenz の対数確率の差の分布から）。` → `domain`
- `[RESEARCH] Rust で使える Sudachi（sudachi.rs 等）による読みの取得と、形態素から文節へのまとめ方の規則。` → `stack`, `domain`
- `[RESEARCH] 左文脈 40 文字切り詰めと KV キャッシュの効き方が再評価時間に与える影響。` → `pitfalls`
- `[RESEARCH] Rust でのグラフ出力手段（plotters 等）。` → `stack`
