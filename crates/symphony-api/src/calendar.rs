//! The proleptic Gregorian calendar the Symphony's times are said in, written once: the days from
//! 1970-01-01 to a civil date and back (Howard Hinnant's `days_from_civil` and `civil_from_days`,
//! counted over eras of 400 years from 0000-03-01, so a leap day ends its year), and the days of a
//! month. Each holds before 1970 as after it.
//!
//! This is only the arithmetic: what reads a time or writes one ([`crate::run_day`], the board's
//! RFC 3339 reader and snapshot names, `symphony::clock`'s stamps, the release's reader of the
//! server's log) keeps its own rule of what it accepts and how it rounds. Two programs keep a copy
//! of their own, since they link no crate of the workspace that holds this one: the email notice
//! plugin, which links `symphony-notice` alone (its `tests/boundary.rs`), and the GitHub exchange.

/// Whether `year` has a 29 February.
pub fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The days of `month` (1 to 12) in `year`: 28 to 31. Any other month is given 31; a caller reads
/// its month as 1 to 12 first.
pub fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The days from 1970-01-01 to `year`-`month`-`day`, negative before it. `month` is 1 to 12; a
/// `day` past its month's end counts on into the next month, as one before its first counts back.
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    // The month counted from March, so February, with its leap day, ends the year.
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_cycle = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_cycle - 719_468
}

/// The date `days` after 1970-01-01, before it when negative: its year, month (1 to 12) and day
/// (1 to 31).
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of_cycle = z.rem_euclid(146_097);
    let of_era = (of_cycle - of_cycle / 1_460 + of_cycle / 36_524 - of_cycle / 146_096) / 365;
    let of_year = of_cycle - (365 * of_era + of_era / 4 - of_era / 100);
    let from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * from_march + 2) / 5 + 1;
    let month = if from_march < 10 {
        from_march + 3
    } else {
        from_march - 9
    };
    (of_era + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_counts_from_1970_and_back_on_either_side_of_it() {
        let cases = [
            ((1970, 1, 1), 0),
            ((1970, 1, 2), 1),
            ((1969, 12, 31), -1),
            ((1969, 1, 1), -365),
            ((1900, 1, 1), -25_567),
            ((0, 3, 1), -719_468),
            ((-1, 12, 31), -719_529),
            ((2000, 2, 29), 11_016),
            ((2000, 3, 1), 11_017),
            ((2026, 12, 2), 20_789),
            ((9999, 12, 31), 2_932_896),
        ];
        for (date, days) in cases {
            assert_eq!(days_from_civil(date.0, date.1, date.2), days, "{date:?}");
            assert_eq!(civil_from_days(days), date, "{days}");
        }
    }

    #[test]
    fn every_day_of_four_centuries_reads_back_to_itself() {
        // 1601 to 2400 holds each kind of year: the plain, the fourth, the century (1700, 1800,
        // 1900, 2100, 2200, 2300) and the fourth century (2000, 2400).
        let mut days = days_from_civil(1601, 1, 1);
        for year in 1601..=2400 {
            for month in 1..=12 {
                for day in 1..=days_in_month(year, month) {
                    assert_eq!(
                        days_from_civil(year, month, day),
                        days,
                        "{year}-{month}-{day}"
                    );
                    assert_eq!(civil_from_days(days), (year, month, day), "{days}");
                    days += 1;
                }
            }
        }
        assert_eq!(days, days_from_civil(2401, 1, 1));
    }

    #[test]
    fn a_leap_day_is_every_fourth_year_but_a_century_not_its_fourth() {
        for (year, leaps) in [
            (2024, true),
            (2026, false),
            (2000, true),
            (2400, true),
            (1900, false),
            (2100, false),
            (0, true),
            (-4, true),
            (-100, false),
        ] {
            assert_eq!(leap(year), leaps, "{year}");
            assert_eq!(
                days_in_month(year, 2),
                if leaps { 29 } else { 28 },
                "{year}"
            );
        }
        let months: Vec<i64> = (1..=12).map(|month| days_in_month(2026, month)).collect();
        assert_eq!(months, [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
        assert_eq!(
            days_in_month(2026, 13),
            31,
            "a month past December is given 31"
        );
    }

    #[test]
    fn a_year_ends_and_the_next_begins_one_day_on() {
        for year in [1969, 1970, 1999, 2000, 2026, 2099, 2100] {
            let last = days_from_civil(year, 12, 31);
            assert_eq!(days_from_civil(year + 1, 1, 1), last + 1, "{year}");
            assert_eq!(civil_from_days(last + 1), (year + 1, 1, 1), "{year}");
            let length = if leap(year) { 366 } else { 365 };
            assert_eq!(last - days_from_civil(year, 1, 1) + 1, length, "{year}");
        }
    }

    #[test]
    fn a_day_past_its_month_counts_on_into_the_next() {
        assert_eq!(days_from_civil(2026, 2, 31), days_from_civil(2026, 3, 3));
        assert_eq!(days_from_civil(2024, 2, 30), days_from_civil(2024, 3, 1));
        assert_eq!(days_from_civil(2026, 3, 0), days_from_civil(2026, 2, 28));
    }
}
