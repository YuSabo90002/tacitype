# Gap Review — 2: 実物の資産で端から端まで動くか — Hugging Face の固定出力の取得（URL と sha256 が実際に一致するか）と、実物の system.dict・zenz モデルでの sekkai-rule の Engine の判定（engine_model テストが一度も走っていない）

Reviewed HEAD: 1fb7d994bc5020562e91b22a29ced3a8764c3fd1
Member reviewed HEAD: sekkai 436f7f097c222b4f9b2c112ec75f5f98e65d715a
Gap verdict: pass
Risk: 実物の資産で端から端まで動くか — Hugging Face の固定出力の取得（URL と sha256 が実際に一致するか）と、実物の system.dict・zenz モデルでの sekkai-rule の Engine の判定（engine_model テストが一度も走っていない）
Waves checked: 1, 2

## Checked evidence

- **Check**: In a disposable sekkai clone at 436f7f097c222b4f9b2c112ec75f5f98e65d715a: (1) `out="$(nix build --no-link --print-out-paths .#default)"`; (2) `SEKKAI_DICT=$out/share/sekkai/system.dict SEKKAI_ZENZ=$out/share/sekkai/zenz-v3.1-xsmall CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release -p sekkai-rule --test engine_model -- --include-ignored`; (3) `curl -sSfL -o <f> https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/resolve/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/<f> && sha256sum <f>` for config.json, vocab.json, merges.txt, model.safetensors, plus `sha256sum $out/share/sekkai/zenz-v3.1-xsmall/*`
- **Observed**: (1) exit 0, out=/nix/store/5h1jmf27ahk5vkg0hw2w7axgc4b1wflz-sekkai-0.1.0 (system.dict 72962409 bytes; model.safetensors 45030848 bytes); (2) exit 0, `test segments_cover_the_reading ... ok`, `test result: ok. 1 passed; 0 failed; 0 ignored` (Engine::load with the real system.dict and zenz model, then judge of きょうはいいてんきです with contiguous segments covering the reading); (3) freshly downloaded sha256 — config.json f793a49a…b93dc, vocab.json 67fd752a…90e0f, merges.txt dde8cf4c…03ca7, model.safetensors 83d61449…53210 — each equals the declared value in nix/package.nix exactly, and the installed store files hash to the same four values; clone `git status --porcelain` empty afterward.
- **Reference**: sekkai nix/package.nix (zenzRepo/zenzRev/zenzFiles block); sekkai crates/rule/tests/engine_model.rs:9-27

## Finding

- **Found**: The pinned Hugging Face fixed-output URLs resolve today to exactly the declared sha256 values, the package builds with them, and the previously never-run asset test passes against the real built system.dict and zenz-v3.1-xsmall model.
- **Fix direction**: none
