# Research Handoff

Phase: research
Status: complete
Intent: `.project/intent/INTENT.md`

## Dispatch

- `domain` — dispatched → `.project/research/evidence-domain.md` — 公開例文（Tatoeba）の取得元・形式・ライセンス・スナップショット、zenz の学習データとの重なり、zenz モデルカードのライセンスという外部の事実が必要
- `stack` — dispatched → `.project/research/evidence-stack.md` — 依存の木のソースを cargo のメタデータから引いて外部コマンド・通信箇所を検査する方法が必要
- `pitfalls` — dispatched → `.project/research/evidence-pitfalls.md` — 打鍵単位にしたときの計算量・所要時間と、打ちかけの読みで M001 の閾値が崩れるリスクを既存コードの上で見積もる
- `similar` — skipped → none — 比較対象の IME は M001 の設計メモで整理済みで、M002 に割り当てる RESEARCH 質問がない

## Question assignments

- `[RESEARCH] Tatoeba の日本語文の取得元・ファイル形式・ライセンス（CC BY 2.0 FR と CC0 の混在）と、固定できるスナップショットの取り方（週次の書き出しが変わる場合の sha256 の扱い）。` → `domain`
- `[RESEARCH] zenz v3.1 の学習データと Tatoeba の重なりの有無。` → `domain`
- `[RESEARCH] 打鍵単位での判定回数と所要時間の見積もり、主設定で早期確定 600 文節を得るのに要る文数、掃引を部分集合にする既定の文数。` → `pitfalls`
- `[RESEARCH] 打鍵単位で M001 の閾値・保留条件の既定値がそのまま使えるか（使えない場合は、既定値を変えずに掃引の結果として報告する）。` → `pitfalls`
- `[RESEARCH] 依存の木の外部コマンド・通信箇所を、cargo のメタデータからソースの場所を引いて検査する方法。` → `stack`
- `[RESEARCH] zenz v3.1 xsmall・small の固定 HF commit のモデルカードに書かれたライセンス（#5）。` → `domain`
