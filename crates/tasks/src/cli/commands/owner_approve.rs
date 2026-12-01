//! `owner-ok SLUG --tip TIP --words WORDS`: the owner's approve of a task's tip said in chat,
//! recorded by its orchestrator ([`crate::Store::record_owner_approve`]), the line the `owner`
//! stamp's one reader takes as the owner's approve of that tip
//! ([`crate::stamps::read::recorded`]).
//!
//! `--tip` is resolved to its whole commit in the main checkout and must be the task's branch's tip
//! there: the owner approves what they saw, and a branch that moved since holds a commit they did
//! not. `--words` quotes what the owner said, as said.

use super::stamps::main_of;
use super::{Context, Stop};
use crate::Store;
use crate::on_review::branch_of;
use crate::stamps::short;
use crate::sweep::git::rev;

pub(super) fn owner_ok(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let actor = c.actor()?;
    let slug = c.arg("slug");
    let main = main_of(c).ok_or_else(|| {
        Stop::Refused(
            "tasks owner-ok runs in a checkout of the task's repository: the tip it records \
             is read from the main checkout"
                .into(),
        )
    })?;
    let named = c.arg("tip");
    let named = named.trim();
    let tip = rev(&main, &format!("{named}^{{commit}}")).ok_or_else(|| {
        Stop::Refused(format!(
            "--tip {named} names no commit in {}",
            main.display()
        ))
    })?;
    let branch = branch_of(&slug);
    let head = rev(&main, &format!("refs/heads/{branch}^{{commit}}")).ok_or_else(|| {
        Stop::Refused(format!(
            "no branch {branch} in {}: the owner approves a task's branch's tip",
            main.display()
        ))
    })?;
    if tip != head {
        return Err(Stop::Refused(format!(
            "--tip {named} is {}, not the tip of {branch}, {}: the owner's approve is of the tip \
             they saw, and a branch that moved since holds a commit they did not",
            short(&tip),
            short(&head)
        )));
    }
    store.record_owner_approve(&slug, &actor, &tip, &c.arg("words"))?;
    c.say(&format!(
        "{slug}: the owner's approve of {} recorded, the owner's words quoted and you named on \
         its thread",
        short(&tip)
    ));
    super::finish::poke(c, &slug);
    Ok(())
}
