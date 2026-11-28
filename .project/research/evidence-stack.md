# Evidence — stack

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: stack
Questions assigned: 出力にどの数え方で数えたかを出す場所と形（run.json の欄か、metrics.csv の列か）を、M001・M002 の fixture のバイト一致を崩さずにどう決めるか; config.txt の読み込みと再読込の仕組み（M004 で消えた `settings_stamp`・`Options::parse` を上流 e9c02ca から手で取り込むか、新しく書き起こすか）; config.txt で zenz の small を選べるようにする方法（Nix で small も導入するか、利用者が置いたモデルを探すか）; `tacitype::engine` を sekkai の共有クレートの再公開として残すか、参照を共有クレートに書き換えるか; 出どころを sekkai に移す範囲（Cargo.toml の 2 クレートだけか、`fetch-assets.sh` の sweet-dictc と、文書・check-docs が名指しする sweet-ime の commit も移すか）; sekkai の変更の push を tacitype の rev 固定より前に置く順序と、オフラインの task Verify の前に sekkai の rev をネットワークで 1 回だけ取得する段階

調べ方: evidence-codebase.md の 17 件を前提にし、重ならない点だけを足した。手で動かした確認は、使い捨てのクローン（scratchpad `m005-stack-gitdep`、tacitype 56654ef を clone）だけで行った。tacitype と sekkai の checkout は読むだけで、何も変えていない。手順は次のとおり。(1) Cargo.toml の `sweet-engine`・`sweet-zenz` を `git = "https://github.com/YuSabo90002/sekkai", rev = "6ceb66e16c875178c8189be62b54217a8368b363"` に替え、同じ URL と rev の `sekkai-rule` を足した。(2) ネットワークありで `nix develop -c cargo fetch` を 1 回だけ実行した。(3) `src/engine` を消して、src/lib.rs を `pub use sekkai_rule as engine;` にした。`Engine::load` の 6 箇所は、`Assets::system_dict()`・`zenz_dir(m)` を渡す形に直した。(4) それ以降は、すべて `CARGO_NET_OFFLINE=true` で実行した。走らせたのは、`cargo check --all-targets --release`、`cargo test --release`、`sim_keystroke_compat`・`sim_bunsetsu_compat`（`--include-ignored`）、`scripts/check-privacy.sh`。資産は、primary の `assets/` の symlink を写して使った。Tatoeba は走らせておらず、`~/.cache/tacitype/corpus` も読んでいない。

## Finding: sekkai の git 依存（6ceb66e）に切り替え、`tacitype::engine` を再公開にしても、M001・M002 の fixture はバイト一致する

- **Claim**: 使い捨てのクローンで、3 クレートを sekkai 6ceb66e の git 依存にし、`src/engine` を `pub use sekkai_rule as engine;` に替えた（`Engine::load` の 6 箇所だけを直した）。その状態をオフラインで確かめた結果は次のとおり。`cargo check --all-targets --release` は exit 0。`cargo test --release` は 29 バイナリで 145 passed / 0 failed / 33 ignored で、切り替え前と同じ数。`bunsetsu_eval_matches_m001_except_the_time_column` は ok（87.10 s）。`keystroke_eval_matches_m002_except_the_time_column` は ok（217.28 s）。この確認では、`judge_and_flush` を共有クレートの `hold_reasons`・`flush_count` に差し替えていない。
- **Source**: scratchpad `m005-stack-gitdep`（Cargo.toml、src/lib.rs、`cargo test` の出力）; tests/sim_keystroke_compat.rs:93-103; tests/sim_bunsetsu_compat.rs
- **Confidence**: high
- **Why it matters here**: SC1 の前半（依存の切り替えと `--rule m002` の fixture の一致）は、依存の切り替えだけなら崩れないと実測で言える。互換を崩しうるのは、規則の中心の差し替えと句読点の新しい扱いに絞られる（M003 の samples の値の一致は今回は未実測）。

## Finding: 同じ git URL と rev で 3 クレートを指定すると、sweet-engine は 1 つの出どころにまとまり、Cargo.lock の差分は小さい

- **Claim**: Cargo は git リポジトリの木をたどって、要求されたクレートの Cargo.toml を探す（Cargo Book）。`cargo fetch` の出力は `Adding sekkai-rule / sweet-engine / sweet-zenz v0.8.6 (…sekkai?rev=6ceb66e…#6ceb66e1)` の 3 行で、Cargo.lock の差分は +14/-2 行だった。`cargo tree -i sweet-engine` を見ると、sekkai-rule・sweet-zenz・tacitype の 3 つが、同じ `sekkai?rev=6ceb66e…` の sweet-engine 1 つに依存している。sekkai-rule の中の `sweet-engine = { path = "../engine" }` も、git の出どころの同じパッケージに解決された。`cargo tree -d` に出る重複は syn・thiserror など既存のものだけで、sweet-* はない。
- **Source**: https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html（"traverses the file tree to find `Cargo.toml` file for the requested crate anywhere inside the `git` repository"）; scratchpad `m005-stack-gitdep` の `cargo fetch`・`cargo tree -d`・`cargo tree -i sweet-engine`・`git diff --stat Cargo.lock`
- **Confidence**: high
- **Why it matters here**: evidence-codebase.md が心配した「別の出どころの同名クレートが 2 つできる」は、3 つの URL と rev の文字列を完全にそろえれば起きない。URL の表記（`.git` の有無など）がずれると別の出どころになる（推論）。そのため、3 行で同じ文字列を使うことを task の受け入れ条件にするのがよい。

## Finding: rev を固定した後は、`cargo fetch` を 1 回実行すれば、以後の check・test はオフラインで通る

- **Claim**: Cargo Book の cargo fetch の説明は「Subsequent Cargo commands will be able to run offline after a `cargo fetch` unless the lock file changes」。クローンでも、ネットワークありの `cargo fetch` を 1 回実行した後は、`CARGO_NET_OFFLINE=true` の check・test・check-privacy（`cargo metadata` を使う）がすべてネットワークなしで走った。取得した sekkai は `~/.cargo/git/db` に入り、primary と Verify 用の作業ツリーで共有される（同じユーザーの cargo のキャッシュ）。
- **Source**: https://doc.rust-lang.org/cargo/commands/cargo-fetch.html; scratchpad `m005-stack-gitdep` の実行記録
- **Confidence**: high
- **Why it matters here**: 「ネットワークで 1 回だけ取得する段階」は、rev を固定した Cargo.toml・Cargo.lock を作る段階に置き、その後に `cargo fetch` を 1 回実行すればよい。Cargo.lock の sekkai の rev が変わるたびに、取得は 1 回ずつ要る。

## Finding: パイプラインの実行時は、メンバーの作業を build 中に push する手順を持たない。member の push は ship の integration だけで行う

- **Claim**: メンバーの ref の push は、integration.py の `_push_member_ref` が `members.authorize_push` で許可を書いてから行う（integration.py:2604-2614）。呼び出し元は ship の integration（`_publish_member_bound` など）だけで、`authorize_push(` の呼び出しは、ほかのスクリプトにない。`git_guard.py` の `member_pre_push_violations` は、メンバーの bound branch（`gsd-path/<coordinator>-…`）の作業を含む push を、許可がなければ拒む（:607-643）。どの ref 名に push しても拒まれる。いまの sekkai の checkout には、member の hook がまだ入っていない（`.git/hooks` に sample 以外のファイルがない）。sekkai の integration は `direct`（MEMBERS.md）。
- **Source**: /home/yuta/Documents/tacitype/.claude/skills/gsd-path/scripts/integration.py:2604-2625; git_guard.py:607-643; members.py:54-58, 426-428; .project/MEMBERS.md; `ls /home/yuta/Documents/sekkai/.git/hooks`
- **Confidence**: high
- **Why it matters here**: 「sekkai の変更の push を tacitype の rev 固定より前に置く」は、同じ milestone の build の中では、実行時の決まった手順としては存在しない。区切りの安定 K と句読点の扱いを含む sekkai の commit を tacitype が固定するには、次の 2 つが要る。(a) build の途中で、メンバーの bound branch を許可つきで publish する手順。(b) その手順を runtime に足すか、user の裁定で 1 回だけ手で行うか。どちらかを decide か plan で決める必要がある（NEEDS-USER の候補）。

## Finding: direct の integration は、メンバーの commit を main の 2 番目の親として残すので、bound branch 上の rev の固定は ship の後も有効なまま

- **Claim**: メンバーの integration は、origin の main から作業ツリーを作り、`git merge --no-ff -m <subject> <reviewed_head>` で merge する（integration.py:2584-2597）。merge commit の 2 番目の親が reviewed_head なので、bound branch の commit は main から到達できる。Cargo Book によれば、`rev` には commit hash を書け、Cargo.lock は `cargo update` までその commit を固定する。
- **Source**: integration.py:2584-2600; https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html
- **Confidence**: medium
- **Why it matters here**: tacitype が固定する rev は、ship の後の main の merge commit でなくてよい。bound branch 上の、push 済みの sekkai の commit で足りる。ただし、bound branch が消えた後の GitHub からの取得は、main から到達できることに頼る（推論。ブランチを消した後の取得は実測していない）。

## Finding: 依存を切り替えると、検査 5 の実測から simeji の 1 行が消え、許可リストと実測は 10 行で一致する見込み

- **Claim**: git 依存の状態で `scripts/check-privacy.sh` を走らせた。検査 5 の差分は `-lib sweet-engine 0.8.6 src/simeji.rs exec_cmd 3` の 1 行だけで、ほかの行は一致した。検査 2・3・4 は ok。検査 1 は、クローンを変更したので NG になった（予想どおり）。
- **Source**: scratchpad `m005-stack-gitdep` の `check-privacy.sh` の出力; scripts/privacy-allowlist.tsv:15
- **Confidence**: high
- **Why it matters here**: evidence-codebase.md の「10 件になる見込み」（medium）が、git 依存の実測で確かめられた。SC6 の検査 5 の更新は、許可リストのこの 1 行を消すことと、tests/check_privacy.rs のテスト 2 件を直すことで足りる。

## Finding: 依存を sekkai に移すと、check-docs が要求する「フォークしていない」が事実に合わなくなる

- **Claim**: `check-docs.sh:117` は、docs/sweet-ime-gaps.md に「フォークしていない」があることを要求する。さらに `:96, :119` は、README と gaps に `aff073b…` があることを要求する。gaps の冒頭は「sweet-ime はフォークしていない。依存は上の commit のまま変更せずに使い」と書く。README.md:347 と :372 も同じ立場で書かれている。一方、sekkai の crates/engine は e9c02ca（木は aff073b と同じ `37ff47ba…`）から変わっている。converter.rs の `apply_options` が消え、`paths.rs` が書き換わり、simeji.rs などが削除された（evidence-codebase.md）。crates/dictc と crates/zenz には、e9c02ca 以降の差分がない（`git diff --stat e9c02ca origin/main -- crates/dictc crates/zenz` は空）。
- **Source**: scripts/check-docs.sh:96, 113-125; docs/sweet-ime-gaps.md:1-12; README.md:345-348, 372; sekkai `git cat-file -p e9c02ca`; aff073b checkout の `git rev-parse HEAD^{tree}`
- **Confidence**: high
- **Why it matters here**: 出どころを移す範囲を Cargo.toml の 2 クレートだけにしても、文書の「フォークしていない」と check-docs の要求は書き換えが要る（SC5 の文書の task に入る）。`aff073b` は、sekkai が取り込んだ元の commit として残せる。そうすれば、check-docs の commit の要求は文言を変えずに通せる。

## Finding: sweet-dictc の出どころは、移しても辞書の中身は変わらないはずだが、取得と再ビルドが 1 回要る

- **Claim**: `fetch-assets.sh` は、`cargo install --git $SWEET_REPO --rev $SWEET_REV sweet-dictc` で辞書の作成ツールを入れる（:162-176）。system.dict のキャッシュの置き場は、名前に `sweet-${SWEET_REV}` を含む（:178）。assets/system.dict の symlink も、`…_sweet-aff073b…/system.dict` を指す。sekkai にも同じ名前のパッケージ `sweet-dictc` がある（crates/dictc/Cargo.toml）。crates/dictc の中身は、取り込み以後変わっていない。ただし、dictc が依存する sweet-engine は変わっている（辞書の読み書きの dict.rs は無変更、evidence-codebase.md）。
- **Source**: scripts/fetch-assets.sh:17-18, 162-190; `ls -la assets/`; sekkai `git show origin/main:crates/dictc/Cargo.toml`
- **Confidence**: medium
- **Why it matters here**: sweet-dictc まで sekkai に移すと、キャッシュの置き場が変わる。そのため、system.dict を作り直す工程（ネットワークでの取得と数分のビルド）と、辞書がバイト一致するかの確認が増える。ROADMAP が名指ししているのは、`sweet-engine`・`sweet-zenz` の出どころだけ。dictc を移さなければ、M001〜M003 の測定が使った辞書をそのまま使い続けられる。

## Finding: `tacitype::engine` は `pub use sekkai_rule as engine;` で保てる。直すのは `Engine::load` の 6 箇所だけ

- **Claim**: クローンでは、`src/engine` を消して `pub use sekkai_rule as engine;` にした。それだけで、tests 10 ファイルの `use tacitype::engine::{…}` と `tacitype::engine::logic::{…}` は、書き換えずにコンパイルが通った。テストの模擬の判定器が実装する `Judge` も、そのまま通った。失敗したのは、引数の形が変わった `Engine::load` だけだった。src/sim/mod.rs:1115、src/eval/mod.rs:221、src/learn/mod.rs:165、examples/calibrate.rs:63, 603、tests/engine_model.rs:9 の 6 箇所で、`(&Assets, Model, opts)` から `(&Path, &Path, opts)` に変わる。
- **Source**: scratchpad `m005-stack-gitdep`（src/lib.rs、`grep -rn Engine::load`、`cargo check --all-targets` の exit 0）; sekkai crates/rule/src/lib.rs:16-22, engine.rs:146
- **Confidence**: high
- **Why it matters here**: 再公開にすれば、tests の書き換え（23 行）を避けられる。そのぶん、task の `files` と差分が小さくなり、互換の確認が依存の切り替えだけに絞れる。参照を `sekkai_rule` に書き換える案は、同じ挙動のまま差分を増やすだけになる。`Assets` から 2 つのパスを出す小さな関数（例: `Assets::load_engine`）を 1 つ置けば、6 箇所の直しも 1 行ずつで済む（推論）。

## Finding: 数え方は SimConfig の欄にすると run.json に自動で出る。この形は M003 の `rule`・`right_reading` で使った前例どおり

- **Claim**: M003 は `rule`・`right_reading` を `SimConfig` の `#[serde(default)]` の欄として足した（src/sim/config.rs:96-102）。どちらも metrics.csv の列には足していない（`METRICS_HEADER_KEYSTROKE` に列がない）。テストはこれを `run["config"]["rule"]` で確かめている（tests/sim_keystroke_compat.rs:104、sim_bunsetsu_compat.rs:120-121、sim_flush_samples.rs:55）。`run_json` は `"config": cfg` を丸ごと書く（src/sim/mod.rs:1072-1080）。互換テストが fixture と比べるのは、時間の列を除いた metrics.csv だけで、run.json の fixture はない（tests/fixtures は m001・m002 の metrics.csv と tatoeba-mini.tsv）。eval_cli.rs:188 は run.json を 2 回の実行どうしで比べるので、欄が増えても通る。
- **Source**: src/sim/config.rs:90-110; src/sim/mod.rs:1072-1080; src/eval/metrics.rs:57-60; tests/sim_keystroke_compat.rs:93-110; tests/eval_cli.rs:33-36, 188-193; `ls tests/fixtures`
- **Confidence**: high
- **Why it matters here**: SC2（E3）の「出力にどの数え方が出る」を `config.counting`（既定 `"gold"`）で満たせば、metrics.csv の 1 行目と行の並びは変わらない。そのため SC1 の fixture の一致は崩れない。E4 は、数字を metrics.csv から写すことを求める。その記録は、同じ出力先の run.json で数え方を示す形になる。`stable:K` は、run.json の中で `"stable:3"` の文字列にするか、`{kind, k}` にするかを決める必要がある（未決）。

## Finding: 上流の `Options::parse` は、E6 の「不正な値はその key だけ既定値に戻し、ログに 1 行」を満たさない。取り込める形は `key = value`・`#` の注釈だけ

- **Claim**: aff073b の `Options::parse` は、行を `#` で切り、`split_once('=')` で分ける。知らない key は黙って無視する（`_ => {}`）。真偽の値は `1|true|on|yes` 以外をすべて false にするので、不正な値を見分けない。数値は parse に失敗すると黙って前の値のままにする。ログは出さない（session/options.rs:90-131）。項目も live_conversion などの sweet-ime のもので、規則の項目はない。sekkai main には `paths::config_file()` と `paths::modified()` が残っている（crates/engine/src/paths.rs:31-39）。
- **Source**: ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/engine/src/session/options.rs:90-131; sekkai `git show origin/main:crates/engine/src/paths.rs`
- **Confidence**: high
- **Why it matters here**: 上流から手で取り込めるのは、行の書き方と注釈の規則（約 10 行）だけ。E6 の知らない key のログ、不正な値の key ごとの既定値、E2 の K ≥ 1 の検査、E1 の `punct = "count"|"attach"` は、新しく書くことになる。`Options` の型そのものは使えない。sekkai-rule の `RuleConfig` に読み込みの関数を置くと、tacitype の CLI の検査（終了コード 2）と同じ値の範囲を共有できる（推論）。

## Finding: 上流の再読込は、打鍵ごとに設定ファイルの mtime を比べる方式で、sekkai に残った部品で作り直せる

- **Claim**: aff073b の fcitx5 は、`settings_stamp()` で 3 ファイルの `paths::modified` を配列にする（crates/fcitx5/src/lib.rs:88-94）。そして、キーの処理の入口（:221）で `reload_settings_if_changed` を呼び、mtime が前と違えば再読込する（:159-174）。ファイルが消えると stamp が `None` に変わるので、その場合も再読込が起きる。sekkai main の `SweetContext` には stamp の欄がなく、`InputMachine::new(RuleConfig::default())` で設定を固定している。`InputMachine` は `cfg` を private の欄に持つ。`apply_judgment` で `hold_reasons(resp, &self.cfg, …)` と `self.cfg.hold` を使い（crates/input/src/lib.rs:95, 129-131, 246-274）、`judge_ticket` で `self.cfg.right_context` を使う（:242）。設定を差し替える関数はない。
- **Source**: aff073b crates/fcitx5/src/lib.rs:88-94, 155-174, 221; sekkai `git show origin/main:crates/fcitx5/src/lib.rs`（:145-160）; `git show origin/main:crates/input/src/lib.rs`（grep 結果の行）
- **Confidence**: high
- **Why it matters here**: 再読込は「`process_key` の入口で config.txt の mtime を比べ、違えば読み直して `InputMachine` の `cfg` だけを差し替える」形で作れる。preedit には触れない。これで E8 の「次の判定から効き、いまの preedit を流さない」を満たせる。ただし、作業スレッドで実行中の判定の結果は、新しい `cfg` で適用される。その判定は古い `right_context` で依頼されている。この扱いを、E8 の held-out テストでどちらに固定するかを決める必要がある。E7（ファイルがない・空）は既定値になる。

## Finding: zenz の small は、Nix で xsmall と同じ方法で導入できる。ハッシュは tacitype に固定済みだが、モデルを切り替えるには判定器の作り直しが要る

- **Claim**: sekkai の nix/package.nix は、xsmall の 4 ファイルを HF の rev 固定 URL と sha256 の `fetchurl` で取り、`$out/share/sekkai/zenz-v3.1-xsmall/` に入れる（:35-49, 106-110）。tacitype の fetch-assets.sh には、small の rev `344612e331bf3ba752a9bfef6633c93c6b933ebb` と 4 ファイルの sha256 がすでに固定されている（:42, 53-58）。small は config.json と model.safetensors が xsmall と違う。キャッシュの大きさは、small が 173M、xsmall が 44M（`du -sh`）。fcitx5 は、`MODEL_DIR = "zenz-v3.1-xsmall"` で 3 つの場所を探す。`SEKKAI_ZENZ`、`SEKKAI_DATADIR/MODEL_DIR`、`data_dir/MODEL_DIR` の順（crates/fcitx5/src/lib.rs:47, 68-81）。`Zenz::load` は、HF 形式のディレクトリと `.swz` のどちらも読む（crates/zenz/src/lib.rs:47-65）。判定器は、process 全体で 1 つの `OnceLock<Option<JudgeWorker>>` で、`Engine` を作業スレッドに渡してしまうので、後から差し替える口がない（lib.rs の `worker()`、worker.rs:41-50）。
- **Source**: sekkai `git show origin/main:nix/package.nix`; scripts/fetch-assets.sh:40-58; `du -sh ~/.cache/tacitype/zenz-v3.1-*`; sekkai crates/fcitx5/src/lib.rs, worker.rs; crates/zenz/src/lib.rs
- **Confidence**: high
- **Why it matters here**: 「Nix で small も入れる」は、既存の xsmall の手順を 1 組複製するだけで済む。ハッシュは tacitype の値を写せる。導入の大きさは約 173M 増え、zenz の CC BY-SA のライセンス文も small の分が要る。「利用者が置いたモデルを探す」は、`data_dir/zenz-v3.1-small` を候補に足すだけで、Nix を変えずに済む。ただしその場合、SC4 の確認は利用者の手での導入に頼る。どちらの案でも、config.txt の `zenz_model` を再読込で効かせるには、作業スレッドの判定器を作り直す仕組みが新しく要る。small の読み込みにかかる時間は測っていない。再読込で切り替えず、次の起動から効く形にすれば、この仕組みはいらない。その場合は、SC4 の「再読込し、その値で流れ方が変わる」の解釈を決める必要がある。

## Finding: sekkai の秘匿検査には、ファイルへの書き込みを調べる検査がない

- **Claim**: sekkai の scripts/check-privacy.sh の 5 検査は、次の 5 つ。(1) 作業ツリーが clean。(2) 追跡している辞書・モデル・`*.jsonl`・`*.log`・名指し以外の `*.tsv`。(3) crates/ のソースの通信の語と `Command::new` の許可。(4) fcitx5 と状態機械の禁止の参照。(5) 依存のソースの外部コマンド・通信・動的ロード。`fs::write`・`File::create` などの書き込みを調べる行はない（`grep -i 'fs::\|create'` は 0 件）。
- **Source**: sekkai `git show origin/main:scripts/check-privacy.sh`（:101-487）
- **Confidence**: high
- **Why it matters here**: INTENT N4 は、config.txt の読み込みで打った内容を書かないことを、「sekkai の秘匿検査（通信の語・書き込み）」で確かめるとしている。しかし、いまの検査は書き込みを見ていない。書き込みの検査を足すか、設定の読み込み部分が読むだけであることを単体テストで固定するかを、計画で決める必要がある。

## Finding: INTENT E1・E6・E8 は、設定の欄と読み込みの単体テストに乗せられる

- **Claim**: tacitype の SimConfig は、`#[serde(default)]` の欄を足すと、設定ファイルで書かなくても既定値で読め、run.json の `config` にも出る（src/sim/config.rs:90-110）。sekkai の `RuleConfig` は Copy の値型で、`InputMachine` が持つ（rule.rs:40-60、input lib.rs:95-131）。E1 の `punct = "count"|"attach"`（既定 attach）を、`RuleConfig` の欄、config.txt の key、SimConfig の欄の 3 つで同じ名前と値にできる。そうすれば、SC1 の samples の比較は `punct = "count"` を書いた設定ファイルで走らせられる。E6（知らない key・不正な値）は構文解析の関数の単体テストで、E8（preedit が空でないときの差し替え）は sekkai-input の単体テストで、それぞれ held-out にできる。
- **Source**: src/sim/config.rs:90-110; sekkai crates/rule/src/rule.rs:40-60; crates/input/src/lib.rs:95-131, 246-274
- **Confidence**: medium
- **Why it matters here**: E1 の既定 attach と `count` による互換の比較、E6・E8 の held-out テストを、新しく書く構文解析と cfg の差し替えの task の受け入れ条件として置ける（推論。まだ実装していない）。

## Assigned questions — answers

- 出力にどの数え方で数えたかを出す場所と形（run.json の欄か、metrics.csv の列か）を、M001・M002 の fixture のバイト一致を崩さずにどう決めるか → M003 の `rule`・`right_reading` と同じく `SimConfig` に `#[serde(default)]` の `counting` 欄（既定 gold）を足し、run.json の `config.counting` に出すのが、fixture（時間の列を除いた metrics.csv だけ）を崩さない形で、metrics.csv に列を足すとヘッダーが fixture と食い違うので不可。`stable:K` の表し方（文字列か {kind,k} か）は未決（src/sim/config.rs:90-110、src/sim/mod.rs:1072-1080、tests/sim_keystroke_compat.rs:93-110）
- config.txt の読み込みと再読込の仕組み（M004 で消えた `settings_stamp`・`Options::parse` を上流 e9c02ca から手で取り込むか、新しく書き起こすか） → 上流の `Options::parse` は知らない key と不正な値を黙って捨てるので E6 を満たさず、取り込めるのは `key = value`・`#` の書式だけ。そのため、構文解析は新しく書く（E1 `punct`・E2 K≥1・E6 のログ 1 行）。再読込は、上流の mtime 方式（`process_key` の入口で `paths::modified(config_file())` を比べる）を、sekkai に残った `paths::config_file`・`modified` で作り直し、`InputMachine` に cfg を差し替える関数を足す（E8: preedit に触れず、次の apply から効く）（aff073b session/options.rs:90-131、fcitx5/src/lib.rs:88-174）
- config.txt で zenz の small を選べるようにする方法（Nix で small も導入するか、利用者が置いたモデルを探すか） → Nix で xsmall と同じ fetchurl の 1 組を足すのが既存の形に沿う（rev 344612e… と sha256 は tacitype の fetch-assets.sh に固定済み、約 173M 増、ライセンス文の追加が要る）。利用者が置く案は `data_dir/zenz-v3.1-small` を探すだけで済むが、確認が手での導入に頼る。どちらの案でも、再読込で切り替えるには、`OnceLock` の判定器を作り直す仕組みが新しく要る（sekkai nix/package.nix:35-49、fcitx5 lib.rs:47-81、worker.rs）
- `tacitype::engine` を sekkai の共有クレートの再公開として残すか、参照を共有クレートに書き換えるか → `pub use sekkai_rule as engine;` の再公開で残す。クローンの実測では、tests 10 ファイルは無変更でコンパイルが通り、M001・M002 の fixture もバイト一致した。直すのは `Engine::load` の 6 箇所だけ（scratchpad m005-stack-gitdep）
- 出どころを sekkai に移す範囲（Cargo.toml の 2 クレートだけか、`fetch-assets.sh` の sweet-dictc と、文書・check-docs が名指しする sweet-ime の commit も移すか） → Cargo.toml は 2 クレートに sekkai-rule を足した 3 つを同じ URL と rev にそろえる。sweet-dictc は移さなければ system.dict のキャッシュと M001〜M003 の辞書をそのまま使え、移すと取得・再ビルドと辞書のバイト一致の確認が増える。文書は、`aff073b` を「sekkai が取り込んだ元の commit」として残せるが、「フォークしていない」（check-docs.sh:117 が要求）は事実に合わなくなるので書き換えが要る（scripts/fetch-assets.sh:162-190、docs/sweet-ime-gaps.md:1-12）
- sekkai の変更の push を tacitype の rev 固定より前に置く順序と、オフラインの task Verify の前に sekkai の rev をネットワークで 1 回だけ取得する段階 → 順序は「sekkai の task が着地する → その commit を GitHub に publish する → tacitype の Cargo.toml・Cargo.lock を固定する → `cargo fetch` を 1 回実行し、以後の Verify は `CARGO_NET_OFFLINE=true`」で成り立つ（Cargo Book の cargo fetch、クローンで実測）。ただし、build 中にメンバーの作業を publish する手順は runtime になく（`authorize_push` は ship の integration だけが呼ぶ、git_guard の member pre-push が拒む）、この手順をどう行うかは user の裁定か runtime の対応が要る。direct の integration は、bound branch の commit を main の第 2 親に残すので、固定した rev は ship 後も到達できる（integration.py:2584-2625、git_guard.py:607-643）


## Dead ends

- Cargo Book で、同じ git リポジトリから複数のクレートを依存にしたときに出どころが 1 つにまとまるかを探した — 明記がなかった。代わりに、クローンで `cargo tree -i` を実行して確かめた。
- sekkai の checkout の member の pre-push hook を探した — まだ入っていない。そのため、今の時点で手で push すれば止められないが、パイプラインの決まった手順ではない。
- small の読み込みにかかる時間と、作業スレッドの判定器を作り直すときの挙動 — 測っていない（判定器を作り直す仕組みがまだないため）。
- M003 の samples の値（`sim_flush_samples`）を、git 依存の状態で確かめること — 今回は M001・M002 の互換テストだけを走らせ、ここは走らせていない。
