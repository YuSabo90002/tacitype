# Archive — 006-operation-and-display

Milestone: operation-and-display
Shipped: 2026-11-29
Final verdict: all criteria met; project verify passed
Waves: 4  Tasks: 10 done / 10 total  Review cycles used: 2/1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| 状態機械の単体テストが、設計メモ「操作体系」の普段の入力中・候補表示中・編集モード中の表と強制確定の場面の表を一行ずつ固定して通る。表の「案」と未決事項の行は、この INTENT のユーザー裁定（Constraints の「キーの裁定」）のとおりに固定する。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (lines 451-600, 795-805 and the harness section); member crates/input/tests/escape.rs:99-151, crates/input/tests/candidate.rs:223-263, crates/input/tests/comma.rs:129-165, crates/input/tests/reselected.rs:1-60, crates/input/src/lib.rs:266-268 and 1413-1418; .project/plan/PLAN.md `## Held-out checks`; .project/intent/INTENT.md Corrections C4 and C5; .project/review/wave-4.cycle1.md |
| text-input-v3 のアプリで、手順を書いた確認に沿って、普段の入力・候補表示中・編集モード・強制確定の場面の各キーが表どおりに動き、候補表示中は fcitx5 の候補窓に範囲と候補が出る。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (text-input-v3 GNOME Text Editor, KWrite, Firefox; 「Re-check after patch wave 4」); .project/plan/PLAN.md `## Surface contract` text-input-v3 and 「Wave 4 の作者の再確認」 1 and 4; .project/review/wave-4.cycle1.md T009; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness `first Ctrl+J:` lines) |
| text-input-v1 のアプリで、手順を書いた確認に沿って、同じ各キーが表どおりに動き、候補窓に範囲と候補が出る。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (text-input-v1 — Chromium; 「Re-check after patch wave 4」 last three bullets); .project/plan/PLAN.md `## Surface contract` text-input-v1 step 1 and 「Wave 4 の作者の再確認」 2; INTENT E18, C4 |
| IM モジュールのアプリで、手順を書いた確認に沿って、決定済み（漢字かな交じり・下線）と保留中（ひらがな・下線）が区別して見え、候補表示中は先頭の文節だけが強調される。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (IM モジュール — mousepad); .project/plan/PLAN.md `## Surface contract` IM モジュール; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md |
| XIM のアプリで、手順を書いた確認に沿って、各キーが表どおりに動き、区間ごとの下線と先頭の強調が見え、候補窓が出る。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (XIM — xterm 410; 「Re-check after patch wave 4」 last bullet); .project/plan/PLAN.md `## Surface contract` XIM and 「Wave 4 の作者の再確認」 3; INTENT E20, C4; .project/review/wave-4.cycle1.md T010 |
| fcitx5 の候補窓に、候補表示中の範囲（`setAuxDown`）と、同じ範囲の別表記と区切りの違う候補が出る。sekkai 独自の候補窓は使われていない（調べる範囲と合格の条件は E13）。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md (候補窓; 「Re-check after patch wave 4」); /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (harness, check-privacy lines 1442-1453, check-privacy-test); .project/plan/PLAN.md `## Surface contract` fcitx5 の候補窓 |
| どの経路の確認でも、編集モードではカーソルのある文節だけがローマ字で出て、preedit に印の文字も色も入らない（調べる範囲と合格の条件は E14）。保留が句点まで延びる長い文でも preedit が表示される。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; member crates/input/tests/preedit_limit.rs, crates/input/tests/edit_mode.rs; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m006-walkthrough-record.md; .project/plan/PLAN.md `## Held-out checks` E11 |
| 移動キー・フォーカス移動・クリックの後、確定ログ（左の文脈）が無効になることを単体テストが固定し、sekkai の秘匿検査が surrounding text の書き換えがないことを示して通る（調べる範囲と合格の条件は E15）。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (lines 529-538, 596-600, 1442-1453); member crates/input/tests/forced.rs, crates/input/tests/reselected.rs, scripts/check-privacy.sh |
| tacitype の文書が DOCS-AUDIT #25〜#29 の推奨どおりに直り、tacitype の check-docs と秘匿検査が通る。#25〜#29 の行には、取り込んだ task の id が入っている。 | met | sidecar README.md:358, docs/sweet-ime-gaps.md:73-76, docs/public-corpus.md:283-284, .project/research/DOCS-AUDIT.md:279-283 and 313-317; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md |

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
- review/PATCH-FINDINGS.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-1.cycle2.md
- review/wave-2.cycle1.md
- review/wave-4.cycle1.md
- tasks/T001-candidate-mode-forced-commit.md
- tasks/T002-candidate-window-keysym-harness.md
- tasks/T003-edit-mode-escape-preedit-limit.md
- tasks/T004-comma-setting-paths-walkthrough.md
- tasks/T005-docs-audit-25-29.md
- tasks/T006-fix-wave-1-cycle-1.md
- tasks/T007-comma-fullwidth-e4-candidate-return.md
- tasks/T008-candidate-approval-flushes.md
- tasks/T009-first-convert-popup-anchor.md
- tasks/T010-walkthrough-v1-record-xim-launch-lines.md

## Notes

- none
