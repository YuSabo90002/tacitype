# Archive — 005-shared-rule-core-counting

Milestone: shared-rule-core-counting
Shipped: 2026-11-29
Final verdict: all criteria met; project verify passed
Waves: 3  Tasks: 7 done / 7 total  Review cycles used: 1/1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| tacitype の依存が、sekkai の共有クレートと `sweet-engine`・`sweet-zenz` を同じ sekkai の rev に固定する。そのうえで、tacitype の sim・eval コマンドについて次の 2 点が成り立つ。 `--rule m002` の fixture がバイト一致する。 M003 の samples の値が切り替え前と一致する。 | met | Cargo.toml:19-21; Cargo.lock:548-550, 647-649, 657-659; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (Output); .project/build/verify-ledger.jsonl; walkthrough outputs in /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m005-final-wt/ |
| tacitype の sim・eval コマンドが数え方 `gold`・`eng`・`stable:K` を受け取る。既定は `gold` で、出力にどの数え方で数えたかが出る。 | met | tests/sim_counting.rs; README.md:188, 199-201, 222, 287-292; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (Output); .project/plan/PLAN.md `## Held-out checks` E2 |
| Tatoeba 全文の主設定で、`eng` と `stable:3`（必要なら hold 4 の `eng`）の誤確定率と Wilson 95 % 区間が、`gold` の 5.57 % と並べて記録されている。決めた既定の数え方とその理由が、手順どおりに記録されている。外れた場合は、NEEDS-USER の裁定が記録されている。 | met | docs/public-corpus.md:15-29, 297-341; README.md:287-315; .project/tasks/T006-measure-counting-docs.md (Log); tests/counting_doc.rs; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md |
| sekkai の設定ファイル config.txt に、閾値・hold・保留条件・読点の扱い・区切りの安定 K・zenz のモデルを書けば、導入済みの sekkai が再読込し、その値で流れ方が変わる。これを手順を書いた確認で確かめる。書かないときは、測定で決めた既定値で動く。K が主ループに反映された判定の回数で数えられることを、単体テストが固定する。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m005-walkthrough-record.md; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness output and the workspace tests config_txt.rs, reload.rs, stable_k.rs); member docs/walkthrough.md:197-280, 349-365; .project/plan/PLAN.md `## Surface contract` (config.txt) and `## Held-out checks` E6, E8 |
| tacitype の文書について、次の 3 点が成り立つ。DOCS-AUDIT #10 の行には、取り込んだ task の id が入っている。 楽観分を 74.4 %・位置ずれ 20.9 % と書いている。 近似であることを明記している。 README の samples の eval 所要時間が実測に合っている（文節単位と打鍵単位の両方）。 | met | .project/research/DOCS-AUDIT.md:252, 277; docs/public-corpus.md:15-29; README.md:101-105; .project/tasks/T006-measure-counting-docs.md (Log); /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md |
| tacitype の秘匿検査と sekkai の秘匿検査が、両方通る。tacitype の検査は、`*.log`・`*.tsv` を足した検査 2 と、更新した検査 5 を含む。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (stdout check-privacy blocks); scripts/privacy-allowlist.tsv; scripts/privacy-tsv-allowlist.tsv; member scripts/privacy-allowlist.tsv; member scripts/privacy-tsv-allowlist.tsv |
| sekkai と tacitype の単体テストが、`gold`・`eng`・`stable:K` のそれぞれで次の 2 点を固定して通る。成功基準 3 の測定の記録は、この扱いで数えたことを示す。 「、」だけの文節は、右の入力済み文節の数に入らない。 前の文節が流れたときは「、」も一緒に流れ、preedit に単独で残らない。 | met | tests/sim_punct.rs:104, 184-346; member crates/input/tests/punct.rs; member crates/rule/tests/punct.rs; member crates/input/tests/stable_k.rs; docs/public-corpus.md:297-321; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; .project/plan/PLAN.md `## Held-out checks` E9, E10 |

## Contents

- build/evidence.json
- build/members.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/RESEARCH.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- research/evidence-pitfalls.md
- research/evidence-stack.md
- review/FINAL.md
- review/final-gap-1.md
- review/final-gap-2.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- review/wave-3.cycle1.md
- tasks/T001-shared-rule-punct-stable.md
- tasks/T002-compat-fence-6ceb66e.md
- tasks/T003-pin-rev-counting-punct.md
- tasks/T004-input-punct-stable-reload.md
- tasks/T005-zenz-small-swappable-worker.md
- tasks/T006-measure-counting-docs.md
- tasks/T007-config-txt-reload-defaults.md

## Notes

- none
