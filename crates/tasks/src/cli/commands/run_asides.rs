//! `aside-run`: a decision about one red operation at the task's current evidence tip. The store
//! enforces caller authority and writes its audit line with the reserved field.

use super::stamps::main_of;
use super::{Context, Stop};
use crate::Store;
use crate::cli::machine_work::recorded;
use crate::land::Settings;
use crate::on_review::{evidence_branch, published_tip};
use crate::stamps::run_asides::{Aside, main_commit};
use crate::stamps::short;
use crate::sweep::git::rev;

pub(super) fn aside_run(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let actor = c.actor()?;
    let slug = c.arg("slug");
    let task = store.get(&slug)?;
    let main = main_of(c).ok_or_else(|| {
        Stop::Refused("tasks aside-run runs in a checkout of the task's repository".into())
    })?;
    let named = c.arg("tip");
    let tip = rev(&main, &format!("{named}^{{commit}}")).ok_or_else(|| {
        Stop::Refused(format!(
            "--tip {named} names no commit in {}",
            main.display()
        ))
    })?;
    let branch = evidence_branch(&task);
    let head = published_tip(&main, store, &task)
        .or_else(|| rev(&main, &format!("refs/heads/{branch}")))
        .ok_or_else(|| {
            Stop::Refused(format!("no branch {branch}: a run decision names its tip"))
        })?;
    if tip != head {
        return Err(Stop::Refused(format!(
            "--tip {named} is not the task's current evidence tip {}",
            short(&head)
        )));
    }
    let mut aside = Aside {
        task: slug.clone(),
        run: c.arg("run"),
        tip,
        by: actor.clone(),
        why: c.arg("why"),
        main: c.parsed.get("main").map(str::to_owned),
    };
    if let Some(claim) = aside.main_claim().map(str::to_owned) {
        let settings = Settings::of(&main).map_err(Stop::Refused)?;
        aside.main =
            Some(main_commit(&main, &settings.default_branch, &claim).map_err(Stop::Refused)?);
    }
    let commits: Vec<&str> = aside.main.as_deref().into_iter().collect();
    let board = store.runs_of(&crate::stamps::family(store, &slug), &commits)?;
    let runs = recorded::everywhere(recorded::folder(c.env).as_deref(), board);
    store.set_run_aside(&aside, &actor, &runs)?;
    c.say(&format!(
        "{slug}: run {} set aside at {} by {actor}: {}",
        aside.run,
        short(&aside.tip),
        aside.why.trim()
    ));
    super::finish::poke(c, &slug);
    Ok(())
}
