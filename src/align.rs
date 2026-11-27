//! Alignment between reference (gold) bunsetsu and engine segments
//! (SYNTHESIS § シミュレーターの文節単位と正解との対応づけ).
//!
//! Both sides cover the same reading left to right with no gap. Groups are the smallest
//! runs whose outer boundaries agree on both sides; a group is correct when the
//! concatenated surfaces are equal after NFC (edge E3: no case or width folding).

use std::ops::Range;

use unicode_normalization::UnicodeNormalization;

/// NFC normal form of `s`.
pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// Code-point equality after NFC on both sides. Case and full/half width are not folded.
pub fn surface_eq(a: &str, b: &str) -> bool {
    a.nfc().eq(b.nfc())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub surface: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub gold: Range<usize>,
    pub output: Range<usize>,
    pub correct: bool,
}

/// Smallest groups, left to right, whose both ends are boundaries on both sides.
///
/// If the two sides do not end at the same position (which the contract rules out),
/// everything left over goes into one final incorrect group.
pub fn align(gold: &[Span], output: &[Span]) -> Vec<Group> {
    let mut groups = Vec::new();
    let (mut gi, mut oi) = (0usize, 0usize);
    while gi < gold.len() && oi < output.len() {
        let (g0, o0) = (gi, oi);
        let mut gend = gold[gi].end;
        let mut oend = output[oi].end;
        gi += 1;
        oi += 1;
        while gend != oend {
            if gend < oend {
                if gi == gold.len() {
                    break;
                }
                gend = gold[gi].end;
                gi += 1;
            } else {
                if oi == output.len() {
                    break;
                }
                oend = output[oi].end;
                oi += 1;
            }
        }
        if gend != oend {
            // Mismatched coverage: swallow the rest into one incorrect group.
            groups.push(Group { gold: g0..gold.len(), output: o0..output.len(), correct: false });
            return groups;
        }
        let gs: String = gold[g0..gi].iter().map(|s| s.surface.as_str()).collect();
        let os: String = output[o0..oi].iter().map(|s| s.surface.as_str()).collect();
        groups.push(Group { gold: g0..gi, output: o0..oi, correct: surface_eq(&gs, &os) });
    }
    if gi < gold.len() || oi < output.len() {
        groups.push(Group { gold: gi..gold.len(), output: oi..output.len(), correct: false });
    }
    groups
}
