# Synthesis

<!-- Written by the decider role. The planner treats Decisions as settled. -->

## Settled

- 言語・環境 — Rust、flake.nix の devShell（INTENT.md § Constraints）
- sweet-ime の取り込み — `sweet-engine`・`sweet-zenz` を commit `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6）の Git 依存にする。`rev` には40桁の完全ハッシュを書く（INTENT.md § Constraints、evidence-stack.md § the three crates are usable as Git dependencies）
- `ZenzReranker`・`convert_best`・`with_reranker` は使わない — SC4 の `git grep` 検査で確かめる（INTENT.md § Scope: out、SC4）
- 推論はすべてローカル。ネットワークは取得手順だけ（INTENT.md § Constraints、N2）
- 段落の切れ目はすべての改行、改行で全部流して左文脈を無効にする（INTENT.md § Constraints、E11）
- 確信の閾値と「有力」線引きは設定化する（INTENT.md § Constraints、ユーザー裁定）。既定値の決め方は Decisions と User rulings を参照
- 速度が README 値の 2 倍以上なら次の作業の前に止めて報告する（INTENT.md § Constraints、E2）
- 正誤は NFC 後のコードポイント完全一致、評価単位は正解側の文節（INTENT.md SC6、E3）
- 英日判別・打ち間違い補正・`english`／`typo` モジュールは配線しない（INTENT.md § Scope: out）
- 個人コーパス・辞書・モデル・派生物はコミットしない（INTENT.md § Scope: out、SC10）
- 文の除外規則は E5 の文字集合が決める。E12 の句点類のうち `．` `?` `!` を含む文は E5 で除外されるが、シミュレーターの句点処理は E12 の全種に対応させる（INTENT.md E5、E12）
- 新規 greenfield リポジトリで、README 以外の既存コードはない（ブリーフ）

## Decisions

### SC2 速度計測の設計（README 値と比べるもの）

- **Decision**: SC2 の文言どおり、比の分子は `Zenz::score` 1回の時間とする。ただし計測の形を README の計測に寄せる。入力はリポジトリに置く固定の計測用読み（自作、互いに異なる20件以上）で、左文脈は空にする。候補は各読みについて `Converter::convert(reading, &[], 5)` の表記5件とし、読みを毎回変えて KV キャッシュがほぼ効かない状態で `score` を1回呼ぶ。この計測を3周以上して平均と p95（nearest-rank）を出す。比は「計測平均 / README 平均値」（xsmall 3.4ms、small 12.4ms）。比が 2.0 以上なら警告を目立つ形で出す（E2）。補助として次も表示・記録する。`convert`＋`score` 1回の合計時間、最大値、`is_x86_feature_detected!` による AVX2/FMA の有無、`available_parallelism`、モデルの読み込み時間（計測から除く）。README の値は `convert_best` 全体（`ZenzReranker` の採点、場合により生成と2回目の採点を含む）なので、`score` 1回はそれより仕事が少ない。この比較は警告が出にくい側に偏る。比が 2 以上なら、その機械は明らかに遅いと言える。この偏りを README と報告に明記する。SC2 の文言はこのままで満たせるので、INTENT の修正は要らない
- **Runner-up**: README と同じ形（`convert_best`＋`ZenzReranker`）を再現して比べる案。比べる物はそろうが、`ZenzReranker` の使用は INTENT で禁止されており、SC4 の不使用検査にも反する。負けた。上流の `zenz_bench.rs`（固定の1プロンプトを20回、キャッシュが効く）をそのまま使う案もある。こちらはキャッシュが効いて README の条件から遠く、p95 も出ないので負けた
- **Evidence**: evidence-stack.md § README speed numbers are whole conversion latency with zenz, not one `Zenz::score` call; evidence-pitfalls.md § README の「xsmall 約3.4ms / small 約12.4ms」は `Zenz::score` 1回の時間ではない; evidence-pitfalls.md § モデルの読み込みは毎回 INT8 量子化を伴い、メモリは small で数百MB; evidence-stack.md § CPU kernels need no build-time CPU flags
- **Confidence**: high

### 決定済み表記の保持（SC5）— フォークせず tacitype 側で候補を絞る

- **Decision**: sweet-ime はフォークしない。再変換は次の3段で行う。(1) preedit の中で、いちばん右の決定済み文節の終わりまでの区切りを、すべて `boundaries`（UTF-8 バイト位置）として渡す。決定済み文節の左にある未決定文節の区切りも、この時点で固定される。それより右は自動区切りに任せる。(2) `convert(text, boundaries, n)` の n-best（n は既定 10、設定可）から、決定済みの区間の表記が決定済みの表記と一致する候補だけを残す。(3) 一つも残らなければ、n-best の第一候補の決定済み区間を決定済みの表記で置き換えた候補を作る。区切りを固定しているので、区間は文節の番号で対応づけられる。`Zenz::score` に渡すのは、この制約を満たす候補だけにする。sweet-ime に表記を固定する口がないことは、SC8 の「足りなかった機能」に記録する。手を入れた箇所は「なし（tacitype 側で候補を絞った）」と書く。SC5 の「境界固定の再変換で保たれる」は、境界を固定した `convert` に候補の制約を加える形で満たす
- **Runner-up**: sweet-engine をフォークし、ラティスに表記を固定する制約を足す案。ラティスの上で正しく固定できるが、INTENT の「変更せずに使うのが基本」に反する。差分の保守も要り、tacitype 側の絞り込みで同じ動作を出せるので負けた。決定済みの部分を `text` から外す案もある。こちらは決定済み文節が未決定文節の右にあるときに使えず、接続コストも失うので負けた
- **Evidence**: evidence-stack.md § `Converter::convert(text, boundaries, n)` exists with the assumed signature, but boundaries pin split points only, not surfaces; evidence-stack.md § n-best candidates are whole-sentence `Conversion`s with `segments`; dedup is by surface
- **Confidence**: medium — wave 1 で、絞り込み後に候補が十分残るか、置き換えの経路にどれだけ頼るかを実測する

### 文節ごとの確信度の出し方（SC4）

- **Decision**: 採点は1つのプロンプトにつき `score` 1回にまとめる。プロンプトは `Zenz::prompt(読み, 確定済み左文脈)` で作る。候補の集合は次の二つを合わせ、表記の重複を除いたものとする。(a) 上の手順で絞った `convert` の n-best 全文候補。(b) 未決定の文節 i ごとに、`segment_candidates(文節iの読み, k)`（k は既定 5）の表記を、zenz 第一候補の文節 i に差し込んだ全文。zenz 第一候補は最大スコアの候補。同点のときは、候補の並び順が先のもの、次に表記の辞書順で決める。文節 i の確信度は二つで表す。一つは `margin_i`（nats）で、「第一候補のスコア」から「文節 i の区間で表記か区切りが第一候補と異なる候補のうち、最大のスコア」を引いた値とする。そういう候補がなければ無限大として記録する。もう一つは `agree_i` で、下書き第一候補（`convert` の 0 番）の文節 i の区間と表記が、zenz 第一候補と一致するかを表す。共通の接頭辞は差の中で打ち消し合うので、`margin_i` は異なる部分（とその後ろの条件づけ）の対数尤度比になる。長さの正規化はしない。右の文脈 r（0〜3）は、文節 i を判断するときの読みを、文節 i+r の終わりまで（preedit の末尾が上限）に切り詰めて渡す。同じ切り詰め位置の文節はまとめて採点する。左文脈が空でも、preedit が1文節だけでも同じ手順で値を返す（E9）。決定の条件は次のとおり。`margin_i` が確信の閾値以上であること。食い違いの保留条件が ON なら `agree_i` も満たすこと。有効な保留条件に当たらないこと
- **Runner-up**: 文節ごとの局所的な確率を求める案。`score_candidates(relative=true)` の非公開 API か、プロンプトを分けて文節ごとに採点する。前者は sweet-ime の変更（フォーク）が要る。後者は1枠の KV キャッシュを追い出して再評価時間が増える。どちらも負けた。全文候補の n-best だけで差を取る案もある。ある文節に別の表記が n-best に現れないと差が出せず、無限大が多くなるので、(b) の差し込みを加えた
- **Evidence**: evidence-domain.md § `Zenz::score` returns whole-candidate natural-log probabilities, so margins are in nats and shared prefixes cancel; evidence-stack.md § `Zenz::score(prompt, candidates) -> Vec<f32>` returns whole-candidate log-probabilities including EOS; evidence-stack.md § Other converter entry points useful for the candidate-list metric; evidence-pitfalls.md § 1回の `score` は全候補を1回の木構造アテンションでまとめて評価する（候補ごとに別実行しない）; evidence-stack.md § Dead ends（per-segment scores）
- **Confidence**: medium — 右の文脈を切り詰めた読みでは EOS 項が文末の形を好む偏りがありうる。wave 1 で分布を見て確かめる

### 保留条件4種の定義

- **Decision**: (1) 有力な同音語が複数。文節の読みだけを左文脈なしで採点する（`segment_candidates(読み, k)` の候補、読みごとにメモ化）。第一候補から「有力」線引き（nats）以内の別表記が1つ以上あれば、その読みは同音語の多い読みとする。この読みの文節は、判断に使う右の文脈に1文節以上が含まれるまで決定しない。含まれた後は通常の閾値で判断する（設計メモの「きしゃが」の例に合わせた）。(2) 過去に選び直した読み。シミュレーション中、文が終わって正誤が確定した時点で、誤って決定していた文節の読みを「選び直した読み」の集合に足す（ユーザーの訂正の代わり）。同じ文の中で正解を先読みしないよう、足すのは文の終わりだけにする。集合に入った読みの文節は、強制のきっかけまで決定しない。(3) 下書きと zenz の食い違い。`agree_i` が偽なら決定しない。(4) 未知語らしい読み。文節に含まれる語のどれかについて、`Dictionary::lookup` でその読みの見出しがなければ未知語らしいとする。未知語らしい文節は決定しない。4種はどれも設定で個別に ON/OFF できる
- **Runner-up**: 「有力」も文脈つきの `margin_i` で判定する案。閾値以上の線引きでないと閾値と重なって意味がなくなる。読みそのものの曖昧さという設計メモの意図からも外れるので負けた。(2) を履歴学習（SC7）の事前集合だけで作る案は、学習なしの実行で条件が働かないので負けた
- **Evidence**: evidence-domain.md § AzooKey Zenzai counts an alternative as strong when its probability ratio to the top token exceeds 0.25, and very strong above 0.5; evidence-stack.md § Other converter entry points useful for the candidate-list metric; evidence-stack.md § n-best candidates are whole-sentence `Conversion`s with `segments`; dedup is by surface
- **Confidence**: low — (4) の未知語判定と (1) の曖昧さの判定は wave 1 のサンプルで働きを確かめる

### 閾値と「有力」線引きの暫定既定値と振る範囲

- **Decision**: 暫定の既定値は、確信の閾値 3.0 nats、「有力」線引き 1.39 nats（= ln 4。AzooKey の比 0.25）とする。閾値の目安は二つの値に挟まれる。sweet-ime の「はっきり好む」1.5 nats と、完全に校正されていた場合に誤り 0.5% に当たる約 5.3 nats である。INTENT の「閾値は大きく保留寄り」に従い、その間で保留寄りに置いた。トレードオフ曲線では、閾値を 0〜8 nats の範囲で 0.5 刻みに振る。「有力」は 0.5〜3.0 nats の範囲で 0.25 刻みに振る（既定値 1.39 も含める）。既定値の確定は wave 1 に回す。サンプルコーパスで `margin_i` の分布（正解の場合と誤りの場合）を測り、その記録とともに設定ファイルの既定値と出典コメントを更新する。この時期の変更はユーザーが確認済み（User rulings 参照）。設定には各値の出典（暫定か実測か）を記録する
- **Runner-up**: 上の目安の値（1.5／1.39）を、そのまま確定の既定値にする案。どの出典にも校正済みの値がなく、校正の文献は分野が変わると生の確信度が当てにならないと示している。ユーザー裁定の「分布を見て決める」にも合わないので負けた
- **Evidence**: evidence-domain.md § sweet-ime treats a 1.5-nat sentence margin as "the model clearly prefers"; evidence-domain.md § AzooKey Zenzai counts an alternative as strong when its probability ratio to the top token exceeds 0.25, and very strong above 0.5; evidence-domain.md § Neural network confidences are typically miscalibrated, and softmax-only abstention degrades under domain shift; evidence-domain.md § Selective classification sets the abstention threshold on held-out data to hit a target risk; evidence-domain.md § Assigned questions — answers
- **Confidence**: low — wave 1 で分布を測る

### 正解文節のまとめ方（SC3）

- **Decision**: sudachi.rs の Mode A（短単位）で形態素に分ける。各形態素を `part_of_speech()` で 接頭／自立／付属 に分け、文節を作る（KNP 型）。規則の出典は BCCWJ 文節認定規程 v1.4 の機械的に適用できる規則と、KNP `mrph_basic.rule` の分類とする。付属にするもの：助詞、助動詞、接尾辞、補助記号（句読点・閉じ括弧。句点は前の文節に付く＝規程 1.4）。接頭にするもの：接頭辞と開き括弧で、次の自立語とまとめる。名詞が続く場合はまとめる（KNP の複合←、エンジンの名詞連続の合併と同じ）。数の表現はまとめる（規程 5.9）。体言＋形式的な する・できる・なさる・いたす はまとめる（規程 5.3）。お／ご〜する 類はまとめる（規程 5.4）。動詞・形容詞の 非自立可能 と 形状詞-助動詞語幹 は、直前が動詞・形容詞の連用形か接続助詞 て／で のときだけ前に付ける。この場合は曖昧だが、エンジンと KNP の付属動詞候補に合わせて「付ける」側に倒す。構文に依存する規程 4（連用・連体修飾の裸の自立語で区切る）は実装しない。そのずれは区切りの正解率に表れる。読みは `reading_form()`（カタカナ）をひらがなに直して使う
- **Runner-up**: GiNZA の `bunsetu_spans`（構文解析器ベース）。精度は高い見込みだが、Python とモデル版に依存し、Rust だけのパイプラインと決定性（E15）を崩すので負けた。sweet-engine の `segments` を正解にする案は、評価対象から正解を作る循環になるので負けた
- **Evidence**: evidence-domain.md § The BCCWJ 文節認定規程 defines bunsetsu boundaries by function-word runs plus syntactic rules; evidence-domain.md § Kyoto Corpus / KNP define a bunsetsu as content word(s) plus following function words, with rule-based exceptions; evidence-domain.md § Sudachi uses UniDic-style POS, where 非自立可能 does not decide auxiliary status; evidence-domain.md § sweet-engine's own `segments` use a POS-class rule over IPAdic-style (Mozc id.def) tags; evidence-domain.md § GiNZA's bunsetu spans come from a trained dependency parser, not POS rules; evidence-stack.md § sudachi.rs exposes reading (katakana) and POS per morpheme; three split modes
- **Confidence**: medium — wave 1 で、サンプルでのエンジン区切りとの一致率と、`reading_form` の忠実さ（は／へ／を、長音）を確かめる

### かな→ローマ字の打鍵列（SC3、E4）

- **Decision**: ローマ字表は Mozc 互換 TSV の設定ファイルを一つ持つ。既定ファイルはリポジトリに置き、Mozc 既定表に準じる。この同じファイルを二方向に使う。逆方向（かな→ローマ字）は tacitype が書く。表を逆引きして最長一致で変換し、規則を加える。「ん」は子音の前で `n`、母音・や行・な行の前と末尾で `nn`。「っ」は次の子音を重ね、続かなければ `xtu`。「ー」は `-`。正方向は `sweet_engine::romaji::parse_rules` で同じファイルを読み、`Table::to_hiragana` に通して元の読みに戻ることをテストで確かめる。E4 の7例は固定のテストにする
- **Runner-up**: 逆変換表をハードコードする案。表を差し替え可能にするという SC3 に反し、往復の検査もできないので負けた
- **Evidence**: evidence-stack.md § sweet-engine's romaji module converts romaji→kana only; there is no kana→romaji
- **Confidence**: high

### 使う API の範囲（禁止領域の英語機能とネットワーク）

- **Decision**: 使うのは次だけにする。`Dictionary::open`、`Converter::new`、`configure(false, false)`（rerank と学習を切る）、`set_english_words(false, false)`、`convert`、`segment_candidates`、`Dictionary::lookup`、`romaji::parse_rules`／`Table`、`Zenz::load`／`prompt`／`score`。`Session`、`convert_best`、`with_reranker`、`with_history`、`learn`、`english`、`typo` は呼ばない。履歴学習は tacitype の中だけで行う。数・挨拶・口語など残りの組み込みの補助候補は、実行時に切れないので下書きの一部として扱い、SC8 の報告に「切れなかった機能」として載せる。N2 の確認のために、tacitype の実行コードに `std::net`・HTTP クライアントのクレート・`Command::new` によるネットワークツールの呼び出しがないことを、テストか grep 検査で示す。依存の `simeji.rs`（curl）は `Session` からしか届かないことを README に記す
- **Runner-up**: `Session` を通してエンジンを使う案。入力セッションの動作は再現できるが、Simeji の curl 経路に届いて N2 に反し、既定で英語の補助候補も入るので負けた
- **Evidence**: evidence-stack.md § `Converter::new` defaults turn on learning, English-word and katakana extras; evidence-stack.md § `sweet-engine` contains a network transport (Simeji cloud via curl), reachable only from `Session`; evidence-stack.md § `Converter::convert` has no left-context parameter; only `convert_best` (reranker path) takes one; evidence-stack.md § `english` and `typo` modules exist (existence noted only; out of scope)
- **Confidence**: high

### 評価の実行モデル（KV キャッシュ、p95、決定性 E15）

- **Decision**: 1回の実行で使うモデルは一つ（xsmall か small、設定で選ぶ）。読み込みは1回で、`Zenz` は1インスタンスにする。コーパスは入力順（ファイル→文→文節）に直列で処理し、文や設定の点を並列に回さない。1ステップ（1文節の入力）ごとに、採点は決まった順序で呼ぶ（右の文脈の切り詰め位置の昇順）。sweet-zenz の rayon プール（`available_parallelism` を 1〜8 に制限）はそのまま使い、スレッド数・AVX2/FMA・CPU 名を出力のメタデータに記録する。スレッド数を変えたいときは `taskset` を使うと README に書く（`RAYON_NUM_THREADS` は効かない）。再評価時間は1ステップの `convert`＋`score`＋規則の判定を `Instant` で測る。p95 は nearest-rank で出す。時間の列は E15 の同一性の比較から外す。同点は候補の並び順、次に表記の辞書順で決める。閾値を振る実行では、(プロンプト, 候補列) をキーにした採点結果のメモを使ってよい。ただしメモを使った実行の時間は再評価時間の指標に使わない。指標表の再評価時間 p95 は、メモなしの主設定の実行から取る。採点値は CPU の経路で変わりうるので、既定値の記録には計測した CPU の情報を添える
- **Runner-up**: 文単位でスレッド並列にして速く回す案。1枠の Mutex キャッシュを奪い合い、時間を水増しする。キャッシュの履歴が順序に依存して 1e-3 程度の差を生み、閾値付近の判断が反転しうるため、E15 を壊す。負けた
- **Evidence**: evidence-pitfalls.md § 1枠の Mutex キャッシュは、並列呼び出しや交互のプロンプトで性能と順序依存を生む; evidence-pitfalls.md § 同じ機械・同じ呼び出し順なら採点は決定的とみられるが、キャッシュの有無で一致することはテストで1e-3までしか保証されていない; evidence-pitfalls.md § 推論スレッドは専用プール（最大8本）で、RAYON_NUM_THREADS は効かない; evidence-pitfalls.md § AVX2+FMA は実行時判定で、無い環境ではスカラー実装に落ちる。CPU によって数値も変わる; evidence-pitfalls.md § 再評価時間への影響のまとめ（40 文字切り詰めと KV キャッシュ）
- **Confidence**: high

### シミュレーターの文節単位と正解との対応づけ（SC5、SC6）

- **Decision**: 1ステップでは、正解の文節を1つ分、読みとして preedit の末尾に足す。状態（未決定／決定済み／流れた）はエンジン側の文節ごとに持つ。「後ろに N 文節入力」は、その文節がいまの表記になってからのステップ数で数える。評価は正解側の文節ごとに行う。エンジンの文節の区切りが正解の区切りと両端で一致する最小のまとまりを作り、そのまとまりの表記の連結が正解の連結と NFC で一致すれば、まとまり内の正解文節をすべて正しいとする。区切りの正しさは「区切りの正解率」で別に数える。正解文節が流れた時点は、その文節を覆うエンジン文節が最後に流れた時点とする。覆うエンジン文節のどれかが強制で流れていれば強制扱いとし、早期確定には数えない（SC11、E19）。エンジンの区切りは、決定済みの部分より右では自動に任せる（区切りの正解は渡さない）
- **Runner-up**: 正解の区切りを毎回 `boundaries` に渡す案。区切りを当てる難しさを消して、指標を実際より良く見せる（N3 に反する）。区切りの正解率も測れなくなるので負けた
- **Evidence**: evidence-stack.md § n-best candidates are whole-sentence `Conversion`s with `segments`; dedup is by surface; evidence-stack.md § `Converter::convert(text, boundaries, n)` exists with the assumed signature, but boundaries pin split points only, not surfaces; evidence-domain.md § sweet-engine's own `segments` use a POS-class rule over IPAdic-style (Mozc id.def) tags
- **Confidence**: medium

### 指標の定義の細部（SC6）

- **Decision**: 誤確定率は「早期に流れて誤っていた正解文節数 ÷ 早期に流れた正解文節数」を指標表の見出しにする。分母が大きくなる「÷ 全正解文節数」の版も、別名の列として CSV に出す。見出しには値が大きく出る厳しい側を使い、N3 に合わせる。猶予中に検出できた誤りは、決定済みで誤っていた文節のうち、猶予の間（流れる前）に右の文脈が増えた再採点で、制約を外した zenz 第一候補が決定済みの表記と違っていたものとする（エンジンが気づけた誤り）。猶予後に流れた誤りは、流れた誤りのうちその兆しがなかったものとする。候補一覧に正解が含まれる率は、流れる直前のステップで、その区間の n-best 文節表記と `segment_candidates` の和集合に正解表記があった割合とする（区切り違いの候補を含む）。延長された保留は、N 文節入力した後もまだ未決定だった文節の割合と、その語の一覧とする。CSV には丸めない値を書く（E13）
- **Runner-up**: 誤確定率を全文節の分母だけで出す案。値が小さく出て目安 0.5% を甘く判定するので、見出しにはしない
- **Evidence**: evidence-domain.md § Verifying a ~0.5% error rate needs hundreds of early-committed bunsetsu per setting; evidence-domain.md § Selective classification sets the abstention threshold on held-out data to hit a target risk
- **Confidence**: medium

### 履歴学習（SC7）

- **Decision**: 前半（E7・E8 の順と境界）の実行の記録から、次の二つの集合を作る。危険語は、前半で一度でも誤って決定した読みと表記の組の読み。即決定語は、前半で2回以上決定され、一度も誤らなかった読み（回数は設定可）。後半を評価するときは、危険語を「過去に選び直した読み」の初期集合として与え、即決定語は閾値を免除する（食い違いと未知語の保留は残す）。学習なしの側は空の集合で始める。どちらの側も、文の終わりに選び直した読みを足す仕組みは同じに動かす。指標は後半の文だけで集計する（SC11）
- **Runner-up**: sweet-engine の `learn` で辞書の履歴に書く案。下書きそのものが変わって効果の出どころが混ざり、`learn` は学習を切った設定と衝突するので負けた
- **Evidence**: evidence-stack.md § Other converter entry points useful for the candidate-list metric; evidence-domain.md § Verifying a ~0.5% error rate needs hundreds of early-committed bunsetsu per setting
- **Confidence**: medium

### 依存・資産の取得と固定（SC1）

- **Decision**: 取得は devShell の中で動くシェルスクリプト（`scripts/fetch-assets.sh`。curl・git・unzip・sha256sum を使う）で行い、Rust のバイナリには通信の処理を入れない（N2）。固定する値は次のとおり。Mozc は `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a` を `src/data/dictionary_oss` だけ sparse で取得する。SudachiDict raw lexicons は `20261015`（small・core・notcore）で、sha256 は sweet-ime の `nix/package.nix` と `scripts/fetch-sudachidict.ps1` の値を写す。sudachi.rs の解析用辞書は `sudachi-dictionary-20261015-core.zip`。zenz は HF の `resolve/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/`（xsmall）と `resolve/344612e331bf3ba752a9bfef6633c93c6b933ebb/`（small）から `config.json`・`vocab.json`・`merges.txt`・`model.safetensors` を取る。sha256 で照合し、HF ディレクトリを `Zenz::load` にそのまま渡す。`sweet-dictc` は `cargo install --git https://github.com/frost-1256/sweet-ime --rev aff073b69154d25b11965e54181141508e1abb9c sweet-dictc --root` でリポジトリ内の無視されるディレクトリに入れ、`system.dict` を作る。モデルの完全な sha256 は wave 1 で HF の LFS メタデータから取ってスクリプトに書く（evidence には一部しかない）
- **Runner-up**: 上流の `get-zenz.sh` と `sweet-zenz-pack` による `.swz` を使う案。上流は `resolve/main` で固定されず再現できない。pack の手順が一つ増えるだけで、読み込み時間は計測から外すので得がない。負けた。資産を nix の固定出力 derivation で取る案は、Mozc・SudachiDict のハッシュを流用できるが、モデルと `sweet-dictc` の生成まで nix で書く量が増えるので見送る
- **Evidence**: evidence-stack.md § `sweet-dictc` CLI and the pinned Mozc revision and SudachiDict version; evidence-stack.md § zenz v3.1 xsmall/small are on Hugging Face under Miwa-Keita, CC BY-SA 4.0, safetensors + BPE files; evidence-stack.md § `Zenz::load` reads a packed `.swz` file or a Hugging Face directory (safetensors); `.gguf` goes only through `pack`; evidence-stack.md § sudachi.rs is not on crates.io; v0.7.x uses a new V1 dictionary format and is marked unstable
- **Confidence**: high

### Rust ツールチェーンとクレート構成

- **Decision**: flake.nix は nixpkgs を固定し、devShell に rustc・cargo（1.88 以上。edition 2024 の let-chains に必要）、clippy、rustfmt、curl、git、unzip を入れる。shellHook で rustc の版を確かめ、1.88 未満なら止める。固定した nixpkgs の rustc が 1.88 未満なら、wave 1 で rust-overlay を固定して入れる。tacitype は edition 2024 の単一バイナリクレート `tacitype` とし、サブコマンドは clap derive で作る（`bench`・`prep`・`sim`・`eval`・`learn`）。設定は TOML（serde＋toml）。sudachi は `sudachi = { git = "https://github.com/WorksApplications/sudachi.rs", rev = "5de0410b6edfd428fc510cc9763440772e9619d5" }`（v0.7.0。タグは動きうるので rev で固定する）。グラフは plotters `=0.3.7` を `default-features = false, features = ["svg_backend", "line_series", "point_series"]` で使い、SVG だけを出す。`Cargo.lock` はコミットする
- **Runner-up**: rust-overlay や fenix を最初から入れる案。入力が一つ増え、nixpkgs の rustc で足りれば要らないので後回しにした。グラフに PNG（`bitmap_backend`＋`ab_glyph`）を使う案は、フォントファイルの同梱が要るので負けた
- **Evidence**: evidence-stack.md § `sweet-engine` has a build script and embedded data, all inside the crate; no external data files needed at build; evidence-stack.md § sudachi.rs is not on crates.io; v0.7.x uses a new V1 dictionary format and is marked unstable; evidence-stack.md § plotters 0.3.7 can render SVG with no system libraries when default features are off
- **Confidence**: medium — nixpkgs の rustc の版は wave 1 で確かめる

### 出力先とライセンス表記（SC8、SC10）

- **Decision**: 資産（辞書・モデル・`sweet-dictc`）はリポジトリ内の `assets/`、出力（JSONL・文節ログ・誤確定一覧・CSV・SVG）の既定先は `out/` とし、どちらも .gitignore に入れる。サンプルコーパスは `samples/` に置いてコミットする（自作の短文）。README のライセンス節には次を書く。sweet-ime（MIT）。Mozc OSS 辞書：`dictionary_oss/README.txt` の条件で、IPAdic（mecab-ipadic-2.7.0-20070801）と沖縄辞書のライセンスを含む。SudachiDict（Apache-2.0）。sudachi.rs（Apache-2.0）。zenz v3.1 xsmall・small（CC BY-SA 4.0、非同梱、HF の commit）。plotters（MIT）。SC8 の報告は `docs/sweet-ime-gaps.md` に置く。中身は次の3点：表記を固定する口がないこと、文節ごとの採点がないこと（`score_candidates` の relative が非公開）、組み込みの補助候補と英語機能を feature で切れないこと
- **Runner-up**: 出力の既定先をリポジトリの外（XDG のデータディレクトリ）にする案。漏れの危険は小さいが、SC10 は作業ツリーの中で .gitignore が効いていることを検査する形で書かれており、README のコマンドの流れも長くなるので負けた
- **Evidence**: evidence-stack.md § Mozc OSS dictionary carries IPAdic and Okinawa-dictionary licensing, not just "Mozc OSS"; evidence-stack.md § zenz v3.1 xsmall/small are on Hugging Face under Miwa-Keita, CC BY-SA 4.0, safetensors + BPE files; evidence-stack.md § Dead ends
- **Confidence**: high

## For the planner

- **Wave-1 blockers**: (1) devShell のツールチェーンが 1.88 以上であること、`aff073b` の Git 依存で `cargo build` が通ること、`fetch-assets.sh` で `system.dict` と両モデルがそろうこと（SC1）。(2) SC2 の速度計測の作業。比が 2.0 以上なら、ここでビルドを止めて報告する（E2）。(3) API スパイク：境界を固定した `convert` と表記の絞り込みで候補がどれだけ残るか、置き換えの経路にどれだけ頼るか。サンプルでの `margin_i` の分布（正解と誤りで分ける）と EOS 偏りの確認。閾値と「有力」の既定値の確定（User rulings の裁定しだい）。(4) Sudachi の `reading_form` の忠実さ（は／へ／を、長音）と、文節まとめ規則とエンジン区切りの一致率。(5) small で 40 文字の左文脈が外れたときの再評価時間（p95 が 50ms 未満の目安）
- **Walking skeleton**: サンプルコーパスで `prep`（JSONL）→ `sim`（xsmall、既定設定、文節ログ）→ `eval`（指標表の CSV）が通る一本道。追加比較、グラフ、`learn` は後の wave に回す
- **Pitfalls → tasks**: 境界では表記が固定されない → 変換呼び出し層の作業で、候補の絞り込みと置き換えを行う。英語の補助候補が既定で ON → 呼び出し層の初期化で `set_english_words(false, false)` と `configure(false, false)` を呼び、テストで確かめる。`Session` の curl 経路 → `Session` を使わない。ネットワーク不使用の検査を最終の作業に入れる。1枠の KV キャッシュと並列 → シミュレーターは直列で `Zenz` を1つにする。採点の呼び出し順を固定する。40 文字切り詰めで流れるたびにキャッシュが外れる → 再評価時間はメモなしの主設定で測り、small の p95 を wave 1 で確かめる。`RAYON_NUM_THREADS` が効かない → 速度計測でスレッド数を記録し、README に `taskset` を書く。読み込み時の INT8 量子化 → 読み込み時間を計測から外す。`reading_form` がカタカナ → 前処理でひらがなに直す。非自立可能の曖昧さ → 文節まとめに文脈の条件を入れ、テストに「食べている」「飛んで行った」を含める。かな→ローマ字の機能がない → 前処理で逆引きを書き、`to_hiragana` で往復を検査する。上流のモデル URL が固定されていない → 取得スクリプトで HF の commit と sha256 を固定する。sudachi.rs v0.7 が不安定 → rev で固定する。plotters の既定 feature が fontconfig を要る → `default-features = false`。同点や CPU の差で判断が揺れる → 同点の決め方を固定し、CPU 情報を記録する。誤確定率 0.5% の検証には早期確定が 600 文節以上要る → 評価の出力に、設定点ごとの早期確定数と rule-of-three の上限を載せる。強制フラッシュの数え方 → SC11 のテスト（句点・改行・段落末、除外件数、後半だけ）を評価と履歴学習の作業に入れる

## User rulings

- 段落の切れ目 → すべての改行（INTENT.md § Constraints、既決）
- 確信の閾値と「有力」線引き → 設定化し、既定値は research で zenz の対数確率の分布を見て決める（INTENT.md § Constraints、既決）
- 速度が README の 2 倍以上 → 次の作業の前に止めて報告する（INTENT.md § Constraints、既決）
- 既定値を決める時期（research は分布を実測していない） → 「暫定値で計画し wave 1 で実測」（2026-11-27 ユーザー裁定）。暫定値は確信の閾値 3.0 nats、「有力」線引き 1.39 nats。wave 1 でサンプルの `margin_i` の分布を測り、既定値を確定して設定に出典を残す
- 確信度の採点の回数（T003 で見つかった矛盾：zenz 第一候補は採点しないと決まらない） → 「同じプロンプトで 2 回採点」（2026-11-27 ユーザー裁定）。1回目は絞った n-best で zenz 第一候補を決め、2回目に (b) の差し込みを加えて採点し、確信度と表記は2回目から出す。プロンプトが同じなので KV キャッシュは効いたまま。2回とも再評価時間に含める

## Still unknown

- 実コーパスのパス — ship の最終レビュー前にユーザーへ聞く（INTENT.md § Open questions の NEEDS-USER。define の裁定「小さなサンプル＋実コーパス」により、計画と build はサンプルコーパスで進め、パスは最終レビュー時にだけ要る）
- 閾値と「有力」の既定値の確定 — wave-1 spike（ユーザー裁定：暫定値で計画し wave 1 で実測して確定）
- zenz の `margin_i` の実際の分布と、閾値を振って誤確定がゼロ付近まで下がるか — wave-1 spike
- 右の文脈を切り詰めた読みでの EOS 項の偏り — wave-1 spike
- 表記の絞り込み後に残る候補の数と、置き換えの経路を使う頻度 — wave-1 spike
- small で左文脈 40 文字のキャッシュが外れたときの再評価 p95 が 50ms を超えるか — wave-1 spike（超えたら xsmall を主設定にし、報告に載せる）
- Sudachi の `reading_form` の忠実さ（は／へ／を、長音）と、文節まとめとエンジン区切りのずれの大きさ — wave-1 spike
- 未知語らしい読みの判定（`Dictionary::lookup`）が働くか — wave-1 spike
- 固定した nixpkgs の rustc が 1.88 以上か — wave-1 spike
- zenz モデルの完全な sha256 — wave-1 spike（HF の LFS メタデータから取る）
- 実コーパスの量が、設定点ごとに早期確定 600 文節以上と前後半への分割に足りるか — accept risk（評価の出力に件数と上限を載せる）
- 既定値が CPU の経路（AVX2/スカラー）によって変わりうること — accept risk（CPU 情報を記録する）
- 既定値を確定した後の新規か sweet-ime フォークかの判断 — 範囲外（このシミュレーターの出力で本人が判断する。設計メモ § 未決事項）
