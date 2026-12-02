//! The agents a launch starts, one [`Agent`] each, with what is said of it once: its name, the
//! word the project file, `--kind`, hc and this machine's search path know it by
//! ([`Agent::name`]); the prefix its conversation is kept under in a launch record
//! ([`Agent::prefix`]: `codex:ID`, `pi:ID`, a Claude id bare); the `--kind` words that start it
//! ([`Agent::kinds`]); the board's own model and effort for it ([`Agent::board_model`],
//! [`Agent::board_effort`]) and the smallest model it offers ([`Agent::smallest`]); and whether it
//! is on where no switch is written ([`Agent::on_unwritten`]).
//!
//! Each per-agent array is in [`Agent::ALL`]'s order, [`Agent::COUNT`] long and indexed by the
//! agent itself (`on[agent]`): `Defaults::on`, `Local::on`, `running::by_agent` and the Settings
//! page's count of each agent's sessions. An agent added is a variant here, and each `match` on one
//! says what it does. Where a public item gives an agent as a word ([`super::defaults::AGENTS`],
//! [`super::defaults::PI`], `Defaults::agent`, `Resolved::agent`), the word is its
//! [`Agent::name`].

use super::defaults::{CLAUDE_MODEL, CLAUDE_SMALLEST, CODEX_EFFORT, CODEX_MODEL, PI_MODEL};
use std::fmt;
use std::ops::{Index, IndexMut};

/// An agent a launch starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Agent {
    /// Codex, the board's own.
    Codex,
    /// Claude Code.
    Claude,
    /// Pi, off until a switch turns it on.
    Pi,
}

impl Agent {
    /// Every agent, the board's own first: the order of each per-agent array.
    pub const ALL: [Agent; 3] = [Agent::Codex, Agent::Claude, Agent::Pi];
    /// How many agents a launch starts: the length of each per-agent array.
    pub const COUNT: usize = Agent::ALL.len();
    /// The board's own, which a launch starts where nothing names one: [`Agent::ALL`]' first.
    pub const BOARDS: Agent = Agent::ALL[0];

    /// Its name: `codex`, `claude`, `pi`.
    pub const fn name(self) -> &'static str {
        match self {
            Agent::Codex => "codex",
            Agent::Claude => "claude",
            Agent::Pi => "pi",
        }
    }

    /// The agent `word` names, exactly; none for any other word.
    pub fn named(word: &str) -> Option<Agent> {
        Agent::ALL.into_iter().find(|agent| agent.name() == word)
    }

    /// The `--kind` words that start it: its name, and for Claude the session kinds a launch
    /// registers, `worker` and `reviewer`.
    pub const fn kinds(self) -> &'static [&'static str] {
        match self {
            Agent::Codex => &["codex"],
            Agent::Claude => &["claude", "worker", "reviewer"],
            Agent::Pi => &["pi"],
        }
    }

    /// The agent the `--kind` word `kind` starts ([`Agent::kinds`]); none for a word that names
    /// no agent. What a launch makes of none is its own (`Defaults::resolve_as`, `super::launch`).
    pub fn of_kind(kind: &str) -> Option<Agent> {
        Agent::ALL
            .into_iter()
            .find(|agent| agent.kinds().contains(&kind))
    }

    /// What starts its conversation in a launch record, before its id: `codex:` (also a Codex
    /// callback's address, before its thread), `pi:`, and nothing for Claude, whose id is kept
    /// bare.
    pub const fn prefix(self) -> &'static str {
        match self {
            Agent::Codex => "codex:",
            Agent::Claude => "",
            Agent::Pi => "pi:",
        }
    }

    /// The board's own model for it: what a launch starts it on where nothing names one.
    pub const fn board_model(self) -> &'static str {
        match self {
            Agent::Codex => CODEX_MODEL,
            Agent::Claude => CLAUDE_MODEL,
            Agent::Pi => PI_MODEL,
        }
    }

    /// The board's own effort for it: Codex's [`CODEX_EFFORT`]; none for the others, which keep
    /// their own.
    pub const fn board_effort(self) -> Option<&'static str> {
        match self {
            Agent::Codex => Some(CODEX_EFFORT),
            Agent::Claude | Agent::Pi => None,
        }
    }

    /// The smallest model it offers, as the board names it: the assessor's with none written.
    /// Claude's [`CLAUDE_SMALLEST`]; none where the board names none.
    pub const fn smallest(self) -> Option<&'static str> {
        match self {
            Agent::Claude => Some(CLAUDE_SMALLEST),
            Agent::Codex | Agent::Pi => None,
        }
    }

    /// Whether it is on where no switch (`[agents.launch.on]`) is written: every agent but Pi,
    /// whose switch written nowhere is `PI_UNWRITTEN`.
    pub const fn on_unwritten(self) -> bool {
        match self {
            Agent::Codex | Agent::Claude => true,
            Agent::Pi => false,
        }
    }

    /// Its place in [`Agent::ALL`], and in each per-agent array.
    pub const fn index(self) -> usize {
        self as usize
    }
}

impl fmt::Display for Agent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl<T> Index<Agent> for [T; Agent::COUNT] {
    type Output = T;

    fn index(&self, agent: Agent) -> &T {
        &self[agent.index()]
    }
}

impl<T> IndexMut<Agent> for [T; Agent::COUNT] {
    fn index_mut(&mut self, agent: Agent) -> &mut T {
        &mut self[agent.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch::defaults::{AGENTS, PI};

    #[test]
    fn each_agent_is_its_place_and_its_name_and_its_name_is_the_public_word() {
        for (at, agent) in Agent::ALL.into_iter().enumerate() {
            assert_eq!(agent.index(), at);
            assert_eq!(AGENTS[at], agent.name());
            assert_eq!(Agent::named(agent.name()), Some(agent));
            assert_eq!(agent.to_string(), agent.name());
        }
        assert_eq!(AGENTS, ["codex", "claude", "pi"]);
        assert_eq!(PI, Agent::Pi.name());
        assert_eq!(Agent::BOARDS, Agent::Codex);
        assert_eq!(Agent::COUNT, 3);
        for word in [
            "",
            "Codex",
            " pi",
            "pi ",
            "claude-code",
            "worker",
            "pi:",
            "gemini",
        ] {
            assert_eq!(Agent::named(word), None, "{word:?}");
        }
    }

    #[test]
    fn every_kind_word_starts_one_agent_and_its_name_starts_itself() {
        let mut words = Vec::new();
        for agent in Agent::ALL {
            assert_eq!(Agent::of_kind(agent.name()), Some(agent));
            for kind in agent.kinds() {
                assert_eq!(Agent::of_kind(kind), Some(agent), "{kind}");
                assert!(!words.contains(kind), "{kind} starts two agents");
                words.push(*kind);
            }
        }
        assert_eq!(words, ["codex", "claude", "worker", "reviewer", "pi"]);
        for word in ["orchestrator", "", "Claude", "codex:", "claude-code"] {
            assert_eq!(Agent::of_kind(word), None, "{word:?}");
        }
    }

    #[test]
    fn the_prefix_of_each_agent_is_its_records_and_only_claudes_is_none() {
        assert_eq!(Agent::Codex.prefix(), "codex:");
        assert_eq!(Agent::Pi.prefix(), "pi:");
        assert_eq!(Agent::Claude.prefix(), "");
        for agent in [Agent::Codex, Agent::Pi] {
            assert_eq!(agent.prefix(), format!("{}:", agent.name()));
        }
    }

    #[test]
    fn the_board_names_a_model_for_each_and_an_effort_and_a_smallest_for_one() {
        assert_eq!(
            Agent::ALL.map(Agent::board_model),
            [CODEX_MODEL, CLAUDE_MODEL, PI_MODEL]
        );
        assert_eq!(
            Agent::ALL.map(Agent::board_effort),
            [Some(CODEX_EFFORT), None, None]
        );
        assert_eq!(
            Agent::ALL.map(Agent::smallest),
            [None, Some(CLAUDE_SMALLEST), None]
        );
        assert_eq!(Agent::ALL.map(Agent::on_unwritten), [true, true, false]);
    }

    #[test]
    fn an_array_of_each_agent_is_indexed_by_the_agent_at_its_place() {
        let mut counts = [0usize; Agent::COUNT];
        counts[Agent::Pi] += 2;
        counts[Agent::Codex] += 1;
        assert_eq!(counts, [1, 0, 2]);
        assert_eq!(counts[Agent::Pi], counts[2]);
        assert_eq!(counts[Agent::Claude], 0);
    }
}
