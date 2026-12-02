//! What a re-read (`tasks reread`, [`crate::usage::reread`]) does to the day files: each call it
//! counted is put in the hour its transcript gives it, under the role it counts in now, and each
//! call it moved is taken out of the hours that held it under the role it was counted in before:
//! its own hour first, then the hours after it (a beat that counted it once the hour had turned
//! put it in the next), then those before. The tokens of one role, model and speed are alike, so
//! what is taken is what the roll-ups put there for it, whichever hour holds it. The file the next
//! roll-up takes its base from ([`super::spend::base`]) keeps in its `usage` what was put in and
//! less what was taken out, so the next roll-up's difference ([`super::spend::gained`]) counts
//! none of it again, and every call is counted once.
//!
//! An hour that no file holds, or holds as unknown, takes nothing in: a call made in it is left to
//! the next roll-up's difference, which counts it in the hours it spans, as every re-read's call
//! was counted before. A moved call that no hour holds yet (one a beat counted after the last
//! roll-up) is taken out by that difference too, since the board no longer has it where the beat
//! put it. A file whose day had ended is written again for this alone ([`super::closed`]).
//!
//! The re-read writes the files under their lock ([`super::hold`]), taken before its write to the
//! board, which a roll-up holds from its read of the board to its last write: so a roll-up reads a
//! re-read's calls on the board with them placed in the files, or neither. Only [`in_folder`] reads
//! and writes files; [`place`] reads no board, file or clock.

use super::spend::{add, counts, is_none, same};
use crate::usage::Tokens;
use crate::usage::reread::Hours;
use std::path::Path;
use symphony_api::reports::{ReportDay, TokenSum};

/// What a re-read did to the day files, all told.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placed {
    /// The calls put in the hours they were made in.
    pub placed: Tokens,
    /// The calls made in an hour no file holds as known: the next roll-up's.
    pub left: Tokens,
    /// What the moved calls were taken out of, in the role they had been counted in.
    pub taken: Tokens,
}

impl Placed {
    /// `other`'s added to this.
    pub fn with(&mut self, other: &Placed) {
        self.placed.add(&other.placed);
        self.left.add(&other.left);
        self.taken.add(&other.taken);
    }
}

/// `tokens` as a day file's sum of `role`, `model` and `speed`.
fn sum_of(role: &str, model: &str, speed: &str, tokens: &Tokens) -> TokenSum {
    TokenSum {
        role: role.into(),
        round: 0,
        model: model.into(),
        speed: speed.into(),
        input: tokens.input,
        cache_write_5m: tokens.cache_write_5m,
        cache_write_1h: tokens.cache_write_1h,
        cache_read: tokens.cache_read,
        output: tokens.output,
        calls: tokens.calls,
    }
}

fn tokens_of(sum: &TokenSum) -> Tokens {
    Tokens {
        input: sum.input,
        cache_write_5m: sum.cache_write_5m,
        cache_write_1h: sum.cache_write_1h,
        cache_read: sum.cache_read,
        output: sum.output,
        calls: sum.calls,
    }
}

/// `hours` put in `files`, the day files they and the next roll-up's base fall in: each call in
/// its own hour where a file holds it as known, each moved call taken out of the hours that held
/// it, and `files[base]`'s `usage` moved by both (none: no file keeps one, and the next roll-up
/// counts nothing it did not see).
pub fn place(files: &mut [ReportDay], base: Option<usize>, hours: &Hours) -> Placed {
    let mut placed = Placed::default();
    // Every hour a file holds as known, by its first second: (start, file, hour).
    let mut known: Vec<(f64, usize, usize)> = Vec::new();
    for (f, file) in files.iter().enumerate() {
        for (h, hour) in file.hours.iter().enumerate() {
            if hour.tokens.is_some() {
                known.push((hour.start, f, h));
            }
        }
    }
    crate::order::sort_by(&mut known, &|a: &(f64, usize, usize), b| {
        a.0.total_cmp(&b.0)
    });
    let mut into_base: Vec<TokenSum> = Vec::new();
    let mut out_of_base: Vec<TokenSum> = Vec::new();
    for ((start, role, model, speed), tokens) in &hours.added {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a second since the epoch is exact in an f64"
        )]
        let start = *start as f64;
        let sum = sum_of(role, model, speed, tokens);
        match known.iter().find(|(at, _, _)| *at == start) {
            Some((_, f, h)) => {
                add(files[*f].hours[*h].tokens.get_or_insert_default(), &sum);
                add(&mut into_base, &sum);
                placed.placed.add(tokens);
            }
            None => placed.left.add(tokens),
        }
    }
    for ((start, role, model, speed), tokens) in &hours.taken {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a second since the epoch is exact in an f64"
        )]
        let start = *start as f64;
        let mut want = sum_of(role, model, speed, tokens);
        let mut got = sum_of(role, model, speed, &Tokens::default());
        // Its own hour, the hours after it, then those before it, the nearest first.
        let order = (known.iter().filter(|(at, _, _)| *at >= start))
            .chain(known.iter().rev().filter(|(at, _, _)| *at < start));
        for (_, f, h) in order {
            let Some(sums) = files[*f].hours[*h].tokens.as_mut() else {
                continue;
            };
            if let Some(kept) = sums.iter_mut().find(|kept| same(kept, &want)) {
                let taking = counts(kept).into_iter().zip(counts(&mut want));
                for ((kept, want), got) in taking.zip(counts(&mut got)) {
                    let take = (*kept).min(*want);
                    *kept -= take;
                    *want -= take;
                    *got += take;
                }
                sums.retain(|sum| !is_none(sum));
            }
            if is_none(&want) {
                break;
            }
        }
        if !is_none(&got) {
            placed.taken.add(&tokens_of(&got));
            add(&mut out_of_base, &got);
        }
    }
    if let Some(usage) = base.and_then(|at| files.get_mut(at)?.usage.as_mut()) {
        for sum in &into_base {
            add(usage, sum);
        }
        for less in &mut out_of_base {
            if let Some(kept) = usage.iter_mut().find(|kept| same(kept, less)) {
                for (kept, less) in counts(kept).into_iter().zip(counts(less)) {
                    *kept = kept.saturating_sub(*less);
                }
            }
        }
    }
    placed
}

/// `hours` put in the day files in `folder` at `now` ([`place`]): the files of the days they fall
/// in and of today and yesterday, the base the next roll-up takes among the last two. Each file it
/// changed is written (`write`), the base last; a dry run writes none.
///
/// # Errors
///
/// A file that does not read, or cannot be written: those before it are written.
pub fn in_folder(folder: &Path, now: f64, hours: &Hours, write: bool) -> Result<Placed, String> {
    let today = super::day_start(now);
    let mut days = vec![today - super::DAY, today];
    for (start, _, _, _) in hours.added.keys().chain(hours.taken.keys()) {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a second since the epoch is exact in an f64"
        )]
        let day = super::day_start(*start as f64);
        if !days.contains(&day) {
            days.push(day);
        }
    }
    let mut files = Vec::new();
    for day in days {
        if let Some(file) = super::read(folder, &symphony_api::run_day(day))? {
            files.push(file);
        }
    }
    let base = super::spend::base(&files, today - super::DAY);
    let before = files.clone();
    let placed = place(&mut files, base, hours);
    if write {
        let changed = (0..files.len()).filter(|at| files[*at] != before[*at]);
        let (last, first): (Vec<usize>, Vec<usize>) = changed.partition(|at| Some(*at) == base);
        for at in first.into_iter().chain(last) {
            super::write(folder, &files[at])?;
        }
    }
    Ok(placed)
}

#[cfg(test)]
#[path = "reread_tests.rs"]
mod tests;
