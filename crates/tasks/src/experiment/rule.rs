//! The rule that decides an experiment: the mixture sequential probability ratio test (Robbins;
//! Johari, Pekelis and Walsh's always-valid p-values), read on a measure and on its guard each
//! time a set point comes. Its chance of ever naming a winner where none is stays under one minus
//! the confidence however many times it is read and wherever it stops (Ville's inequality), which
//! a fixed-sample test read at each set point does not; it needs no number of reads fixed in
//! advance and is a closed form (docs/workflow/analysis/dreaming.md, how it is decided). The guard
//! only vetoes, keeping control, so the chance of keeping a trial where nothing changed is the
//! measure's alone.
//!
//! Pure: [`judge`] is given each arm's figures and the experiment's terms, and says which arm is
//! kept, or that it runs on.

use super::{CONTROL, End, Settings, TRIAL};
use serde::{Deserialize, Serialize};

/// The mixture's width, in standard deviations of the measure: the changes the rule is most
/// sensitive to are about half of one, a factor of 1.5 in cost.
pub const TAU: f64 = 0.5;
/// The figures an arm holds at least before a read can name anything.
pub const LEAST: usize = 10;

/// One arm's figures on one measure: how many, and their mean.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Side {
    pub n: usize,
    pub mean: f64,
}

/// Both arms on one measure, and the rule's figure for the gap between them: none where an arm
/// holds fewer than [`LEAST`] figures or the figures do not vary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    pub control: Side,
    pub trial: Side,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lambda: Option<f64>,
}

impl Gap {
    /// The gap between `control` and `trial`, each arm's figures; `binary` where each figure is 0
    /// or 1, whose variance is the pooled share's `p(1 − p)`.
    pub fn of(control: &[f64], trial: &[f64], binary: bool) -> Gap {
        let (c, t) = (side(control), side(trial));
        let mut gap = Gap {
            control: c,
            trial: t,
            lambda: None,
        };
        if c.n < LEAST || t.n < LEAST {
            return gap;
        }
        #[allow(clippy::cast_precision_loss)]
        let (nc, nt) = (c.n as f64, t.n as f64);
        let variance = if binary {
            let p = (c.mean * nc + t.mean * nt) / (nc + nt);
            p * (1.0 - p)
        } else {
            let squares = |values: &[f64], mean: f64| -> f64 {
                values.iter().map(|x| (x - mean) * (x - mean)).sum()
            };
            (squares(control, c.mean) + squares(trial, t.mean)) / (nc + nt - 2.0)
        };
        if variance <= 0.0 || !variance.is_finite() {
            return gap;
        }
        let v = 1.0 / nc + 1.0 / nt;
        let d = t.mean - c.mean;
        gap.lambda = Some(lambda(d * d / (variance * v), v));
        gap
    }

    /// The arm whose mean is higher, where the gap is beyond chance at `confidence`: the worse
    /// arm, as every measure is better lower.
    pub fn worse(&self, confidence: f64) -> Option<&'static str> {
        let beyond = self.lambda.is_some_and(|l| l >= threshold(confidence));
        let higher = if self.trial.mean > self.control.mean {
            TRIAL
        } else {
            CONTROL
        };
        beyond.then_some(higher)
    }
}

/// The count and mean of `values`.
fn side(values: &[f64]) -> Side {
    #[allow(clippy::cast_precision_loss)]
    let mean = if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    };
    Side {
        n: values.len(),
        mean,
    }
}

/// The mixture's likelihood ratio of a gap whose squared z is `z2`, its variance `v` in units of
/// the measure's variance: `√(v / (v + τ²)) · exp(z² τ² / (2 (v + τ²)))`.
pub fn lambda(z2: f64, v: f64) -> f64 {
    let t2 = TAU * TAU;
    // Past e^700 a double overflows; a ratio that large is beyond every threshold already.
    (v / (v + t2)).sqrt() * (z2 * t2 / (2.0 * (v + t2))).min(700.0).exp()
}

/// The ratio a gap must reach to be beyond chance at `confidence`: `1 / (1 − confidence)`.
pub fn threshold(confidence: f64) -> f64 {
    1.0 / (1.0 - confidence)
}

/// What a read concludes: the arm kept and the end it came to, or none, and it runs on. The guard
/// only vetoes: read worse in the trial it ends the experiment keeping control, and read worse in
/// control it decides nothing, so only the measure named before the start can keep the trial.
pub fn judge(
    measure: &Gap,
    guard: &Gap,
    landed: usize,
    settings: &Settings,
    keep_at_ceiling: &str,
) -> Option<(&'static str, End)> {
    let other = |arm: &str| if arm == TRIAL { CONTROL } else { TRIAL };
    if guard.worse(settings.confidence) == Some(TRIAL) {
        return Some((CONTROL, End::Guard));
    }
    if let Some(worse) = measure.worse(settings.confidence) {
        return Some((other(worse), End::Winner));
    }
    let ceiling = usize::try_from(settings.ceiling).unwrap_or(usize::MAX);
    (landed >= ceiling).then(|| {
        let kept = if keep_at_ceiling == TRIAL {
            TRIAL
        } else {
            CONTROL
        };
        (kept, End::Ceiling)
    })
}

#[cfg(test)]
#[path = "rule_tests.rs"]
mod tests;
