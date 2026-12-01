//! `experiment`: the board's experiments ([`crate::experiment`]) from the command line. With no
//! action, every experiment, newest first; `show NAME` its record and each arm's figures now;
//! `open NAME` opens one; `read` makes the read that is due, as a land makes it; `end NAME` ends
//! one by hand.

use super::{Context, Stop, file_or_stdin};
use crate::Store;
use crate::experiment::{CONTROL, Experiment, Measure, Settings, Trial, named};
use crate::sys::local_minute;
use std::path::PathBuf;

pub(super) fn run(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let name = c.parsed.get("name");
    match (c.parsed.get("action"), name) {
        (None, None) => list(store, c),
        (Some("show"), Some(name)) => show(store, c, name),
        (Some("open"), Some(name)) => open(store, c, name),
        (Some("read"), None) => read(store, c),
        (Some("end"), Some(name)) => end(store, c, name),
        (action, _) => Err(Stop::Refused(format!(
            "experiment takes no action (the list), show NAME, open NAME, read or end NAME, not \
             {}",
            crate::quote::repr(&[action.unwrap_or(""), name.unwrap_or("")].join(" "))
        ))),
    }
}

/// The main checkout's project file, which the settings and a model written to the board's store
/// are read against; none outside a repository.
fn project_file(c: &Context) -> PathBuf {
    crate::limits::file_of(c.env).unwrap_or_default()
}

fn list(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let all = store.experiments()?;
    if c.parsed.flag("json") {
        let json = serde_json::to_value(&all).expect("records are JSON");
        c.say(&serde_json::to_string_pretty(&json).expect("JSON values serialize"));
        return Ok(());
    }
    if all.is_empty() {
        c.say("no experiment: `just tasks experiment open NAME` opens one");
    }
    for experiment in &all {
        c.say(&experiment.line());
    }
    Ok(())
}

fn show(store: &Store, c: &mut Context, name: &str) -> Result<(), Stop> {
    let experiment = store.experiment(name)?;
    // An open one is read now, as its next set point would read it, and nothing is written.
    let now = experiment
        .open()
        .then(|| store.experiment_landed(&experiment))
        .transpose()?
        .map(|tasks| experiment.read(&tasks, store.now()));
    if c.parsed.flag("json") {
        let mut json = serde_json::to_value(&experiment).expect("a record is JSON");
        if let (Some(fields), Some(now)) = (json.as_object_mut(), &now) {
            fields.insert(
                "now".into(),
                serde_json::to_value(now).expect("a reading is JSON"),
            );
        }
        c.say(&serde_json::to_string_pretty(&json).expect("JSON values serialize"));
        return Ok(());
    }
    for line in lines(&experiment, now.as_ref()) {
        c.say(&line);
    }
    Ok(())
}

/// What `show` prints of `experiment`, `now` its read of the figures as they stand.
fn lines(experiment: &Experiment, now: Option<&crate::experiment::Reading>) -> Vec<String> {
    let settings = &experiment.settings;
    let mut lines = vec![
        experiment.line(),
        format!(
            "  opened {} by {}; read every {} landed tasks, a winner named at {} %, ended with no \
             difference at {}, keeping {}",
            local_minute(experiment.opened),
            experiment.by,
            settings.read_every,
            settings.confidence * 100.0,
            settings.ceiling,
            experiment.keep_at_ceiling
        ),
    ];
    for (role, model) in &experiment.trial.models {
        lines.push(format!("  trial: the {role} runs on {model}"));
    }
    if !experiment.trial.lines.is_empty() {
        lines.push("  trial: its briefs gain".into());
        lines.extend(
            experiment
                .trial
                .lines
                .lines()
                .map(|line| format!("    {line}")),
        );
    }
    for reading in &experiment.readings {
        lines.push(format!(
            "  {}: {}",
            local_minute(reading.at),
            experiment.reading_line(reading)
        ));
    }
    if let Some(ended) = &experiment.ended {
        let why = (!ended.why.is_empty())
            .then(|| format!(": {}", ended.why))
            .unwrap_or_default();
        lines.push(format!(
            "  ended {} by {}: {} kept, {}{why}",
            local_minute(ended.at),
            ended.by,
            ended.kept,
            ended.end.said()
        ));
    }
    if let Some(now) = now {
        lines.push(format!("  now: {}", experiment.reading_line(now)));
    }
    lines
}

fn open(store: &Store, c: &mut Context, name: &str) -> Result<(), Stop> {
    let actor = c.actor()?;
    let settings = Settings::of(&project_file(c)).map_err(Stop::Refused)?;
    if !settings.on {
        return Err(Stop::Refused(
            "experiments are off here: the main checkout's symphony.toml sets [experiments] on = \
             true to open one"
                .into(),
        ));
    }
    let name = named(name).map_err(Stop::Refused)?.to_string();
    let p = c.parsed;
    let from = (p.get("from").filter(|from| !from.trim().is_empty()))
        .ok_or_else(|| Stop::Refused("--from names the task whose finding it tries".into()))?;
    let measure = p
        .get("measure")
        .ok_or_else(|| {
            Stop::Refused("--measure names what it is judged by: cost, sent-back or lead".into())
        })
        .and_then(|measure| Measure::named(measure).map_err(Stop::Refused))?;
    let lines = match (p.get("lines"), p.get("lines_file")) {
        (Some(_), Some(_)) => {
            return Err(Stop::Refused(
                "--lines and --lines-file both give the lines: give one".into(),
            ));
        }
        (Some(lines), None) => lines.to_string(),
        (None, Some(file)) => file_or_stdin(c, file, "lines", "--lines-file")?,
        (None, None) => String::new(),
    };
    let trial = Trial::of(p.all("model"), &lines).map_err(Stop::Refused)?;
    let experiment = Experiment {
        name,
        opened: store.now(),
        by: actor,
        from: from.trim().to_string(),
        measure,
        guard: measure.guard(),
        trial,
        keep_at_ceiling: p.or("keep_at_ceiling", CONTROL).to_string(),
        settings,
        readings: Vec::new(),
        ended: None,
    };
    store.open_new_experiment(&experiment)?;
    c.say(&format!(
        "opened {}: each top-level task filed from now on is put in an arm by its slug's hash",
        experiment.line()
    ));
    Ok(())
}

fn read(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let actor = c.actor()?;
    match store.read_experiment(&actor, &project_file(c))? {
        Some(read) => {
            for line in &read.said {
                c.say(line);
            }
        }
        None => {
            let said = match store.open_experiment()? {
                None => "no experiment is open: nothing to read".to_string(),
                Some(open) => format!(
                    "no read of {} is due: {} of its tasks landed, its last reading at {}, one \
                     every {}",
                    open.name,
                    store.landed_in(&open.name)?,
                    open.readings.last().map_or(0, |reading| reading.landed),
                    open.settings.read_every
                ),
            };
            c.say(&said);
        }
    }
    Ok(())
}

fn end(store: &Store, c: &mut Context, name: &str) -> Result<(), Stop> {
    let actor = c.actor()?;
    let why = c.parsed.or("why", "");
    let ended = store.end_experiment(name, &actor, why)?;
    for line in &ended.said {
        c.say(line);
    }
    Ok(())
}
