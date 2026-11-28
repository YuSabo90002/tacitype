//! Simulator configuration (`config/default.toml`, interface contract「設定ファイル」).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context as _, bail};

use crate::assets::Model;
use crate::engine::EngineOptions;

/// How the reading comma 「、」 is treated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Comma {
    /// No special treatment.
    Plain,
    /// Same as a period: decide everything, flush at the next input.
    Period,
}

/// How the simulator advances (SC1, SC3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    /// One romaji keystroke per step (default).
    #[default]
    Keystroke,
    /// One gold bunsetsu reading per step (M001).
    Bunsetsu,
}

/// Which decision and flush rule the simulator applies (M003 SC1, SC2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Rule {
    /// Flush-time decision (default): the leftmost segment flushes only when `hold` gold
    /// bunsetsu are complete to its right and the same judgment is confident.
    #[default]
    M003,
    /// M002: decide with the right context available, keep the decided surface, flush
    /// `hold` gold bunsetsu later.
    M002,
}

/// The reading the M003 rule judges on (`Request::cut`; SYNTHESIS U1).
/// The default was measured on the first 500 Tatoeba sentences: the Wilson intervals of the
/// two readings overlap, so U1 keeps `preedit` (docs/public-corpus.md § 右の読みの 2 案).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum RightReading {
    /// The whole preedit, including the reading of the bunsetsu being typed.
    #[default]
    Preedit,
    /// The preedit up to the end of the last complete gold bunsetsu.
    Completed,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Decision {
    /// Confidence threshold on `margin_i` (nats).
    pub threshold_nats: f64,
    /// A homophone is「有力」when its gap is at most this (nats).
    pub strong_nats: f64,
    /// Segments input after a decided segment before it flushes (1..=3).
    pub hold: u8,
    /// Right context used for a decision, in segments (0..=3).
    pub right_context: u8,
    pub comma: Comma,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Conditions {
    pub homophones: bool,
    pub reselected: bool,
    pub disagreement: bool,
    pub unknown_word: bool,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Candidates {
    pub nbest: usize,
    pub segment_k: usize,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Learn {
    pub instant_min_count: u32,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SimConfig {
    pub model: Model,
    /// `step = "keystroke" | "bunsetsu"`; keystroke when omitted.
    #[serde(default)]
    pub step: Step,
    /// `rule = "m003" | "m002"`; m003 when omitted (M003 SC1, SC2).
    #[serde(default)]
    pub rule: Rule,
    /// `right_reading = "preedit" | "completed"`; preedit when omitted. Used by the
    /// m003 rule only.
    #[serde(default)]
    pub right_reading: RightReading,
    pub decision: Decision,
    pub conditions: Conditions,
    pub candidates: Candidates,
    pub learn: Learn,
    #[serde(default)]
    pub provenance: BTreeMap<String, String>,
}

impl SimConfig {
    /// Reads and validates a TOML configuration file.
    pub fn load(path: &Path) -> anyhow::Result<SimConfig> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("設定ファイルを読めません: {}", path.display()))?;
        let cfg: SimConfig = toml::from_str(&text)
            .with_context(|| format!("設定ファイルの形式が不正です: {}", path.display()))?;
        cfg.validate().with_context(|| format!("設定ファイルの値が範囲外です: {}", path.display()))?;
        Ok(cfg)
    }

    /// Range checks (hold 1..=3, right_context 0..=3, finite non-negative nats, nbest >= 1).
    pub fn validate(&self) -> anyhow::Result<()> {
        let d = &self.decision;
        if !(1..=3).contains(&d.hold) {
            bail!("decision.hold = {} は 1..=3 の外です", d.hold);
        }
        if d.right_context > 3 {
            bail!("decision.right_context = {} は 0..=3 の外です", d.right_context);
        }
        if !d.threshold_nats.is_finite() || d.threshold_nats < 0.0 {
            bail!("decision.threshold_nats = {} は 0 以上の有限の値でなければなりません", d.threshold_nats);
        }
        if !d.strong_nats.is_finite() || d.strong_nats < 0.0 {
            bail!("decision.strong_nats = {} は 0 以上の有限の値でなければなりません", d.strong_nats);
        }
        if self.candidates.nbest < 1 {
            bail!("candidates.nbest = {} は 1 以上でなければなりません", self.candidates.nbest);
        }
        if self.learn.instant_min_count < 1 {
            bail!("learn.instant_min_count = {} は 1 以上でなければなりません", self.learn.instant_min_count);
        }
        Ok(())
    }

    pub fn engine_options(&self) -> EngineOptions {
        EngineOptions { nbest: self.candidates.nbest, segment_k: self.candidates.segment_k }
    }
}
