//! Decision and flush rules, and the simulator itself (SC5; SYNTHESIS § シミュレーターの
//! 文節単位と正解との対応づけ, § 文節ごとの確信度の出し方, § 保留条件4種の定義).
//!
//! One step appends one gold bunsetsu reading to the end of the preedit, asks the
//! [`Judge`], and applies the rules:
//!
//! - A pending segment is decided when `margin >= threshold`, `agree` holds (when the
//!   disagreement condition is on), and no enabled hold condition applies. Instant
//!   readings ([`LearnedSets::instant`]) skip the threshold and the homophone hold.
//! - A decided segment keeps its surface: the request pins every boundary up to the
//!   rightmost decided segment and the decided surfaces; a response that changes a
//!   decided surface is an error.
//! - A decided segment flushes once `hold` segments have been input since it got its
//!   current surface. Flushing goes left to right and stops at the first segment that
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

pub use config::*;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context as _, bail};

use crate::align::{self, Span};
use crate::assets::Assets;
use crate::bench::CpuInfo;
use crate::corpus::Sentence;
use crate::engine::{Engine, FixedSpan, Judge, Request, Response, SpanCandidate};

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
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StepRecord {
    pub step: u64,
    pub sentence: u64,
    pub preedit_chars: usize,
    pub elapsed_us: u64,
    pub memo: bool,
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
}

impl SentenceState<'_> {
    /// Flushes the leftmost track.
    fn flush_first(&mut self, step: u64, reason: Option<ForceReason>, left: &mut String) {
        let tr = self.tracks.remove(0);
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

/// Runs the rules over `sentences` (in input order) with one judge, serially.
pub fn run<J: Judge>(
    judge: &mut J,
    sentences: &[Sentence],
    cfg: &SimConfig,
    learned: &LearnedSets,
) -> anyhow::Result<SimLog> {
    cfg.validate()?;
    let d = &cfg.decision;
    let c = &cfg.conditions;
    let hold = u64::from(d.hold);
    let right_context = usize::from(d.right_context);

    let mut log = SimLog { segments: Vec::new(), gold: Vec::new(), steps: Vec::new() };
    let mut reselected: BTreeSet<String> = learned.risky.clone();
    let mut left = String::new();
    let mut step: u64 = 0;

    for (si, sent) in sentences.iter().enumerate() {
        if sent.bunsetsu.is_empty() {
            continue;
        }
        let next = sentences[si + 1..].iter().find(|s| !s.bunsetsu.is_empty());
        let next_same_paragraph = next.is_some_and(|n| n.paragraph == sent.paragraph);
        let next_breaks = next_same_paragraph && next.is_some_and(|n| n.context_break);
        let continues = next_same_paragraph && !next_breaks;

        let mut st = SentenceState {
            sent,
            reading: String::new(),
            offset: 0,
            tracks: Vec::new(),
            done: Vec::new(),
        };
        let mut pending_flush: Option<ForceReason> = None;
        let last_bi = sent.bunsetsu.len() - 1;

        for (bi, b) in sent.bunsetsu.iter().enumerate() {
            let t = step;
            step += 1;
            if let Some(reason) = pending_flush.take() {
                st.flush_all(t, reason, &mut left);
            }
            st.reading.push_str(&b.reading);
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
            let req = Request { left_context: &left, reading: preedit, fixed: &fixed, right_context, detect };
            let resp = judge
                .judge(&req)
                .with_context(|| format!("文 {} の第 {} 文節（ステップ {t}）の判定に失敗しました", sent.index, bi))?;
            let rule_t0 = Instant::now();
            check_response(&resp, preedit, &fixed)
                .with_context(|| format!("文 {} の第 {} 文節（ステップ {t}）", sent.index, bi))?;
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
                            tr.since = t;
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
                        appear: t,
                        since: t,
                        decided: None,
                        hold_reasons: Vec::new(),
                        candidates: Vec::new(),
                        detected: false,
                        extended: false,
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
                let instant = learned.instant.contains(&tr.reading);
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
                    if t - tr.appear >= hold {
                        tr.extended = true;
                    }
                }
            }

            // Period-class trigger, or hold-count flush.
            let mut trigger = if b.reading.contains(PERIODS) {
                Some(ForceReason::Period)
            } else if d.comma == Comma::Period && b.reading.contains(COMMAS) {
                Some(ForceReason::Comma)
            } else {
                None
            };
            if trigger.is_none() && bi == last_bi && continues {
                trigger = Some(ForceReason::Period);
            }
            if let Some(reason) = trigger {
                for tr in &mut st.tracks {
                    if tr.decided.is_none() {
                        tr.decided = Some(t);
                        tr.history.push(HistoryEntry { step: t, surface: tr.surface.clone(), state: SegState::Decided });
                    }
                }
                pending_flush = Some(reason);
            } else {
                while st.tracks.first().is_some_and(|tr| tr.decided.is_some() && t - tr.since >= hold) {
                    st.flush_first(t, None, &mut left);
                }
            }

            let rule = rule_t0.elapsed();
            log.steps.push(StepRecord {
                step: t,
                sentence: sent.index,
                preedit_chars,
                elapsed_us: (resp.elapsed + rule).as_micros() as u64,
                memo: resp.memo,
            });
        }

        // End of the sentence.
        if continues {
            // Flushed at the next input (the next sentence's first step).
            let reason = pending_flush.unwrap_or(ForceReason::Period);
            st.flush_all(step, reason, &mut left);
        } else {
            let reason = if next_breaks {
                ForceReason::ContextBreak
            } else {
                pending_flush.unwrap_or(ForceReason::ParagraphEnd)
            };
            st.flush_all(step - 1, reason, &mut left);
            left.clear();
        }
        finish_sentence(st, &mut reselected, &mut log);
    }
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
fn finish_sentence(st: SentenceState<'_>, reselected: &mut BTreeSet<String>, log: &mut SimLog) {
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

fn write_jsonl<T: serde::Serialize>(path: &Path, rows: &[T]) -> anyhow::Result<()> {
    let mut buf = Vec::new();
    for r in rows {
        serde_json::to_writer(&mut buf, r)?;
        buf.push(b'\n');
    }
    std::fs::write(path, buf).with_context(|| format!("{} を書けません", path.display()))
}

/// Writes `log.jsonl`, `gold.jsonl`, `steps.jsonl` and `run.json` under `out`.
pub fn write_outputs(
    out: &Path,
    log: &SimLog,
    cfg: &SimConfig,
    cpu: &CpuInfo,
    sentences: usize,
) -> anyhow::Result<()> {
    std::fs::create_dir_all(out).with_context(|| format!("出力先 {} を作れません", out.display()))?;
    write_jsonl(&out.join("log.jsonl"), &log.segments)?;
    write_jsonl(&out.join("gold.jsonl"), &log.gold)?;
    write_jsonl(&out.join("steps.jsonl"), &log.steps)?;
    let run = serde_json::json!({
        "config": cfg,
        "model": cfg.model.name(),
        "cpu": cpu,
        "sentences": sentences,
        "steps": log.steps.len(),
    });
    let path = out.join("run.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&run)?).with_context(|| format!("{} を書けません", path.display()))
}

/// `tacitype sim`.
pub fn run_cli(args: &crate::cli::SimArgs) -> anyhow::Result<()> {
    let mut cfg = SimConfig::load(&args.config)?;
    if let Some(m) = args.model {
        cfg.model = m;
    }
    let sentences = crate::corpus::read_jsonl(&args.corpus)
        .with_context(|| format!("コーパス {} を読めません", args.corpus.display()))?;
    let assets = Assets::locate()?;
    let mut engine = Engine::load(&assets, cfg.model, cfg.engine_options())?;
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
