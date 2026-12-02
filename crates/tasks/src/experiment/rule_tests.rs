use super::*;
use crate::experiment::{CONTROL, End, Settings, TRIAL};

/// A seeded source of figures, so a simulated arm is the same every run.
struct Seeded(u64);

impl Seeded {
    /// A uniform draw in (0, 1).
    fn uniform(&mut self) -> f64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        #[allow(clippy::cast_precision_loss)]
        let u = (x >> 11) as f64 / (1u64 << 53) as f64;
        u.max(f64::MIN_POSITIVE)
    }

    /// A normal draw of mean `mean` and standard deviation `sd` (Box and Muller).
    fn normal(&mut self, mean: f64, sd: f64) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        mean + sd * (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }

    /// `n` log costs as this board spreads them (a standard deviation of 0.84), centred on `mean`.
    fn costs(&mut self, n: usize, mean: f64) -> Vec<f64> {
        (0..n).map(|_| self.normal(mean, 0.84)).collect()
    }

    /// `n` tasks each sent back with chance `share`.
    fn sent_back(&mut self, n: usize, share: f64) -> Vec<f64> {
        (0..n)
            .map(|_| if self.uniform() < share { 1.0 } else { 0.0 })
            .collect()
    }
}

fn settings() -> Settings {
    Settings {
        on: true,
        ..Settings::default()
    }
}

#[test]
fn the_ratio_is_one_with_no_gap_and_grows_with_it() {
    // No gap: the mixture weighs only the spread it would have had, below 1.
    let v = 2.0 / 25.0;
    assert!(lambda(0.0, v) < 1.0);
    assert!((lambda(0.0, v) - (v / (v + TAU * TAU)).sqrt()).abs() < 1e-12);
    let mut last = 0.0;
    for z in [0.5, 1.0, 2.0, 3.0, 4.0] {
        let now = lambda(z * z, v);
        assert!(now > last, "{z}: {now} after {last}");
        last = now;
    }
    // A gap past every threshold does not overflow.
    assert!(lambda(1e9, v).is_finite());
    assert!((threshold(0.95) - 20.0).abs() < 1e-9);
    assert!((threshold(0.9) - 10.0).abs() < 1e-9);
}

#[test]
fn the_gap_beyond_chance_narrows_as_the_arms_grow() {
    // The gap in standard deviations that reaches 20 with n tasks an arm: 0.89 at 25, 0.61 at 50,
    // 0.36 at 150, as the design says.
    for (n, sd) in [(25.0, 0.885), (50.0, 0.608), (150.0, 0.355)] {
        let v = 2.0 / n;
        assert!(lambda(sd * sd / v * 1.01, v) >= 20.0, "{n}");
        assert!(lambda(sd * sd / v * 0.99, v) < 20.0, "{n}");
    }
}

#[test]
fn a_gap_needs_ten_figures_an_arm_and_figures_that_vary() {
    let few = Gap::of(&[1.0; 9], &[5.0; 30], false);
    assert_eq!((few.control.n, few.trial.n, few.lambda), (9, 30, None));
    // Every task alike in both arms: nothing to read a gap from.
    let alike = Gap::of(&[0.0; 12], &[0.0; 12], true);
    assert_eq!(alike.lambda, None);
    assert_eq!(alike.worse(0.95), None);
    let none = Gap::of(&[], &[], false);
    assert_eq!(
        (none.control, none.trial),
        (Side::default(), Side::default())
    );
}

#[test]
fn the_means_and_the_pooled_variance_are_the_arms() {
    let control = [1.0, 2.0, 3.0, 4.0, 5.0, 1.0, 2.0, 3.0, 4.0, 5.0];
    let trial = [2.0, 3.0, 4.0, 5.0, 6.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let gap = Gap::of(&control, &trial, false);
    assert_eq!(gap.control, Side { n: 10, mean: 3.0 });
    assert_eq!(gap.trial, Side { n: 10, mean: 4.0 });
    // Each arm's squares add to 20; pooled over 18: 40 / 18.
    let (v, s2) = (0.2, 40.0 / 18.0);
    let expected = lambda(1.0 / (s2 * v), v);
    assert!((gap.lambda.unwrap() - expected).abs() < 1e-12);
    // A share sent back: p(1 − p) of the pooled share, 6 of 20 here.
    let shares = Gap::of(
        &[1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        &[1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        true,
    );
    let (p, d) = (0.3, -0.2);
    let expected = lambda(d * d / (p * (1.0 - p) * v), v);
    assert!((shares.lambda.unwrap() - expected).abs() < 1e-12);
}

#[test]
fn the_worse_arm_is_the_higher_mean_once_beyond_chance() {
    let mut seeded = Seeded(7);
    let (cheap, dear) = (seeded.costs(80, 2.0), seeded.costs(80, 2.0 + 0.69));
    assert_eq!(Gap::of(&cheap, &dear, false).worse(0.95), Some(TRIAL));
    assert_eq!(Gap::of(&dear, &cheap, false).worse(0.95), Some(CONTROL));
    // The same figures at a confidence their gap does not reach name none.
    let gap = Gap::of(&cheap, &dear, false);
    let reached = gap.lambda.unwrap();
    assert_eq!(gap.worse(1.0 - 1.0 / (reached * 2.0)), None);
}

#[test]
fn a_halved_cost_is_kept_and_no_difference_runs_on_until_the_ceiling() {
    let mut seeded = Seeded(11);
    let settings = settings();
    let sent = |seeded: &mut Seeded| {
        Gap::of(
            &seeded.sent_back(60, 0.265),
            &seeded.sent_back(60, 0.265),
            true,
        )
    };
    // The trial halves the cost: kept, as the winner.
    let halved = Gap::of(&seeded.costs(60, 2.0), &seeded.costs(60, 2.0 - 0.69), false);
    let guard = sent(&mut seeded);
    assert_eq!(guard.worse(settings.confidence), None, "{guard:?}");
    assert_eq!(
        judge(&halved, &guard, 120, &settings, CONTROL),
        Some((TRIAL, End::Winner))
    );
    // No difference: it runs on, then at the ceiling keeps the arm named at opening.
    let same = Gap::of(&seeded.costs(60, 2.0), &seeded.costs(60, 2.0), false);
    assert_eq!(same.worse(settings.confidence), None, "{same:?}");
    assert_eq!(judge(&same, &guard, 120, &settings, TRIAL), None);
    assert_eq!(judge(&same, &guard, 299, &settings, TRIAL), None);
    assert_eq!(
        judge(&same, &guard, 300, &settings, TRIAL),
        Some((TRIAL, End::Ceiling))
    );
    assert_eq!(
        judge(&same, &guard, 301, &settings, CONTROL),
        Some((CONTROL, End::Ceiling))
    );
    // A word that names no arm keeps control.
    assert_eq!(
        judge(&same, &guard, 300, &settings, "x"),
        Some((CONTROL, End::Ceiling))
    );
}

#[test]
fn a_cheaper_arm_that_is_sent_back_more_loses_on_its_guard() {
    let mut seeded = Seeded(23);
    let settings = settings();
    // The trial skips review: cheaper by half, and sent back three times as often.
    let cost = Gap::of(&seeded.costs(80, 2.0), &seeded.costs(80, 2.0 - 0.69), false);
    let guard = Gap::of(&seeded.sent_back(80, 0.2), &seeded.sent_back(80, 0.6), true);
    assert_eq!(cost.worse(settings.confidence), Some(CONTROL));
    assert_eq!(guard.worse(settings.confidence), Some(TRIAL));
    assert_eq!(
        judge(&cost, &guard, 160, &settings, TRIAL),
        Some((CONTROL, End::Guard))
    );
    // A guard worse in control decides nothing: the measure alone can keep the trial.
    let flipped = Gap::of(&seeded.sent_back(80, 0.6), &seeded.sent_back(80, 0.2), true);
    assert_eq!(flipped.worse(settings.confidence), Some(CONTROL));
    let even = Gap::of(&seeded.costs(80, 2.0), &seeded.costs(80, 2.0), false);
    assert_eq!(even.worse(settings.confidence), None);
    assert_eq!(judge(&even, &flipped, 160, &settings, CONTROL), None);
    assert_eq!(
        judge(&even, &flipped, 300, &settings, TRIAL),
        Some((TRIAL, End::Ceiling)),
        "at the ceiling, the arm named at opening"
    );
    assert_eq!(
        judge(&cost, &flipped, 160, &settings, CONTROL),
        Some((TRIAL, End::Winner)),
        "the measure's own winner"
    );
    let dearer = Gap::of(&seeded.costs(80, 2.0 - 0.69), &seeded.costs(80, 2.0), false);
    assert_eq!(
        judge(&dearer, &flipped, 160, &settings, TRIAL),
        Some((CONTROL, End::Winner)),
        "a trial worse on its measure loses, however its guard reads"
    );
}

/// What simulated experiments came to: how many a winner was named in by the measure, how many of
/// those the wrong way (any, where the arms were alike), how many kept the trial whatever ended
/// them, and how many the guard ended.
#[derive(Debug, Default)]
struct Came {
    named: usize,
    wrong: usize,
    trial_kept: usize,
    guarded: usize,
}

/// Runs `runs` simulated experiments, each task put in an arm by a coin and given a log cost (the
/// measure, the trial's shifted by `trial_shift`) and a sent back (the guard, 26.5 % in control,
/// shifted by `guard_shift` in the trial), read every `read_every` to `ceiling` with control kept
/// there.
fn simulate(runs: usize, trial_shift: f64, guard_shift: f64, seed: u64) -> Came {
    let settings = settings();
    let ceiling = settings.ceiling as usize;
    let every = settings.read_every as usize;
    let mut seeded = Seeded(seed);
    let mut came = Came::default();
    for _ in 0..runs {
        let (mut control, mut trial) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
        for landed in 1..=ceiling {
            if seeded.uniform() < 0.5 {
                control.0.push(seeded.normal(0.0, 0.84));
                control.1.extend(seeded.sent_back(1, 0.265));
            } else {
                trial.0.push(seeded.normal(trial_shift, 0.84));
                trial.1.extend(seeded.sent_back(1, 0.265 + guard_shift));
            }
            if landed % every != 0 {
                continue;
            }
            let measure = Gap::of(&control.0, &trial.0, false);
            let guard = Gap::of(&control.1, &trial.1, true);
            let Some((kept, end)) = judge(&measure, &guard, landed, &settings, CONTROL) else {
                continue;
            };
            came.trial_kept += usize::from(kept == TRIAL);
            match end {
                End::Winner => {
                    came.named += 1;
                    let better = if trial_shift < 0.0 { TRIAL } else { CONTROL };
                    if trial_shift == 0.0 || kept != better {
                        came.wrong += 1;
                    }
                }
                End::Guard => came.guarded += 1,
                _ => {}
            }
            break;
        }
    }
    came
}

#[test]
fn read_at_every_set_point_it_names_few_false_winners_and_finds_a_halving() {
    // No difference on either: the trial kept under one in twenty however often it was read, as
    // only the measure can keep it; the guard's false vetoes keep control, as nothing changed.
    let came = simulate(400, 0.0, 0.0, 41);
    assert_eq!(came.named, came.wrong);
    assert!(came.trial_kept <= came.named, "{came:?}");
    assert!(came.trial_kept < 20, "{came:?}");
    assert!(came.named + came.guarded < 40, "{came:?}");
    // A halved cost is found nearly every time, and never the wrong way.
    let came = simulate(200, -0.69, 0.0, 43);
    assert!(came.named >= 180, "{came:?}");
    assert_eq!(came.wrong, 0, "{came:?}");
    // Halved, but sent back three times as often: the guard stops it, or at worst it is kept by
    // a measure read before the guard could be.
    let came = simulate(200, -0.69, 0.5, 47);
    assert!(came.guarded >= 100, "{came:?}");
}
