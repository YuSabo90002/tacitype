---
id: T002
title: keysym 層を表の全キーに広げ、fcitx5 の候補窓に候補と範囲・先頭の強調を出し、私的な D-Bus の UpdateClientSideUI で候補窓を自動で確かめ、独自の窓がないことを秘匿検査で確かめる
wave: 1
deps: [T001]
status: done
agent: build_T002
base: a2a1ce49170c9f3ada54572ba8ffc8c222368e30
member_base: c9424a3e3e74c1d5206d27f4a1d888b00622c9ac
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/fcitx5/src/keysym.rs
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/src/ffi.rs
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/cpp/sweet_ime.h
  - crates/fcitx5/tests/keysym.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
  - scripts/check-privacy.sh
  - scripts/tests/check-privacy-test.sh
  - docs/walkthrough.md
---

# T002 — keysym 層を表の全キーに広げ、fcitx5 の候補窓に候補と範囲・先頭の強調を出し、私的な D-Bus の UpdateClientSideUI で候補窓を自動で確かめ、独自の窓がないことを秘匿検査で確かめる

## Context

INTENT SC6: fcitx5 の候補窓に、候補表示中の範囲（`setAuxDown`）と、同じ範囲の別表記と区切りの違う候補が出る。sekkai 独自の候補窓は使われていない（E13）。今の keysym 層（`crates/fcitx5/src/keysym.rs:29-49`）は Ctrl・Alt 付きのキーをすべてアプリに渡し（Ctrl+J・Ctrl+K も）、preedit があるときの矢印・Tab・Delete・Home・End・Esc を黙って捨て、変換（0xff23）を IME オンに割り当てている。候補窓の C++（`crates/fcitx5/cpp/engine.cpp` の `CommonCandidateList`・`setAuxDown`・`SweetCandidateWord`）は残っているが、`SweetContext::snapshot` が候補を常に空にし（`crates/fcitx5/src/lib.rs` の「No candidate list in M001」）、`sweet_select_candidate` は何もしない（`crates/fcitx5/src/ffi.rs`）。preedit はすべての区間を `Underline | DontCommit` で描き、属性を見ない。D-Bus の確認（`crates/fcitx5/tests/dbus_harness.py`）は `CommitString` と `UpdateFormattedPreedit` だけを受け、カーソルを見ず、候補窓の信号を受けていない。ROADMAP M006 Risks: `dbus_harness.py` が候補窓の信号を受けて自動確認に流用できるかは未確認で、wave 1 で確かめる。T001 が状態機械の候補表示中と Interface contract の口を入れる。キーの裁定（INTENT Constraints）: 変換キーは Ctrl+J と同じ役、半角/全角は IME のオン/オフの切り替えのまま、無変換は IME オフのまま。

## Approach

- keysym（`crates/fcitx5/src/keysym.rs`）: Interface contract「keysym の対応」のとおりに写す。`translate` の既存の単体テスト（`maps_m001_keys`）は「preedit があるときに矢印などを捨てる」ことを固定していて、M006 の表と逆なので、表のとおりに書き直す（INTENT Risks「N7 の例外。表の行が優先する」）。修飾キーだけの押下（Shift_L など）と、表にない非印字のキーは、今までどおり preedit があるときは食べて何もしない（流さない）。新しい `crates/fcitx5/tests/keysym.rs` に、表の各キーの対応を固定するテストを置く（`translate` と `Input` は crate root から公開済み）。
- snapshot と C ABI（`crates/fcitx5/src/lib.rs`・`crates/fcitx5/src/ffi.rs`・`crates/fcitx5/cpp/sweet_ime.h`）: `InputMachine::candidates()` の `items`・`cursor`・`range` を写し、`SpanKind::Selected` の区間の属性を `SWEET_SPAN_FOCUSED`（2）、ほかを `SWEET_SPAN_INPUT`（0）にする。範囲を返す getter（`sweet_candidate_aux`、`const char *`）を足す。`sweet_select_candidate` は `InputMachine::select_candidate` を呼ぶ。sweet-ime の「予測」（`sweet_candidate_kind == 1`、「Tab で選択」）の分岐は使わないので消す（`kind` は常に 0 か、getter ごと消してよい）。
- C++（`crates/fcitx5/cpp/engine.cpp`）: 区間はすべて `Underline | DontCommit`、属性が 2 の区間だけ `HighLight` も付ける。カーソルは `sweet_preedit_caret`。候補があるときは `CommonCandidateList`（縦、ラベルは空。数字は文字として打たれるので番号を付けない、E6）に候補を並べ、選んでいる候補にカーソルを置き、`setAuxDown` に `sweet_candidate_aux` の範囲をそのまま出す。候補が多いときに選んでいる候補が必ず見えるように、ページの切り方は coder が決める。候補のクリックは選ぶだけ。キーが食べられなかったとき（false）は、確定文字列があれば先に送ってからキーをアプリに渡す（今の形を保つ）。sekkai 独自の窓（UserInterface の addon、GTK・Qt・Wayland の surface・xcb の窓）は作らない（N3）。
- D-Bus の確認（`crates/fcitx5/tests/dbus_harness.py`）: Interface contract「D-Bus の確認の観測の口」を作る。`org.fcitx.Fcitx.InputContext1` の `UpdateClientSideUI`（preedit・cursor・auxUp・auxDown・candidates・candidateIndex・layoutHint・hasPrev・hasNext）を受けて候補・選んでいる位置・auxDown を、`UpdateFormattedPreedit` のカーソルの引数を記録する。私的な fcitx5 は `classicui` を外して動かすが、IC の能力に `CLIENT_SIDE_INPUT_PANEL` を立てているので候補はこの信号で届く見込み（evidence-codebase、未確認）。届かなければ NEEDS-ORCHESTRATOR で止める（PLAN Wave 1 の Goal）。足す場面（実物のモデルに依らない合否）: preedit が空のときの Ctrl+J・変換・Ctrl+K・Esc・矢印・Home・End・Tab がどれも食べられず何も確定しない（E1）。一文を打って Ctrl+J で食べられ、候補が 1 つ以上・auxDown が空でない・HighLight の区間がちょうど 1 つで先頭から始まり・カーソルが 0。Ctrl+J で選んでいる位置が進む。Esc で preedit が Ctrl+J の前と同じで候補が消える。Ctrl+K で確定文字列が届く。候補表示中の Enter で全部が確定して Return が食べられない。preedit があるときの左矢印で全部が確定して食べられない。区切りの違う候補（wave 1 の危険の確かめ）: 決めた文で候補を最後まで巡回し、auxDown が 2 通り以上になることを合否にする（どの文でも出なければ NEEDS-ORCHESTRATOR）。全場面の preedit の更新で、見える書式（`DontCommit` を除くビット）が `Underline` か `Underline | HighLight` だけ、HighLight は候補が出ている間だけで 1 区間、印の文字がないことを数え、最後に 0 件を確かめる。既存の 41 の場面と config.txt の場面はそのまま通す（(3) の「HIGHLIGHT がない」は普段の入力中の場面なのでそのまま）。モデルに依る中身（候補の文字列など）は `finding:` に出す。
- 秘匿検査（`scripts/check-privacy.sh`・`scripts/tests/check-privacy-test.sh`、E13）: 5 検査の数は変えない。検査 3 の `crates/` のソースの規則に、窓を作る API（少なくとも `gtk_window_new`・`GtkWindow`・`QWidget`・`QWindow`・`QMainWindow`・`wl_compositor_create_surface`・`xdg_surface`・`zwlr_layer_shell`・`xcb_create_window`・`XCreateWindow`・`XCreateSimpleWindow`）と、`crates/fcitx5/cpp` で `CommonCandidateList` 以外の候補の列（`DisplayOnlyCandidateList`、`fcitx::CandidateList` を継承する class）と `fcitx::UserInterface` を継承する class を拒む規則を足す。許可の行は置かない。今のソースに当たる箇所があれば、止めて NEEDS-ORCHESTRATOR で知らせる。自己テストに、写した木にそれぞれを足すと NG になる場面を足す。surrounding text の検査（E15）と書き込みの API の検査（N2）は変えずに通す。
- 手順書（`docs/walkthrough.md`）: 節「## 候補窓」を足し、PLAN Surface contract「fcitx5 の候補窓」の Walkthrough の 2〜6 の手順と見えるはずのもの、記録欄の書式（日付・アプリ名・範囲の欄・区切りの違う候補の例の有無・気づいた点）を書く。「機械で確かめる部分」に、足した D-Bus の場面を書き足す。経路ごとの節（text-input-v3・v1・IM モジュール・XIM）は T004 が書き直すので、このタスクでは触れない。
- `crates/input`・`crates/rule`・`crates/engine`・`crates/zenz` は変えない。

## Interface contract

- 【sekkai-input の M006 の口（T001 が定義し、T002・T003・T004 が使う）】
- `pub enum Key`（`#[derive(Clone, Copy, Debug, PartialEq, Eq)]`）に足す値: `Convert`（Ctrl+J と変換キー）、`Approve`（Ctrl+K）、`Left`・`Right`・`Up`・`Down`（矢印）、`Escape`、`Move`（Home・End・Tab・Delete・Page Up・Page Down）。既存の `Char(char)`・`Space`・`Enter`・`Backspace` はそのまま
- `pub fn handle(&mut self, key: Key) -> bool`: true = sekkai がキーを食べる、false = アプリがキーを受け取る。どちらの場合も、流れた文字列は `take_commit` で取る（呼び出し側は false のときも先に確定文字列を送ってからキーをアプリに渡す）
- `pub enum Mode { Normal, Candidate, Edit }`（`#[derive(Clone, Copy, Debug, PartialEq, Eq)]`）と `pub fn mode(&self) -> Mode`。`Mode::Edit` に入る行は T003 が足す
- `pub enum SpanKind` に `Selected` を足す: 候補表示中の対象（先頭の文節、選んでいる候補の範囲）。表示は選んでいる候補の表記。fcitx5 では下線と強調で描く。ほかの区間は `Decided`・`Pending`・`Romaji` のまま下線だけ
- `Preedit.caret`（バイト位置）: `Mode::Normal` では `text.len()`、`Mode::Candidate` では `Selected` の区間の先頭（常に 0）、`Mode::Edit` では編集中の文節の中のカーソル（T003）
- `pub struct Candidates { pub items: Vec<String>, pub cursor: usize, pub range: String }`（`#[derive(Clone, Debug, PartialEq, Eq)]`）と `pub fn candidates(&self) -> Option<Candidates>`: `Mode::Candidate` のときだけ `Some`。`items` は 1 つ以上の表記で、並びは (1) 先頭の文節の判定の表記、(2) 同じ範囲の別表記、(3) 先頭から始まり終わりが違う候補（n-best の順）、(4) 範囲のひらがな（まだなければ）。表記と範囲の両方が同じものは 1 つ。`cursor < items.len()` は選んでいる候補。`range` は選んでいる候補の範囲の読み（ひらがな、印なし）で、fcitx5 の `setAuxDown` にそのまま出す
- `pub fn select_candidate(&mut self, index: usize) -> bool`: `Mode::Candidate` で `index < items.len()` なら、その候補を選んでいる候補にして（巡回と同じ。流さない）true。ほかは何もせず false
- `pub struct JudgeTicket` に `pub fixed: Vec<sekkai_rule::FixedSpan>` を足し、`request()` は `fixed: &self.fixed` を渡す。普段の入力中で固定がなければ空
- `commit_all`・`reset` はどの状態でも、preedit に見えているもの（候補表示中は選んでいる候補）を流して `Mode::Normal` に戻り、確定ログを空にする。候補表示中・編集モード中に反映された判定は何も流さない
- 既存の `InputConfig`・`new`・`with_config`・`config`・`set_config`・`judge_ticket`・`apply_judgment`・`preedit`・`take_commit`・`is_active` のシグネチャは変えない

- 【D-Bus の確認の観測の口（T002 が定義し、T004 が使う）】
- `crates/fcitx5/tests/dbus_harness.py` の名前: `CTRL = 1 << 2`。`KEYSYMS` に `"Escape": 0xFF1B`・`"Left": 0xFF51`・`"Up": 0xFF52`・`"Right": 0xFF53`・`"Down": 0xFF54`・`"Home": 0xFF50`・`"End": 0xFF57`・`"Tab": 0xFF09`・`"Henkan": 0xFF23` を足す（1 文字の名前は今までどおり `ord`）。`key(name, mods=0, wait=True) -> bool`（食べられたか）・`check(name, got, want)`・`clear()`・`settle()`・`fresh_focus()`・`write_config(text)`・`log_lines()` は今のシグネチャのまま
- `state` に足す項目: `"cursor"`（最後の `UpdateFormattedPreedit` のカーソル、バイト位置の int）、`"spans"`（最後の preedit の `(文字列, 書式の int)` の list）、`"candidates"`（最後の `UpdateClientSideUI` の候補の文字列の list）、`"candidate_index"`（その選んでいる位置の int、候補がなければ -1）、`"aux_down"`（その auxDown をつないだ文字列）。`clear()` はこれらも空に戻す
- 書式の検査: preedit の更新のたびに、見える書式（`DontCommit` = `1 << 5` を除いたビット）が `UNDERLINE` か `UNDERLINE | HIGHLIGHT` でない区間、HIGHLIGHT が 2 区間以上、候補がないときの HIGHLIGHT、印の文字（`MARKS`）を `format_violations`（list）に足す。最後に `check("every preedit update: only underline and the leading highlight, no marks", format_violations, [])` を 1 回だけ行う。T004 が足す場面もこの検査の対象になる

- 【keysym の対応（T002 が定義する。T004 の D-Bus の場面と手順書はこのキーを送る）】
- `translate(sym, unicode, mods, active) -> Input` は、`mods` が Ctrl だけ（Shift・Alt なし）で `sym` が `j`（0x6a）か `J`（0x4a）なら `Input::Key(Key::Convert)`、`k`（0x6b）か `K`（0x4b）なら `Input::Key(Key::Approve)`。ほかの Ctrl・Alt 付きのキーは今までどおり `Input::Pass`
- 修飾なし（Shift は無視）: 0xff23 Henkan_Mode → `Key::Convert`、0xff1b Escape → `Key::Escape`、0xff51・0xff96 → `Key::Left`、0xff53・0xff98 → `Key::Right`、0xff52・0xff97 → `Key::Up`、0xff54・0xff99 → `Key::Down`、0xff50 Home・0xff57 End・0xff09 Tab・0xfe20 ISO_Left_Tab・0xffff Delete・0xff55 Prior・0xff56 Next とテンキーの Home・End・Prior・Next・Delete（0xff95・0xff9c・0xff9a・0xff9b・0xff9f） → `Key::Move`。これらは `active` に関わらず `Input::Key` を返す（preedit が空なら状態機械が false を返し、アプリがキーを受け取る、E1）
- 変わらないもの: 0xff22 Muhenkan → `Toggle(Some(false))`、0xff21・0xff28・0xff29・0xff2a → `Toggle(None)`、Space・Return・BackSpace・印字できる ASCII → 今までどおり。表にない非印字のキー（修飾キーだけの押下を含む）は `active` なら `Input::Swallow`、そうでなければ `Input::Pass`

## Intent coverage

- SC6
- SC8

## Acceptance criteria

1. keysym: `crates/fcitx5/tests/keysym.rs` と `crates/fcitx5/src/keysym.rs` の単体テストが、Interface contract「keysym の対応」の各行（Ctrl+J・Ctrl+K・変換・Esc・矢印とテンキーの矢印・Move の各キー・無変換と半角/全角の切り替え・Ctrl+他のキーの Pass・修飾キーだけの押下が preedit のあるときに Swallow）を固定して通る。変換（0xff23）はもう IME オンに割り当てられていない。
2. SC6: `crates/fcitx5/src/lib.rs`・`crates/fcitx5/src/ffi.rs`・`crates/fcitx5/cpp/sweet_ime.h`・`crates/fcitx5/cpp/engine.cpp` が、候補表示中に `CommonCandidateList`（縦、ラベルなし）に `Candidates.items` を並べて選んでいる候補にカーソルを置き、`setAuxDown` に `Candidates.range` を出し、`Selected` の区間だけを `Underline | HighLight`、ほかを `Underline` で描き、カーソルを `Preedit.caret` に置く。候補のクリックは `select_candidate` で選ぶだけ。sweet-ime の予測の分岐と「No candidate list」の固定の空は残っていない。
3. SC6: `sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` が `UpdateClientSideUI` で候補窓を受け、Approach の候補窓の場面（E1 の各キー、Ctrl+J で候補が 1 つ以上・auxDown が空でない・HIGHLIGHT が先頭の 1 区間・カーソル 0、Ctrl+J で位置が進む、Esc で元の preedit に戻り候補が消える、Ctrl+K で確定、候補表示中の Enter、preedit があるときの左矢印）と、候補を巡回すると auxDown が 2 通り以上になる文の場面を、既存の場面とあわせてすべて ok で通る。
4. SC6（E13）: `scripts/check-privacy.sh` の 5 検査の数は変わらず、検査 3 が `crates/` の追跡されているソースで窓を作る API と、`crates/fcitx5/cpp` で `CommonCandidateList` 以外の候補の列と `fcitx::UserInterface` の継承を拒み（許可の行なし、今のソースで 0 件）、`scripts/tests/check-privacy-test.sh` がそれぞれを足した写しで NG になることを含めて通る。
5. SC8（E15）: `CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が 5 検査とも ok で終わり、surrounding text の検査（`crates/fcitx5`・`crates/input`・`crates/rule` を含む `crates/` のソース）とファイルへの書き込みの API の検査が ok である。
6. SC6: D-Bus の確認の全場面で、見える書式が `Underline` か `Underline | HighLight`（候補表示中の 1 区間）だけで、印の文字がない（`format_violations` が空）。`docs/walkthrough.md` に節「## 候補窓」があり、作者が確かめる手順・見えるはずのもの（範囲の欄、区切りの違う候補、番号のラベルなし、独自の窓なし）・記録欄の書式がある。
7. 差分に sekkai の `crates/input`・`crates/rule`・`crates/engine`・`crates/zenz` が含まれない。ワークスペース全体のテストが通り、`nix build` の出力が `scripts/check-nix-output.sh` を通る。

## Verify

```bash
git add -A && test -z "$(git status --porcelain -- crates/input crates/rule crates/engine crates/zenz)" && test -s crates/fcitx5/tests/keysym.rs && grep -q '^## 候補窓' docs/walkthrough.md && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && cargo test --locked --release -p sweet-fcitx5 --test keysym && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh"; s=$?; git reset -q; test "$s" -eq 0
```

Heavy: yes

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T002 (coder): keysym.rs が Interface contract「keysym の対応」を写す（Ctrl だけ + j/J → Convert、k/K → Approve、変換 0xff23 → Convert（IME オンへの割り当てを外した）、Esc・矢印・テンキーの矢印・Move の各キーは active に関わらず Input::Key、無変換・半角/全角と表にない非印字のキーは変えない）。単体テスト maps_m001_keys を maps_m006_keys に書き直し、新しい tests/keysym.rs（9 tests）で表の各行を固定。lib.rs の snapshot が candidates() の items・cursor・range を写し、Selected の区間を SWEET_SPAN_FOCUSED(2)、ほかを 0 にする。ffi.rs: sweet_select_candidate が InputMachine::select_candidate を呼ぶ。sweet_candidate_aux を追加。sweet_candidate_kind・page_start・total を削除（候補はすべて絶対の番号で渡す）。engine.cpp: 区間はすべて Underline|DontCommit、属性 2 だけ HighLight を足す。候補は CommonCandidateList（縦、ラベルは空、ページは 9 件で、選んでいる候補のページを setPage で出す）。setAuxDown には範囲をそのまま出す。予測の分岐と「No candidate list」を削除。dbus_harness.py: CTRL、KEYSYMS の 9 個、state の cursor・spans・candidates・candidate_index・aux_down（clear で空に戻す）、UpdateClientSideUI の受け口、format_violations と最後に 1 回の検査を追加（「候補がないときの HIGHLIGHT」は、fcitx5 が preedit を先に、input panel を後に送るので、続いて届く UpdateClientSideUI で判定する）。fresh_focus は定義の場所を上へ移しただけで、シグネチャは同じ。場面 (11)〜(18) を config.txt の節の前に足した。check-privacy.sh の検査 3 に、窓を作る API の規則と、crates/fcitx5/cpp の候補の列・UserInterface の継承の規則を足した（許可の行なし、今のソースで 0 件、検査は 5 つのまま）。自己テストに 14 場面を足して計 31 件。walkthrough.md に「## 候補窓」と記録欄の書式を足し、「機械で確かめる部分」に場面を書き足した。run-dbus-harness.sh は変えていない（変える必要がなかった）。
- 2026-11-29 — build_T002 Verify: pass（VERIFY_RC=0。cargo test は workspace 全体で 196 passed / 0 failed、keysym 9 passed、check-nix-output ok、D-Bus harness ALL PASSED（79 ok / 0 FAIL）、check-privacy は 5 検査とも ok（generated）、check-privacy-test は 31/31。git reset -q で index は空に戻した）。wave 1 の危険は起きなかった。私的な bus に UpdateClientSideUI が届き、Ctrl+J で候補 6 件。巡回の文 0・1 は範囲が 1 通り、文 2 は 8 手で一巡して範囲が 2 通りになった（区切りの違う候補が実物のモデルで出る）。候補の本文はここに引用しない。
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T002): pass, exit 0; output tail:
  ```
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/keysym.rs (target/release/deps/keysym-d65670c2a6c0ff8c)
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
