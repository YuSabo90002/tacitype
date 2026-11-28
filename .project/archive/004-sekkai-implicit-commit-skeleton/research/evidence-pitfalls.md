# Evidence — pitfalls

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: pitfalls
Questions assigned: 実際の入力では、流す条件の「右の入力済み文節」を正解の境界なしにどう数えるか（エンジンの区切り、判定回数など）。; 入力ログの形式と、tacitype の入力形式への変換。パスワード欄など、記録してはいけない場面の検出。

測定の条件（数え方の finding 共通）: 使い捨てのクローン `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-pitfalls/repo`（ee34e31 の clean checkout）だけで実行した。`CARGO_NET_OFFLINE=true nix develop -c` で `scripts/fetch-assets.sh`（全資産 cached）→ `cargo build --locked --release` → `tacitype prep samples`（採用 90 文・正解文節 480・除外 5、すべて disallowed_char）→ 数え方ごとに `tacitype sim`（既定設定: rule m003・打鍵単位・hold 3・閾値 3.0・right_reading preedit・xsmall）。数え方は環境変数 `TACITYPE_COUNT` で切り替える使い捨ての計測コードで、`src/sim/mod.rs` の流す条件 `right_done(end) >= hold` だけを差し替えた（差分 `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-pitfalls/count-variants.patch`、82 行。`FlushRecord` に右のエンジン文節数 `eng_right` と正解境界の一致 `aligned` を足した）。集計は `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-pitfalls/an.py`。正誤（`correct`）と早期・強制の分類は、どの数え方でも従来どおり正解文節で採点している。数え方の記号: `gold` は現行（右の入りきった正解文節 ≥ 3）、`eng` は右のエンジン文節のうちいちばん右（入力中）を除いた数 ≥ 3、`engall` はいちばん右を含めた数 ≥ 3、`goldeng` は gold と eng の両方、`stable:K` は eng のうち同じ区切りで K 回以上の判定を生き延びた文節の数 ≥ 3、`kana:K` は左端の終わりより右の読みが K かな以上。Tatoeba とキャッシュのコーパスは読んでも走らせてもいない。本文は引用しない。

## Finding: エンジンの文節で数えても、正解境界の数え方の上限にも下限にもならない

- **Claim**: samples の新規則で、gold の数え方で強制でなく流れた 86 回のうち、いちばん右（入力中）を除いた右のエンジン文節が 3 未満だったものは 64 回（74.4 %、内訳 1 が 6 回・2 が 58 回）。逆に eng の数え方で流れた 95 回のうち 35 回（36.8 %）は右の入りきった正解文節が 3 未満（1 が 4 回・2 が 31 回）だった。エンジン文節は 564、正解文節は 480 で、エンジンのほうが細かい。どちらの向きのずれもあり、エンジンの数え方は正解境界の数え方より常に慎重とも常に楽観とも言えない。
- **Source**: 使い捨てクローンの `out/sim-gold/steps.jsonl`・`out/sim-eng/steps.jsonl` の `flushes`（`right_done`・`eng_right`）、`out/sim-gold/log.jsonl` の行数を `an.py` で集計；数える箇所は src/sim/mod.rs:300-330（`right_done`）と :700-713（流しのループ）
- **Confidence**: medium
- **Why it matters here**: 憲章の「右の入力済み文節と閾値で決める」を IME で実装すると、M003 の 5.57 % は置き換え後の値の予測にならない。数え方を変えたら tacitype で測り直す（憲章 Constraints）ことが必須で、上下どちらかに補正する近道はない。

## Finding: samples では数え方を変えると早期確定数は 65〜198 と大きく動くが、誤確定は 1〜6 件で区別がつかない

- **Claim**: samples（正解文節 480）での早期確定・誤確定・誤確定率（Wilson 95 %）・確定遅れ平均（打鍵）は次のとおり。gold 77・1・1.30 %（0.2–7.0）・16.98、eng 76・2・2.63 %（0.7–9.1）・17.12、engall 125・3・2.40 %（0.8–6.8）・14.95、goldeng 69・1・1.45 %（0.3–7.8）・17.45、stable:2 75・2・2.67 %・17.32、stable:3 73・1・1.37 %・17.70、stable:5 65・1・1.54 %・18.23、kana:6 198・6・3.03 %（1.4–6.5）・12.68、kana:9 156・2・1.28 %（0.4–4.6）・14.74、kana:12 106・2・1.89 %・16.37。文末の正解率は kana:6 の 92.50 % を除いてすべて 92.71 %。区間はすべて重なる。sim 1 回は約 21〜29 秒。
- **Source**: 使い捨てクローンの `out/sim-*/gold.jsonl`（`forced`・`correct`・`chars_flushed_step`・`complete_step`）を `an.py` で集計；実行時間は `run.log` の GNU time
- **Confidence**: medium
- **Why it matters here**: samples では数え方の選択を誤確定率で決められない。決めるには Tatoeba 全文（主設定 1 本で約 31 分、docs/public-corpus.md の `main_elapsed_s` 1872.9 秒）を数え方の数だけ走らせる必要がある。早期確定の件数（＝待つ量）は数え方で 3 倍近く変わるので、「設定で待つ側に寄せる」（憲章）の調整幅もここで決まる。

## Finding: いちばん右のエンジン文節を「入力済み」に数えると、流しの 96 % が正解では右に 3 文節そろわないまま流れる

- **Claim**: engall（いちばん右の文節も数える）では強制でない流し 145 回のうち 139 回（95.9 %）が右の入りきった正解文節 3 未満で、早期確定は gold の 77 から 125 に増え、確定遅れ平均は 16.98 → 14.95 打鍵に縮む。打鍵単位では読みの末尾はいつも打ちかけの文節で、エンジンは未変換のローマ字（`KeyFeed::pending`、エンジンには渡らない）も、次の打鍵で文節が伸びるかも知らない（境界をまたぐ促音は次の文節の最初の打鍵で前の文節に入る、src/sim/keystroke.rs:11-13）。
- **Source**: 使い捨てクローンの `out/sim-engall/steps.jsonl`・`gold.jsonl` の集計；src/sim/keystroke.rs:1-14, 55-71
- **Confidence**: medium
- **Why it matters here**: 憲章の「入力中の文節と左の入力済み 3 文節を残す」をエンジンの区切りで実装するなら、いちばん右は必ず「入力中」として数えから外す必要がある。外さないと実質 hold が 1 減り、M003 の samples 掃引の hold 2 と同じ方向（早期確定が増える）にずれる。

## Finding: 区切りの安定（判定回数）を条件に足すと、正解と食い違う流しは減るが早期確定も減る

- **Claim**: eng に「同じ区切りで K 回以上の判定を生き延びた文節だけを数える」を足すと、右の入りきった正解文節 3 未満の流しは K=2 で 92 回中 26 回、K=3 で 85 回中 16 回、K=5 で 72 回中 7 回に減り、正解境界でない位置で終わる流しも 24 → 19 → 13 回に減る。代わりに早期確定は 75 → 73 → 65、確定遅れ平均は 17.32 → 17.70 → 18.23 打鍵に悪化する。gold と eng の両方を要る goldeng は 69 回。判定は読みが伸びた打鍵だけで行う（src/sim/mod.rs の Keystroke 経路の `judged`）ので、判定回数は「かなが増えた打鍵の回数」と同じで、打つ速さや間は入らない。
- **Source**: 使い捨てクローンの `out/sim-stable-{2,3,5}`・`out/sim-goldeng` の集計；src/sim/mod.rs:884（`judged = !added.is_empty()`）
- **Confidence**: medium
- **Why it matters here**: 判定回数は「待つ側に寄せる」設定項目として使える単調な つまみ になりうる一方、samples では誤確定の差が見えない。実 IME では判定が非同期（sweet-ime は live 変換を worker スレッドで返す、crates/fcitx5/cpp/engine.cpp:171-193）なので、打鍵数と判定回数が一致する前提はシミュレーターだけのもの。

## Finding: 右の読みの長さ（かな数）で数えると K に強く依存し、文節の数とは無関係な条件になる

- **Claim**: kana:6・9・12 では強制でない流しの大半が右の入りきった正解文節 3 未満（207 中 206、171 中 163、133 中 87）で、右のエンジン文節（入力中を除く）が 0 のまま流れたものも kana:6 で 66 回あった。誤確定は 6・2・2 件。
- **Source**: 使い捨てクローンの `out/sim-kana-{6,9,12}` の集計
- **Confidence**: medium
- **Why it matters here**: 打鍵数・かな数での数え方は実装が簡単だが、憲章の「右の入力済み文節」とは別物の規則になる。採るなら M003 規則の変更として憲章・tacitype の両方で別の規則として扱う必要がある。

## Finding: 正解境界での数え方が隠している楽観分は、流しの約 2 割の位置ずれと約 7 割の右の文節不足に及ぶ

- **Claim**: 今回の gold 実行で強制でない流し 86 回のうち 18 回（20.9 %）は終わりが正解境界でない位置（M003 試作の 82 中 17、Tatoeba の 14.64 % と同じ桁）。右のエンジン文節がいちばん右を含めて 2 以下だったのは 6 回（7.0 %、M003 記録の 7.3 % に一致）だが、いちばん右を入力中として除くと 3 未満は 64 回（74.4 %）。つまり M003 記録の 7.3 % は入力中の文節も入力済みに数えた値で、憲章の「入力済み」の定義で数えれば楽観分ははるかに大きい。
- **Source**: 使い捨てクローンの `out/sim-gold/steps.jsonl` の `aligned`・`eng_right`；docs/public-corpus.md「この数字の位置づけ」（14.64 %・7.3 %）；.project/archive/003-flush-time-decision-rule/research/evidence-pitfalls.md:33
- **Confidence**: medium
- **Why it matters here**: README・docs の「楽な近似」の注記（憲章 Constraints）を IME 化の後も続けるとき、7.3 % だけを楽観分の目安として書くと過小になる。

## Finding: tacitype の入力形式は正解文節の表記・読み・打鍵を要求し、実際の入力ログはそのどれも正解としては持たない

- **Claim**: `prep` の出力 JSONL は 1 文 1 行の `Sentence { file, index, paragraph, context_break, text, bunsetsu: [{surface, reading, keys}] }` で、正解文節は SudachiDict の Mode A 解析から作り、`keys` はローマ字表で読みから逆算する。`sim` の打鍵単位は `keys` をそのまま 1 打鍵ずつ入れ、変換した読みが正解の読みの先頭と一致しないと文をエラーにする（BackSpace・打ち間違い・編集モード・候補操作のキーは表せない）。
- **Source**: src/corpus/mod.rs:1-6, 24-39, 152-232；src/sim/keystroke.rs:1-14, 55-71
- **Confidence**: high
- **Why it matters here**: 憲章の「ログから prep・eval を走らせて指標が出る」は、ログの打鍵をそのまま再生する形では成り立たない。現実的な変換は「最終的に確定した文字列 → テキストファイル → prep」で、そのとき実際に打った読み（例: 同じ漢字の別の読み）・打鍵（別のローマ字綴り）・編集の操作はすべて捨てられ、Sudachi の推定で置き換わる。ログ側で実際の読みを持っても、Sudachi の文節の読みと食い違う文は今の prep では落とす口（`romaji_mismatch` など）しかない。

## Finding: ログの最終文字列を正解とすると、気づかれなかった誤確定が正解に混ざり、誤確定率が楽観側に偏る

- **Claim**: 流し終わった文節の書き換えは憲章で禁止されており、流した後の直しは IME の外（アプリの中の BackSpace と打ち直し）で起きる。IME が見るのは preedit がないときに素通りさせたキーだけなので、ログに「確定直後の素通り BackSpace と打ち直し」を残さないと、直された誤確定と直されなかった誤確定のどちらもログの最終文字列では区別できない。また sekkai の出力を見て作者が次に打つ内容が変わるため、別の閾値・hold で同じログを再生すると、実際には起きなかった入力の上で測ることになる。
- **Source**: .project/CHARTER.md「Full scope: out」（流し終わった文節の書き換え・呼び戻し）；src/eval/metrics.rs:102-120（誤確定は正解文節との一致で数える）；sweet-ime aff073b crates/engine/src/session.rs:383-386（`last_commit`、確定直後のキーで取り消せる仕組みは上流にある）
- **Confidence**: medium
- **Why it matters here**: 本人コーパスの値は、確定した文字列だけを正解にすると Tatoeba よりさらに楽観側になる。ログの形式には、確定ごとの「流した文節・その後の素通り BackSpace の数・打ち直した文字列」を残す欄が要り、IME 上の直接の誤確定の代理指標（流した直後に消された文節の割合）は正解なしで数えられる。

## Finding: prep の文字規則は英字・数字を含む文を丸ごと落とすので、英日の判別を含む入力は評価から消える

- **Claim**: `gold_bunsetsu` は E5（ひらがな・カタカナ・漢字・長音符・々・和文の句読点と括弧類だけ）を満たさない文を `disallowed_char` で除外する。Tatoeba では 5640 文中 496（8.8 %）、samples では 95 文中 5 文がこれで落ちている。除外された文の次の文は `context_break` になる。
- **Source**: src/corpus/text.rs:1-45；src/corpus/mod.rs:152-232；docs/public-corpus.md 要約の表（`excluded_disallowed_char` 496）；この調査の `prep` 出力（除外 5、すべて disallowed_char）
- **Confidence**: high
- **Why it matters here**: 憲章の英日の判別（英語として流す・保留する・英単語＋空白で左を決定する）は、今の prep・sim・eval では一文も測れない。本人のログは英語混じりの文が多いと見込まれ、変換で落とすと本人コーパスの規模も偏りも変わる。英日を測るなら入力形式（英語区間の印、空白のキー）と sim の両方に新しい経路が要る。

## Finding: ログの文・段落・文脈の切れ目は、フォーカス移動やアプリの切り替えで切らないと左の文脈がアプリをまたぐ

- **Claim**: tacitype の左の文脈は流し済みの文字列を段落の切れ目まで渡し、`paragraph` が変わるか `context_break` のときに空にする。prep は改行ごとに段落を進め、`context_break` は直前の文が除外されたときにだけ立てる。実際の入力では Enter・フォーカス移動・クリック・アプリの切り替え（憲章の強制確定の場面）が文脈の切れ目に当たる。
- **Source**: src/sim/mod.rs:786-800, 930-946；src/corpus/mod.rs:171-196；.project/CHARTER.md「操作体系の全部」
- **Confidence**: high
- **Why it matters here**: ログを単純にアプリをまたいで連結した文字列として prep に渡すと、別の文書の文字列を左の文脈に使った値になる。ログはフォーカスの単位（入力コンテキスト）ごとに区切りを記録し、変換で段落の切れ目にする必要がある。

## Finding: sweet-ime の fcitx5 フロントエンドは Password・Sensitive をクラウド呼び出しの判定にしか使わず、学習を止める `private` を立てない

- **Claim**: aff073b の crates/fcitx5/cpp/engine.cpp は `allowCloud` で `CapabilityFlag::Password` と `Sensitive` を見るが、`Session::private`（「パスワード欄・プライベートウィンドウでは何も学習しない」）を立てる呼び出しは Android フロントエンド（crates/android/src/lib.rs:170-172）にしかなく、crates/fcitx5 には一つもない（`grep -rn private crates/fcitx5/src` が 0 件）。学習は `UserHistory` として読み・表記・回数を TSV でディスクに保存し（crates/engine/src/learning.rs:1-6）、別に `reports.tsv` も書く。上流には curl でクラウド（`https://cloud.simeji.me/...`）に読みを送る simeji の経路もある（既定は off）。
- **Source**: ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/fcitx5/cpp/engine.cpp:179-183；crates/engine/src/session.rs:378-380；crates/engine/src/session/options.rs:46-47, 66, 79；crates/android/src/lib.rs:170-172；crates/engine/src/learning.rs:1-6；crates/engine/src/reports.rs:142；crates/engine/src/simeji.rs:1-8, 48-70；https://raw.githubusercontent.com/fcitx/fcitx5/master/src/lib/fcitx-utils/capabilityflags.h（`Password`・`Sensitive`・`PasswordOrSensitive`）
- **Confidence**: high
- **Why it matters here**: フォーク元をそのまま使うと、パスワード欄の入力が学習ファイルに残る経路がすでにある。sekkai では学習（憲章で範囲外）と simeji（推論はローカルのみ）を消したうえで、入力ログの記録の停止を `PasswordOrSensitive` で自前に実装する必要があり、上流の `private` の仕組みに頼れない。

## Finding: 欄の種類の申告は任意で既定は「普通の入力」なので、申告がないことは記録してよい根拠にならない

- **Claim**: text-input-unstable-v3 の content type は任意で、既定は hint `none`・purpose `normal`。パスワードは purpose `password`（`sensitive_data` と組む）、`sensitive_data` は「打った文字を保存しない」と定義される。端末は purpose `terminal` で、端末の中の sudo などのパスワード入力は欄として申告されない（端末は表示しないだけ）。
- **Source**: https://wayland.app/protocols/text-input-unstable-v3（content_purpose・content_hint・set_content_type の既定）；fcitx5 capabilityflags.h（上の finding）
- **Confidence**: medium
- **Why it matters here**: 「Password・Sensitive が立っていなければ記録する」だけでは、端末のパスワード入力や申告しないアプリのパスワード欄が打鍵ログに残る。素通りさせた英字（英日の判別で英語として流したもの）や直接入力の打鍵を生のまま記録しない、端末（purpose terminal、または端末のアプリ名）では記録しない、といった既定の側を安全にする設計が要る（検出の事実の詳細は domain 担当）。

## Finding: 秘匿検査は拡張子とリポジトリの中しか見ないので、ログの置き場と名前を決めないと検査をすり抜ける

- **Claim**: tacitype の `check-privacy.sh` の検査 2 は追跡ファイルを `*.dict *.dic *.safetensors *.swz *.gguf *.jsonl` の拡張子で止め、検査 1 は作業ツリーが clean であることだけを見る。`.tsv`・`.log` などの名前の入力ログは拡張子の検査に掛からない。XDG Base Directory の仕様は `$XDG_STATE_HOME`（既定 `$HOME/.local/state`）を「履歴・ログ」などの再起動をまたいで残す状態の置き場と定めている。
- **Source**: scripts/check-privacy.sh:10-17, 86-89；https://specifications.freedesktop.org/basedir/latest/（`$XDG_STATE_HOME`）
- **Confidence**: high
- **Why it matters here**: 憲章の秘匿検査（SC6）を両リポジトリで通すには、ログの拡張子・既定の置き場（リポジトリ外の `$XDG_STATE_HOME/sekkai/` など）を固定し、その拡張子とファイル名を検査の対象に加える必要がある。ログはキーロガーと同じ中身なので、ファイル権限・保持期間・設定で止めたときの既存ログの扱いも形式と一緒に決める必要がある。

## Assigned questions — answers

- 実際の入力では、流す条件の「右の入力済み文節」を正解の境界なしにどう数えるか（エンジンの区切り、判定回数など）。 → 候補はエンジン文節（いちばん右の入力中を除く）・区切りの安定（判定回数 K）・右の読みのかな数で、samples の実測（使い捨てクローン、`count-variants.patch`）では早期確定が gold 77 に対して eng 76・stable:3 73・stable:5 65・engall 125・kana:9 156 と動くが、誤確定は 1〜6 件で Wilson 区間がすべて重なり、samples では選べない。エンジンの数え方は正解境界の数え方の上限にも下限にもならず（gold の流しの 74.4 % は入力中を除くと右のエンジン文節 3 未満、eng の流しの 36.8 % は正解では右 3 未満）、いちばん右を入力済みに数えると流しの 95.9 % が正解で右 3 未満になる。区切りの安定を足すと食い違いは減る（K=3 で 16/85、K=5 で 7/72）が早期確定と遅れが悪化する。M003 記録の楽観分 7.3 % は入力中の文節を入力済みに数えた値で、憲章の定義では 74.4 %、位置ずれは 20.9 % に及ぶ。決めるには Tatoeba 全文での数え方ごとの測定（1 本約 31 分）が要る。
- 入力ログの形式と、tacitype の入力形式への変換。パスワード欄など、記録してはいけない場面の検出。 → tacitype の入力（prep JSONL）は正解文節の表記・読み・打鍵を要求し、sim は正解の読みと前方一致しない打鍵列を拒むので、実ログ（BackSpace・編集・候補操作・英語を含む）はそのまま再生できない。変換は「入力コンテキストごとに区切った確定文字列 → prep」が現実的で、実際の読みと打鍵は捨てられ、英字・数字を含む文は E5 で丸ごと落ちる（Tatoeba 8.8 %）。最終文字列を正解にすると気づかれなかった誤確定が正解に混ざるので、確定直後の素通り BackSpace と打ち直しを記録する欄が要る。記録の停止は、フォーク元が fcitx5 で Password・Sensitive をクラウドの判定にしか使わず学習を止めない（engine.cpp:179-183、private を立てるのは Android だけ）ため自前で `PasswordOrSensitive` を見る必要があり、申告は任意で既定は normal なので、端末（purpose terminal）や申告のない欄、素通りの英字・直接入力の打鍵は既定で記録しない側に倒す必要がある。置き場は `$XDG_STATE_HOME` などリポジトリ外に固定し、秘匿検査（拡張子 `*.jsonl` などで止める）にログの拡張子・名前を加える必要がある（検出の仕様の事実は domain 担当）。

## Dead ends

- 端末の sudo などのパスワード入力を IME 側で検出する方法の一次資料 — Web 検索では端末がエコーを止めるという説明しか見つからず、IME に知らせる仕組みの資料は見つからなかった。
- 区切りの変化の頻度を `log.jsonl` の `history` から数える — `history` は最初の表記と決定の記録も含むので、564 文節中 563 で 2 件以上になり、区切りの安定の指標にならなかった（代わりに `stable:K` の実行で測った）。
- sweet-ime のデバッグログ（`FCITX_LOGC(sweet_log, Debug)`）が打った文字を journal に出すか — aff073b の engine.cpp で使われているのは辞書がないときの警告 1 か所だけで、文字列を出す呼び出しは見つからなかった。
