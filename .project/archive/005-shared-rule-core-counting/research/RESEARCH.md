# Research Handoff

Phase: research
Status: complete
Intent: `.project/intent/INTENT.md`

## Dispatch

- `domain` — skipped → none — 外部の事実を要する RESEARCH 質問がない。8 問とも tacitype と sekkai のコードの上で答える
- `stack` — dispatched → `.project/research/evidence-stack.md` — 依存の切り替え（rev 固定・出どころの範囲・取得の順序・`tacitype::engine`）、出力への数え方の表示、config.txt の読み込みと再読込、zenz small の導入を、移行の手間と互換とともに調べる
- `pitfalls` — dispatched → `.project/research/evidence-pitfalls.md` — `stable:K` の定義と判定回数の同一視、hold 4 の範囲の拡張が、数字と互換をどう崩しうるかを、samples の試行も含めて調べる
- `similar` — skipped → none — 比較対象の IME は設計メモで整理済みで、割り当てる RESEARCH 質問がない

## Question assignments

- `` [RESEARCH] `stable:K` の正確な定義（M004 の捨てコードの定義をそのまま仕様にするか）と、IME の「主ループに反映された判定の回数」を tacitype の「読みが伸びた打鍵ごとの判定の回数」と同じものとして扱ってよいか `` → `pitfalls`
- `` [RESEARCH] 出力にどの数え方で数えたかを出す場所と形（run.json の欄か、metrics.csv の列か）を、M001・M002 の fixture のバイト一致を崩さずにどう決めるか `` → `stack`
- `` [RESEARCH] hold 4 の予備の測定に備えて `decision.hold` の範囲の検査（1..=3）を広げることを、この milestone の範囲に入れるか `` → `pitfalls`
- `` [RESEARCH] config.txt の読み込みと再読込の仕組み（M004 で消えた `settings_stamp`・`Options::parse` を上流 e9c02ca から手で取り込むか、新しく書き起こすか） `` → `stack`
- `` [RESEARCH] config.txt で zenz の small を選べるようにする方法（Nix で small も導入するか、利用者が置いたモデルを探すか） `` → `stack`
- `` [RESEARCH] `tacitype::engine` を sekkai の共有クレートの再公開として残すか、参照を共有クレートに書き換えるか `` → `stack`
- `` [RESEARCH] 出どころを sekkai に移す範囲（Cargo.toml の 2 クレートだけか、`fetch-assets.sh` の sweet-dictc と、文書・check-docs が名指しする sweet-ime の commit も移すか） `` → `stack`
- `` [RESEARCH] sekkai の変更の push を tacitype の rev 固定より前に置く順序と、オフラインの task Verify の前に sekkai の rev をネットワークで 1 回だけ取得する段階 `` → `stack`
