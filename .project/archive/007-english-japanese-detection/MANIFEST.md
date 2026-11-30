# Archive — 007-english-japanese-detection

Milestone: english-japanese-detection
Shipped: 2026-11-30
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 4 done / 4 total  Review cycles used: 1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| 単体テストが、ローマ字として成り立たない英単語が英語として流れること、両方に読める語が保留中の文節になって右の文脈で決まること、明らかな英単語＋空白で左の保留が決定し英単語が猶予なしで流れることを固定して通る。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (sekkai-input test sections and the `english_model` findings); member crates/input/tests/english_classify.rs:19-58, crates/input/tests/english_space.rs:13-155, crates/input/tests/english_hold.rs:62-173, crates/input/src/english.rs:1-81; .project/plan/PLAN.md `## Held-out checks`; .project/intent/INTENT.md Corrections C4, C5; .project/review/wave-1.cycle1.md, .project/review/wave-2.cycle1.md |
| text-input-v3 のアプリで、手順を書いた確認に沿って、日本語の途中に英単語＋空白を打つと英単語がそのまま英語として流れ、その左の保留が決定する。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m007-walkthrough-record.md (section 「text-input-v3 — GNOME Text Editor (SC2)」); member docs/walkthrough.md:442-490 (procedure) and :669-672 (record format); .project/plan/PLAN.md `## Surface contract`; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness section) |
| X11 のアプリで、手順を書いた確認に沿って、英語とも日本語とも読める語が保留中の文節（ひらがなと英字のどちらにも確定していない状態）として残り、右の文脈を打つと決まる。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m007-walkthrough-record.md (section 「IM モジュール — mousepad (SC3)」); member docs/walkthrough.md:492-509 (procedure) and :669-672 (record format); .project/plan/PLAN.md `## Surface contract`; .project/intent/INTENT.md E6, E10, E14; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness `both ways` lines) |
| sekkai の秘匿検査が通り、判別の経路から打ち間違いの補正の関数（`correct_with_gain` など）が参照されていない（調べる範囲と合格の条件は E11）。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (sekkai `check-privacy:` and `check-privacy-test:` lines); member scripts/check-privacy.sh (check 3 `ref_re`), crates/input/src/english.rs:4; .project/intent/INTENT.md E11, N1, N2; .project/review/wave-2.cycle1.md T004/AC6 |

## Contents

- build/evidence.json
- build/members.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- review/FINAL.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-judge-spelled-real-model-findings.md
- tasks/T002-classify-english-space-flush.md
- tasks/T003-both-readable-hold-candidates-edit.md
- tasks/T004-worker-spellings-dbus-walkthrough-privacy.md

## Notes

- none
