use super::*;

fn experiment(measure: Measure) -> Experiment {
    Experiment {
        keep_at_ceiling: TRIAL.into(),
        ..Experiment::new(
            "reviewer-sonnet",
            1000.0,
            "solar-dunlin",
            "dream/2026-12-01",
            measure,
            Trial::of(&["reviewer=sonnet".into()], "").unwrap(),
            Settings {
                on: true,
                confidence: 0.95,
                read_every: 20,
                ceiling: 60,
            },
        )
    }
}

/// A landed task of `arm`, its figures as given.
fn landed(arm: &str, cost: Option<f64>, sent_back: bool, lead_hours: f64) -> Landed {
    Landed {
        slug: format!("t/{arm}"),
        arm: arm.into(),
        cost,
        sent_back,
        lead_seconds: lead_hours * 3600.0,
    }
}

#[test]
fn a_measure_is_named_by_its_word_and_guarded_by_another() {
    for measure in Measure::ALL {
        assert_eq!(Measure::named(measure.name()), Ok(measure));
        assert_ne!(measure.guard(), measure);
        let json = serde_json::to_value(measure).unwrap();
        assert_eq!(json, serde_json::json!(measure.name()));
    }
    assert_eq!(Measure::Cost.guard(), Measure::SentBack);
    assert_eq!(Measure::Lead.guard(), Measure::SentBack);
    assert_eq!(Measure::SentBack.guard(), Measure::Cost);
    let refused = Measure::named("speed").unwrap_err();
    assert_eq!(
        refused,
        "an experiment is judged by cost, sent-back or lead, not 'speed'"
    );
}

#[test]
fn a_new_record_is_open_guarded_by_its_measures_guard_and_keeps_control_at_the_ceiling() {
    let settings = Settings {
        on: true,
        confidence: 0.9,
        read_every: 5,
        ceiling: 10,
    };
    let trial = Trial::of(&["executor=sonnet".into()], " Say less. ").unwrap();
    for measure in Measure::ALL {
        let made = Experiment::new(
            "plainer-briefs",
            1234.5,
            "amber-heron",
            "dream/night-1",
            measure,
            trial.clone(),
            settings,
        );
        assert_eq!(
            (made.name.as_str(), made.opened, made.by.as_str()),
            ("plainer-briefs", 1234.5, "amber-heron")
        );
        assert_eq!(
            (made.from.as_str(), made.measure),
            ("dream/night-1", measure)
        );
        assert_eq!(made.guard, measure.guard(), "{measure:?}");
        assert_eq!((&made.trial, made.settings), (&trial, settings));
        assert_eq!(made.keep_at_ceiling, CONTROL);
        assert!(made.readings.is_empty() && made.ended.is_none());
        assert!(made.open() && !made.due(4) && made.due(5));
        assert_eq!(made.trial_model("executor"), Some("sonnet"));
    }
}

#[test]
fn a_tasks_figures_are_logs_of_cost_and_lead_and_a_one_for_sent_back() {
    let task = landed(CONTROL, Some(12.5), true, 2.0);
    assert_eq!(Measure::Cost.of(&task), Some(12.5f64.ln()));
    assert_eq!(Measure::SentBack.of(&task), Some(1.0));
    assert_eq!(Measure::Lead.of(&task), Some(7200f64.ln()));
    let unpriced = landed(CONTROL, None, false, 0.0);
    assert_eq!(Measure::Cost.of(&unpriced), None);
    assert_eq!(
        Measure::Cost.of(&landed(CONTROL, Some(0.0), false, 1.0)),
        None
    );
    assert_eq!(Measure::SentBack.of(&unpriced), Some(0.0));
    // Closed as it was filed: a second, so its log is 0.
    assert_eq!(Measure::Lead.of(&unpriced), Some(0.0));
}

#[test]
fn a_trial_changes_a_roles_model_or_its_briefs_and_nothing_else() {
    let trial = Trial::of(
        &["reviewer = sonnet".into(), "executor=haiku".into()],
        "  Run the tests first.\n",
    )
    .unwrap();
    assert_eq!(
        trial.models.get("reviewer").map(String::as_str),
        Some("sonnet")
    );
    assert_eq!(trial.lines, "Run the tests first.");
    assert_eq!(
        trial.said(),
        "executor on haiku; reviewer on sonnet; lines in the brief"
    );
    assert_eq!(Trial::of(&[], "x").unwrap().said(), "lines in the brief");
    for (models, lines, refusal) in [
        (vec![], " ", "a trial changes something"),
        (vec!["orchestrator=opus"], "", "never 'orchestrator'"),
        (
            vec!["reviewer"],
            "",
            "--model takes ROLE=MODEL, not 'reviewer'",
        ),
        (vec!["reviewer= "], "", "--model reviewer= names no model"),
        (
            vec!["reviewer=a", "reviewer=b"],
            "",
            "names the reviewer's model twice",
        ),
    ] {
        let models: Vec<String> = models.into_iter().map(String::from).collect();
        let why = Trial::of(&models, lines).unwrap_err();
        assert!(why.contains(refusal), "{why}");
    }
}

#[test]
fn the_settings_are_off_with_nothing_written_and_take_their_defaults() {
    let none = Settings::parse("[project]\nname = 'x'\n").unwrap();
    assert_eq!(none, Settings::default());
    assert!(!none.on);
    let on = Settings::parse("[experiments]\non = true\n").unwrap();
    assert_eq!(
        on,
        Settings {
            on: true,
            ..Settings::default()
        }
    );
    let all = Settings::parse(
        "[experiments]\non = true\nconfidence = 0.9\nread_every = 10\nceiling = 10\n",
    )
    .unwrap();
    assert_eq!((all.confidence, all.read_every, all.ceiling), (0.9, 10, 10));
    assert_eq!(
        Settings::of(Path::new("/no/such/symphony.toml")),
        Ok(Settings::default())
    );
}

#[test]
fn a_setting_that_is_not_what_its_key_takes_is_refused_naming_it() {
    for (text, refusal) in [
        (
            "[experiments]\non = 'yes'",
            "[experiments] on is true or false",
        ),
        (
            "[experiments]\nconfidence = 0.5",
            "[experiments] confidence is a number above 0.5",
        ),
        (
            "[experiments]\nconfidence = 1.0",
            "[experiments] confidence is a number above 0.5",
        ),
        (
            "[experiments]\nconfidence = 1",
            "[experiments] confidence is a number above 0.5",
        ),
        (
            "[experiments]\nread_every = 0",
            "[experiments] read_every is a whole number",
        ),
        (
            "[experiments]\nceiling = -3",
            "[experiments] ceiling is a whole number",
        ),
        (
            "[experiments]\nceiling = 'x'",
            "[experiments] ceiling is a whole number",
        ),
        (
            "[experiments]\nread_every = 50\nceiling = 40",
            "[experiments] ceiling is at least read_every (50)",
        ),
        (
            "[experiments]\nwinner = 'trial'",
            "[experiments] winner is no key of the table, which takes on, confidence, read_every, ceiling",
        ),
        ("experiments = 3", "[experiments] is a table"),
        ("[experiments\n", "symphony.toml: "),
    ] {
        let why = Settings::parse(text).unwrap_err();
        assert!(why.starts_with("symphony.toml: "), "{why}");
        assert!(why.contains(refusal), "{text}: {why}");
    }
}

#[test]
fn the_arm_is_the_first_bit_of_the_slugs_hash_and_splits_near_half() {
    // SHA-256 of "a" begins 0xca, of "b" 0x3e.
    assert_eq!(arm_of("a"), TRIAL);
    assert_eq!(arm_of("b"), CONTROL);
    assert_eq!(arm_of("a"), arm_of("a"));
    let trial = (0..1000)
        .filter(|n| arm_of(&format!("app/task-{n}")) == TRIAL)
        .count();
    assert!((450..=550).contains(&trial), "{trial} of 1000");
}

#[test]
fn only_a_top_level_agents_task_takes_an_arm() {
    assert!(takes("app/x", None));
    assert!(takes("tests/release-red-3", None));
    assert!(!takes("app/x/slice", Some("app/x")));
    for slug in [
        "generated/outputs-at-3b1875dd162f-c1572f6",
        "docs/owner-save-660",
        "dream/2026-12-01",
        "refactor-review/2026-12-02",
    ] {
        assert!(!takes(slug, None), "{slug}");
    }
}

#[test]
fn a_slug_takes_an_arm_by_the_one_classifiers_reading_which_the_kept_list_agrees_with() {
    // Each prefix the list kept for consumers names, bare or with more after it, takes none.
    for left in LEFT_OUT {
        assert!(!takes(left, None), "{left}");
        assert!(!takes(&format!("{left}x/y"), None), "{left}x/y");
    }
    // A slug that only looks like the machinery's is an agent's, as the classifier reads it.
    for slug in [
        "docs/owner-saves-explained",
        "generated/a-file",
        "dreams/notes",
        "refactor/2026-12-02",
    ] {
        assert!(takes(slug, None), "{slug}");
    }
}

#[test]
fn a_trial_brief_gains_its_lines_under_the_experiments_name() {
    let mut e = experiment(Measure::Cost);
    assert_eq!(briefed("Do it.", &e), "Do it.");
    e.trial.lines = "Run the closest tests first.".into();
    assert_eq!(
        briefed("Do it.\n\n", &e),
        "Do it.\n\n**Experiment, trial arm: reviewer-sonnet.**\nRun the closest tests first."
    );
    assert_eq!(
        briefed("", &e),
        "**Experiment, trial arm: reviewer-sonnet.**\nRun the closest tests first."
    );
    // The lines as the record keeps them, which `Trial::of` trimmed: the filing's write takes
    // them so too.
    e.trial.lines = "First.\n\nSecond.".into();
    assert_eq!(
        briefed("Do it.\u{3000}", &e),
        "Do it.\n\n**Experiment, trial arm: reviewer-sonnet.**\nFirst.\n\nSecond."
    );
    assert_eq!(Trial::of(&[], "  Say less.\n ").unwrap().lines, "Say less.");
}

#[test]
fn a_trial_tasks_role_runs_on_the_trials_model_while_it_is_open() {
    let mut e = experiment(Measure::Cost);
    let of = Some("reviewer-sonnet");
    assert_eq!(
        model_for(Some(&e), of, Some(TRIAL), "reviewer"),
        Some("sonnet")
    );
    assert_eq!(model_for(Some(&e), of, Some(TRIAL), "executor"), None);
    assert_eq!(model_for(Some(&e), of, Some(CONTROL), "reviewer"), None);
    assert_eq!(model_for(Some(&e), of, None, "reviewer"), None);
    assert_eq!(model_for(None, of, Some(TRIAL), "reviewer"), None);
    // An arm named trial by hand, or by an experiment before, is no trial task of this one.
    assert_eq!(model_for(Some(&e), None, Some(TRIAL), "reviewer"), None);
    assert_eq!(
        model_for(Some(&e), Some("older"), Some(TRIAL), "reviewer"),
        None
    );
    e.ended = Some(Ended {
        at: 2.0,
        kept: TRIAL.into(),
        end: End::Winner,
        by: "x".into(),
        why: String::new(),
    });
    assert_eq!(model_for(Some(&e), of, Some(TRIAL), "reviewer"), None);
}

#[test]
fn a_launch_on_a_trial_task_takes_the_trials_model_for_the_role_and_nothing_else() {
    let e = experiment(Measure::Cost);
    let mut written = Defaults::default();
    written.models.set("executor", "opus");
    let trial = launched_on(
        written.clone(),
        Some(&e),
        Some("reviewer-sonnet"),
        Some(TRIAL),
    );
    assert_eq!(trial.models.of("reviewer"), Some("sonnet"));
    assert_eq!(
        trial.models.of("executor"),
        Some("opus"),
        "a role it leaves keeps its model"
    );
    assert_eq!(
        trial.resolve_as(Some("reviewer"), None, None).model,
        "sonnet"
    );
    for (arm, of) in [
        (Some(CONTROL), Some("reviewer-sonnet")),
        (Some(TRIAL), None),
        (None, None),
    ] {
        assert_eq!(
            launched_on(written.clone(), Some(&e), of, arm),
            written,
            "{arm:?} {of:?}"
        );
    }
    assert_eq!(
        launched_on(written.clone(), None, Some("reviewer-sonnet"), Some(TRIAL)),
        written
    );
}

/// A task `slug` under `parent`, in `arm` of the experiment `reviewer-sonnet` where one is given.
fn filed(slug: &str, parent: Option<&str>, arm: Option<&str>) -> Task {
    let fields = arm.map_or_else(Default::default, |arm| {
        let board = [("arm", arm), (MARK, "reviewer-sonnet")]
            .map(|(key, value)| (key.to_string(), serde_json::Value::from(value)));
        std::iter::once((crate::red::FIELDS.to_string(), board.into_iter().collect())).collect()
    });
    Task {
        branch: None,
        id: 0,
        slug: slug.into(),
        title: slug.into(),
        body: String::new(),
        status: "ready".into(),
        priority: 2,
        parent: parent.map(Into::into),
        created_by: String::new(),
        created: 0.0,
        updated: 0.0,
        links: Vec::new(),
        depends: Vec::new(),
        roles: Vec::new(),
        instruction: false,
        fields,
    }
}

#[test]
fn a_subtask_runs_on_its_top_level_tasks_arm_however_deep() {
    let tasks = [
        filed("work/trial", None, Some(TRIAL)),
        filed("work/trial/part", Some("work/trial"), None),
        filed("work/trial/part/step", Some("work/trial/part"), None),
        filed("work/orphan", Some("work/gone"), None),
        filed("work/loop-a", Some("work/loop-b"), None),
        filed("work/loop-b", Some("work/loop-a"), None),
    ];
    let find = |slug: &str| tasks.iter().find(|t| t.slug == slug);
    for (slug, top) in [
        ("work/trial", "work/trial"),
        ("work/trial/part", "work/trial"),
        ("work/trial/part/step", "work/trial"),
        ("work/orphan", "work/orphan"),
    ] {
        assert_eq!(top_level(find(slug).unwrap(), find).slug, top, "{slug}");
    }
    // A line read as a loop ends after LINE steps, at the task it reached.
    let ended = top_level(find("work/loop-a").unwrap(), find);
    assert_eq!(ended.slug, "work/loop-a", "an even number of steps");
    let e = experiment(Measure::Cost);
    let step = top_level(find("work/trial/part/step").unwrap(), find);
    let launched = launched(Defaults::default(), Some(&e), step);
    assert_eq!(launched.models.of("reviewer"), Some("sonnet"));
    assert_eq!(
        super::launched(
            Defaults::default(),
            Some(&e),
            find("work/trial/part").unwrap()
        ),
        Defaults::default(),
        "the subtask's own fields hold no arm"
    );
}

#[test]
fn a_role_s_model_is_written_for_a_role_and_nothing_for_another_word() {
    let mut models = crate::launch::defaults::Models::default();
    for role in ["orchestrator", "executor", "reviewer", "assessor"] {
        models.set(role, &format!("{role}-model"));
        assert_eq!(models.of(role), Some(format!("{role}-model").as_str()));
    }
    let before = models.clone();
    models.set("owner", "any");
    assert_eq!(models, before);
}

#[test]
fn a_read_is_due_at_each_multiple_of_read_every_since_the_last() {
    let mut e = experiment(Measure::Cost);
    assert!(!e.due(0));
    assert!(!e.due(19));
    assert!(e.due(20));
    assert!(e.due(33));
    let read = e.read(&[], 3.0);
    e.readings.push(Reading { landed: 33, ..read });
    assert!(!e.due(52));
    assert!(e.due(53));
    e.ended = Some(Ended {
        at: 4.0,
        kept: CONTROL.into(),
        end: End::ByHand,
        by: "owner".into(),
        why: "enough".into(),
    });
    assert!(!e.due(1000));
}

/// `n` landed tasks an arm: control's lead `control` hours and trial's `trial`, each spread a
/// little, none sent back but every fourth.
fn arms(n: usize, control: f64, trial: f64) -> Vec<Landed> {
    let mut tasks = Vec::new();
    for i in 0..n {
        #[allow(clippy::cast_precision_loss)]
        let wobble = 1.0 + (i % 5) as f64 * 0.1;
        tasks.push(landed(CONTROL, Some(10.0), i % 4 == 0, control * wobble));
        tasks.push(landed(TRIAL, Some(10.0), i % 4 == 0, trial * wobble));
    }
    tasks
}

#[test]
fn a_read_names_the_winner_runs_on_or_ends_at_the_ceiling() {
    let e = experiment(Measure::Lead);
    // A trial three times quicker, its guard even: kept as the winner.
    let read = e.read(&arms(10, 6.0, 2.0), 5.0);
    assert_eq!(
        (read.landed, read.kept.as_deref(), read.end),
        (20, Some(TRIAL), Some(End::Winner))
    );
    assert_eq!(read.measure.control.n, 10);
    assert!(read.measure.lambda.unwrap() >= 20.0);
    assert_eq!(read.guard.lambda.map(|l| l < 20.0), Some(true));
    // The arms alike: it runs on below the ceiling...
    let alike = e.read(&arms(15, 3.0, 3.0), 6.0);
    assert_eq!(
        (alike.landed, alike.kept.as_deref(), alike.end),
        (30, None, None)
    );
    assert!(
        e.reading_line(&alike)
            .ends_with("runs on (Λ 20 names a winner at 95 %)"),
        "{}",
        e.reading_line(&alike)
    );
    // ...and at it keeps the arm named at opening.
    let ceiling = e.read(&arms(30, 3.0, 3.0), 7.0);
    assert_eq!(
        (ceiling.landed, ceiling.kept.as_deref(), ceiling.end),
        (60, Some(TRIAL), Some(End::Ceiling))
    );
    assert!(
        e.reading_line(&ceiling)
            .ends_with("trial kept: the ceiling came with no difference seen")
    );
}

#[test]
fn a_record_reads_back_as_written_and_says_itself_in_a_line() {
    let mut e = experiment(Measure::Cost);
    let read = e.read(&arms(10, 2.0, 2.0), 8.0);
    e.readings.push(read);
    let json = serde_json::to_value(&e).unwrap();
    assert_eq!(json["measure"], "cost");
    assert_eq!(json["guard"], "sent-back");
    assert_eq!(
        json["trial"],
        serde_json::json!({"models": {"reviewer": "sonnet"}})
    );
    assert_eq!(
        json["settings"],
        serde_json::json!({"confidence": 0.95, "read_every": 20, "ceiling": 60})
    );
    assert!(json.get("ended").is_none());
    let back: Experiment = serde_json::from_value(json).unwrap();
    assert!(
        back.settings.on,
        "a record reads as opened while they were on"
    );
    assert_eq!(back.readings, e.readings);
    assert_eq!(
        e.line(),
        "reviewer-sonnet: trial reviewer on sonnet, judged by cost (guard sent-back), from \
         dream/2026-12-01; open, 20 landed at its last reading"
    );
    e.ended = Some(Ended {
        at: 9.0,
        kept: CONTROL.into(),
        end: End::Guard,
        by: "amber".into(),
        why: String::new(),
    });
    assert!(
        e.line()
            .ends_with("; ended: control kept, the guard read worse in the trial")
    );
}

#[test]
fn an_experiments_name_is_a_plain_word() {
    assert_eq!(named("reviewer-sonnet"), Ok("reviewer-sonnet"));
    let why = named("Reviewer Sonnet").unwrap_err();
    assert!(why.starts_with("an experiment's name is one word"), "{why}");
}

#[test]
fn a_reading_says_each_arms_typical_task_in_its_measures_units_and_a_large_ratio_as_a_power() {
    assert_eq!(Measure::Cost.shown(2.5_f64.ln()), "$2.50");
    assert_eq!(Measure::Lead.shown((3.0_f64 * 3600.0).ln()), "3.0 h");
    assert_eq!(Measure::SentBack.shown(0.25), "25 % sent back");
    assert_eq!(super::ratio(19.987), "19.99");
    assert_eq!(super::ratio(9999.0), "9999.00");
    assert_eq!(super::ratio(1.3e53), "1.3e53");
}
