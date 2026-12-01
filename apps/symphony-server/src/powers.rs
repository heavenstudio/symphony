//! What a person a board named may write through each route (docs/product/analysis/
//! users-and-identity.md, "The way from one owner", step 3): the powers a write needs of them, read
//! from the board's rows when it is asked, before its body is read ([`crate::write::answer`]). The
//! person at the machine holds every power and is never asked. Whether the thing a decision is on
//! is theirs to decide, of its group (step 4), is the save's to say once the body names it
//! (`symphony::owners::refused_task`, `refused_card`, `refused_settings`).
//!
//! A verdict, its note, a move, a field, Later and a setting are deciding. A line that reaches the
//! board's agents (an ask and its reply, a quick chat) is speaking that directs them, and so is
//! passing a held message, a held comment or a held task on; an attempt's control or view is
//! deciding that directs them. A task's message, a document's comment and a card's message are
//! speaking alone: the board holds the words of one who may not direct agents for people until
//! someone who may passes them on (`symphony_board::held`). Filing a task (a quick task) is
//! speaking alone: it is filed in `concept` and starts no agent, and held for people, no task yet,
//! where its filer may not direct agents (users-and-identity.md, "Who acts on a task"). An upload
//! is speaking alone. A change of the board's people is administering; a profile's write needs no
//! power beyond being on the board, as whose profile it may write is
//! `symphony_board::people::change`'s to say. A route this table does not place is the person at
//! the machine's alone, as the agent focus is.

use symphony_board::people::{People, Power, Powers};

/// What a write route needs of a person a board named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Needs {
    /// Each of these powers.
    Powers(&'static [Power]),
    /// To be the person at the machine.
    Machine,
}

const DECIDE: Needs = Needs::Powers(&[Power::Decide]);
const SPEAK_TO_AGENTS: Needs = Needs::Powers(&[Power::Speak, Power::DirectAgents]);
const SPEAK: Needs = Needs::Powers(&[Power::Speak]);
const DIRECT_ATTEMPTS: Needs = Needs::Powers(&[Power::Decide, Power::DirectAgents]);
const ADMINISTER: Needs = Needs::Powers(&[Power::Administer]);
/// Being on the board, which every person a board named is.
const ON_THE_BOARD: Needs = Needs::Powers(&[]);

/// What a write to `route` (unscoped: `/api/…`) needs.
pub(crate) fn needs(route: &str) -> Needs {
    match route {
        "/api/postpone" | "/api/decision" | "/api/task-priority" | "/api/task-field"
        | "/api/task-cancel" => DECIDE,
        symphony_api::TASK_ACTION_ROUTE
        | symphony::save::WORKFLOW_APPLY
        | symphony_api::SETTING_WRITE_PATH => DECIDE,
        "/api/ask"
        | "/api/ask-reply"
        | "/api/quick-chat"
        | symphony_api::TASK_PASS_ROUTE
        | symphony_api::DOCUMENT_PASS_ROUTE
        | symphony_api::HELD_TASK_PASS_ROUTE => SPEAK_TO_AGENTS,
        "/api/task-message"
        | "/api/comment"
        | "/api/message"
        | "/api/quick-task"
        | symphony_api::UPLOAD_PATH => SPEAK,
        symphony_api::ATTEMPT_CONTROL_ROUTE | symphony_api::ATTEMPT_VIEW_ROUTE => DIRECT_ATTEMPTS,
        symphony_api::PEOPLE_CHANGE_PATH => ADMINISTER,
        symphony_api::PROFILE_PATH
        | symphony_api::TASK_HAND_ROUTE
        | symphony_api::CARD_HAND_ROUTE => ON_THE_BOARD,
        _ => Needs::Machine,
    }
}

/// Why `name`, holding `held`, may not write where `needs` says: none where they may.
pub(crate) fn refused(name: &str, held: &Powers, needs: Needs) -> Option<String> {
    let Needs::Powers(powers) = needs else {
        return Some("Forbidden: this route answers the person at this machine alone".into());
    };
    (held.lacking(powers))
        .map(|power| format!("Forbidden: {name} may not {} on this board", power.said()))
}

/// Whether `name`, a person of the board `people`, may write to `route`. The person at the machine
/// always may, and is no row here.
fn may(people: &People, name: &str, route: &str) -> bool {
    refused(name, &people.powers_of(name), needs(route)).is_none()
}

/// Whether `name`, a person of the board `people`, may pass a held message on: they hold what
/// `symphony_api::TASK_PASS_ROUTE` needs.
pub(crate) fn may_pass(people: &People, name: &str) -> bool {
    may(people, name, symphony_api::TASK_PASS_ROUTE)
}

/// Who asks, by the mark the gate put on their request ([`crate::front::Admitted`]): one reading of
/// it that every write ([`crate::write::answer`]) and every control a page draws for a write
/// ([`Writer::may`]) take their branches from, so a control is drawn where its write is answered.
#[derive(Clone)]
pub(crate) enum Writer {
    /// A visitor hosted admission let in, who saves nothing here.
    Hosted,
    /// A request no gate marked, which is no one's ([`crate::front::unmarked`]).
    Unmarked,
    /// The person at the machine, who holds every power and is never asked.
    Machine(symphony_plugin::Actor),
    /// A person a board named, whose powers are the board's rows, read when they write.
    Named(symphony_plugin::Actor),
}

impl Writer {
    /// Who asks a request whose extensions are `extensions`.
    pub(crate) fn of(extensions: &axum::http::Extensions) -> Writer {
        match extensions.get::<crate::front::Admitted>() {
            None => Writer::Unmarked,
            Some(crate::front::Admitted::Hosted(_)) => Writer::Hosted,
            Some(crate::front::Admitted::Machine(actor)) => Writer::Machine(actor.clone()),
            Some(crate::front::Admitted::Named { actor, .. }) => Writer::Named(actor.clone()),
        }
    }

    /// Whether they may write to `route` (unscoped: `/api/…`), as its write answers them: the
    /// person at the machine always; a person a board named where the board's people, read by
    /// `people` for them alone, give them what it needs, and not where they cannot be read, as the
    /// write is then refused; never a hosted visitor, nor a request no gate marked.
    pub(crate) fn may<E>(&self, route: &str, people: impl FnOnce() -> Result<People, E>) -> bool {
        let [may] = self.may_each([route], people);
        may
    }

    /// Whether they may write to each of `routes` ([`Writer::may`]), in their order, the board's
    /// people read once at most.
    pub(crate) fn may_each<const N: usize, E>(
        &self,
        routes: [&str; N],
        people: impl FnOnce() -> Result<People, E>,
    ) -> [bool; N] {
        match self {
            Writer::Hosted | Writer::Unmarked => [false; N],
            Writer::Machine(_) => [true; N],
            Writer::Named(actor) => match people() {
                Ok(people) => routes.map(|route| may(&people, actor.name(), route)),
                Err(_) => [false; N],
            },
        }
    }
}

#[cfg(test)]
#[path = "powers_tests.rs"]
mod tests;
