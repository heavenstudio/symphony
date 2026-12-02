//! What keeps an agent from starting: its switch turned off (`[agents.launch.on]`,
//! [`Defaults::off`]), or its program missing from this machine. A launch, a restore of a closed
//! pane (and a reviewer's resume, which is one) and the staffing pass ask [`refusing`] before
//! anything starts, so no start of either kind passes it; an agent already running is never
//! stopped by it. Its program is looked for as the Settings page looks for it: by its name on the
//! caller's search path ([`Machine::path`](super::Machine)), whatever the switch says.
//!
//! A Pi agent starts besides only in a checkout that holds the Symphony's Pi extension
//! ([`PI_EXTENSION`], [`unheard`]), which carries its heartbeat and the board's messages: one with
//! neither would read stale, then lost, while it works, and hear nothing. A launch asks once its
//! checkout is made, and a restore once its worktree is there again.

use super::{Agent, Defaults};
use crate::builds;
use std::ffi::OsStr;
use std::path::Path;

/// Where a project keeps the Symphony's Pi extension, which `symphony init` writes while Pi's
/// switch is on in the project file ([Pi](../../../../docs/operations/PI.md)).
pub const PI_EXTENSION: &str = ".pi/extensions/symphony.ts";

/// Why a Pi agent may not start in `checkout`: it holds no [`PI_EXTENSION`], so the board would
/// neither hear it nor reach it. None for another agent (`agent` names one, [`Agent::name`]), or a
/// checkout that holds one (the Symphony's, or the project's own of that name, which init never
/// writes over).
pub fn unheard(agent: &str, checkout: &Path) -> Option<String> {
    (Agent::named(agent) == Some(Agent::Pi) && !checkout.join(PI_EXTENSION).exists()).then(|| {
        format!(
            "{} has no {PI_EXTENSION}, the Symphony's Pi extension, which carries a Pi agent's \
             heartbeat and the board's messages: symphony init installs it while symphony.toml \
             turns Pi on ([agents.launch.on] pi = true), and the checkout must hold it committed",
            checkout.display()
        )
    })
}

/// Why `agent` (`claude`, `codex` or `pi`) may not start, under the settings in force
/// (`defaults`) on a machine whose search path is `path`: turned off, naming where, and its
/// program missing, each that holds; none when it may.
pub fn refusing(defaults: &Defaults, path: Option<&OsStr>, agent: &str) -> Option<String> {
    let mut why = Vec::new();
    if let Some(switch) = defaults.off(agent) {
        // Pi, off where no switch is written, was never on to be turned on again.
        let never = switch.unwritten();
        let again = if never { "" } else { " again" };
        why.push(format!(
            "{agent} is turned off ({}): the board starts none while it is, and turning it \
             on{again} is that switch alone",
            switch.said()
        ));
    }
    if builds::on_path(agent, path).is_none() {
        why.push(format!(
            "this machine has no {agent} program on its search path, so it cannot start here"
        ));
    }
    (!why.is_empty()).then(|| why.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch::defaults::Switch;
    use crate::limits::Written;
    use crate::stand_ins::StandIns;

    fn off(agent: usize, at: &str, line: Option<usize>) -> Defaults {
        let mut defaults = Defaults {
            agent: Some(Agent::Claude),
            ..Defaults::default()
        };
        defaults.on[agent] = Some(Switch {
            on: false,
            at: Written {
                at: at.into(),
                line,
            },
        });
        defaults
    }

    #[test]
    fn an_agent_on_with_its_program_starts() {
        let programs = StandIns::new("launch-off-on", &["claude", "codex"]);
        let path = programs.path();
        let defaults = Defaults::default();
        for agent in ["claude", "codex"] {
            assert_eq!(refusing(&defaults, Some(&path), agent), None, "{agent}");
        }
    }

    #[test]
    fn an_agent_turned_off_is_refused_naming_where_from_each_place() {
        let programs = StandIns::new("launch-off-each", &["claude", "codex"]);
        let path = programs.path();
        for (at, line, said) in [
            (
                "[agents.launch.on] codex",
                Some(9),
                "symphony.toml [agents.launch.on] codex, line 9",
            ),
            (
                "the board's store [agents.launch.on] codex",
                None,
                "the board's store [agents.launch.on] codex",
            ),
            (
                "symphony.local.toml [agents.launch.on] codex",
                Some(2),
                "symphony.local.toml [agents.launch.on] codex, line 2",
            ),
        ] {
            assert_eq!(
                refusing(&off(0, at, line), Some(&path), "codex"),
                Some(format!(
                    "codex is turned off ({said}): the board starts none while it is, and \
                     turning it on again is that switch alone"
                )),
                "{at}"
            );
            // The other agent is not touched.
            assert_eq!(refusing(&off(0, at, line), Some(&path), "claude"), None);
        }
    }

    #[test]
    fn pi_is_refused_until_a_switch_turns_it_on_and_then_starts_as_the_others_do() {
        let programs = StandIns::new("launch-off-pi", &["claude", "codex", "pi"]);
        let path = programs.path();
        assert_eq!(
            refusing(&Defaults::default(), Some(&path), "pi"),
            Some(
                "pi is turned off (its switch [agents.launch.on] pi written nowhere, which leaves \
                 it off): the board starts none while it is, and turning it on is that switch \
                 alone"
                    .into()
            )
        );
        let mut on = Defaults::default();
        on.on[2] = Some(Switch {
            on: true,
            at: Written {
                at: "the board's store [agents.launch.on] pi".into(),
                line: None,
            },
        });
        assert_eq!(refusing(&on, Some(&path), "pi"), None);
        // Turned off where it was once on, it is turned on again as the others are.
        assert_eq!(
            refusing(&off(2, "[agents.launch.on] pi", Some(4)), Some(&path), "pi"),
            Some(
                "pi is turned off (symphony.toml [agents.launch.on] pi, line 4): the board starts \
                 none while it is, and turning it on again is that switch alone"
                    .into()
            )
        );
        let bare = StandIns::new("launch-off-pi-missing", &["claude"]);
        assert_eq!(
            refusing(&on, Some(&bare.path()), "pi"),
            Some(
                "this machine has no pi program on its search path, so it cannot start here".into()
            )
        );
    }

    #[test]
    fn a_pi_agent_is_unheard_in_a_checkout_without_the_extension_and_another_agent_never() {
        let checkout =
            std::env::temp_dir().join(format!("launch-off-unheard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&checkout);
        std::fs::create_dir_all(&checkout).unwrap();
        assert_eq!(
            unheard("pi", &checkout),
            Some(format!(
                "{} has no .pi/extensions/symphony.ts, the Symphony's Pi extension, which carries \
                 a Pi agent's heartbeat and the board's messages: symphony init installs it while \
                 symphony.toml turns Pi on ([agents.launch.on] pi = true), and the checkout must \
                 hold it committed",
                checkout.display()
            ))
        );
        for agent in ["claude", "codex"] {
            assert_eq!(unheard(agent, &checkout), None, "{agent}");
        }
        let extension = checkout.join(PI_EXTENSION);
        std::fs::create_dir_all(extension.parent().unwrap()).unwrap();
        std::fs::write(&extension, "// the project's own\n").unwrap();
        assert_eq!(unheard("pi", &checkout), None);
        std::fs::remove_dir_all(&checkout).unwrap();
    }

    #[test]
    fn the_launch_default_starts_whatever_its_switch_says() {
        let programs = StandIns::new("launch-off-default", &["claude", "codex"]);
        let path = programs.path();
        // A switch turning off claude while claude is the default does not hold.
        let defaults = off(1, "the board's store [agents.launch.on] claude", None);
        assert_eq!(refusing(&defaults, Some(&path), "claude"), None);
    }

    #[test]
    fn an_agent_whose_program_is_missing_is_refused_whatever_its_switch_says() {
        let programs = StandIns::new("launch-off-missing", &["claude"]);
        let path = programs.path();
        let missing =
            "this machine has no codex program on its search path, so it cannot start here";
        assert_eq!(
            refusing(&Defaults::default(), Some(&path), "codex"),
            Some(missing.into())
        );
        assert_eq!(
            refusing(&Defaults::default(), None, "claude"),
            Some(
                "this machine has no claude program on its search path, so it cannot start here"
                    .into()
            ),
            "no search path finds nothing"
        );
        // Off and missing: both are said.
        let both = refusing(
            &off(0, "[agents.launch.on] codex", Some(3)),
            Some(&path),
            "codex",
        );
        assert_eq!(
            both,
            Some(format!(
                "codex is turned off (symphony.toml [agents.launch.on] codex, line 3): the board \
                 starts none while it is, and turning it on again is that switch alone; {missing}"
            ))
        );
    }
}
