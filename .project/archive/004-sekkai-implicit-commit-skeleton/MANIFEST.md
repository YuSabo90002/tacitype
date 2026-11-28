# Archive — 004-sekkai-implicit-commit-skeleton

Milestone: sekkai-implicit-commit-skeleton
Shipped: 2026-11-29
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 6 done / 6 total  Review cycles used: 1/1
Carried forward: 1 DOCS-AUDIT ruling(s)

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| ユーザーの承認の記録の後に作られた public の `YuSabo90002/sekkai` の `main` で、最初のコミットが親を持たない単独のコミットで、その本文に `https://github.com/frost-1256/sweet-ime`・`aff073b` の完全な SHA・v0.8.6 が書かれ、その tree の SHA が上流 `aff073b` の tree の SHA と一致する。sekkai は tacitype の `.project/MEMBERS.md` に Default branch `main`・Integration `direct` で登録されている。 | met | .project/MEMBERS.md; .project/STATE.md Log (2026-11-28 define line); sekkai scripts/check-provenance.sh; .project/review/final-gap-1.md |
| sekkai の LICENSE に sweet-ime の MIT の著作権表示が残り、README に sweet-ime・Mozc OSS 辞書・SudachiDict・zenz の出典とライセンスが書かれている。辞書もモデルも追跡されていない。 | met | sekkai LICENSE; sekkai README.md:47-72; .project/review/final-gap-1.md |
| sekkai の Nix flake から `nix build` で fcitx5 addon ができ、作者の Linux 機に導入して fcitx5 で `sekkai` の入力メソッドを有効にできる。sweet-ime と並べて入れても addon 名・入力メソッド名・設定とデータの置き場が衝突しない。zenz のモデルはコミットされずに、導入済みの addon から読まれる。 | met | PLAN.md Surface contract (sekkai の Nix flake); sekkai scripts/check-nix-output.sh; sekkai crates/engine/tests/paths_sekkai.rs; sekkai docs/walkthrough.md 導入; .project/review/final-gap-1.md; .project/review/final-gap-2.md; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-walkthrough-record.md |
| Hyprland 上の text-input-v3 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに日本語の一文を打つと、preedit の決定済みは漢字かな交じり・保留中はひらがなで出て、閾値に届き右に入力済み 3 文節がそろった文節から左から流れ、句点で保留が決定し、Enter で全部流れて改行が入る。preedit に印の文字は入らない。 | met | PLAN.md Surface contract (Hyprland); sekkai crates/input/src/lib.rs:143-345; sekkai crates/input/tests/short_sentence.rs; .project/review/final-gap-1.md; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-walkthrough-record.md |
| X11 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに同じ一文を入れられ、フォーカスを移すと preedit が全部流れる。 | met | PLAN.md Surface contract (X11); sekkai crates/input/tests/pending_romaji.rs; .project/review/final-gap-1.md; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-walkthrough-record.md |
| 状態機械の単体テストが、文字が末尾に入る・Space が空白・Enter が全部流して改行・句点類で保留を全部決定・フォーカス移動で全部流す・BackSpace が末尾の一打鍵を消す、の各動作と、数え方 `eng` がいちばん右の入力中の文節を数えないこと（`engall` との違い）を固定して通る。 | met | sekkai crates/input/tests/{keys,period,counting,pending_romaji}.rs; .project/review/final-gap-1.md |
| 共有クレートが sekkai のワークスペースにあり、`Judge`・`Engine`・`logic` と規則の中心を含み、「右の入力済み文節の数」を呼び出し側から受け取る口を持つ。旧 `Session` と `engine/tests/session.rs` はリポジトリにない。 | met | sekkai crates/rule/src/{engine,lib,rule}.rs; .project/review/final-gap-1.md; .project/review/final-gap-2.md |
| sekkai の秘匿検査が 5 検査とも通り、範囲外のクレート・simeji・更新確認・`reports.rs` がなく、fcitx5 クレートと状態機械から禁止の参照も通信の語もないことを示す。tacitype の既存の秘匿検査も通る。 | met | sekkai scripts/check-privacy.sh:78,166; sekkai scripts/privacy-allowlist.tsv; sekkai scripts/privacy-tsv-allowlist.tsv; .project/review/final-gap-1.md |

## Contents

- build/evidence.json
- build/members.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/RESEARCH.md
- research/SYNTHESIS.md
- research/evidence-capability-map.md
- research/evidence-codebase.md
- research/evidence-domain.md
- research/evidence-pitfalls.md
- research/evidence-stack.md
- review/FINAL.md
- review/final-gap-1.md
- review/final-gap-2.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-foundation-nix-rename.md
- tasks/T002-shared-rule-crate.md
- tasks/T003-implicit-commit-machine.md
- tasks/T004-fcitx5-integration-async.md
- tasks/T005-remove-old-session.md
- tasks/T006-sekkai-privacy-check.md

## Notes

- none
