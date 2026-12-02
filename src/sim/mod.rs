//! Decision and flush rules, and the simulator itself (SC5; SYNTHESIS § シミュレーターの
//! 文節単位と正解との対応づけ, § 文節ごとの確信度の出し方, § 保留条件4種の定義).
//!
//! Two drivers share the rules (`cfg.step`, M002 SC1/SC3):
//!
//! - keystroke (default): one step is one romaji keystroke of the gold bunsetsu `keys`,
//!   fed to one composer per sentence ([`keystroke`]). The judge is asked, and the rules
//!   applied, only after a keystroke that changed the converted reading; unconverted
//!   romaji never reaches it. The hold clock below advances by one at each keystroke
//!   that completes a gold bunsetsu reading; step numbers in the logs are keystrokes.
//! - bunsetsu (M001): one step appends one gold bunsetsu reading; the hold clock is the
//!   step number.
//!
//! Two rules (`cfg.rule`). The default is the M003 flush-time rule (M003 SC1):
//!
//! - Nothing is fixed before it flushes: the judge gets no fixed span and no detection,
//!   and every segment of the preedit takes the surface (and boundaries) of each new
//!   response. The reading judged is cut by `cfg.right_reading` ([`Request::cut`]).
//! - The leftmost segment flushes only when, in the same judgment, at least `hold`
//!   gold bunsetsu whose reading is complete start at or after its end (`right_done`;
//!   the bunsetsu being typed and the rest of a gold bunsetsu it ends inside are not
//!   counted, M003 E1, E2), and its margin, agreement and hold conditions are the M002
//!   decision conditions below (instant readings skip the threshold and the homophone
//!   hold but not the count, M003 E5). Flushing goes on left to right while that holds
//!   and stops at the first segment that fails, so nothing right of it flushes
//!   (M003 E3). `decided_step` is the step of that flush.
//! - Periods, paragraph ends and context breaks force flushes as in M002 (M003 E4);
//!   nothing else does (no flush for the preedit's length, size or time, M003 N2),
//!   except punctuation with no preceding segment under `punct = "attach"` (below).
//! - The input segments to the right are counted by `cfg.counting` (sekkai M005 SC2):
//!   `gold` the complete gold bunsetsu above (the default), `eng` the engine segments
//!   to the right but the rightmost one (sekkai-rule `right_counts`), `stable:K` those
//!   of them whose boundaries survived `K - 1` judgments in a row (sekkai-rule
//!   `stable_counts`). `right_done` in `steps.jsonl` stays the gold count.
//! - `punct = "attach"` (the default; keystroke driver only, sekkai M005 SC7, E9):
//!   right after the response is checked, its segments go through sekkai-rule
//!   `attach_punct`, so 「、。，．？！」 join the preceding segment and never count as a
//!   segment of their own; everything after (tracks, conditions, counting, flushing,
//!   records) uses those segments. Punctuation at the head of the preedit (nothing
//!   before it left to attach to) flushes at once, forced with `force_reason =
//!   "punct"`. A period's pending flush goes first: at the next keystroke everything
//!   up to the period flushes, then that keystroke's leading punctuation flushes. The
//!   reading the judge gets does not change, nor does the output text.
//! - Each flush is recorded in `steps.jsonl` (`flushes` of the row of its
//!   `flushed_step`).
//!
//! The M002 rule (`rule = "m002"`) is the following. At each judged step the preedit
//! goes to the [`Judge`] and the rules apply:
//!
//! - A pending segment is decided when `margin >= threshold`, `agree` holds (when the
//!   disagreement condition is on), and no enabled hold condition applies. Instant
//!   readings ([`LearnedSets::instant`]) skip the threshold and the homophone hold.
//! - A decided segment keeps its surface: the request pins every boundary up to the
//!   rightmost decided segment and the decided surfaces; a response that changes a
//!   decided surface is an error.
//! - A decided segment flushes once the hold clock has advanced by `hold` (gold
//!   bunsetsu input) since it got its current surface. Flushing goes left to right and stops at the first segment that
//!   is pending or not yet due, so nothing right of a pending segment flushes.
//! - A period (「。．？！?!」, and 「、」 when `comma = "period"`) decides everything
//!   pending; the flush happens at the next input (forced). At a paragraph end, or
//!   before a sentence marked `context_break`, everything flushes at that point
//!   (forced) and the left context is cleared. A sentence that ends without a period
//!   but is followed by another sentence of the same paragraph is treated as ending
//!   with a period (prep only splits sentences at periods or line ends).
//! - When a sentence is fully flushed it is aligned with its gold bunsetsu
//!   ([`crate::align::align`]); the readings of wrong segments join the reselected set.
//!
//! The preedit never spans two sentences: everything of a sentence flushes before the
//! next sentence's first bunsetsu is appended.

mod config;
mod keystroke;

pub use config::*;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context as _, bail};

use crate::align::{self, Span};
use crate::assets::Assets;
use crate::bench::CpuInfo;
use crate::corpus::Sentence;
use crate::engine::{
    Bound, Conditions as RuleConditions, Counting as RuleCounting, FixedSpan, HoldReason as RuleHoldReason, Judge,
    Request, Response, RuleConfig, SpanCandidate, attach_punct, bound, carry_survival, flush_count, hold_reasons,
    right_counts, stable_counts,
};
use crate::output;

/// Period-class characters (E12).
pub const PERIODS: &[char] = &['。', '．', '？', '！', '?', '!'];
/// Comma characters treated as periods when `comma = "period"`.
pub const COMMAS: &[char] = &['、', '，', ','];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LearnedSets {
    /// Initial reselected readings.
    pub risky: BTreeSet<String>,
    /// Readings exempt from the threshold and the homophone hold.
    pub instant: BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForceReason {
    Period,
    Comma,
    ParagraphEnd,
    ContextBreak,
    /// Punctuation with no preceding segment in the preedit, flushed at once under
    /// `punct = "attach"` (sekkai M005 E9).
    Punct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldReason {
    Threshold,
    Homophones,
    Reselected,
    Disagreement,
    UnknownWord,
}

impl From<RuleHoldReason> for HoldReason {
    /// Same order as the shared rule core.
    fn from(r: RuleHoldReason) -> Self {
        match r {
            RuleHoldReason::Threshold => HoldReason::Threshold,
            RuleHoldReason::Homophones => HoldReason::Homophones,
            RuleHoldReason::Reselected => HoldReason::Reselected,
            RuleHoldReason::Disagreement => HoldReason::Disagreement,
            RuleHoldReason::UnknownWord => HoldReason::UnknownWord,
        }
    }
}

impl HoldReason {
    fn order(self) -> u8 {
        match self {
            HoldReason::Threshold => 0,
            HoldReason::Homophones => 1,
            HoldReason::Reselected => 2,
            HoldReason::Disagreement => 3,
            HoldReason::UnknownWord => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegState {
    Pending,
    Decided,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HistoryEntry {
    pub step: u64,
    pub surface: String,
    pub state: SegState,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SegmentRecord {
    pub sentence: u64,
    pub paragraph: u64,
    pub seg: u32,
    pub start: usize,
    pub end: usize,
    pub reading: String,
    pub history: Vec<HistoryEntry>,
    pub decided_step: Option<u64>,
    pub flushed_step: u64,
    pub forced: bool,
    pub force_reason: Option<ForceReason>,
    pub surface: String,
    pub candidates: Vec<SpanCandidate>,
    pub hold_reasons: Vec<HoldReason>,
    pub correct: bool,
    pub detected_in_grace: bool,
    pub extended: bool,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GoldRecord {
    pub file: String,
    pub sentence: u64,
    pub index: u32,
    pub paragraph: u64,
    pub reading: String,
    pub surface: String,
    pub output: String,
    pub correct: bool,
    pub forced: bool,
    pub flushed_step: u64,
    pub boundary_ok: bool,
    pub candidate_hit: bool,
    pub extended: bool,
    pub detected_in_grace: bool,
    /// Keystroke driver: step at which this bunsetsu's reading was complete (E2: the
    /// next bunsetsu's first keystroke).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complete_step: Option<u64>,
    /// Keystroke driver: latest `flushed_step` of the engine segments overlapping
    /// this bunsetsu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chars_flushed_step: Option<u64>,
}

/// One flushed engine segment in `steps.jsonl` (M003 rule only, M003 SC1).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FlushRecord {
    /// Sentence reading byte positions, as in [`SegmentRecord`].
    pub start: usize,
    pub end: usize,
    /// Complete gold bunsetsu starting at or after `end` when it flushed.
    pub right_done: u32,
    /// Margin of its last judgment (`null` when it has none; `"inf"` when the judgment
    /// found no rival candidate, i.e. +∞).
    #[serde(with = "margin_json")]
    pub margin: Option<f64>,
    pub forced: bool,
}

/// JSON form of [`FlushRecord::margin`]: a finite margin is a number, ±∞ the string
/// `"inf"` / `"-inf"`, and no judgment value `null` (serde_json would write ±∞ as `null`).
mod margin_json {
    use serde::{Deserialize as _, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(m: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
        match m {
            None => s.serialize_none(),
            Some(x) if *x == f64::INFINITY => s.serialize_str("inf"),
            Some(x) if *x == f64::NEG_INFINITY => s.serialize_str("-inf"),
            Some(x) => s.serialize_f64(*x),
        }
    }

    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Repr {
        Num(f64),
        Str(String),
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
        match Option::<Repr>::deserialize(d)? {
            None => Ok(None),
            Some(Repr::Num(x)) => Ok(Some(x)),
            Some(Repr::Str(t)) => match t.as_str() {
                "inf" => Ok(Some(f64::INFINITY)),
                "-inf" => Ok(Some(f64::NEG_INFINITY)),
                _ => Err(serde::de::Error::custom(format!("margin の値が不正です: {t}"))),
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StepRecord {
    pub step: u64,
    pub sentence: u64,
    pub preedit_chars: usize,
    pub elapsed_us: u64,
    pub memo: bool,
    /// Keystroke driver: this keystroke.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Keystroke driver: the preedit reading after this keystroke (converted kana not
    /// yet flushed; what the judge saw when `judged`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kana: Option<String>,
    /// Keystroke driver: the unconverted romaji.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<String>,
    /// Keystroke driver: whether the judge was asked after this keystroke.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judged: Option<bool>,
    /// Keystroke driver: keystrokes typed after the one at which the last flushed
    /// character entered the reading, this one included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preedit_keys: Option<usize>,
    /// M003 rule: the engine segments flushed at this step, in flush order (absent
    /// when none flushed, and always absent under `rule = "m002"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flushes: Option<Vec<FlushRecord>>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SimLog {
    pub segments: Vec<SegmentRecord>,
    pub gold: Vec<GoldRecord>,
    pub steps: Vec<StepRecord>,
}

/// An unflushed engine segment. Positions are sentence positions.
struct Track {
    start: usize,
    end: usize,
    reading: String,
    surface: String,
    history: Vec<HistoryEntry>,
    /// Step the span appeared.
    appear: u64,
    /// Step the current surface (and span) began.
    since: u64,
    decided: Option<u64>,
    hold_reasons: Vec<HoldReason>,
    candidates: Vec<SpanCandidate>,
    detected: bool,
    extended: bool,
    /// Margin of the latest judgment (M003 rule only).
    margin: Option<f64>,
    /// Judgments in a row its boundaries survived (`stable:K`; sekkai-rule
    /// `carry_survival`).
    survival: u32,
}

impl Track {
    fn add_reason(&mut self, r: HoldReason) {
        if !self.hold_reasons.contains(&r) {
            self.hold_reasons.push(r);
        }
    }
}

/// The values of one segment in the latest response that the decision uses.
struct View {
    margin: f64,
    agree: bool,
    homophone_gap: f64,
    unknown: bool,
}

/// State of the sentence being typed.
struct SentenceState<'a> {
    sent: &'a Sentence,
    reading: String,
    /// Sentence position where the preedit starts (everything left of it has flushed).
    offset: usize,
    tracks: Vec<Track>,
    done: Vec<SegmentRecord>,
    /// Byte end of each gold bunsetsu in the sentence reading.
    gold_ends: Vec<usize>,
    /// Gold bunsetsu whose reading is complete (keystroke: `KeyFeed::done`; bunsetsu:
    /// the bunsetsu appended so far, the current one included).
    gold_done: usize,
    /// Record flushes ([`FlushRecord`]; M003 rule).
    record: bool,
    flushes: Vec<FlushRecord>,
}

impl SentenceState<'_> {
    /// M003 SC1, E1, E2: complete gold bunsetsu starting at or after `end`
    /// (`#{ j < gold_done : start_j >= end }`, `start_j` the end of bunsetsu `j - 1`,
    /// `start_0 = 0`; `end > 0`, so only `j >= 1` can count).
    fn right_done(&self, end: usize) -> usize {
        let Some(k) = self.gold_done.checked_sub(1) else {
            return 0;
        };
        let ends = &self.gold_ends[..k];
        k - ends.partition_point(|&e| e < end)
    }

    /// Flushes the leftmost track.
    fn flush_first(&mut self, step: u64, reason: Option<ForceReason>, left: &mut String) {
        let tr = self.tracks.remove(0);
        if self.record {
            self.flushes.push(FlushRecord {
                start: tr.start,
                end: tr.end,
                right_done: self.right_done(tr.end) as u32,
                margin: tr.margin,
                forced: reason.is_some(),
            });
        }
        left.push_str(&tr.surface);
        self.offset = tr.end;
        let mut hold_reasons = tr.hold_reasons;
        hold_reasons.sort_by_key(|r| r.order());
        self.done.push(SegmentRecord {
            sentence: self.sent.index,
            paragraph: self.sent.paragraph,
            seg: self.done.len() as u32,
            start: tr.start,
            end: tr.end,
            reading: tr.reading,
            history: tr.history,
            decided_step: tr.decided,
            flushed_step: step,
            forced: reason.is_some(),
            force_reason: reason,
            surface: tr.surface,
            candidates: tr.candidates,
            hold_reasons,
            correct: false,
            detected_in_grace: tr.detected,
            extended: tr.extended,
        });
    }

    fn flush_all(&mut self, step: u64, reason: ForceReason, left: &mut String) {
        while !self.tracks.is_empty() {
            self.flush_first(step, Some(reason), left);
        }
    }
}

/// Installs the romaji table at `path` for every [`sweet_engine::romaji::Composer`] in
/// this process (the keystroke driver uses it).
pub fn install_romaji(path: &Path) -> anyhow::Result<()> {
    let text = std::fs::read_to_string(path).with_context(|| format!("ローマ字表 {} を読めません", path.display()))?;
    let rules = sweet_engine::romaji::parse_rules(&text);
    if rules.is_empty() {
        bail!("ローマ字表 {} に有効な行がありません", path.display());
    }
    sweet_engine::romaji::set_rules(Some(&rules));
    Ok(())
}

/// The fixed parts of the rules for one run.
struct Rules<'a> {
    d: &'a Decision,
    c: &'a Conditions,
    hold: u64,
    right_context: usize,
    learned: &'a LearnedSets,
    rule: Rule,
    right_reading: RightReading,
    /// How the M003 rule counts the input segments to the right.
    counting: Counting,
    /// `punct = "attach"` on the M003 keystroke path.
    attach: bool,
}

/// What one judged step produced.
struct Judged {
    preedit_chars: usize,
    elapsed_us: u64,
    memo: bool,
    /// Period-class trigger: everything was decided and flushes at the next input.
    trigger: Option<ForceReason>,
}

/// Asks the judge about the current preedit (`st.reading[st.offset..]`) and applies the
/// decision and flush rules. `t` is the step number recorded in the logs; `clock` is
/// the hold clock (`since` and `appear` are compared with it). `added` is the reading
/// that entered at this step; `end_period` makes this step a period (the last step of
/// a sentence followed by another of the same paragraph).
#[allow(clippy::too_many_arguments)]
fn judge_and_apply<J: Judge>(
    judge: &mut J,
    r: &Rules<'_>,
    st: &mut SentenceState<'_>,
    left: &mut String,
    reselected: &BTreeSet<String>,
    t: u64,
    clock: u64,
    added: &str,
    end_period: bool,
    what: &dyn Fn() -> String,
) -> anyhow::Result<Judged> {
    let (d, c, hold, right_context) = (r.d, r.c, r.hold, r.right_context);
    let preedit = &st.reading[st.offset..];
    let off = st.offset;

    let fixed: Vec<FixedSpan> = match st.tracks.iter().rposition(|tr| tr.decided.is_some()) {
        Some(k) => st.tracks[..=k]
            .iter()
            .map(|tr| FixedSpan {
                end: tr.end - off,
                surface: tr.decided.map(|_| tr.surface.clone()),
            })
            .collect(),
        None => Vec::new(),
    };
    let detect = st.tracks.iter().any(|tr| tr.decided.is_some());
    let req = Request { left_context: left, reading: preedit, fixed: &fixed, right_context, detect, cut: None };
    let resp = judge.judge(&req).with_context(|| format!("{}の判定に失敗しました", what()))?;
    let rule_t0 = Instant::now();
    check_response(&resp, preedit, &fixed).with_context(what)?;
    let preedit_chars = preedit.chars().count();

    // Carry tracks over to the new segmentation.
    let old = std::mem::take(&mut st.tracks);
    let mut old = old.into_iter().map(Some).collect::<Vec<_>>();
    let mut views = Vec::with_capacity(resp.segments.len());
    for seg in &resp.segments {
        let (start, end) = (seg.start + off, seg.end + off);
        let found = old
            .iter_mut()
            .find(|o| o.as_ref().is_some_and(|o| o.start == start && o.end == end))
            .and_then(Option::take);
        let mut tr = match found {
            Some(mut tr) => {
                if tr.decided.is_none() && tr.surface != seg.surface {
                    tr.surface = seg.surface.clone();
                    tr.since = clock;
                    tr.history.push(HistoryEntry { step: t, surface: seg.surface.clone(), state: SegState::Pending });
                }
                tr
            }
            None => Track {
                start,
                end,
                reading: seg.reading.clone(),
                surface: seg.surface.clone(),
                history: vec![HistoryEntry { step: t, surface: seg.surface.clone(), state: SegState::Pending }],
                appear: clock,
                since: clock,
                decided: None,
                hold_reasons: Vec::new(),
                candidates: Vec::new(),
                detected: false,
                extended: false,
                margin: None,
                survival: 0,
            },
        };
        tr.candidates = seg
            .candidates
            .iter()
            .map(|c| SpanCandidate { start: c.start + off, end: c.end + off, surface: c.surface.clone() })
            .collect();
        if tr.decided.is_some() && seg.unconstrained_differs == Some(true) {
            tr.detected = true;
        }
        views.push(View {
            margin: seg.margin,
            agree: seg.agree,
            homophone_gap: seg.homophone_gap,
            unknown: seg.unknown,
        });
        st.tracks.push(tr);
    }

    // Decide.
    let n = st.tracks.len();
    for (i, (tr, v)) in st.tracks.iter_mut().zip(&views).enumerate() {
        if tr.decided.is_some() {
            continue;
        }
        let instant = r.learned.instant.contains(&tr.reading);
        let mut reasons = Vec::new();
        if !instant && !(v.margin >= d.threshold_nats) {
            reasons.push(HoldReason::Threshold);
        }
        let right_available = right_context.min(n - 1 - i);
        if c.homophones && !instant && v.homophone_gap <= d.strong_nats && right_available < 1 {
            reasons.push(HoldReason::Homophones);
        }
        if c.reselected && reselected.contains(&tr.reading) {
            reasons.push(HoldReason::Reselected);
        }
        if c.disagreement && !v.agree {
            reasons.push(HoldReason::Disagreement);
        }
        if c.unknown_word && v.unknown {
            reasons.push(HoldReason::UnknownWord);
        }
        if reasons.is_empty() {
            tr.decided = Some(t);
            tr.history.push(HistoryEntry { step: t, surface: tr.surface.clone(), state: SegState::Decided });
        } else {
            for r in reasons {
                tr.add_reason(r);
            }
            if clock - tr.appear >= hold {
                tr.extended = true;
            }
        }
    }

    // Period-class trigger, or hold-count flush.
    let mut trigger = if added.contains(PERIODS) {
        Some(ForceReason::Period)
    } else if d.comma == Comma::Period && added.contains(COMMAS) {
        Some(ForceReason::Comma)
    } else {
        None
    };
    if trigger.is_none() && end_period {
        trigger = Some(ForceReason::Period);
    }
    if trigger.is_some() {
        for tr in &mut st.tracks {
            if tr.decided.is_none() {
                tr.decided = Some(t);
                tr.history.push(HistoryEntry { step: t, surface: tr.surface.clone(), state: SegState::Decided });
            }
        }
    } else {
        while st.tracks.first().is_some_and(|tr| tr.decided.is_some() && clock - tr.since >= hold) {
            st.flush_first(t, None, left);
        }
    }

    let rule = rule_t0.elapsed();
    Ok(Judged { preedit_chars, elapsed_us: (resp.elapsed + rule).as_micros() as u64, memo: resp.memo, trigger })
}

/// The M003 flush-time rule (M003 SC1, E1–E6): asks the judge about the current
/// preedit with nothing fixed and no detection, gives every segment the surface of
/// this response, then flushes from the left while the leftmost segment has
/// `right_done >= hold` and meets the decision conditions in this same judgment. A
/// period-class trigger decides everything instead (flushed at the next input, as in
/// M002). Arguments as in [`judge_and_apply`].
#[allow(clippy::too_many_arguments)]
fn judge_and_flush<J: Judge>(
    judge: &mut J,
    r: &Rules<'_>,
    st: &mut SentenceState<'_>,
    left: &mut String,
    reselected: &BTreeSet<String>,
    t: u64,
    clock: u64,
    added: &str,
    end_period: bool,
    what: &dyn Fn() -> String,
) -> anyhow::Result<Judged> {
    let (d, c, hold, right_context) = (r.d, r.c, r.hold, r.right_context);
    let preedit = &st.reading[st.offset..];
    let off = st.offset;

    // The reading judged (SYNTHESIS U1): the whole preedit, or up to the end of the last
    // complete gold bunsetsu when that lies inside the preedit.
    let cut = match r.right_reading {
        RightReading::Preedit => preedit.len(),
        RightReading::Completed => match st.gold_done.checked_sub(1).map(|k| st.gold_ends[k]) {
            Some(e) if e > off => e - off,
            _ => preedit.len(),
        },
    };
    let req = Request { left_context: left, reading: preedit, fixed: &[], right_context, detect: false, cut: Some(cut) };
    let mut resp = judge.judge(&req).with_context(|| format!("{}の判定に失敗しました", what()))?;
    let rule_t0 = Instant::now();
    check_response(&resp, preedit, &[]).with_context(what)?;
    let preedit_chars = preedit.chars().count();

    // Punctuation attached to the preceding segment (sekkai M005 SC7); from here on the
    // response's segments are the attached ones. `lead` bytes of punctuation at the head
    // of the preedit have no segment to join and flush at once (E9).
    let mut lead = 0;
    if r.attach {
        let a = attach_punct(&resp.segments);
        lead = a.lead;
        resp.segments = a.segments;
    }

    // Carry tracks over to the new segmentation; every surface follows the response.
    let old = std::mem::take(&mut st.tracks);
    // Boundaries and survival counts of the previous judgment (`stable:K`), in sentence
    // positions, which flushing does not move.
    let prev: Vec<(Bound, u32)> = old.iter().map(|tr| (bound(tr.start, tr.end, &tr.reading), tr.survival)).collect();
    let mut old = old.into_iter().map(Some).collect::<Vec<_>>();
    if lead > 0 {
        let text = preedit[..lead].to_string();
        let (start, end) = (off, off + lead);
        let mut tr = old
            .iter_mut()
            .find(|o| o.as_ref().is_some_and(|o| o.start == start && o.end == end))
            .and_then(Option::take)
            .unwrap_or_else(|| Track {
                start,
                end,
                reading: text.clone(),
                surface: text.clone(),
                history: vec![HistoryEntry { step: t, surface: text.clone(), state: SegState::Pending }],
                appear: clock,
                since: clock,
                decided: None,
                hold_reasons: Vec::new(),
                candidates: Vec::new(),
                detected: false,
                extended: false,
                margin: None,
                survival: 0,
            });
        tr.surface = text.clone();
        tr.margin = None;
        tr.decided = Some(t);
        tr.history.push(HistoryEntry { step: t, surface: text, state: SegState::Decided });
        st.tracks.push(tr);
        st.flush_first(t, Some(ForceReason::Punct), left);
    }
    for seg in &resp.segments {
        let (start, end) = (seg.start + off, seg.end + off);
        let found = old
            .iter_mut()
            .find(|o| o.as_ref().is_some_and(|o| o.start == start && o.end == end))
            .and_then(Option::take);
        let mut tr = match found {
            Some(mut tr) => {
                if tr.surface != seg.surface {
                    tr.surface = seg.surface.clone();
                    tr.since = clock;
                    tr.history.push(HistoryEntry { step: t, surface: seg.surface.clone(), state: SegState::Pending });
                }
                tr
            }
            None => Track {
                start,
                end,
                reading: seg.reading.clone(),
                surface: seg.surface.clone(),
                history: vec![HistoryEntry { step: t, surface: seg.surface.clone(), state: SegState::Pending }],
                appear: clock,
                since: clock,
                decided: None,
                hold_reasons: Vec::new(),
                candidates: Vec::new(),
                detected: false,
                extended: false,
                margin: None,
                survival: 0,
            },
        };
        tr.candidates = seg
            .candidates
            .iter()
            .map(|c| SpanCandidate { start: c.start + off, end: c.end + off, surface: c.surface.clone() })
            .collect();
        tr.margin = Some(seg.margin);
        st.tracks.push(tr);
    }
    let now: Vec<Bound> = st.tracks.iter().map(|tr| bound(tr.start, tr.end, &tr.reading)).collect();
    for (tr, n) in st.tracks.iter_mut().zip(carry_survival(&prev, &now)) {
        tr.survival = n;
    }

    // The decision conditions of this judgment (as in M002), per segment: the shared
    // rule core (sekkai-rule `hold_reasons`).
    let rule_cfg = RuleConfig {
        threshold_nats: d.threshold_nats,
        strong_nats: d.strong_nats,
        hold: usize::try_from(hold).unwrap_or(usize::MAX),
        right_context,
        conditions: RuleConditions {
            homophones: c.homophones,
            reselected: c.reselected,
            disagreement: c.disagreement,
            unknown_word: c.unknown_word,
        },
    };
    let shared = hold_reasons(&resp, &rule_cfg, reselected, &r.learned.instant);
    let mut ready = Vec::with_capacity(st.tracks.len());
    for (tr, reasons) in st.tracks.iter_mut().zip(shared) {
        ready.push(reasons.is_empty());
        if !reasons.is_empty() {
            for r in reasons {
                tr.add_reason(HoldReason::from(r));
            }
            if clock - tr.appear >= hold {
                tr.extended = true;
            }
        }
    }

    // Period-class trigger (M003 E4), or the flush-time flush (M003 E3).
    let mut trigger = if added.contains(PERIODS) {
        Some(ForceReason::Period)
    } else if d.comma == Comma::Period && added.contains(COMMAS) {
        Some(ForceReason::Comma)
    } else {
        None
    };
    if trigger.is_none() && end_period {
        trigger = Some(ForceReason::Period);
    }
    if trigger.is_some() {
        for tr in &mut st.tracks {
            if tr.decided.is_none() {
                tr.decided = Some(t);
                tr.history.push(HistoryEntry { step: t, surface: tr.surface.clone(), state: SegState::Decided });
            }
        }
    } else {
        // Input segments to the right, counted by `cfg.counting` (the flush changes
        // neither `gold_done` nor these counts), then the shared left-to-right flush
        // (sekkai-rule `flush_count`).
        let right_done = match r.counting {
            Counting::Gold => st.tracks.iter().map(|tr| st.right_done(tr.end)).collect::<Vec<_>>(),
            Counting::Eng => right_counts(st.tracks.len(), RuleCounting::Eng),
            // An approximation of the IME: a judgment is counted once per keystroke that
            // extended the reading (the IME counts each reflected judgment), and nothing
            // is judged again after a flush (SYNTHESIS「区切りの安定 K の仕様」追加 2).
            Counting::Stable(k) => {
                stable_counts(&st.tracks.iter().map(|tr| tr.survival).collect::<Vec<_>>(), k)
            }
        };
        for _ in 0..flush_count(&ready, &right_done, rule_cfg.hold) {
            let tr = &mut st.tracks[0];
            tr.decided = Some(t);
            tr.history.push(HistoryEntry { step: t, surface: tr.surface.clone(), state: SegState::Decided });
            st.flush_first(t, None, left);
        }
    }

    let rule = rule_t0.elapsed();
    Ok(Judged { preedit_chars, elapsed_us: (resp.elapsed + rule).as_micros() as u64, memo: resp.memo, trigger })
}

/// Applies the configured rule at one judged step ([`judge_and_apply`] for M002,
/// [`judge_and_flush`] for M003).
#[allow(clippy::too_many_arguments)]
fn judge_step<J: Judge>(
    judge: &mut J,
    r: &Rules<'_>,
    st: &mut SentenceState<'_>,
    left: &mut String,
    reselected: &BTreeSet<String>,
    t: u64,
    clock: u64,
    added: &str,
    end_period: bool,
    what: &dyn Fn() -> String,
) -> anyhow::Result<Judged> {
    match r.rule {
        Rule::M002 => judge_and_apply(judge, r, st, left, reselected, t, clock, added, end_period, what),
        Rule::M003 => judge_and_flush(judge, r, st, left, reselected, t, clock, added, end_period, what),
    }
}

/// Moves the recorded flushes into a step row's `flushes` (`None` when there are none).
fn take_flushes(st: &mut SentenceState<'_>, carry: &mut Vec<FlushRecord>) -> Option<Vec<FlushRecord>> {
    let mut f = std::mem::take(carry);
    f.append(&mut st.flushes);
    (!f.is_empty()).then_some(f)
}

/// Runs the rules over `sentences` (in input order) with one judge, serially.
/// `cfg.step` selects the keystroke driver (the romaji table installed by
/// [`install_romaji`]) or the M001 bunsetsu driver.
pub fn run<J: Judge>(
    judge: &mut J,
    sentences: &[Sentence],
    cfg: &SimConfig,
    learned: &LearnedSets,
) -> anyhow::Result<SimLog> {
    run_with_progress(judge, sentences, cfg, learned, &mut |_, _| {})
}

/// [`run`] with a progress callback: `progress(done, n)` is called before each
/// sentence with the number of sentences done so far (`0..n`), and once at the end
/// with `(n, n)`.
pub fn run_with_progress<J: Judge>(
    judge: &mut J,
    sentences: &[Sentence],
    cfg: &SimConfig,
    learned: &LearnedSets,
    progress: &mut dyn FnMut(usize, usize),
) -> anyhow::Result<SimLog> {
    cfg.validate()?;
    let rules = Rules {
        d: &cfg.decision,
        c: &cfg.conditions,
        hold: u64::from(cfg.decision.hold),
        right_context: usize::from(cfg.decision.right_context),
        learned,
        rule: cfg.rule,
        right_reading: cfg.right_reading,
        counting: cfg.counting,
        attach: cfg.punct == Punct::Attach && cfg.step == Step::Keystroke && cfg.rule == Rule::M003,
    };

    let mut log = SimLog { segments: Vec::new(), gold: Vec::new(), steps: Vec::new() };
    let mut reselected: BTreeSet<String> = learned.risky.clone();
    let mut left = String::new();
    let mut step: u64 = 0;
    // Hold clock of the keystroke driver: number of gold bunsetsu complete so far.
    let mut clock: u64 = 0;
    // M003 rule: flushes at the end of a sentence followed in its paragraph, recorded on
    // the next sentence's first row (their `flushed_step`).
    let mut carry: Vec<FlushRecord> = Vec::new();

    for (si, sent) in sentences.iter().enumerate() {
        progress(si, sentences.len());
        if sent.bunsetsu.is_empty() {
            continue;
        }
        let next = sentences[si + 1..].iter().find(|s| !s.bunsetsu.is_empty());
        let next_same_paragraph = next.is_some_and(|n| n.paragraph == sent.paragraph);
        let next_breaks = next_same_paragraph && next.is_some_and(|n| n.context_break);
        let continues = next_same_paragraph && !next_breaks;

        let mut gold_ends = Vec::with_capacity(sent.bunsetsu.len());
        let mut pos = 0;
        for b in &sent.bunsetsu {
            pos += b.reading.len();
            gold_ends.push(pos);
        }
        let mut st = SentenceState {
            sent,
            reading: String::new(),
            offset: 0,
            tracks: Vec::new(),
            done: Vec::new(),
            gold_ends,
            gold_done: 0,
            record: cfg.rule == Rule::M003,
            flushes: Vec::new(),
        };
        let mut pending_flush: Option<ForceReason> = None;
        let mut complete: Option<Vec<Option<u64>>> = None;

        match cfg.step {
            Step::Bunsetsu => {
                let last_bi = sent.bunsetsu.len() - 1;
                for (bi, b) in sent.bunsetsu.iter().enumerate() {
                    let t = step;
                    step += 1;
                    if let Some(reason) = pending_flush.take() {
                        st.flush_all(t, reason, &mut left);
                    }
                    st.reading.push_str(&b.reading);
                    st.gold_done = bi + 1;
                    let what = || format!("文 {} の第 {} 文節（ステップ {t}）", sent.index, bi);
                    let j = judge_step(
                        judge,
                        &rules,
                        &mut st,
                        &mut left,
                        &reselected,
                        t,
                        t,
                        &b.reading,
                        bi == last_bi && continues,
                        &what,
                    )?;
                    pending_flush = j.trigger;
                    log.steps.push(StepRecord {
                        step: t,
                        sentence: sent.index,
                        preedit_chars: j.preedit_chars,
                        elapsed_us: j.elapsed_us,
                        memo: j.memo,
                        key: None,
                        kana: None,
                        pending: None,
                        judged: None,
                        preedit_keys: None,
                        flushes: take_flushes(&mut st, &mut carry),
                    });
                }
            }
            Step::Keystroke => {
                let mut feed = keystroke::KeyFeed::new(sent);
                let keys: Vec<char> = feed.keys().collect();
                let Some(last_k) = keys.len().checked_sub(1) else {
                    bail!("文 {} に打鍵がありません（keys が空です）", sent.index);
                };
                let first_step = step;
                // Step at which each byte of the sentence reading entered it.
                let mut entered: Vec<u64> = Vec::new();
                let mut done_at: Vec<Option<u64>> = vec![None; sent.bunsetsu.len()];
                for (ki, &key) in keys.iter().enumerate() {
                    let t = step;
                    step += 1;
                    if let Some(reason) = pending_flush.take() {
                        st.flush_all(t, reason, &mut left);
                    }
                    let before = feed.done();
                    let ev = feed.push(key)?;
                    st.gold_done = feed.done();
                    for slot in &mut done_at[before..before + ev.completed] {
                        *slot = Some(t);
                    }
                    clock += ev.completed as u64;
                    let added = &feed.kana()[ev.prev_len..];
                    let judged = !added.is_empty();
                    let judge_off = st.offset;
                    let (preedit_chars, elapsed_us, memo) = if judged {
                        st.reading.push_str(added);
                        entered.resize(st.reading.len(), t);
                        let what = || format!("文 {} の打鍵 {ki}（ステップ {t}）", sent.index);
                        let j = judge_step(
                            judge,
                            &rules,
                            &mut st,
                            &mut left,
                            &reselected,
                            t,
                            clock,
                            added,
                            ki == last_k && continues,
                            &what,
                        )?;
                        pending_flush = j.trigger;
                        (j.preedit_chars, j.elapsed_us, j.memo)
                    } else {
                        (st.reading[judge_off..].chars().count(), 0, false)
                    };
                    let kana = st.reading[judge_off..].to_string();
                    let last_entered = if judge_off == 0 { first_step.checked_sub(1) } else { Some(entered[judge_off - 1]) };
                    let preedit_keys = match last_entered {
                        Some(e) => t - e,
                        None => t + 1,
                    };
                    log.steps.push(StepRecord {
                        step: t,
                        sentence: sent.index,
                        preedit_chars,
                        elapsed_us,
                        memo,
                        key: Some(key.to_string()),
                        kana: Some(kana),
                        pending: Some(feed.pending().to_string()),
                        judged: Some(judged),
                        preedit_keys: Some(preedit_keys as usize),
                        flushes: take_flushes(&mut st, &mut carry),
                    });
                }
                feed.finish()?;
                complete = Some(done_at);
            }
        }

        // End of the sentence.
        if continues {
            // Flushed at the next input (the next sentence's first step).
            let reason = pending_flush.unwrap_or(ForceReason::Period);
            st.flush_all(step, reason, &mut left);
            carry.append(&mut st.flushes);
        } else {
            let reason = if next_breaks {
                ForceReason::ContextBreak
            } else {
                pending_flush.unwrap_or(ForceReason::ParagraphEnd)
            };
            st.flush_all(step - 1, reason, &mut left);
            left.clear();
            // Recorded on this sentence's last row (step `step - 1`).
            if !st.flushes.is_empty()
                && let Some(row) = log.steps.last_mut()
            {
                row.flushes.get_or_insert_with(Vec::new).append(&mut st.flushes);
            }
        }
        finish_sentence(st, complete.as_deref(), &mut reselected, &mut log);
    }
    progress(sentences.len(), sentences.len());
    Ok(log)
}

/// Checks that the response covers the preedit and keeps every fixed boundary and
/// decided surface.
fn check_response(resp: &Response, preedit: &str, fixed: &[FixedSpan]) -> anyhow::Result<()> {
    let mut pos = 0;
    for s in &resp.segments {
        if s.start != pos || s.end <= s.start {
            bail!("判定器の文節が読みを左から隙間なく覆っていません（位置 {pos} で {}..{}）", s.start, s.end);
        }
        pos = s.end;
    }
    if pos != preedit.len() {
        bail!("判定器の文節が読みの末尾 {} まで届いていません（{pos} まで）", preedit.len());
    }
    let mut start = 0;
    for f in fixed {
        let Some(seg) = resp.segments.iter().find(|s| s.end == f.end) else {
            bail!("固定した区切り {} が返り値にありません", f.end);
        };
        if let Some(surface) = &f.surface {
            if seg.start != start || &seg.surface != surface {
                bail!(
                    "決定済みの区間 {start}..{} の表記が変わりました（決定済み「{surface}」、返り値「{}」）",
                    f.end,
                    seg.surface
                );
            }
        }
        start = f.end;
    }
    Ok(())
}

/// Aligns a fully flushed sentence with its gold bunsetsu and records both sides.
/// `complete` (keystroke driver only) is the step at which each gold bunsetsu's
/// reading was complete.
fn finish_sentence(
    st: SentenceState<'_>,
    complete: Option<&[Option<u64>]>,
    reselected: &mut BTreeSet<String>,
    log: &mut SimLog,
) {
    let sent = st.sent;
    let mut done = st.done;
    let mut gold_spans = Vec::with_capacity(sent.bunsetsu.len());
    let mut pos = 0;
    for b in &sent.bunsetsu {
        gold_spans.push(Span { start: pos, end: pos + b.reading.len(), surface: b.surface.clone() });
        pos += b.reading.len();
    }
    let out_spans: Vec<Span> =
        done.iter().map(|r| Span { start: r.start, end: r.end, surface: r.surface.clone() }).collect();
    let groups = align::align(&gold_spans, &out_spans);
    for g in &groups {
        for r in &mut done[g.output.clone()] {
            r.correct = g.correct;
        }
    }
    let starts: BTreeSet<usize> = done.iter().map(|r| r.start).collect();
    let ends: BTreeSet<usize> = done.iter().map(|r| r.end).collect();
    for g in &groups {
        let outs = &done[g.output.clone()];
        let output: String = outs.iter().map(|r| r.surface.as_str()).collect();
        let forced = outs.iter().any(|r| r.forced);
        let flushed_step = outs.iter().map(|r| r.flushed_step).max().unwrap_or(0);
        let extended = outs.iter().any(|r| r.extended);
        let detected = outs.iter().any(|r| r.detected_in_grace);
        for gi in g.gold.clone() {
            let gs = &gold_spans[gi];
            let candidate_hit = outs.iter().any(|r| {
                r.candidates
                    .iter()
                    .any(|c| c.start == gs.start && c.end == gs.end && align::surface_eq(&c.surface, &gs.surface))
            });
            log.gold.push(GoldRecord {
                file: sent.file.clone(),
                sentence: sent.index,
                index: gi as u32,
                paragraph: sent.paragraph,
                reading: sent.bunsetsu[gi].reading.clone(),
                surface: gs.surface.clone(),
                output: output.clone(),
                correct: g.correct,
                forced,
                flushed_step,
                boundary_ok: starts.contains(&gs.start) && ends.contains(&gs.end),
                candidate_hit,
                extended,
                detected_in_grace: !g.correct && detected,
                complete_step: complete.and_then(|c| c[gi]),
                chars_flushed_step: complete.and_then(|_| {
                    done.iter().filter(|r| r.start < gs.end && r.end > gs.start).map(|r| r.flushed_step).max()
                }),
            });
        }
    }
    for r in &done {
        if !r.correct {
            reselected.insert(r.reading.clone());
        }
    }
    log.segments.extend(done);
}

/// Writes `log.jsonl`, `gold.jsonl` and `steps.jsonl` under `out`, each atomically
/// and streamed row by row ([`crate::output`]).
pub fn write_logs(out: &Path, log: &SimLog) -> anyhow::Result<()> {
    std::fs::create_dir_all(out).with_context(|| format!("出力先 {} を作れません", out.display()))?;
    output::write_jsonl_atomic(&out.join("log.jsonl"), &log.segments)?;
    output::write_jsonl_atomic(&out.join("gold.jsonl"), &log.gold)?;
    output::write_jsonl_atomic(&out.join("steps.jsonl"), &log.steps)?;
    Ok(())
}

/// The keys of `run.json`: `config`, `model`, `cpu`, `sentences`, `steps`.
pub fn run_json(log: &SimLog, cfg: &SimConfig, cpu: &CpuInfo, sentences: usize) -> serde_json::Value {
    serde_json::json!({
        "config": cfg,
        "model": cfg.model.name(),
        "cpu": cpu,
        "sentences": sentences,
        "steps": log.steps.len(),
    })
}

/// Writes `log.jsonl`, `gold.jsonl`, `steps.jsonl` and, last, `run.json` under `out`.
pub fn write_outputs(
    out: &Path,
    log: &SimLog,
    cfg: &SimConfig,
    cpu: &CpuInfo,
    sentences: usize,
) -> anyhow::Result<()> {
    write_logs(out, log)?;
    let run = run_json(log, cfg, cpu, sentences);
    output::write_atomic(&out.join("run.json"), &serde_json::to_vec_pretty(&run)?)
}

/// The command-line settings of `sim` and `eval` that override the configuration file.
pub struct Overrides {
    pub model: Option<crate::assets::Model>,
    pub step: Option<Step>,
    pub rule: Option<Rule>,
    pub right_reading: Option<RightReading>,
    pub counting: Option<Counting>,
    pub punct: Option<Punct>,
    /// `decision.threshold_nats` (eval only; finite and non-negative).
    pub threshold_nats: Option<f64>,
    /// `decision.hold` (eval only; 1..=4 by sekkai-rule `check_hold`). Wider than `u8`
    /// so an out-of-range value from the command line reaches the range check.
    pub hold: Option<i64>,
}

/// Loads `config` and applies `o`. An out-of-range `threshold_nats` or `hold` from `o`
/// is a [`UsageError`] (exit code 2). A counting other than gold with `step = "bunsetsu"`
/// or `rule = "m002"` is a [`UsageError`] (exit code 2) when the counting, the step or
/// the rule came from the command line (sekkai M005 E2); the caller checks this before
/// anything is written.
pub fn load_with_overrides(config: &Path, o: &Overrides) -> anyhow::Result<SimConfig> {
    let mut cfg = SimConfig::load(config)?;
    if let Some(m) = o.model {
        cfg.model = m;
    }
    if let Some(step) = o.step {
        cfg.step = step;
    }
    if let Some(rule) = o.rule {
        cfg.rule = rule;
    }
    if let Some(rr) = o.right_reading {
        cfg.right_reading = rr;
    }
    if let Some(c) = o.counting {
        cfg.counting = c;
    }
    if let Some(p) = o.punct {
        cfg.punct = p;
    }
    if let Some(t) = o.threshold_nats {
        if !t.is_finite() || t < 0.0 {
            return Err(UsageError(format!("--threshold-nats {t} は 0 以上の有限の値でなければなりません")).into());
        }
        cfg.decision.threshold_nats = t;
    }
    if let Some(h) = o.hold {
        let checked = usize::try_from(h).map_err(|_| format!("{h} は 1..=4 の外です")).and_then(|n| {
            crate::engine::check_hold(n).map_err(|e| e.to_string())?;
            u8::try_from(n).map_err(|_| format!("{h} は 1..=4 の外です"))
        });
        match checked {
            Ok(n) => cfg.decision.hold = n,
            Err(e) => return Err(UsageError(format!("--hold {h}: {e}")).into()),
        }
    }
    if let Err(e) = cfg.check_counting() {
        if o.counting.is_some() || o.step.is_some() || o.rule.is_some() {
            return Err(UsageError(e).into());
        }
        bail!("{e}");
    }
    Ok(cfg)
}

/// `tacitype sim`.
pub fn run_cli(args: &crate::cli::SimArgs) -> anyhow::Result<()> {
    let cfg = load_with_overrides(
        &args.config,
        &Overrides {
            model: args.model,
            step: args.step,
            rule: args.rule,
            right_reading: args.right_reading,
            counting: args.counting,
            punct: args.punct,
            threshold_nats: None,
            hold: None,
        },
    )?;
    install_romaji(&args.romaji)?;
    let sentences = crate::corpus::read_jsonl(&args.corpus)
        .with_context(|| format!("コーパス {} を読めません", args.corpus.display()))?;
    let assets = Assets::locate()?;
    let mut engine = assets.load_engine(cfg.model, cfg.engine_options())?;
    engine.set_memo(false);
    let log = run(&mut engine, &sentences, &cfg, &LearnedSets::default())?;
    let cpu = CpuInfo::detect();
    write_outputs(&args.out, &log, &cfg, &cpu, sentences.len())?;
    println!(
        "sim: model {} / 文 {} / ステップ {} / エンジン文節 {} / 正解文節 {} → {}",
        cfg.model.name(),
        sentences.len(),
        log.steps.len(),
        log.segments.len(),
        log.gold.len(),
        args.out.display()
    );
    Ok(())
}
