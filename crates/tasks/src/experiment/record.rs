//! An experiment's record read from the value its row holds and written as that value, each
//! struct of it by field ([`crate::objects::fields`]), as its derived reader reads it and its
//! derived writer writes it: neither links a reader or a writer of its own for a struct, so the
//! record, which every filing reads while one is open, costs the board's binary no reader of a map
//! and a sequence for each of its structs, nor a writer of each field. Its enums
//! ([`super::Measure`], [`End`]) are read by their derived readers, which keep their refusals'
//! words, and written as the names those read.

use super::rule::{Gap, Side};
use super::{End, Ended, Experiment, Reading, Settings, Trial};
use crate::objects::{Fields, fields, items, read};
use serde::de::Error as _;
use serde_json::{Error, Map, Value};

impl Experiment {
    /// The record `value` holds; refused as its derived reader refuses it.
    pub(crate) fn of_value(value: &Value) -> Result<Experiment, Error> {
        let f = fields(value, "struct Experiment")?;
        Ok(Experiment {
            name: f.field("name")?,
            opened: f.field("opened")?,
            by: f.field("by")?,
            from: f.field("from")?,
            measure: f.field("measure")?,
            guard: f.field("guard")?,
            trial: trial(required(&f, "trial")?)?,
            keep_at_ceiling: f.field("keep_at_ceiling")?,
            settings: settings(required(&f, "settings")?)?,
            readings: match f.value("readings") {
                Some(readings) => items(readings)?
                    .iter()
                    .map(reading)
                    .collect::<Result<_, _>>()?,
                None => Vec::new(),
            },
            ended: match f.value("ended") {
                None | Some(Value::Null) => None,
                Some(ended) => Some(ended_of(ended)?),
            },
        })
    }

    /// The record `value` holds, none where it is null: the open one, where none may be.
    pub(crate) fn of_optional(value: &Value) -> Result<Option<Experiment>, Error> {
        match value {
            Value::Null => Ok(None),
            value => Experiment::of_value(value).map(Some),
        }
    }

    /// The records `value`, an array, holds.
    pub(crate) fn of_list(value: &Value) -> Result<Vec<Experiment>, Error> {
        items(value)?.iter().map(Experiment::of_value).collect()
    }

    /// The record as its row keeps it, written as its derived writer writes it.
    pub(crate) fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "name", self.name.as_str().into());
        put(&mut m, "opened", self.opened.into());
        put(&mut m, "by", self.by.as_str().into());
        put(&mut m, "from", self.from.as_str().into());
        put(&mut m, "measure", self.measure.name().into());
        put(&mut m, "guard", self.guard.name().into());
        let mut trial = Map::new();
        if !self.trial.models.is_empty() {
            let models = (self.trial.models.iter())
                .map(|(role, model)| (role.clone(), model.as_str().into()))
                .collect();
            put(&mut trial, "models", Value::Object(models));
        }
        if !self.trial.lines.is_empty() {
            put(&mut trial, "lines", self.trial.lines.as_str().into());
        }
        put(&mut m, "trial", Value::Object(trial));
        put(
            &mut m,
            "keep_at_ceiling",
            self.keep_at_ceiling.as_str().into(),
        );
        let mut settings = Map::new();
        put(&mut settings, "confidence", self.settings.confidence.into());
        put(&mut settings, "read_every", self.settings.read_every.into());
        put(&mut settings, "ceiling", self.settings.ceiling.into());
        put(&mut m, "settings", Value::Object(settings));
        let readings = self.readings.iter().map(Reading::to_value).collect();
        put(&mut m, "readings", Value::Array(readings));
        if let Some(ended) = &self.ended {
            let mut e = Map::new();
            put(&mut e, "at", ended.at.into());
            put(&mut e, "kept", ended.kept.as_str().into());
            put(&mut e, "end", end_name(ended.end).into());
            put(&mut e, "by", ended.by.as_str().into());
            if !ended.why.is_empty() {
                put(&mut e, "why", ended.why.as_str().into());
            }
            put(&mut m, "ended", Value::Object(e));
        }
        Value::Object(m)
    }
}

impl Reading {
    /// The reading as its record keeps it, written as its derived writer writes it.
    pub(crate) fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "at", self.at.into());
        put(&mut m, "landed", self.landed.into());
        put(&mut m, "measure", gap_value(&self.measure));
        put(&mut m, "guard", gap_value(&self.guard));
        if let Some(kept) = &self.kept {
            put(&mut m, "kept", kept.as_str().into());
        }
        if let Some(end) = self.end {
            put(&mut m, "end", end_name(end).into());
        }
        Value::Object(m)
    }
}

/// `value` under `key`, in the order the struct's fields are written.
fn put(m: &mut Map<String, Value>, key: &'static str, value: Value) {
    m.insert(key.into(), value);
}

fn gap_value(gap: &Gap) -> Value {
    let side = |side: &Side| {
        let mut m = Map::new();
        put(&mut m, "n", side.n.into());
        put(&mut m, "mean", side.mean.into());
        Value::Object(m)
    };
    let mut m = Map::new();
    put(&mut m, "control", side(&gap.control));
    put(&mut m, "trial", side(&gap.trial));
    if let Some(lambda) = gap.lambda {
        put(&mut m, "lambda", lambda.into());
    }
    Value::Object(m)
}

/// The name an end is written as, which its derived reader reads.
fn end_name(end: End) -> &'static str {
    match end {
        End::Winner => "winner",
        End::Guard => "guard",
        End::Ceiling => "ceiling",
        End::ByHand => "by-hand",
    }
}

/// The field `name`, refused as missing where the object has none.
fn required<'a>(f: &'a Fields<'_>, name: &'static str) -> Result<&'a Value, Error> {
    f.value(name).ok_or_else(|| Error::missing_field(name))
}

fn trial(value: &Value) -> Result<Trial, Error> {
    let f = fields(value, "struct Trial")?;
    Ok(Trial {
        models: f.defaulted("models")?,
        lines: f.defaulted("lines")?,
    })
}

fn settings(value: &Value) -> Result<Settings, Error> {
    let f = fields(value, "struct Settings")?;
    Ok(Settings {
        // Never written on a record, which reads it as on: the experiment opened while it was.
        on: f.value("on").map_or(Ok(true), read)?,
        confidence: f.field("confidence")?,
        read_every: f.field("read_every")?,
        ceiling: f.field("ceiling")?,
    })
}

fn reading(value: &Value) -> Result<Reading, Error> {
    let f = fields(value, "struct Reading")?;
    Ok(Reading {
        at: f.field("at")?,
        landed: f.field("landed")?,
        measure: gap(required(&f, "measure")?)?,
        guard: gap(required(&f, "guard")?)?,
        kept: f.optional("kept")?,
        end: f.optional("end")?,
    })
}

fn gap(value: &Value) -> Result<Gap, Error> {
    let f = fields(value, "struct Gap")?;
    Ok(Gap {
        control: side(required(&f, "control")?)?,
        trial: side(required(&f, "trial")?)?,
        lambda: f.optional("lambda")?,
    })
}

fn side(value: &Value) -> Result<Side, Error> {
    let f = fields(value, "struct Side")?;
    Ok(Side {
        n: f.field("n")?,
        mean: f.field("mean")?,
    })
}

fn ended_of(value: &Value) -> Result<Ended, Error> {
    let f = fields(value, "struct Ended")?;
    Ok(Ended {
        at: f.field("at")?,
        kept: f.field("kept")?,
        end: f.field("end")?,
        by: f.field("by")?,
        why: f.defaulted("why")?,
    })
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
