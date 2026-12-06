use super::*;

/// Every write route the server answers: a save, the upload, an attempt's control and view, and
/// the agent focus.
fn routes() -> Vec<&'static str> {
    let mut routes = symphony::save::ROUTES.to_vec();
    routes.extend([
        symphony_api::UPLOAD_PATH,
        symphony_api::ATTEMPT_CONTROL_ROUTE,
        symphony_api::ATTEMPT_VIEW_ROUTE,
        symphony_api::AGENT_FOCUS_PATH,
        crate::codex_thread::ROUTE,
    ]);
    routes
}

#[test]
fn every_write_route_is_placed_and_native_session_controls_are_the_machines_alone() {
    for route in routes() {
        let placed = needs(route);
        assert_eq!(
            placed == Needs::Machine,
            matches!(
                route,
                symphony_api::AGENT_FOCUS_PATH | crate::codex_thread::ROUTE
            ),
            "{route}: {placed:?}"
        );
        // Every route the server answers as a write is one this table names.
        assert!(crate::write::methods(route).is_some(), "{route}");
    }
    assert_eq!(
        needs("/api/a-route-of-tomorrow"),
        Needs::Machine,
        "unplaced: the machine's"
    );
}

#[test]
fn deciding_speaking_to_agents_uploading_and_directing_attempts_need_what_the_rulings_say() {
    for route in [
        "/api/postpone",
        "/api/decision",
        "/api/task-priority",
        "/api/task-field",
        "/api/task-cancel",
        symphony_api::TASK_ACTION_ROUTE,
        symphony::save::WORKFLOW_APPLY,
        symphony_api::SETTING_WRITE_PATH,
    ] {
        assert_eq!(needs(route), Needs::Powers(&[Power::Decide]), "{route}");
    }
    for route in [
        "/api/ask",
        "/api/ask-reply",
        "/api/quick-chat",
        symphony_api::TASK_PASS_ROUTE,
        symphony_api::DOCUMENT_PASS_ROUTE,
        symphony_api::HELD_TASK_PASS_ROUTE,
    ] {
        assert_eq!(
            needs(route),
            Needs::Powers(&[Power::Speak, Power::DirectAgents]),
            "{route}"
        );
    }
    // A task's message, a document's comment and a card's message are speaking alone: the board
    // holds them when their writer may not direct agents. Filing a task is speaking alone too: it
    // is filed in `concept` and starts no agent, and held for people where its filer may not
    // direct agents.
    for route in [
        "/api/task-message",
        "/api/comment",
        "/api/message",
        "/api/quick-task",
        symphony_api::UPLOAD_PATH,
    ] {
        assert_eq!(needs(route), Needs::Powers(&[Power::Speak]), "{route}");
    }
    // A hand-over needs only being on the board: the board refuses one by a non-member.
    for route in [
        symphony_api::PROFILE_PATH,
        symphony_api::TASK_HAND_ROUTE,
        symphony_api::CARD_HAND_ROUTE,
    ] {
        assert_eq!(needs(route), Needs::Powers(&[]), "{route}");
    }
    for route in [
        symphony_api::ATTEMPT_CONTROL_ROUTE,
        symphony_api::ATTEMPT_VIEW_ROUTE,
    ] {
        assert_eq!(
            needs(route),
            Needs::Powers(&[Power::Decide, Power::DirectAgents]),
            "{route}"
        );
    }
}

#[test]
fn a_refusal_names_the_person_and_the_first_power_they_lack() {
    let speaks = Powers::of([Power::Speak]);
    assert_eq!(
        refused("ana", &speaks, needs(symphony_api::UPLOAD_PATH)),
        None
    );
    assert_eq!(
        refused("ana", &speaks, needs("/api/decision")).as_deref(),
        Some("Forbidden: ana may not decide on this board")
    );
    for route in ["/api/task-message", "/api/comment", "/api/message"] {
        assert_eq!(
            refused("ana", &speaks, needs(route)),
            None,
            "{route}: her words are held"
        );
    }
    assert_eq!(
        refused("ana", &speaks, needs("/api/quick-task")),
        None,
        "she files a task"
    );
    assert_eq!(
        refused("ana", &Powers::of([Power::Read]), needs("/api/quick-task")).as_deref(),
        Some("Forbidden: ana may not speak on this board")
    );
    for route in [
        "/api/ask",
        "/api/quick-chat",
        symphony_api::TASK_PASS_ROUTE,
        symphony_api::DOCUMENT_PASS_ROUTE,
    ] {
        assert_eq!(
            refused("ana", &speaks, needs(route)).as_deref(),
            Some("Forbidden: ana may not direct agents on this board"),
            "{route}"
        );
    }
    assert_eq!(
        refused("ana", &Powers::default(), needs("/api/comment")).as_deref(),
        Some("Forbidden: ana may not speak on this board")
    );
    let decides = Powers::of([Power::Decide]);
    assert_eq!(refused("ana", &decides, needs("/api/task-priority")), None);
    assert_eq!(
        refused("ana", &decides, needs(symphony_api::ATTEMPT_CONTROL_ROUTE)).as_deref(),
        Some("Forbidden: ana may not direct agents on this board")
    );
    assert_eq!(
        refused("ana", &Powers::all(), Needs::Machine).as_deref(),
        Some("Forbidden: this route answers the person at this machine alone")
    );
    // Holding every power, as the person at the machine does, every placed route passes.
    for route in routes() {
        if needs(route) != Needs::Machine {
            assert_eq!(
                refused("owner", &Powers::all(), needs(route)),
                None,
                "{route}"
            );
        }
    }
}

/// A board naming ana (speak and direct agents), bo (speak), cy (direct agents), di (speak, and
/// direct agents by the group leads) and ed (every power).
fn people() -> symphony_board::people::People {
    use symphony_board::people::{Group, Member, People};
    let member = |name: &str, groups: &[&str], powers: &[Power]| Member {
        name: name.into(),
        groups: groups.iter().map(|group| group.to_string()).collect(),
        powers: powers.to_vec(),
        revision: 0,
    };
    People {
        members: vec![
            member("ana", &[], &[Power::Speak, Power::DirectAgents]),
            member("bo", &[], &[Power::Speak]),
            member("cy", &[], &[Power::DirectAgents]),
            member("di", &["leads"], &[Power::Speak]),
            member("ed", &[], &Power::ALL),
        ],
        groups: vec![Group {
            name: "leads".into(),
            powers: vec![Power::DirectAgents],
            revision: 0,
        }],
        revision: 1,
    }
}

/// The names of [`people`], the person at the machine's word and a name the board holds no person
/// by, that `may` holds for.
fn those_who(may: fn(&symphony_board::people::People, &str) -> bool) -> Vec<&'static str> {
    let people = people();
    ["ana", "bo", "cy", "di", "ed", "owner", "zed"]
        .into_iter()
        .filter(|name| may(&people, name))
        .collect()
}

/// Who may pass a held message on, by what the pass route needs: speak and direct agents, their
/// own or a group's; a name the board holds no person by never may.
#[test]
fn one_may_pass_a_held_message_holding_speak_and_direct_agents_by_themselves_or_a_group() {
    assert_eq!(those_who(may_pass), ["ana", "di", "ed"]);
}

/// A person a board named, `name`, as a gate admits them.
fn named(name: &str) -> Writer {
    use symphony_plugin::execution::{Principal, PrincipalKind};
    use symphony_plugin::{Actor, Sender};
    let principal = Principal::new(
        PrincipalKind::Human,
        "test-host".into(),
        format!("u-{name}"),
    );
    Writer::Named(Actor::new(Sender::new(name, name, Vec::new()), principal))
}

/// Who may ask about a document and follow an ask up, by what the ask needs: speak and direct
/// agents, their own or a group's. Speaking alone, or directing agents alone, is not asking, and a
/// name the board holds no person by never may. The follow-up needs what the ask does, so one
/// word says both.
#[test]
fn one_may_ask_and_follow_up_holding_speak_and_direct_agents_by_themselves_or_a_group() {
    let may_ask = |people: &symphony_board::people::People, name: &str| {
        named(name).may("/api/ask", || Ok::<_, ()>(people.clone()))
    };
    assert_eq!(those_who(may_ask), ["ana", "di", "ed"]);
    assert_eq!(needs("/api/ask-reply"), needs("/api/ask"));
}

/// What a write's control is drawn by is what the write answers: the person at the machine may
/// write anything, the board unread; a hosted visitor and a request no gate marked nothing, the
/// board unread; a person a board named what their powers give them, and nothing where the
/// board's people cannot be read, as the write is then refused.
#[test]
fn a_writer_may_write_where_its_write_is_answered() {
    let unread = || -> Result<symphony_board::people::People, ()> {
        panic!("the board's people are read for a person a board named alone")
    };
    let machine = Writer::Machine(symphony_board::workflow::local_actor());
    for route in [
        "/api/ask",
        "/api/quick-task",
        symphony_api::PEOPLE_CHANGE_PATH,
        "/api/elsewhere",
    ] {
        assert!(machine.may(route, unread), "{route}");
        assert!(!Writer::Hosted.may(route, unread), "{route}");
        assert!(!Writer::Unmarked.may(route, unread), "{route}");
    }
    let board = || Ok::<_, ()>(people());
    assert!(named("ana").may("/api/ask", board));
    assert!(!named("bo").may("/api/ask", board), "speak alone");
    assert!(named("bo").may("/api/comment", board));
    assert!(
        !named("ana").may("/api/elsewhere", board),
        "the machine's alone"
    );
    assert!(
        !named("zed").may("/api/comment", board),
        "no person by that name"
    );
    assert!(
        !named("ana").may("/api/ask", || Err(())),
        "the board's people unread"
    );
}

/// Whether one may write each of several routes, in their order, is whether they may write it
/// alone, the board's people read once for them all, and never for one whose writes need no board:
/// the `+` sheet's task for one who may speak, its chat for one who may direct agents as well.
#[test]
fn a_writer_may_write_each_route_as_they_may_write_it_the_board_read_once() {
    let reads = std::cell::Cell::new(0);
    let board = || {
        reads.set(reads.get() + 1);
        Ok::<_, ()>(people())
    };
    let quick = ["/api/quick-task", "/api/quick-chat"];
    assert_eq!(named("ana").may_each(quick, board), [true, true]);
    assert_eq!(
        named("bo").may_each(quick, board),
        [true, false],
        "speak alone"
    );
    assert_eq!(
        named("cy").may_each(quick, board),
        [false, false],
        "direct agents alone"
    );
    assert_eq!(
        named("di").may_each(quick, board),
        [true, true],
        "by a group"
    );
    assert_eq!(
        named("zed").may_each(quick, board),
        [false, false],
        "nobody"
    );
    assert_eq!(named("bo").may_each([], board), [false; 0]);
    assert_eq!(reads.get(), 6, "once a call");
    for (name, may) in [("ana", true), ("bo", true), ("cy", false)] {
        assert_eq!(named(name).may("/api/quick-task", board), may, "{name}");
    }
    let unread = || -> Result<symphony_board::people::People, ()> {
        panic!("the board's people are read for a person a board named alone")
    };
    let machine = Writer::Machine(symphony_board::workflow::local_actor());
    assert_eq!(machine.may_each(quick, unread), [true, true]);
    assert_eq!(Writer::Hosted.may_each(quick, unread), [false, false]);
    assert_eq!(Writer::Unmarked.may_each(quick, unread), [false, false]);
    assert_eq!(
        named("ana").may_each(quick, || Err(())),
        [false, false],
        "the board's people unread"
    );
}

/// The mark a gate put on a request is who asks it, and a request with none is no one's.
#[test]
fn a_writer_is_who_the_gate_marked() {
    let mut extensions = axum::http::Extensions::new();
    assert!(matches!(Writer::of(&extensions), Writer::Unmarked));
    let ana = match named("ana") {
        Writer::Named(actor) => actor,
        _ => unreachable!(),
    };
    extensions.insert(crate::front::Admitted::Named {
        actor: ana,
        origin: None,
    });
    assert!(matches!(Writer::of(&extensions), Writer::Named(actor) if actor.name() == "ana"));
    let local = symphony_board::workflow::local_actor();
    extensions.insert(crate::front::Admitted::Machine(local));
    assert!(matches!(Writer::of(&extensions), Writer::Machine(_)));
}
