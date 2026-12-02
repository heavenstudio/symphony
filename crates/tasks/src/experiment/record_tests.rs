use super::super::{CONTROL, End, Measure, TRIAL};
use super::*;
use serde_json::json;

/// A record with every field written: a trial of a model and lines, a reading that ran on with no
/// figure for its gap, one that ended it, and its end with a why.
fn full() -> Experiment {
    let side = |n, mean| Side { n, mean };
    let reading = |at, lambda, kept: Option<&str>, end| Reading {
        at,
        landed: 20,
        measure: Gap {
            control: side(10, 1.5),
            trial: side(10, 0.75),
            lambda,
        },
        guard: Gap {
            control: side(10, 0.25),
            trial: side(10, 0.5),
            lambda: None,
        },
        kept: kept.map(String::from),
        end,
    };
    Experiment {
        name: "reviewer-sonnet".into(),
        opened: 1000.0,
        by: "solar-dunlin".into(),
        from: "dream/2026-12-01".into(),
        measure: Measure::Cost,
        guard: Measure::SentBack,
        trial: Trial::of(&["reviewer=sonnet".into()], "Write it plainly.").unwrap(),
        keep_at_ceiling: TRIAL.into(),
        settings: Settings {
            on: true,
            confidence: 0.95,
            read_every: 20,
            ceiling: 60,
        },
        readings: vec![
            reading(2000.0, None, None, None),
            reading(3000.0, Some(41.5), Some(TRIAL), Some(End::Winner)),
        ],
        ended: Some(Ended {
            at: 3000.0,
            kept: TRIAL.into(),
            end: End::Winner,
            by: "amber".into(),
            why: "enough".into(),
        }),
    }
}

/// What the derived reader, read through the board's reader as the store read it before, makes of
/// `value`, and what the read by field does: each the record, or the words it is refused with.
fn both(value: &Value) -> (Result<Experiment, String>, Result<Experiment, String>) {
    (
        crate::objects::read::<Experiment>(value).map_err(|e| e.to_string()),
        Experiment::of_value(value).map_err(|e| e.to_string()),
    )
}

#[test]
fn a_record_read_by_field_is_the_one_written_as_its_derived_reader_reads_it() {
    let written = full();
    let value = serde_json::to_value(&written).unwrap();
    let (derived, by_field) = both(&value);
    assert_eq!(by_field, Ok(written.clone()));
    assert_eq!(derived, by_field);
    // A record of nothing but what it needs: no readings, no end, a trial of lines alone, and
    // settings with `on` unwritten, which read as on.
    let bare = Experiment {
        trial: Trial::of(&[], "Lines.").unwrap(),
        readings: Vec::new(),
        ended: None,
        keep_at_ceiling: CONTROL.into(),
        ..written
    };
    let value = serde_json::to_value(&bare).unwrap();
    assert!(value.get("readings").is_some_and(|r| r == &json!([])));
    let mut value = value;
    value.as_object_mut().unwrap().remove("readings");
    let (derived, by_field) = both(&value);
    assert_eq!(by_field, Ok(bare.clone()));
    assert_eq!(derived, by_field);
    // `on` written false reads false, and a null end reads as none.
    value["settings"]["on"] = json!(false);
    value["ended"] = Value::Null;
    let read = Experiment::of_value(&value).unwrap();
    assert!(!read.settings.on && read.ended.is_none());
    assert_eq!(both(&value).0.map(|e| e.settings.on), Ok(false));
}

#[test]
fn a_record_wrong_in_one_field_is_refused_in_its_derived_readers_words() {
    let good = serde_json::to_value(full()).unwrap();
    let broken = |path: &[&str], with: Option<Value>| {
        let mut value = good.clone();
        let (last, parents) = path.split_last().unwrap();
        let mut at = &mut value;
        for key in parents {
            at = if let Ok(i) = key.parse::<usize>() {
                &mut at[i]
            } else {
                &mut at[*key]
            };
        }
        let fields = at.as_object_mut().unwrap();
        match with {
            Some(with) => fields.insert((*last).into(), with),
            None => fields.remove(*last),
        };
        value
    };
    let cases = [
        (
            json!("a record"),
            "invalid type: string \"a record\", expected struct Experiment",
        ),
        (broken(&["trial"], None), "missing field `trial`"),
        (broken(&["settings"], None), "missing field `settings`"),
        (
            broken(&["name"], Some(json!(3))),
            "invalid type: number, expected a string",
        ),
        (
            broken(&["measure"], Some(json!("speed"))),
            "unknown variant `speed`, expected one of `cost`, `sent-back`, `lead`",
        ),
        (
            broken(&["trial"], Some(json!([]))),
            "invalid type: sequence, expected struct Trial",
        ),
        (
            broken(&["settings", "ceiling"], None),
            "missing field `ceiling`",
        ),
        (
            broken(&["settings", "on"], Some(json!("yes"))),
            "invalid type: string \"yes\", expected a boolean",
        ),
        (
            broken(&["readings"], Some(json!({}))),
            "invalid type: map, expected a sequence",
        ),
        (
            broken(&["readings", "1", "guard"], None),
            "missing field `guard`",
        ),
        (
            broken(&["readings", "1", "measure", "trial"], Some(json!(1))),
            "invalid type: number, expected struct Side",
        ),
        (
            broken(&["readings", "0", "measure", "control", "n"], None),
            "missing field `n`",
        ),
        (
            broken(&["readings", "1", "end"], Some(json!("later"))),
            "unknown variant `later`, expected one of `winner`, `guard`, `ceiling`, `by-hand`",
        ),
        (broken(&["ended", "kept"], None), "missing field `kept`"),
        (
            broken(&["ended"], Some(json!(true))),
            "invalid type: boolean `true`, expected struct Ended",
        ),
    ];
    for (value, words) in cases {
        let (derived, by_field) = both(&value);
        assert_eq!(by_field, Err(words.to_string()), "{value}");
        assert_eq!(derived, by_field, "{value}");
    }
}

#[test]
fn the_open_record_is_none_where_null_and_a_list_is_read_item_by_item() {
    let value = serde_json::to_value(full()).unwrap();
    assert_eq!(Experiment::of_optional(&Value::Null).unwrap(), None);
    assert_eq!(Experiment::of_optional(&value).unwrap(), Some(full()));
    assert_eq!(
        Experiment::of_list(&json!([value, value])).unwrap(),
        vec![full(), full()]
    );
    assert_eq!(Experiment::of_list(&json!([])).unwrap(), Vec::new());
    assert_eq!(
        Experiment::of_list(&Value::Null).map_err(|e| e.to_string()),
        Err("invalid type: null, expected a sequence".into())
    );
    assert_eq!(
        Experiment::of_list(&json!([1])).map_err(|e| e.to_string()),
        Err("invalid type: number, expected struct Experiment".into())
    );
}

#[test]
fn a_record_written_by_field_is_what_its_derived_writer_writes() {
    let derived = |e: &Experiment| serde_json::to_value(e).unwrap().to_string();
    let written = full();
    assert_eq!(written.to_value().to_string(), derived(&written));
    for reading in &written.readings {
        let derived = serde_json::to_value(reading).unwrap().to_string();
        assert_eq!(reading.to_value().to_string(), derived);
    }
    // What is written only when it says something: no models, no lines, no readings, no end; an
    // end with no why; each end by its name.
    let mut bare = Experiment {
        trial: Trial::default(),
        readings: Vec::new(),
        ended: None,
        ..full()
    };
    assert_eq!(bare.to_value().to_string(), derived(&bare));
    assert_eq!(bare.to_value()["trial"], json!({}));
    for end in [End::Winner, End::Guard, End::Ceiling, End::ByHand] {
        bare.ended = Some(Ended {
            at: 1.5,
            kept: CONTROL.into(),
            end,
            by: "amber".into(),
            why: String::new(),
        });
        assert_eq!(bare.to_value().to_string(), derived(&bare), "{end:?}");
        assert_eq!(Experiment::of_value(&bare.to_value()).unwrap(), bare);
    }
}
