# 本人のログでの測定（sekkai M009）

作者本人の sekkai の入力ログ（sekkai が書く打鍵と確定の記録を `tacitype import-log` で確定文字列にしたもの）で、
sekkai の既定（閾値 3.0・hold 3・区切りの安定 1・句読点 attach）と、待つ側に振った 6 点の設定の誤確定率を
Wilson の 95% 区間つきで比べ、既定値を変えるかどうかを決めた記録。測定日 2026-12-02（sekkai M009）。

## この記録の位置づけ

- これは**本人の入力ログでの測定**で、[docs/public-corpus.md](public-corpus.md)（Tatoeba の日本語文、他人の書いた代わりの
  コーパス）とは別の記録である。2 つの数字を混ぜて読まない。
- 測定は**作者が `scripts/measure-log.sh` を流した標準出力を写した**ものだけで、エージェントは作者のログもその派生物も
  読んでいない（sekkai M009 E7・N5）。同じログと同じ版からは同じ表が出る。
- 記録に残すのは件数・率・区間・確定遅れの統計と、測った版（tacitype・sekkai の rev）、ログのファイル数・行数・文数だけで、
  ログや確定文字列の本文と文ごとの行は残さない（sekkai M009 E6・N3）。測定の中間物と出力はリポジトリの外に置く。

## 手順

```bash
nix develop -c scripts/measure-log.sh [--log-dir DIR] [--out DIR]
```

- `--log-dir` を省くと、`tacitype import-log` が sekkai の既定のログの置き場を自分で解く。
- 書き出し先の既定は `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log/measure`（リポジトリの外）。
  `--out` が git のリポジトリの中（そのディレクトリか親に `.git` がある。import-log の拒否と同じ規則）なら、何も作らずに
  終了コード 2 で止まる（sekkai M009 E10）。
- 手順は import-log（`<out>/import`）→ prep（`<out>/prep/corpus.jsonl`）→ 7 点の設定ごとの eval（`<out>/eval/<設定>`）→
  表の順に 1 本で流す。eval はどれも `--corpus <out>/prep/corpus.jsonl --config config/default.toml --step keystroke
  --rule m003 --sweep-limit 1` に、設定ごとの引数を足す。

  | 設定 | eval の引数 |
  |---|---|
  | `base`（基準） | `--counting eng --punct attach --threshold-nats 3.0 --hold 3` |
  | `threshold-4.0` | `--counting eng --punct attach --threshold-nats 4.0 --hold 3` |
  | `threshold-5.0` | `--counting eng --punct attach --threshold-nats 5.0 --hold 3` |
  | `threshold-6.0` | `--counting eng --punct attach --threshold-nats 6.0 --hold 3` |
  | `hold-4` | `--counting eng --punct attach --threshold-nats 3.0 --hold 4` |
  | `stable-2` | `--counting stable:2 --punct attach --threshold-nats 3.0 --hold 3` |
  | `stable-3` | `--counting stable:3 --punct attach --threshold-nats 3.0 --hold 3` |

  基準は sekkai の既定に合わせる（`--counting eng --punct attach`、閾値 3.0・hold 3。sekkai M009 E3）。待つ側の設定は
  1 つずつ振る。
- `--sweep-limit 1` は、eval が主設定のほかに先頭の文で回す組み込みの掃引をほぼ空にするため（掃引の結果は使わない）。
- 各サブコマンドの標準出力と標準エラーは書き出し先の `run-logs/` に入る（文が出ることがあるので記録しない）。
  標準出力に出るのは下の表と同じ行だけで、同じものが `<out>/table.md` にも書かれる。
- 表と判断だけは `nix develop -c scripts/log-table.sh <out>/eval` で、eval の `run.json` から作り直せる。

## 結果

作者が tacitype の checkout で `nix develop -c scripts/measure-log.sh` を流し（既定のログの置き場と書き出し先、終了コード 0）、
その標準出力を 1 行も変えずに下に写した。率は百分率、区間は Wilson の 95% 区間、`-` は分母が 0 で値がないこと。

<!-- author-table:begin -->
```text
tacitype: f4698210468c40b1bbab18f09fcc12f87e3fc4b5
sekkai: e7243092453fb2824968caac47c256c3d3b61d1e
ログ: ファイル 2 / 行 44 / 段落 8 / 流した文節 15
代理指標: erased_rate 0.00% / partly_erased_rate 0.00%
文: 8

| 設定 | counting | punct | threshold_nats | hold | sentences | early_flushed | early_wrong | 誤確定率 | 誤確定率 95% 区間 | 早期確定率 | 早期確定率 95% 区間 | lag_keys_mean | lag_keys_median | lag_keys_p95 | forced_flush_share | 判定 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | eng | attach | 3.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 基準 |
| threshold-4.0 | eng | attach | 4.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
| threshold-5.0 | eng | attach | 5.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
| threshold-6.0 | eng | attach | 6.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
| hold-4 | eng | attach | 3.0 | 4 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
| stable-2 | stable:2 | attach | 3.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
| stable-3 | stable:3 | attach | 3.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |

判断: 判断できない（量が足りない）
基準 2000 件までのおよその文数: -
```
<!-- author-table:end -->

測った版は tacitype `f4698210468c40b1bbab18f09fcc12f87e3fc4b5`・sekkai `e7243092453fb2824968caac47c256c3d3b61d1e`、
ログはファイル 2・行 44・文 8（段落 8、流した文節 15）。7 点とも早期確定は 0 件で、誤確定率は分母が 0 のため値も区間もない。
誤確定 0 件は「誤確定が少ない」ことを意味しない: 0 件のときの 95% の上限はおよそ 3/n（n は早期確定の件数）で、
n = 0 ではそもそも何も言えない（sekkai M009 N4）。

## 判断

判断は表の件数から次の 3 段の規則で決める（`scripts/log-table.sh`。比べるのは丸める前の値で、表は表示のために丸めている）。

1. **量の門**: 基準（`base`）の `early_flushed` が 2000 以上のときだけ基準が門を通る。設定が門を通るのは、基準が門を通り、
   その設定の `early_flushed` が 1500 以上のとき。通らなければ判定は `量が足りない`。
2. **区間の重なり（sekkai M009 E5）**: 門を通った設定のうち、誤確定率の 95% 区間の上端が基準の区間の下端より小さい
   （重ならない。等しいときは候補にしない）ものが `候補`、そうでなければ `差は言えない`。
3. **選択**: 候補のうち確定遅れ `lag_keys_mean` がいちばん小さいもの（同じなら `lag_keys_median`、`lag_keys_p95`、表の順）が
   `候補（選択）`。

`判断:` の行は、候補があれば `判断: 変える（<設定>）`、候補がなく門を通った設定があれば `判断: 変えない（差は言えない）`、
門を通った設定がなければ `判断: 判断できない（量が足りない）` になる。

**今回の判断: `判断: 判断できない（量が足りない）`。** 基準の早期確定が 0 件で、量の門（2000 件）に届かない。
したがって既定値は変えない:

- sekkai の config.txt の既定（閾値 3.0・hold 3・stable_k 1・句読点 attach）も、sekkai の手順書も変えない（sekkai M009 E9）。
  変えないので、config.txt を書かずに打つ確認の手順も要らない。
- 確定キーを足さず、従来の確定方式に切り替えない（sekkai M009 N1、憲章の拒否 C4）。sekkai のキーの扱いは変えていない。
- 細かい調整はログが貯まってからの後のマイルストーンに回す（ユーザーの裁定「さっさと一旦完成まで持っていって、
  次以降のマイルストーンで細かい挙動を修正していく」）。

## 確定遅れと代理指標

- **確定遅れ**は `lag_keys_mean`・`lag_keys_median`・`lag_keys_p95`（文節が流れるまでの打鍵数）と `forced_flush_share`
  （強制的に流れた文節の割合）。判断では候補の間の選択にだけ使う。
- **代理指標**は import-log の `erased_rate`（流した文節がまるごと消された割合）・`partly_erased_rate`（一部消された割合）で、
  記録はするが判断には使わない（sekkai M009 E4）。

## 必要な量の見積もり

誤確定率 4% 対 2% 程度の差を、区間が重ならない確率 80% で言う（E5 の規則で `候補` が出る）には、**基準の早期確定が
およそ 2000〜2500 件**、待つ側の各設定でもおよそ 1500 件以上が要る（調査 evidence-domain の計算。期待値どおりなら
1120〜1530 件で重ならなくなるが、ばらつき込みで 80% にするには 2250〜2500 件。6% 対 3% なら 1500〜1750 件、
6% 対 4% なら 3500〜4250 件）。早期確定は文あたり 0.5〜0.8 件（Tatoeba の値）なので、**文でおよそ 2500〜5000 文、
流した文節でおよそ 12000〜20000 文節**に当たる。量の門の 2000・1500 はこの見積もりから取った。

表の最後の行「基準 2000 件までのおよその文数」は、本人のログの文あたりの早期確定から割った見積もり
（`ceil(2000 × 文数 ÷ 基準の early_flushed)`）で、基準の早期確定が 0 件の今回は `-`（割れない）。
本人の文での誤確定率と文あたりの早期確定は未測定なので、量が貯まった時点の実測で見直す（確度: 中）。

## 近似と偏りの注記

- **正解の文節境界で数える近似**: tacitype は確定後の最終文字列から Sudachi で文節・読み・表のローマ字の打鍵を作り直して
  流す。作者が実際に打った打鍵でも、IME が知り得る文節境界でもない。
- **最終文字列を正解にする偏り**: 直さずに残した誤確定は最終文字列に入り、そのまま正解に混ざる。誤確定率は少なめに出る。
  件数を増やしてもこの偏りは消えない。
- **`stable:K` は sekkai の `stable_k` の近似**: 判定の回数の数え方が違う。
- **読点**: tacitype の `comma = "plain"` と `--punct attach` で、sekkai の `comma = attach` に当たる。
- **区間は文の独立を仮定した近似**: 誤確定が文・段落・セッションごとにまとまると、区間は狭すぎ（楽観的に）なる（設計効果）。
- **対応のある比較**: 同じ文を流すので本来は対応のある比較（McNemar）も使えるが、早期確定する文節が設定ごとに揃わず、
  判断の規則は E5（区間の重なり）でユーザーが固定しているので、判断には使わない。
- 誤確定 0 件のときの上限は 3/n（上の「結果」）。

## 左の文脈の 40 文字

zenz に渡す左の文脈の上限（sekkai の crates/zenz の lib.rs にある `MAX_CONTEXT_CHARS = 40`）は、**M009 では変えない**
（sekkai M009 SC3・E8・N6）。理由:

- 今のログの量では、長さを振った効果を区間で言えない（上の判断と同じく量が足りない）。
- 変えるには sekkai の `MAX_CONTEXT_CHARS` の変更、sekkai の版の公開、tacitype の sekkai の rev の固定し直しが要る。

sekkai の crates は変えていない。制限の中身は [docs/sweet-ime-gaps.md](sweet-ime-gaps.md) にある。
