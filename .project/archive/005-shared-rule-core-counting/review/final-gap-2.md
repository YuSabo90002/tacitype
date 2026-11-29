# Gap Review — 2: U1 で途中公開した sekkai の bound branch（origin の gsd-path/tacitype-M005 = dfb66bd）を、ship の close-members（direct）が受け付けて 20d3ebe まで進めて main に統合できるか、tacitype の固定した rev dfb66bd が統合後も main から辿れるか

Reviewed HEAD: 369059999c1734f99fa5d7c27695ce04bb1078df
Member reviewed HEAD: sekkai 20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a
Gap verdict: pass
Risk: U1 で途中公開した sekkai の bound branch（origin の gsd-path/tacitype-M005 = dfb66bd）を、ship の close-members（direct）が受け付けて 20d3ebe まで進めて main に統合できるか、tacitype の固定した rev dfb66bd が統合後も main から辿れるか
Waves checked: 1, 2, 3

## Checked evidence

- **Check**: `git -C /home/yuta/Documents/sekkai ls-remote origin; B=/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/bound/tacitype-M005; git -C $B rev-parse HEAD refs/heads/gsd-path/tacitype-M005; git -C $B merge-base --is-ancestor dfb66bd871aa767620ce422e3573b4bc5e11c463 20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a; git -C /home/yuta/Documents/sekkai merge-base --is-ancestor 6ceb66e16c875178c8189be62b54217a8368b363 20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a` plus a static read of integration.py `integrate_member` / `_publish_member_bound` / `_require_member_close` / `close_members`
- **Observed**: origin shows `20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a refs/heads/gsd-path/tacitype-M005` and `6ceb66e16c875178c8189be62b54217a8368b363 refs/heads/main`; the bound checkout's HEAD and local `gsd-path/tacitype-M005` are both 20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a, so `_require_member_close` (local bound == reviewed HEAD) holds; dfb66bd is an ancestor of 20d3ebe (exit 0); origin/main 6ceb66e is an ancestor of 20d3ebe (exit 0), so the reviewed HEAD has not yet reached main and the `--adopt-landed-member` branch is not taken — `integrate_member` creates the `--no-ff` merge onto origin/main. `_publish_member_bound` (integration.py:2617-2623) pushes only when the remote ref is absent, raises only when it differs from the reviewed HEAD, and does nothing when the remote equals the reviewed HEAD: with the live remote at 20d3ebe it accepts without a push, and close-members goes on to push the merge to main and the tag. Because dfb66bd is an ancestor of the merge's second parent 20d3ebe, tacitype's pinned rev dfb66bd becomes reachable from sekkai main after the merge (not reachable today, as expected before ship). STATE.md Log records the user ruling 「GitHub のブランチを 20d3ebe まで進める」 and the fast-forward dfb66bd -> 20d3ebe under lease dfb66bd.
- **Reference**: /home/yuta/Documents/tacitype/.claude/skills/path/scripts/integration.py:2617-2623, :2625-2631, :2634-2670, :2901; .project/STATE.md Log "member bound ref fast-forwarded on origin dfb66bd -> 20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a (lease dfb66bd)"; .project/research/SYNTHESIS.md U1 (Still unknown)

## Finding

- **Found**: Now that the ruled fast-forward is done, origin's sekkai bound branch equals the member reviewed HEAD 20d3ebe, so direct `close-members` accepts it with no adoption flag and can merge it into main with `--no-ff`. The pin dfb66bd is an ancestor of 20d3ebe, so it stays reachable from main after the integration. The U1 "Still unknown" item is resolved by the recorded user ruling and the fast-forward.
- **Fix direction**: none
