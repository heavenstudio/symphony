//! The reader's zone: a window's days and weeks cut at the reader's midnight, just before and just
//! after it, in a zone behind UTC and one ahead of it; a day of a change of clocks one period of
//! its 23 or 25 hours, its hours in it; a midnight the clocks skip; a week from the reader's Monday;
//! what the roll-up keeps of a whole UTC day in the reader's day that holds most of it; a name the
//! system does not know read as UTC; and the route cutting by the zone the ask names.

use super::tests::{MONDAY, folders, hour, report, wednesday, window};
use super::*;
use crate::testing::Tree;
use symphony_api::reports::Round;

fn zone(name: &str) -> Zone {
    let zone = Zone::named(Some(name));
    assert_eq!(zone.name(), name, "the system knows {name}");
    zone
}

/// The owner's minute: Wednesday 2026-12-02, 01:46 UTC, Tuesday 22:46 in São Paulo.
fn owners_minute() -> f64 {
    MONDAY + 23.0 * DAY + HOUR + 46.0 * 60.0
}

/// The start of the last period of a window of two days at `now` in `zone`.
fn today(now: f64, zone: &Zone) -> f64 {
    periods(&window(Grain::Day, 2, zone), now).last().unwrap().0
}

#[test]
fn the_owners_evening_stands_under_their_own_day_in_a_zone_behind_utc_and_the_next_one_ahead_of_it()
{
    let now = owners_minute();
    let wednesday_utc = MONDAY + 23.0 * DAY;
    // São Paulo, three hours behind: today began at Tuesday 03:00 UTC, and the window ends at the
    // end of the clock's hour.
    let sao_paulo = zone("America/Sao_Paulo");
    let days = periods(&window(Grain::Day, 2, &sao_paulo), now);
    assert_eq!(
        days,
        [
            (
                wednesday_utc - 2.0 * DAY + 3.0 * HOUR,
                wednesday_utc - DAY + 3.0 * HOUR
            ),
            (wednesday_utc - DAY + 3.0 * HOUR, wednesday_utc + 2.0 * HOUR),
        ]
    );
    // Tokyo, nine hours ahead: the same minute is Wednesday 10:46 there.
    let tokyo = zone("Asia/Tokyo");
    assert_eq!(today(now, &tokyo), wednesday_utc - 9.0 * HOUR);
    // In UTC, as before.
    assert_eq!(today(now, &Zone::utc()), wednesday_utc);
}

#[test]
fn a_day_begins_at_the_readers_midnight_and_not_a_second_before() {
    let wednesday_utc = MONDAY + 23.0 * DAY;
    let sao_paulo = zone("America/Sao_Paulo");
    // Tuesday 23:59:59 there is still Tuesday; Wednesday 00:00 begins Wednesday, an hour long so far.
    let midnight = wednesday_utc + 3.0 * HOUR;
    assert_eq!(today(midnight - 1.0, &sao_paulo), midnight - DAY);
    assert_eq!(
        periods(&window(Grain::Day, 2, &sao_paulo), midnight).last(),
        Some(&(midnight, midnight + HOUR))
    );
    let tokyo = zone("Asia/Tokyo");
    let midnight = wednesday_utc - 9.0 * HOUR;
    assert_eq!(today(midnight - 1.0, &tokyo), midnight - DAY);
    assert_eq!(today(midnight, &tokyo), midnight);
    // Kolkata, five and a half hours ahead: its midnight falls within a UTC hour.
    let kolkata = zone("Asia/Kolkata");
    let midnight = MONDAY - 5.5 * HOUR;
    assert_eq!(today(midnight - 1.0, &kolkata), midnight - DAY);
    assert_eq!(today(midnight, &kolkata), midnight);
}

#[test]
fn a_day_of_a_change_of_clocks_is_one_period_of_its_25_or_23_hours() {
    let new_york = zone("America/New_York");
    // Sunday 2026-11-01: the clocks went back at 02:00, so the day ran from 04:00 UTC to 05:00 the
    // next day.
    let november = MONDAY - 8.0 * DAY + 4.0 * HOUR;
    let days = periods(&window(Grain::Day, 3, &new_york), november + 37.0 * HOUR);
    assert_eq!(days[0], (november - DAY, november));
    assert_eq!(days[1], (november, november + 25.0 * HOUR));
    assert_eq!(days[2].0, november + 25.0 * HOUR);
    // Sunday 2026-03-08: they went forward, and the day ran 23 hours.
    let march = MONDAY - 21_236_400.0;
    let days = periods(&window(Grain::Day, 2, &new_york), march + 30.0 * HOUR);
    assert_eq!(days[0], (march, march + 23.0 * HOUR));
    // A week across the change is from Monday to Monday all the same: 169 hours.
    let weeks = periods(&window(Grain::Week, 14, &new_york), november + 37.0 * HOUR);
    assert_eq!(weeks[0].1 - weeks[0].0, 169.0 * HOUR);
}

#[test]
fn a_midnight_the_clocks_skip_begins_the_day_at_the_first_second_after_it() {
    // Havana went from 23:59:59 on 2026-03-07 to 01:00 on the 8th, at 05:00 UTC.
    let havana = zone("America/Havana");
    let eighth = MONDAY - 21_236_400.0;
    let days = periods(&window(Grain::Day, 2, &havana), eighth + 12.0 * HOUR);
    assert_eq!(days[0], (eighth - DAY, eighth));
    assert_eq!(days[1].0, eighth);
}

#[test]
fn a_change_of_clocks_keeps_every_hour_of_its_day_in_its_one_period() {
    let tree = Tree::new();
    let new_york = zone("America/New_York");
    let november = MONDAY - 8.0 * DAY + 4.0 * HOUR;
    // The 25 hours of that Sunday, a task done in each, across two UTC day files.
    let sunday_utc = MONDAY - 8.0 * DAY;
    let hours = |from: u32, to: u32, day: f64| -> Vec<symphony_api::ReportHour> {
        (from..to)
            .map(|n| hour(day + f64::from(n) * HOUR, 1, 0))
            .collect()
    };
    report(&tree, sunday_utc, hours(0, 24, sunday_utc), |_| {});
    report(
        &tree,
        sunday_utc + DAY,
        hours(0, 24, sunday_utc + DAY),
        |_| {},
    );
    let page = page(
        &folders(&tree),
        &window(Grain::Day, 3, &new_york),
        november + 37.0 * HOUR,
        |_| Ok(Vec::new()),
    );
    assert_eq!(page.zone, "America/New_York");
    let sunday = &page.buckets[1];
    assert_eq!(
        (sunday.start, sunday.end),
        (november, november + 25.0 * HOUR)
    );
    assert_eq!(sunday.rolled, 25);
    assert_eq!(sunday.flow.unwrap().done, Some(25));
    // Saturday's last four hours are in the first UTC file; Monday's, up to the end of the clock's
    // hour, in the second.
    assert_eq!(page.buckets[0].rolled, 4);
    assert_eq!(page.buckets[2].rolled, 13);
}

#[test]
fn a_week_begins_at_the_readers_monday() {
    let sao_paulo = zone("America/Sao_Paulo");
    let monday = MONDAY + 3.0 * HOUR;
    assert_eq!(
        periods(&window(Grain::Week, 7, &sao_paulo), wednesday()),
        [(monday, wednesday() + 0.5 * HOUR)]
    );
    // Sunday 23:30 there, though Monday has begun in UTC, is the week before's last half hour.
    let sunday_night = monday + 7.0 * DAY - 0.5 * HOUR;
    assert_eq!(
        periods(&window(Grain::Week, 7, &sao_paulo), sunday_night)[0].0,
        monday
    );
    assert_eq!(
        periods(
            &window(Grain::Week, 7, &sao_paulo),
            sunday_night + 0.5 * HOUR
        )[0]
        .0,
        monday + 7.0 * DAY
    );
}

#[test]
fn what_the_roll_up_keeps_of_a_whole_utc_day_stands_in_the_readers_day_that_holds_most_of_it() {
    let tree = Tree::new();
    // Tuesday's and Wednesday's UTC files, each with its verdicts and its lead time.
    for (day, approved) in [(MONDAY + DAY, 1), (MONDAY + 2.0 * DAY, 4)] {
        report(
            &tree,
            day,
            vec![hour(day + 9.0 * HOUR, 1, 0)],
            move |file| {
                file.rounds = vec![Round {
                    number: 1,
                    changes: 0,
                    approved,
                }];
                file.top.lead = Some(Spread {
                    n: 1,
                    median: 60.0,
                    p90: 60.0,
                });
            },
        );
    }
    let approved = |page: &ReportsPage| -> Vec<Option<u32>> {
        (page.buckets.iter())
            .map(|bucket| bucket.verdicts.map(|verdicts| verdicts.approved))
            .collect()
    };
    let at = |now: f64, zone: &Zone| {
        page(&folders(&tree), &window(Grain::Day, 3, zone), now, |_| {
            Ok(Vec::new())
        })
    };
    // São Paulo at Wednesday 10:30 UTC: Tuesday's file is 21 hours of its Tuesday, Wednesday's of
    // its Wednesday, today, though that day's UTC midday is still to come.
    let sao_paulo = at(wednesday(), &zone("America/Sao_Paulo"));
    assert_eq!(approved(&sao_paulo), [None, Some(1), Some(4)]);
    assert_eq!(sao_paulo.buckets[2].lead.map(|lead| lead.n), Some(1));
    // Tokyo, the same minute: its Wednesday holds most of the UTC Wednesday too.
    assert_eq!(
        approved(&at(wednesday(), &zone("Asia/Tokyo"))),
        [None, Some(1), Some(4)]
    );
    // Kiritimati, fourteen hours ahead, at 09:30 UTC (23:30 its Wednesday): the UTC Wednesday is
    // mostly its Thursday, which has not begun, and Tuesday mostly its Wednesday.
    let kiritimati = at(wednesday() - HOUR, &zone("Pacific/Kiritimati"));
    assert_eq!(approved(&kiritimati), [None, None, Some(1)]);
    // By the hour, a whole day's figures stand nowhere.
    let hours = page(
        &folders(&tree),
        &window(Grain::Hour, 2, &zone("America/Sao_Paulo")),
        wednesday(),
        |_| Ok(Vec::new()),
    );
    assert!(hours.buckets.iter().all(|bucket| bucket.verdicts.is_none()));
}

#[test]
fn a_zone_the_system_does_not_know_or_no_zone_at_all_is_utc() {
    let long = "A".repeat(65);
    for asked in [
        None,
        Some(""),
        Some("Mars/Olympus_Mons"),
        Some("../../../etc/passwd"),
        Some("/etc/localtime"),
        Some("America/Sao Paulo"),
        Some(long.as_str()),
    ] {
        let zone = Zone::named(asked);
        assert_eq!(zone.name(), "UTC", "{asked:?}");
        assert_eq!(today(owners_minute(), &zone), MONDAY + 23.0 * DAY);
    }
    // A fixed offset is a zone of its own, and keeps the name it was asked by.
    let behind = zone("Etc/GMT+3");
    assert_eq!(
        today(owners_minute(), &behind),
        MONDAY + 22.0 * DAY + 3.0 * HOUR
    );
}

#[tokio::test]
async fn the_route_cuts_both_reads_in_the_zone_the_ask_names() {
    use std::sync::Arc;
    let tree = Tree::new();
    let root = crate::testing::repository(&tree);
    let shared = crate::front::Shared::new(1, 1234, &root, None, crate::testing::open_gate());
    let mut hub = crate::live::Hub::new(&root, &root.join("build/client"));
    hub.clock = Box::new(wednesday);
    super::tests::week(&tree);
    hub.report_folders.set(folders(&tree)).unwrap();
    assert!(shared.api.set(Arc::new(hub)).is_ok());
    let ask = |uri: &'static str| {
        let shared = shared.clone();
        async move {
            let request = axum::http::Request::builder()
                .uri(uri)
                .header("Host", "localhost:1234")
                .body(())
                .unwrap();
            let request = crate::testing::at_the_machine(&shared, request);
            let response = crate::api::answer(&shared, request).await.unwrap();
            assert_eq!(response.status(), axum::http::StatusCode::OK);
            axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
        }
    };
    let tokyo = zone("Asia/Tokyo");
    let body = ask("/api/reports?grain=day&days=3&zone=Asia%2FTokyo").await;
    let page: ReportsPage = serde_json::from_slice(&body).unwrap();
    assert_eq!(page.zone, "Asia/Tokyo");
    assert_eq!(
        page,
        super::page(
            &folders(&tree),
            &window(Grain::Day, 3, &tokyo),
            wednesday(),
            |_| Ok(Vec::new())
        )
    );
    assert_eq!(page.from, MONDAY - 9.0 * HOUR);
    // The same window in UTC is another answer, kept beside it.
    let body = ask("/api/reports?grain=day&days=3").await;
    let utc: ReportsPage = serde_json::from_slice(&body).unwrap();
    assert_eq!((utc.zone.as_str(), utc.from), ("UTC", MONDAY));
    let body = ask("/api/reports/landed?grain=day&days=3&zone=Asia%2FTokyo").await;
    let landed: LandedPage = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        (landed.zone.as_str(), landed.from),
        ("Asia/Tokyo", MONDAY - 9.0 * HOUR)
    );
}

/// The UTC day files from `first` on, `count` of them, every hour of each with tasks done, 1, 2 or
/// 3 in turn, so an hour summed in the wrong period changes a sum.
fn every_hour(tree: &Tree, first: f64, count: u32) {
    for n in 0..count {
        let day = first + f64::from(n) * DAY;
        let hours = (0..24u32)
            .map(|h| hour(day + f64::from(h) * HOUR, 1 + (n * 24 + h) % 3, 0))
            .collect();
        report(tree, day, hours, |_| {});
    }
}

/// Zones whose midnight falls within a UTC hour: half an hour ahead (Kolkata), ten and a half hours
/// ahead in its summer (Adelaide in November), three quarters (Kathmandu, +5:45) and half an hour
/// behind (St John's, -3:30).
const OFF_THE_HOUR: [&str; 4] = [
    "Asia/Kolkata",
    "Australia/Adelaide",
    "Asia/Kathmandu",
    "America/St_Johns",
];

#[test]
fn a_day_that_begins_within_a_utc_hour_begins_with_that_hour_and_is_never_empty() {
    for name in OFF_THE_HOUR {
        let tree = Tree::new();
        let zone = zone(name);
        every_hour(&tree, MONDAY - DAY, 4);
        // Ten minutes into the reader's Wednesday: the roll-up has written the hour across their
        // midnight, which began before it, and no later one.
        let midnight = zone.start(zone.date(MONDAY + 2.0 * DAY + 12.0 * HOUR));
        let across = hour_of(midnight);
        assert!(
            across < midnight,
            "{name}: its midnight is within a UTC hour"
        );
        let read = |grain| {
            page(
                &folders(&tree),
                &window(grain, 2, &zone),
                midnight + 600.0,
                |_| Ok(Vec::new()),
            )
        };
        let days = read(Grain::Day);
        let [yesterday, today] = &days.buckets[..] else {
            panic!("{name}: two days");
        };
        assert_eq!(
            (today.start, today.end),
            (midnight, across + HOUR),
            "{name}"
        );
        // The hour across midnight is today's, whole, and yesterday keeps 24 hours of its 24.
        let hours = read(Grain::Hour);
        let last = hours.buckets.last().unwrap();
        assert_eq!(last.start, across, "{name}");
        assert_eq!(today.rolled, 1, "{name}: today is not empty");
        assert_eq!(today.flow.unwrap().done, last.flow.unwrap().done, "{name}");
        assert_eq!(yesterday.rolled, 24, "{name}");
        assert_eq!(
            (yesterday.start, yesterday.end),
            (zone.start(zone.date(midnight - 1.0)), midnight),
            "{name}"
        );
    }
}

#[test]
fn a_days_figures_are_those_of_the_hours_under_it_by_the_hour_and_cover_it() {
    for name in OFF_THE_HOUR {
        let tree = Tree::new();
        let zone = zone(name);
        every_hour(&tree, MONDAY - DAY, 5);
        let now = MONDAY + 3.0 * DAY + 0.25 * HOUR;
        let read = |grain, days| {
            page(&folders(&tree), &window(grain, days, &zone), now, |_| {
                Ok(Vec::new())
            })
        };
        let (days, hours) = (read(Grain::Day, 3), read(Grain::Hour, 4));
        // The hours of the Hours view under each day, those whose middle the day holds as the
        // page's axis puts them: their sum is the Days view's day, whole or under way, every hour
        // of the day is among them, and they cover it.
        for day in &days.buckets {
            let under: Vec<&ReportBucket> = (hours.buckets.iter())
                .filter(|hour| (day.start..day.end).contains(&middle(hour.start)))
                .collect();
            let done: u32 = (under.iter())
                .map(|hour| hour.flow.unwrap().done.unwrap())
                .sum();
            assert_eq!(day.flow.unwrap().done, Some(done), "{name} {}", day.start);
            assert_eq!(day.rolled as usize, under.len(), "{name} {}", day.start);
            assert!(
                f64::from(day.rolled) * HOUR >= day.end - day.start,
                "{name}: {} h recorded of the {} h from {}",
                day.rolled,
                (day.end - day.start) / HOUR,
                day.start
            );
        }
    }
}

#[test]
fn what_happened_within_the_hour_across_midnight_stands_with_that_hour() {
    let tree = Tree::new();
    let kolkata = zone("Asia/Kolkata");
    // Kolkata's Wednesday begins at Tuesday 18:30 UTC, within the hour from 18:00.
    let tuesday = MONDAY + DAY;
    let midnight = tuesday + 18.5 * HOUR;
    let landing = |slug: &str, at: f64| Landed {
        slug: slug.into(),
        at,
        spent: vec![super::tests::opus("executor", 1, 1)],
        ..Landed::default()
    };
    report(
        &tree,
        tuesday,
        (0..24u32)
            .map(|h| hour(tuesday + f64::from(h) * HOUR, 0, 0))
            .collect(),
        |day| {
            day.landed = vec![
                // 23:20 there, in the hour from 22:30: Tuesday's.
                landing("a/tuesday", midnight - 40.0 * 60.0),
                // 23:40 there, in the hour from 23:30, whose middle is Wednesday's first second:
                // Wednesday's, as that hour is.
                landing("a/across", midnight - 20.0 * 60.0),
            ];
        },
    );
    let now = midnight + 2.0 * HOUR;
    let days = page(
        &folders(&tree),
        &window(Grain::Day, 2, &kolkata),
        now,
        |_| Ok(Vec::new()),
    );
    let landed: Vec<Option<u32>> = (days.buckets.iter())
        .map(|bucket| bucket.landed.map(|landed| landed.tasks))
        .collect();
    assert_eq!(landed, [Some(1), Some(1)]);
    // The Landed tab of Wednesday alone holds the one its hour put there, as Over time does.
    let today = landed_page(
        &folders(&tree).reports,
        &window(Grain::Day, 1, &kolkata),
        now,
    );
    let slugs: Vec<&str> = today.tasks.iter().map(|task| task.slug.as_str()).collect();
    assert_eq!((today.from, slugs), (midnight, vec!["a/across"]));
    // By the hour, each is in the hour it happened in.
    let hours = page(
        &folders(&tree),
        &window(Grain::Hour, 1, &kolkata),
        now,
        |_| Ok(Vec::new()),
    );
    let at = |start: f64| {
        (hours.buckets.iter())
            .find(|bucket| bucket.start == start)
            .and_then(|bucket| bucket.landed.map(|landed| landed.tasks))
    };
    assert_eq!(
        (at(tuesday + 17.0 * HOUR), at(tuesday + 18.0 * HOUR)),
        (Some(1), Some(1))
    );
}
