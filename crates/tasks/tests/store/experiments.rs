//! The board's experiments (`symphony_board::experiment`, `Store::open_new_experiment`,
//! `Store::read_experiment`, `Store::end_experiment`): one open at a time, from a task on the
//! board; each top-level task filed while it is open put in an arm by its slug, a trial task's
//! brief gaining the trial's lines, in the filing's one round trip, as on a board with none open
//! or without the step; a read due at each set point, which names a winner by the figures, runs
//! on, or ends at the ceiling, writes what it kept and tells the orchestrator once, with nobody
//! asked.

use crate::common::{Fixture, HOST, NOW, Seed, counted, database, held_flow, refused};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::Path;
use symphony_board::experiment::{
    CONTROL, End, Experiment, LINE, LINES_HEAD, Measure, Settings, TRIAL, Trial, arm_of, briefed,
    top_level,
};
use symphony_board::held::AskedTask;
use symphony_board::live::Live;
use symphony_board::people::Power;
use symphony_board::schema::{ADDED, EXPERIMENTS};
use symphony_board::workflow::Host;
use symphony_board::{NewTask, Opening, Schema, Store};

/// The task a dream's finding came from, which every experiment here is opened from.
const FROM: &str = "dream/night-1";

/// A board with an orchestrator holding [`FROM`] and a worker that executes what lands.
struct Board {
    f: Fixture,
    orch: String,
    worker: String,
}

fn board() -> Board {
    let f = Fixture::new(Seed::default());
    let orch = f.session("orchestrator");
    let worker = f.session("worker");
    f.task(FROM);
    f.store.take_role(FROM, &orch, "orchestrator").unwrap();
    Board { f, orch, worker }
}

/// Read every 20 landed tasks, a winner at 95 %, the ceiling at 60.
fn quick() -> Settings {
    Settings {
        on: true,
        confidence: 0.95,
        read_every: 20,
        ceiling: 60,
    }
}

impl Board {
    /// The experiment `name` opened now from [`FROM`] by the orchestrator, judged by `measure`,
    /// its trial `models` (ROLE=MODEL) and `lines`, keeping `at_ceiling` at the ceiling.
    fn experiment(&self, name: &str, measure: Measure, models: &[&str], lines: &str) -> Experiment {
        let models: Vec<String> = models.iter().map(|m| m.to_string()).collect();
        Experiment {
            name: name.into(),
            opened: self.f.now(),
            by: self.orch.clone(),
            from: FROM.into(),
            measure,
            guard: measure.guard(),
            trial: Trial::of(&models, lines).unwrap(),
            keep_at_ceiling: CONTROL.into(),
            settings: quick(),
            readings: Vec::new(),
            ended: None,
        }
    }

    fn open(&self, experiment: &Experiment) {
        self.f.store.open_new_experiment(experiment).unwrap();
    }

    /// `slug` filed now by the orchestrator, claimed by the worker and landed `hours` later.
    fn land(&self, slug: &str, hours: f64) {
        let store = &self.f.store;
        store
            .create(&NewTask::new(slug, "A change", &self.orch))
            .unwrap();
        store.claim(slug, &self.worker).unwrap();
        self.f.advance(hours * 3600.0);
        store
            .landed(
                slug,
                &self.worker,
                "landed on main",
                false,
                &["in_progress"],
            )
            .unwrap();
    }

    /// `count` tasks landed, alternating control and trial, a control one landing after
    /// `control(i)` hours and a trial one after `trial(i)`, `i` counting each arm's from 0, each
    /// one's slug the next of `work/PREFIX-N` that the arm's hash puts there; then the read that
    /// is due, if one is.
    fn land_arms(
        &self,
        prefix: &str,
        count: usize,
        control: impl Fn(usize) -> f64,
        trial: impl Fn(usize) -> f64,
    ) {
        let mut next = 0;
        let mut slug_in = |arm: &str| loop {
            let slug = format!("work/{prefix}-{next}");
            next += 1;
            if arm_of(&slug) == arm {
                return slug;
            }
        };
        for i in 0..count {
            let (arm, hours) = if i % 2 == 0 {
                (CONTROL, control(i / 2))
            } else {
                (TRIAL, trial(i / 2))
            };
            self.land(&slug_in(arm), hours);
        }
    }

    fn read(&self) -> Option<symphony_board::ExperimentRead> {
        self.f
            .store
            .read_experiment(&self.orch, Path::new(""))
            .unwrap()
    }

    /// What the board told the orchestrator of [`FROM`] on its thread.
    fn told(&self) -> Vec<String> {
        (self.f.store.thread(FROM).unwrap().into_iter())
            .filter(|m| m.sender == "board" && m.recipient.as_deref() == Some("@orchestrator"))
            .map(|m| m.text)
            .collect()
    }
}

/// The first `work/PREFIX-N` slug whose SHA-256 begins with the byte `first`.
fn slug_at(prefix: &str, first: u8) -> String {
    (0..)
        .map(|n| format!("work/{prefix}-{n}"))
        .find(|slug| Sha256::digest(slug.as_bytes())[0] == first)
        .unwrap()
}

/// Lead hours that differ a little from one task to the next, the same way in either arm.
fn spread(base: f64) -> impl Fn(usize) -> f64 {
    move |i| base * [1.0, 1.3, 0.8, 1.1, 0.9][i % 5]
}

#[test]
fn an_experiment_opens_from_a_task_on_the_board_and_one_is_open_at_a_time() {
    let b = board();
    assert_eq!(b.f.store.experiments().unwrap(), []);
    assert_eq!(b.f.store.open_experiment().unwrap(), None);
    let mut nowhere = b.experiment("reviewer-sonnet", Measure::Cost, &["reviewer=sonnet"], "");
    nowhere.from = "dream/never-filed".into();
    assert_eq!(
        refused(b.f.store.open_new_experiment(&nowhere)),
        "no task 'dream/never-filed' to open it from: --from names the task whose finding it tries"
    );
    assert_eq!(b.f.store.experiments().unwrap(), [], "nothing was written");
    let first = b.experiment("reviewer-sonnet", Measure::Cost, &["reviewer=sonnet"], "");
    b.open(&first);
    assert_eq!(b.f.store.open_experiment().unwrap(), Some(first.clone()));
    assert_eq!(b.f.store.experiment("reviewer-sonnet").unwrap(), first);
    let second = b.experiment("shorter-briefs", Measure::Lead, &[], "Say less.");
    assert_eq!(
        refused(b.f.store.open_new_experiment(&second)),
        "the experiment reviewer-sonnet is open, and one is open at a time: nothing was opened"
    );
    assert_eq!(
        refused(b.f.store.experiment("shorter-briefs")),
        "no experiment is named 'shorter-briefs'"
    );
    // Ended, its name stays its own, and the next one opens.
    b.f.store
        .end_experiment("reviewer-sonnet", &b.orch, "the dream was wrong")
        .unwrap();
    b.f.advance(60.0);
    let again = b.experiment("reviewer-sonnet", Measure::Lead, &["reviewer=haiku"], "");
    assert_eq!(
        refused(b.f.store.open_new_experiment(&again)),
        "an experiment was named 'reviewer-sonnet' before: name this one otherwise"
    );
    let second = b.experiment("shorter-briefs", Measure::Lead, &[], "Say less.");
    b.open(&second);
    let names: Vec<String> = (b.f.store.experiments().unwrap().into_iter())
        .map(|e| e.name)
        .collect();
    assert_eq!(names, ["shorter-briefs", "reviewer-sonnet"], "newest first");
    assert_eq!(
        b.f.store.open_experiment().unwrap().map(|e| e.name),
        Some("shorter-briefs".into())
    );
}

#[test]
fn a_task_filed_while_one_is_open_takes_the_arm_its_slug_gives_and_a_trial_brief_its_lines() {
    let b = board();
    let store = &b.f.store;
    // Before one opens, a task takes no arm, and one is given by hand.
    assert_eq!(
        store
            .create(&NewTask::new("work/before", "Before", &b.orch))
            .unwrap()
            .arm(),
        None
    );
    let by_hand = store
        .create_in_arm(&NewTask::new("work/by-hand", "By hand", &b.orch), "faster")
        .unwrap();
    assert_eq!(
        (by_hand.arm(), by_hand.experiment()),
        (Some("faster"), None)
    );
    let open = b.experiment(
        "plainer-briefs",
        Measure::Lead,
        &[],
        "Write the brief plainly.",
    );
    b.open(&open);
    let mut arms = Vec::new();
    for i in 0..24 {
        let slug = format!("work/filed-{i}");
        let new = NewTask {
            body: "Do the thing.".into(),
            ..NewTask::new(&slug, "Filed", &b.orch)
        };
        let task = store.create(&new).unwrap();
        assert_eq!(task.arm(), Some(arm_of(&slug)), "{slug}");
        assert_eq!(task.experiment(), Some("plainer-briefs"), "{slug}");
        if arm_of(&slug) == TRIAL {
            assert_eq!(
                task.body,
                format!(
                    "Do the thing.\n\n{LINES_HEAD} plainer-briefs.**\nWrite the brief plainly."
                )
            );
        } else {
            assert_eq!(task.body, "Do the thing.", "a control brief is as filed");
        }
        assert_eq!(store.get(&slug).unwrap(), task, "as written");
        arms.push(arm_of(&slug));
    }
    assert!(arms.contains(&CONTROL) && arms.contains(&TRIAL), "{arms:?}");
    // A subtask, the board's own work and a dream's take none.
    let sub = store
        .create(&NewTask {
            parent: Some("work/filed-0".into()),
            ..NewTask::new("work/filed-0/part", "Part", &b.orch)
        })
        .unwrap();
    for slug in [
        "generated/outputs-at-abc123",
        "docs/owner-save-700",
        "dream/night-2",
        "refactor-review/week-50",
    ] {
        let task = store
            .create(&NewTask::new(slug, "Board's", &b.orch))
            .unwrap();
        assert_eq!((task.arm(), task.experiment()), (None, None), "{slug}");
    }
    assert_eq!((sub.arm(), sub.experiment()), (None, None));
    // Nor an owner's task, filed with a receipt, whatever its slug.
    let owner = store
        .persist_owner_task(&NewTask::new("work/owner-asked", "Asked", "owner"), "r-1")
        .unwrap();
    assert_eq!((owner.arm(), owner.experiment()), (None, None));
    // Nor a held task passed on, a person's quick task as that one is, held with a receipt or
    // without, on a slug the trial would take, so an arm given would show in its brief too.
    store
        .add_person("ana", &[], &[Power::Speak], &b.orch)
        .unwrap();
    let ana = b.f.other().for_person("ana");
    for (i, receipt) in [None, Some("r-2")].into_iter().enumerate() {
        let slug = (0..)
            .map(|n| format!("work/held-{i}-{n}"))
            .find(|slug| arm_of(slug) == TRIAL)
            .unwrap();
        let asked = AskedTask {
            title: format!("Held {i}"),
            body: "Asked for.".into(),
            priority: 2,
            links: Vec::new(),
            slug: Some(slug.clone()),
        };
        let held = ana.hold_task("ana", &asked, receipt).unwrap();
        let passed = store.pass_task(held.id, "owner").unwrap();
        assert_eq!(passed.slug, slug);
        assert_eq!(
            (passed.arm(), passed.experiment(), passed.body.as_str()),
            (None, None, "Asked for."),
            "held with {receipt:?}"
        );
    }
    // No arm by hand while it is open, whatever the task.
    for slug in ["work/hand-again", "dream/night-3"] {
        assert_eq!(
            refused(store.create_in_arm(&NewTask::new(slug, "Hand", &b.orch), "faster")),
            "the experiment plainer-briefs is open, so the board gives each task its arm: --arm \
             is refused while it is",
            "{slug}"
        );
        assert!(store.get(slug).is_err(), "{slug} was not filed");
    }
    // Ended, a task filed takes none again, and an arm by hand is taken.
    store
        .end_experiment("plainer-briefs", &b.orch, "enough")
        .unwrap();
    let after = store
        .create(&NewTask::new("work/after", "After", &b.orch))
        .unwrap();
    assert_eq!((after.arm(), after.experiment()), (None, None));
    let by_hand = store
        .create_in_arm(&NewTask::new("work/hand-after", "After", &b.orch), "faster")
        .unwrap();
    assert_eq!(by_hand.arm(), Some("faster"));
}

#[test]
fn a_filing_is_one_round_trip_with_an_experiment_open_or_none_and_its_arm_is_its_slugs() {
    let b = board();
    let store = &b.f.store;
    let filed = |slug: &str, body: &str| {
        let new = NewTask {
            body: body.into(),
            ..NewTask::new(slug, "Filed", &b.orch)
        };
        counted(store, || store.create(&new).unwrap())
    };
    let (requests, before) = filed("work/none-open", "Do it.");
    assert_eq!(
        (requests, before.arm(), before.body.as_str()),
        (1, None, "Do it.")
    );
    let open = b.experiment("plainer-briefs", Measure::Lead, &[], "Write it plainly.");
    b.open(&open);
    // The arm is the first bit of the slug's hash, as `arm_of` reads it, at each edge of the bit:
    // a first byte of 0x7f is the last control's and 0x80 the first trial's.
    for first in [0x00, 0x7f, 0x80, 0xff] {
        let slug = slug_at("edge", first);
        let (requests, task) = filed(&slug, "Do it.");
        let arm = if first < 0x80 { CONTROL } else { TRIAL };
        assert_eq!(arm_of(&slug), arm, "{slug}");
        assert_eq!(
            (requests, task.arm(), task.experiment()),
            (1, Some(arm), Some("plainer-briefs")),
            "{slug}"
        );
        let brief = match arm {
            TRIAL => briefed("Do it.", &open),
            _ => "Do it.".into(),
        };
        assert_eq!(task.body, brief, "{slug}");
    }
    for i in 0..48 {
        let slug = format!("tools/arm-{i}");
        let (requests, task) = filed(&slug, "");
        assert_eq!((requests, task.arm()), (1, Some(arm_of(&slug))), "{slug}");
    }
    // A trial brief is the body as filed, up to its trailing whitespace whatever it is, then the
    // lines: as `briefed` makes it, the body sent once.
    let mut trials = (0..)
        .map(|n| format!("work/brief-{n}"))
        .filter(|s| arm_of(s) == TRIAL);
    for body in [
        "Do the thing.",
        "",
        " \n\t ",
        "Do it.\n\n",
        "Do it.\r\n",
        "  Indented, kept.  ",
        "Ünïcödé, 😀 and 漢字\n",
        "Ends in an ideographic space\u{3000}\u{a0}\u{2003}",
        "\u{3000}",
        "100 % of it, %s and $board$ and 'quoted'",
    ] {
        let slug = trials.next().unwrap();
        let (requests, task) = filed(&slug, body);
        assert_eq!(
            (requests, task.body.as_str()),
            (1, briefed(body, &open).as_str()),
            "{body:?}"
        );
        assert_eq!(store.get(&slug).unwrap(), task, "as written");
    }
    let control = (0..)
        .map(|n| format!("work/kept-{n}"))
        .find(|s| arm_of(s) == CONTROL)
        .unwrap();
    let (requests, task) = filed(&control, "As filed.\n");
    assert_eq!((requests, task.body.as_str()), (1, "As filed.\n"));
    // A subtask, a slug left out and an owner's task take none, in the one round trip they took.
    let (requests, sub) = counted(store, || {
        store
            .create(&NewTask {
                parent: Some(control.clone()),
                ..NewTask::new(&format!("{control}/part"), "Part", &b.orch)
            })
            .unwrap()
    });
    assert_eq!((requests, sub.arm()), (1, None));
    let (requests, dream) = filed("dream/night-9", "A dream.");
    assert_eq!(
        (requests, dream.arm(), dream.body.as_str()),
        (1, None, "A dream.")
    );
    let (requests, owner) = counted(store, || {
        store
            .persist_owner_task(&NewTask::new("work/owner-9", "Asked", "owner"), "r-9")
            .unwrap()
    });
    assert_eq!((requests, owner.arm()), (1, None));
    // An arm by hand is refused in the same round trip, nothing filed.
    let (requests, why) = counted(store, || {
        refused(store.create_in_arm(&NewTask::new("work/hand-9", "Hand", &b.orch), "faster"))
    });
    assert_eq!(requests, 1, "{why}");
    assert!(store.get("work/hand-9").is_err());
    // A trial that changes only a model leaves a trial brief as filed.
    store
        .end_experiment("plainer-briefs", &b.orch, "enough")
        .unwrap();
    let (requests, after) = filed("work/ended", "Do it.");
    assert_eq!((requests, after.arm()), (1, None));
    let model = b.experiment("reviewer-sonnet", Measure::Cost, &["reviewer=sonnet"], "");
    b.open(&model);
    let trial = slug_at("model", 0x80);
    let (requests, task) = filed(&trial, "Do it.\n");
    assert_eq!(
        (requests, task.arm(), task.body.as_str()),
        (1, Some(TRIAL), "Do it.\n")
    );
}

#[test]
fn under_a_custom_workflow_a_filing_takes_its_arm_where_it_is_filed_again_at_the_initial_pair() {
    // Active before the first task, which it would hold at a pair it does not declare.
    let f = Fixture::new(Seed::default());
    let (orch, worker) = (f.session("orchestrator"), f.session("worker"));
    f.store
        .activate_workflow(&held_flow(), &Host::local())
        .unwrap();
    f.task(FROM);
    let b = Board { f, orch, worker };
    let store = &b.f.store;
    let open = b.experiment("plainer-briefs", Measure::Lead, &[], "Write it plainly.");
    b.open(&open);
    for first in [0x7f, 0x80] {
        let slug = slug_at("flow", first);
        let new = NewTask {
            body: "Do it.".into(),
            ..NewTask::new(&slug, "Flow", &b.orch)
        };
        let task = store.create(&new).unwrap();
        let brief = match arm_of(&slug) {
            TRIAL => briefed("Do it.", &open),
            _ => "Do it.".into(),
        };
        assert_eq!(
            (task.arm(), task.experiment(), task.body.as_str()),
            (Some(arm_of(&slug)), Some("plainer-briefs"), brief.as_str()),
            "{slug}"
        );
        assert!(
            store.workflow_position(&slug).unwrap().is_some(),
            "{slug} placed at the workflow's initial pair"
        );
    }
    assert_eq!(
        refused(store.create_in_arm(&NewTask::new("work/flow-hand", "Hand", &b.orch), "faster")),
        "the experiment plainer-briefs is open, so the board gives each task its arm: --arm is \
         refused while it is"
    );
}

#[test]
fn a_read_is_due_at_each_set_point_and_names_the_winner_its_figures_show() {
    let b = board();
    b.open(&b.experiment("reviewer-sonnet", Measure::Lead, &["reviewer=sonnet"], ""));
    assert_eq!(b.read(), None, "nothing landed: no read is due");
    // The trial lands its tasks in a fifth of the time.
    b.land_arms("fast", 18, spread(10.0), spread(2.0));
    assert_eq!(b.f.store.landed_in("reviewer-sonnet").unwrap(), 18);
    assert_eq!(b.read(), None, "18 landed: the first set point is 20");
    b.land_arms("more", 2, spread(10.0), spread(2.0));
    let read = b.read().expect("20 landed: a read is due");
    let reading = read.experiment.readings.last().unwrap();
    assert_eq!(reading.landed, 20);
    assert_eq!(
        (reading.measure.control.n, reading.measure.trial.n),
        (10, 10)
    );
    assert!(reading.measure.trial.mean < reading.measure.control.mean);
    assert_eq!(
        (reading.kept.as_deref(), reading.end),
        (Some(TRIAL), Some(End::Winner))
    );
    let ended = read.experiment.ended.clone().expect("a winner ends it");
    assert_eq!(
        (ended.kept.as_str(), ended.end, ended.by.as_str()),
        (TRIAL, End::Winner, b.orch.as_str())
    );
    assert_eq!(
        b.f.store.experiment("reviewer-sonnet").unwrap(),
        read.experiment,
        "as written"
    );
    assert_eq!(b.f.store.open_experiment().unwrap(), None);
    // What it kept is every task's now: the reviewer's model in the board's store.
    let entries = b.f.store.stored_entries().unwrap();
    let model = entries
        .iter()
        .find(|e| e.key == "agents.models.reviewer")
        .unwrap();
    assert_eq!(model.value, Some(json!("sonnet")));
    assert!(
        read.said[0].starts_with("experiment reviewer-sonnet: 20 landed; lead: control 10 at 10."),
        "{:?}",
        read.said
    );
    assert!(
        read.said[0].contains(" h, trial 10 at 2."),
        "{:?}",
        read.said
    );
    assert!(
        read.said[0]
            .contains("; sent-back: control 10 at 0 % sent back, trial 10 at 0 % sent back, Λ -;"),
        "{:?}",
        read.said
    );
    assert!(read.said.iter().any(|line| line.starts_with(
        "the reviewer runs on sonnet for every task now: [agents.models] reviewer in the board's store"
    )), "{:?}", read.said);
    // The orchestrator of the task it came from is told once; nobody is asked.
    let told = b.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].starts_with("Experiment reviewer-sonnet ended: trial kept, "),
        "{told:?}"
    );
    assert!(told[0].contains("(20 landed tasks)"), "{told:?}");
    assert!(
        told[0].contains("The reviewer runs on sonnet for every task now"),
        "{told:?}"
    );
    assert_eq!(b.f.store.asks(None).unwrap(), [], "nobody is asked");
    // Ended, nothing more is read, nor said.
    b.land_arms("late", 20, spread(10.0), spread(2.0));
    assert_eq!(b.read(), None);
    assert_eq!(b.told(), told);
}

#[test]
fn alike_arms_run_on_at_each_set_point_and_the_ceiling_keeps_the_arm_named_at_opening() {
    let b = board();
    let mut alike = b.experiment(
        "plainer-briefs",
        Measure::Lead,
        &[],
        "Write the brief plainly.",
    );
    alike.keep_at_ceiling = TRIAL.into();
    b.open(&alike);
    b.land_arms("first", 20, spread(5.0), spread(5.0));
    let first = b.read().expect("a read at 20");
    let reading = first.experiment.readings.last().unwrap();
    assert_eq!(
        (reading.landed, reading.kept.as_deref(), reading.end),
        (20, None, None)
    );
    assert!(first.experiment.open(), "it runs on");
    assert_eq!(
        first.said.len(),
        1,
        "a reading that runs on says itself alone"
    );
    assert!(
        first.said[0].ends_with("runs on (Λ 20 names a winner at 95 %)"),
        "{:?}",
        first.said
    );
    assert_eq!(b.read(), None, "read once at a set point");
    b.land_arms("second", 20, spread(5.0), spread(5.0));
    let second = b.read().expect("a read at 40");
    assert_eq!(second.experiment.readings.len(), 2);
    assert!(second.experiment.open());
    assert_eq!(
        b.told(),
        Vec::<String>::new(),
        "nothing is said while it runs on"
    );
    b.land_arms("third", 20, spread(5.0), spread(5.0));
    let third = b.read().expect("a read at 60, the ceiling");
    let reading = third.experiment.readings.last().unwrap();
    assert_eq!(
        (reading.landed, reading.kept.as_deref(), reading.end),
        (60, Some(TRIAL), Some(End::Ceiling))
    );
    assert_eq!(third.experiment.readings.len(), 3);
    // Lines kept are a committed change: the orchestrator is told to file it.
    assert!(
        third
            .said
            .iter()
            .any(|line| line.starts_with("its trial lines are a committed change")),
        "{:?}",
        third.said
    );
    let told = b.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].ends_with(". Its trial lines are a committed change: file them as a task into the template that carries them."), "{told:?}");
    assert!(told[0].starts_with("Experiment plainer-briefs ended: trial kept, the ceiling came with no difference seen (60 landed tasks)"), "{told:?}");
    assert_eq!(b.f.store.stored_entries().unwrap(), [], "no model changed");
}

#[test]
fn an_experiment_ended_by_hand_keeps_control_says_why_and_tells_the_orchestrator() {
    let b = board();
    b.open(&b.experiment("reviewer-sonnet", Measure::Cost, &["reviewer=sonnet"], ""));
    assert_eq!(
        refused(b.f.store.end_experiment("reviewer-sonnet", &b.orch, "  ")),
        "an experiment ended by hand says why: --why TEXT"
    );
    assert_eq!(
        refused(b.f.store.end_experiment("no-such", &b.orch, "why")),
        "no experiment is named 'no-such'"
    );
    let ended =
        b.f.store
            .end_experiment("reviewer-sonnet", &b.orch, "the owner wants it back")
            .unwrap();
    let record = ended.experiment.ended.clone().unwrap();
    assert_eq!(
        (record.kept.as_str(), record.end, record.why.as_str()),
        (CONTROL, End::ByHand, "the owner wants it back")
    );
    assert!(ended.experiment.readings.is_empty());
    assert_eq!(
        b.f.store.experiment("reviewer-sonnet").unwrap(),
        ended.experiment
    );
    assert_eq!(
        refused(
            b.f.store
                .end_experiment("reviewer-sonnet", &b.orch, "again")
        ),
        "the experiment reviewer-sonnet has ended already"
    );
    let told = b.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].starts_with("Experiment reviewer-sonnet ended: control kept, ended by hand"),
        "{told:?}"
    );
    assert!(
        told[0].contains("Why: the owner wants it back."),
        "{told:?}"
    );
    assert!(
        told[0].ends_with("Nothing changes for the tasks that follow."),
        "{told:?}"
    );
    assert_eq!(
        b.f.store.stored_entries().unwrap(),
        [],
        "control kept: nothing written"
    );
}

/// A board made by a build of the contract before the step, which this build meets when it may
/// not move the board: it has no experiment, files every task on no arm, and refuses an opening
/// before anything is sent.
#[test]
fn a_board_without_the_step_has_no_experiment_and_refuses_one() {
    let db = database();
    let step = ADDED.iter().position(|step| *step == EXPERIMENTS).unwrap();
    let step = i64::try_from(step).unwrap();
    let open = |how: &Opening| {
        Store::opening_on(
            db.another(),
            Box::new(|| NOW),
            Box::new(|_| false),
            HOST,
            how,
        )
        .unwrap()
    };
    let writer = open(&Opening::write().at(Schema::of_this_contract(step)));
    let orch = writer
        .register(&symphony_board::NewSession::new("orchestrator"))
        .unwrap()
        .row
        .handle;
    writer
        .create(&NewTask::new(FROM, "A dream", &orch))
        .unwrap();
    let reader = open(&Opening::read());
    assert_eq!(reader.additions().unwrap(), step, "nothing moved the board");
    for store in [&writer, &reader] {
        assert_eq!(store.experiments().unwrap(), []);
        assert_eq!(store.open_experiment().unwrap(), None);
        assert_eq!(store.read_experiment(&orch, Path::new("")).unwrap(), None);
    }
    // Filed in one round trip, by the build before the step and by this one, which may not move
    // the board (a project's live board before its `just tasks migrate`, its repository
    // committing no board source): the open experiment is read only where its table is, and an
    // arm by hand is taken, as no experiment can be open there.
    let common = std::env::temp_dir().join(format!(
        "experiments-{}-{}",
        std::process::id(),
        db.database()
    ));
    std::fs::create_dir_all(&common).unwrap();
    let live = Live {
        project: "fixture".into(),
        common: common.clone(),
    };
    let this = open(&Opening::write().live(Some(live)));
    for (store, which) in [(&writer, "before"), (&this, "this")] {
        let (requests, filed) = counted(store, || {
            store
                .create(&NewTask::new(
                    &format!("work/plain-{which}"),
                    "Plain",
                    &orch,
                ))
                .unwrap()
        });
        assert_eq!(
            (requests, filed.arm(), filed.experiment()),
            (1, None, None),
            "{which}"
        );
        let (requests, by_hand) = counted(store, || {
            store
                .create_in_arm(
                    &NewTask::new(&format!("work/by-hand-{which}"), "By hand", &orch),
                    "faster",
                )
                .unwrap()
        });
        assert_eq!(
            (requests, by_hand.arm(), by_hand.experiment()),
            (1, Some("faster"), None),
            "{which}"
        );
    }
    assert_eq!(this.additions().unwrap(), step, "still without the step");
    let _ = std::fs::remove_dir_all(common);
    let experiment = Experiment {
        name: "reviewer-sonnet".into(),
        opened: NOW,
        by: orch.clone(),
        from: FROM.into(),
        measure: Measure::Cost,
        guard: Measure::SentBack,
        trial: Trial::of(&["reviewer=sonnet".to_string()], "").unwrap(),
        keep_at_ceiling: CONTROL.into(),
        settings: quick(),
        readings: Vec::new(),
        ended: None,
    };
    let why = refused(writer.open_new_experiment(&experiment));
    assert!(
        why.starts_with("experiments are not on this board yet"),
        "{why}"
    );
    assert!(why.ends_with("nothing was opened"), "{why}");
}

#[test]
fn a_launch_on_a_trial_task_takes_the_trials_model_and_any_other_the_files() {
    let b = board();
    let store = &b.f.store;
    let mut written = symphony_board::launch::Defaults::default();
    written.models.set("executor", "opus");
    store
        .create(&NewTask::new("work/before", "Before", &b.orch))
        .unwrap();
    assert_eq!(
        store.launching_on(written.clone(), "work/before").unwrap(),
        written
    );
    b.open(&b.experiment("reviewer-sonnet", Measure::Cost, &["reviewer=sonnet"], ""));
    let (mut trial, mut control) = (None, None);
    for i in 0..16 {
        let slug = format!("work/launched-{i}");
        store
            .create(&NewTask::new(&slug, "Launched", &b.orch))
            .unwrap();
        if arm_of(&slug) == TRIAL {
            trial.get_or_insert(slug);
        } else {
            control.get_or_insert(slug);
        }
    }
    let (trial, control) = (trial.unwrap(), control.unwrap());
    // A slice under each, and one under the trial's slice: each runs on its top-level task's arm.
    for (parent, slice) in [
        (&trial, format!("{trial}/slice")),
        (&control, format!("{control}/slice")),
    ] {
        store
            .create(&NewTask {
                parent: Some(parent.clone()),
                ..NewTask::new(&slice, "A slice", &b.orch)
            })
            .unwrap();
    }
    let step = format!("{trial}/slice/step");
    store
        .create(&NewTask {
            parent: Some(format!("{trial}/slice")),
            ..NewTask::new(&step, "A step", &b.orch)
        })
        .unwrap();
    for slug in [trial.clone(), format!("{trial}/slice"), step.clone()] {
        let launched = store.launching_on(written.clone(), &slug).unwrap();
        assert_eq!(launched.models.of("reviewer"), Some("sonnet"), "{slug}");
        assert_eq!(launched.models.of("executor"), Some("opus"), "{slug}");
    }
    assert_eq!(store.get(&step).unwrap().arm(), None);
    let top = store.top_level_task(&step).unwrap();
    assert_eq!(
        (top.slug.as_str(), top.arm(), top.experiment()),
        (trial.as_str(), Some(TRIAL), Some("reviewer-sonnet"))
    );
    for slug in [control.clone(), format!("{control}/slice")] {
        assert_eq!(
            store.launching_on(written.clone(), &slug).unwrap(),
            written,
            "{slug}"
        );
    }
    assert_eq!(
        store.launching_on(written.clone(), "work/before").unwrap(),
        written,
        "filed before it opened: on no arm of it"
    );
    assert!(
        store
            .launching_on(written.clone(), "work/never-filed")
            .is_err()
    );
    store
        .end_experiment("reviewer-sonnet", &b.orch, "enough")
        .unwrap();
    assert_eq!(
        store.launching_on(written.clone(), &trial).unwrap(),
        written,
        "ended"
    );
    // A trial that changes no model reads no task for a launch.
    b.open(&b.experiment("plainer-briefs", Measure::Lead, &[], "Say less."));
    assert_eq!(
        store
            .launching_on(written.clone(), "work/never-filed")
            .unwrap(),
        written
    );
}

#[test]
fn a_tasks_top_level_task_is_one_read_of_its_line_by_slug_and_fields() {
    let b = board();
    let store = &b.f.store;
    b.open(&b.experiment("reviewer-sonnet", Measure::Cost, &["reviewer=sonnet"], ""));
    let top = "work/top";
    store.create(&NewTask::new(top, "Top", &b.orch)).unwrap();
    store.take_role(top, &b.worker, "reviewer").unwrap();
    let mut line = vec![top.to_string()];
    for depth in 1..=3 {
        let slug = format!("{}/step-{depth}", line[depth - 1]);
        store
            .create(&NewTask {
                parent: Some(line[depth - 1].clone()),
                ..NewTask::new(&slug, "Under it", &b.orch)
            })
            .unwrap();
        line.push(slug);
    }
    let armed = (Some(arm_of(top)), Some("reviewer-sonnet"));
    // Each of the line, itself the top included, is one read whatever its depth, of the top's
    // slug and fields: its arm and experiment, and nothing of the sessions holding it.
    for slug in &line {
        let (requests, found) = counted(store, || store.top_level_task(slug).unwrap());
        assert_eq!(requests, 1, "{slug}");
        assert_eq!(
            (found.slug.as_str(), found.arm(), found.experiment()),
            (top, armed.0, armed.1),
            "{slug}"
        );
    }
    // A task filed on no arm has none at its top either.
    let plain = store.top_level_task(FROM).unwrap();
    assert_eq!(
        (plain.slug.as_str(), plain.arm(), plain.experiment()),
        (FROM, None, None)
    );
    assert_eq!(
        refused(store.top_level_task("work/never-filed")),
        "no task 'work/never-filed'"
    );
}

/// A line whose parent is gone runs on the last task found, as the launch pass's walk does
/// (`experiment::top_level`): a show and a launch on it take that task's arm, never a refusal. Only
/// a row set past the board's writes leaves one, as a filing and a move refuse a parent the board
/// does not hold.
#[test]
fn a_line_whose_parent_is_gone_runs_on_the_last_task_found() {
    let b = board();
    let store = &b.f.store;
    b.open(&b.experiment("reviewer-sonnet", Measure::Cost, &["reviewer=sonnet"], ""));
    let top = (0..)
        .map(|i| format!("work/orphaned-{i}"))
        .find(|slug| arm_of(slug) == TRIAL)
        .unwrap();
    let part = format!("{top}/part");
    store.create(&NewTask::new(&top, "Top", &b.orch)).unwrap();
    store
        .create(&NewTask {
            parent: Some(top.clone()),
            ..NewTask::new(&part, "A part", &b.orch)
        })
        .unwrap();
    (store.raw().row("task", top.as_str()))
        .set(json!({"parent": "work/gone"}))
        .unwrap();
    let tasks = [store.get(&top).unwrap(), store.get(&part).unwrap()];
    assert_eq!(tasks[0].parent.as_deref(), Some("work/gone"));
    let find = |slug: &str| tasks.iter().find(|t| t.slug == slug);
    for slug in [&top, &part] {
        let (requests, found) = counted(store, || store.top_level_task(slug).unwrap());
        assert_eq!(requests, 1, "{slug}");
        assert_eq!(
            (found.slug.as_str(), found.arm(), found.experiment()),
            (top.as_str(), Some(TRIAL), Some("reviewer-sonnet")),
            "{slug}"
        );
        assert_eq!(top_level(find(slug).unwrap(), find).slug, top, "{slug}");
        let launched = (store.launching_on(Default::default(), slug)).unwrap();
        assert_eq!(launched.models.of("reviewer"), Some("sonnet"), "{slug}");
    }
}

/// A line deeper than [`LINE`] parents stops that many up, at the task reached, and one that
/// loops ends there too: where the launch pass's walk stops (`experiment::top_level`), in the one
/// read whatever the depth.
#[test]
fn a_line_deeper_than_its_bound_stops_where_the_walk_stops() {
    let b = board();
    let store = &b.f.store;
    let line: Vec<String> = (0..=LINE + 1).map(|at| format!("work/deep-{at}")).collect();
    for (at, slug) in line.iter().enumerate() {
        store
            .create(&NewTask {
                parent: at.checked_sub(1).map(|up| line[up].clone()),
                ..NewTask::new(slug, "Deep", &b.orch)
            })
            .unwrap();
    }
    // Two tasks that are each other's parent, which only a row set past a move can make.
    for (slug, parent) in [("work/loop-a", None), ("work/loop-b", Some("work/loop-a"))] {
        store
            .create(&NewTask {
                parent: parent.map(String::from),
                ..NewTask::new(slug, "Looped", &b.orch)
            })
            .unwrap();
    }
    (store.raw().row("task", "work/loop-a"))
        .set(json!({"parent": "work/loop-b"}))
        .unwrap();
    let (requests, bottom) = counted(store, || store.top_level_task(&line[LINE + 1]).unwrap());
    assert_eq!(
        (requests, bottom.slug.as_str()),
        (1, line[1].as_str()),
        "the bottom, LINE parents up"
    );
    assert_eq!(
        store.top_level_task(&line[LINE]).unwrap().slug,
        line[0],
        "LINE parents up reach the top"
    );
    let looped = ["work/loop-a", "work/loop-b"];
    let tasks: Vec<_> = (line.iter().map(String::as_str))
        .chain(looped)
        .map(|slug| store.get(slug).unwrap())
        .collect();
    let find = |slug: &str| tasks.iter().find(|t| t.slug == slug);
    for slug in line.iter().map(String::as_str).chain(looped) {
        assert_eq!(
            store.top_level_task(slug).unwrap().slug,
            top_level(find(slug).unwrap(), find).slug,
            "{slug}"
        );
    }
    assert_eq!(
        store.top_level_task("work/loop-a").unwrap().slug,
        "work/loop-a",
        "a loop ends after an even number of steps"
    );
}
