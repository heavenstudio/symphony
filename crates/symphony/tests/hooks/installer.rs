//! The installed commands' ownership and whole-event forwarding through the real CLI.

use super::{common::*, support::Tree};
use serde_json::json;
use std::process::{Command, Stdio};

const MISSING_BEAT: &str = "Symphony binary was not found: no tool call counts as a heartbeat. Link .target/bin/symphony, install a Symphony release, or put symphony on PATH; then run symphony init.\n";
const MISSING_GUARD: &str = "Blocked: Symphony binary was not found. Link .target/bin/symphony, install a Symphony release, or put symphony on PATH; then run symphony init.\n";

#[test]
fn installed_commands_forward_whole_events_and_warn_once_without_building() {
    let tree = Tree::checkout();
    let mut init = Command::new(BIN);
    init.args(["init", "--root"])
        .arg(&tree.root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let done = spawn(init, "");
    assert_eq!(done.code, 0, "{done:?}");
    let settings: serde_json::Value =
        serde_json::from_str(&tree.read(".claude/settings.json")).unwrap();
    let recorder = tree.path("recorder");
    crate::fixture_script::write(
        &recorder,
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$0.argv\"\ncat >> \"$0.stdin\"\n",
        false,
    );
    let lookup = tree.write(
        "tools/rs-bin.sh",
        "#!/bin/sh\necho called > \"$0.called\"\nexit 99\n",
    );
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&lookup, std::fs::Permissions::from_mode(0o755)).unwrap();
    let raw = format!(
        "  {}\n",
        json!({"agent_id":"child", "cwd":tree.root,
        "tool_input":{"command":"just tasks inbox"}, "padding":"x".repeat(1 << 20)})
    );
    for linked in [false, true] {
        if linked {
            std::fs::create_dir_all(tree.path(".target/bin")).unwrap();
            std::os::unix::fs::symlink(BIN, tree.path(".target/bin/symphony")).unwrap();
        }
        for event in ["PreToolUse", "PostToolUse"] {
            let mut commands = hook_commands(&settings, event);
            commands.retain(|(_, command)| command.contains("tasks-beat"));
            assert_eq!(commands.len(), 1);
            let mut shell = Command::new("sh");
            shell
                .args(["-c", &commands[0].1])
                .current_dir(&tree.root)
                .env_clear()
                .env("PATH", "/usr/bin:/bin")
                .env("CLAUDE_PROJECT_DIR", &tree.root)
                .env("TASKS_BIN", &recorder)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            retain_coverage_env(&mut shell);
            let done = spawn(shell, &raw);
            assert_eq!(
                (done.code, done.stdout.as_str(), done.stderr.as_str()),
                (
                    0,
                    "",
                    if !linked && event == "PreToolUse" {
                        MISSING_BEAT
                    } else {
                        ""
                    }
                )
            );
        }
        assert_eq!(
            std::fs::read_to_string(tree.path("recorder.argv")).unwrap_or_default(),
            if linked { "beat\nbeat\n" } else { "" }
        );
        assert_eq!(
            std::fs::read_to_string(tree.path("recorder.stdin")).unwrap_or_default(),
            if linked { raw.repeat(2) } else { String::new() }
        );
        assert!(!tree.path("tools/rs-bin.sh.called").exists());
        assert_eq!(
            tree.path(".target/symphony-hooks-missing").is_dir(),
            !linked
        );
        // No board was made or started.
        for made in ["postgresql", "backend.json"] {
            assert!(!tree.path(&format!(".git/symphony/tasks/{made}")).exists());
        }
    }
}

#[test]
fn missing_binary_is_reported_even_when_the_warning_marker_cannot_be_written() {
    let tree = Tree::checkout();
    let done = Command::new(BIN)
        .args(["init", "--root"])
        .arg(&tree.root)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
    tree.write(".target", "not a folder");
    let settings = serde_json::from_str(&tree.read(".claude/settings.json")).unwrap();
    let hook = hook_commands(&settings, "PostToolUse").remove(0).1;
    let mut shell = Command::new("sh");
    shell
        .args(["-c", &hook])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("CLAUDE_PROJECT_DIR", &tree.root)
        .current_dir(&tree.root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let done = spawn(shell, "{}");
    assert_eq!(
        (done.code, done.stdout.as_str(), done.stderr.as_str()),
        (0, "", MISSING_BEAT)
    );
}

#[test]
fn real_init_preserves_unstamped_hooks_and_updates_stamped_paths_and_quoting() {
    let tree = Tree::checkout();
    for command in [
        "\"$CLAUDE_PROJECT_DIR/.target/bin/symphony\" hook tasks-beat",
        "'/old path/symphony' hook tasks-beat",
        "/old/symphony hook tasks-beat",
    ] {
        for stamped in [false, true] {
            let command = if stamped {
                format!("{command} # symphony-stamp: heartbeat-v0")
            } else {
                command.to_string()
            };
            let own = json!({"matcher":"Read", "hooks":[{
                "type":"command", "command":command, "async":true, "timeout":4
            }]});
            tree.write(
                ".claude/settings.json",
                &json!({"hooks":{
                    "PreToolUse":[own.clone()], "PostToolUse":[own.clone()]
                }})
                .to_string(),
            );
            for _ in 0..2 {
                let done = Command::new(BIN)
                    .args(["init", "--root"])
                    .arg(&tree.root)
                    .output()
                    .unwrap();
                assert!(done.status.success(), "{done:?}");
                let settings: serde_json::Value =
                    serde_json::from_str(&tree.read(".claude/settings.json")).unwrap();
                for event in ["PreToolUse", "PostToolUse"] {
                    let mut groups = settings["hooks"][event].as_array().unwrap().clone();
                    // The memory guard's group sits beside the heartbeat's before a tool call.
                    groups.retain(|group| !group.to_string().contains("memory-guard"));
                    assert_eq!(groups.len(), 1, "{event}: {groups:?}");
                    if stamped {
                        assert_eq!(
                            groups[0]["matcher"],
                            if event == "PreToolUse" { "Bash" } else { "" }
                        );
                        let hook = &groups[0]["hooks"][0];
                        assert_eq!(hook["timeout"], 10);
                        assert_eq!(hook["async"], serde_json::Value::Null);
                        assert!(
                            hook["command"]
                                .as_str()
                                .unwrap()
                                .ends_with("# symphony-stamp: heartbeat-v3"),
                            "{hook}"
                        );
                        assert!(
                            !hook["command"].as_str().unwrap().contains("/old"),
                            "{hook}"
                        );
                    } else {
                        assert_eq!(groups[0], own, "unstamped override: {command}");
                    }
                }
            }
        }
    }
}

/// `git ARGS` in `cwd`, which must succeed.
fn git(cwd: &std::path::Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(done.status.success(), "git {args:?}: {done:?}");
}

#[test]
fn the_installed_hooks_run_the_main_checkouts_build_from_a_worktree_and_else_the_search_paths() {
    // A session started in a linked worktree with no links of its own runs what the recipes run:
    // the main checkout's `.target/bin/symphony`, else `symphony` on PATH.
    let tree = Tree::new();
    let main = tree.path("main");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["commit", "-q", "--allow-empty", "-m", "x"]);
    let linked = tree.path("linked");
    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            linked.to_str().unwrap(),
        ],
    );
    let done = Command::new(BIN)
        .args(["init", "--root"])
        .arg(&main)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
    let settings: serde_json::Value =
        serde_json::from_str(&tree.read("main/.claude/settings.json")).unwrap();
    let command = |name: &str| {
        let mut commands = hook_commands(&settings, "PreToolUse");
        commands.retain(|(_, command)| command.contains(name));
        assert_eq!(commands.len(), 1, "{commands:?}");
        commands.remove(0).1
    };
    let (beat, guard) = (command("tasks-beat"), command("memory-guard"));
    // A stand-in `symphony` that records its run and refuses as the guard does.
    let stand_in = "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$0.argv\"\ncat > /dev/null\n\
                    [ \"$2\" = memory-guard ] && { echo 'Blocked: here' >&2; exit 2; }\nexit 0\n";
    let run = |hook: &str, path: &str| {
        let mut shell = Command::new("sh");
        shell
            .args(["-c", hook])
            .current_dir(&linked)
            .env_clear()
            .env("PATH", path)
            .env("SYMPHONY_MACHINE_DIR", tree.path("machine"))
            .env("CLAUDE_PROJECT_DIR", &linked)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        retain_coverage_env(&mut shell);
        let done = spawn(shell, "{}");
        (done.code, done.stdout, done.stderr)
    };
    let runs = |build: &std::path::Path| {
        std::fs::read_to_string(format!("{}.argv", build.display())).unwrap_or_default()
    };
    let refused = (2, String::new(), "Blocked: here\n".to_string());
    let quiet = (0, String::new(), String::new());

    // None anywhere: the beat warns once, while the guard blocks.
    assert_eq!(
        run(&beat, "/usr/bin:/bin"),
        (0, String::new(), MISSING_BEAT.into())
    );
    assert_eq!(run(&beat, "/usr/bin:/bin"), quiet);
    assert_eq!(
        run(&guard, "/usr/bin:/bin"),
        (2, String::new(), MISSING_GUARD.into())
    );
    // One on the search path.
    let installed = tree.path("installed/symphony");
    std::fs::create_dir_all(installed.parent().unwrap()).unwrap();
    crate::fixture_script::write(&installed, stand_in, false);
    let path = format!("{}:/usr/bin:/bin", tree.path("installed").display());
    assert_eq!(run(&beat, &path), quiet);
    assert_eq!(run(&guard, &path), refused);
    assert_eq!(runs(&installed), "hook tasks-beat\nhook memory-guard\n");
    // The installed release wins over PATH.
    let released = tree.path("machine/current/bin/symphony");
    std::fs::create_dir_all(released.parent().unwrap()).unwrap();
    crate::fixture_script::write(&released, stand_in, false);
    assert_eq!(run(&beat, &path), quiet);
    assert_eq!(run(&guard, &path), refused);
    assert_eq!(runs(&released), "hook tasks-beat\nhook memory-guard\n");
    // Unusable local candidates never hide the release.
    let own = linked.join(".target/bin/symphony");
    std::fs::create_dir_all(&own).unwrap();
    assert_eq!(run(&guard, &path), refused);
    std::fs::remove_dir(&own).unwrap();
    std::fs::write(&own, "not executable").unwrap();
    assert_eq!(run(&guard, &path), refused);
    std::fs::remove_file(&own).unwrap();
    std::os::unix::fs::symlink(tree.path("absent"), &own).unwrap();
    assert_eq!(run(&guard, &path), refused);
    std::fs::remove_file(&own).unwrap();
    // The main checkout's link wins over it.
    let mains = main.join(".target/bin/symphony");
    std::fs::create_dir_all(mains.parent().unwrap()).unwrap();
    crate::fixture_script::write(&mains, stand_in, false);
    assert_eq!(run(&beat, &path), quiet);
    assert_eq!(run(&guard, &path), refused);
    assert_eq!(runs(&mains), "hook tasks-beat\nhook memory-guard\n");
    // And the worktree's own over both.
    let own = linked.join(".target/bin/symphony");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    crate::fixture_script::write(&own, stand_in, false);
    assert_eq!(run(&beat, &path), quiet);
    assert_eq!(run(&guard, &path), refused);
    assert_eq!(runs(&own), "hook tasks-beat\nhook memory-guard\n");
    assert_eq!(runs(&installed), "hook tasks-beat\nhook memory-guard\n");
    assert_eq!(runs(&mains), "hook tasks-beat\nhook memory-guard\n");
    assert_eq!(
        runs(&released),
        "hook tasks-beat\nhook memory-guard\nhook memory-guard\nhook memory-guard\nhook memory-guard\n"
    );
}

#[test]
fn installed_app_hooks_guard_memory_and_forward_beats_with_each_machine_folder_setting() {
    let tree = Tree::checkout();
    let init = Command::new(BIN)
        .args(["init", "--root"])
        .arg(&tree.root)
        .output()
        .unwrap();
    assert!(init.status.success(), "{init:?}");
    let settings: serde_json::Value =
        serde_json::from_str(&tree.read(".claude/settings.json")).unwrap();
    let commands = hook_commands(&settings, "PreToolUse");
    let beat = &commands
        .iter()
        .find(|(_, c)| c.contains("tasks-beat"))
        .unwrap()
        .1;
    let guard = &commands
        .iter()
        .find(|(_, c)| c.contains("memory-guard"))
        .unwrap()
        .1;
    for (platform, explicit, xdg, folder) in [
        (
            "Darwin",
            None,
            None,
            "home/Library/Application Support/Symphony",
        ),
        ("Linux", None, None, "home/.local/share/symphony"),
        (
            "Linux",
            None,
            Some("relative"),
            "home/.local/share/symphony",
        ),
        ("Linux", None, Some("data"), "data/symphony"),
        (
            "Darwin",
            Some("chosen machine"),
            Some("data"),
            "chosen machine",
        ),
    ] {
        let uname = tree.path("tools/uname");
        std::fs::create_dir_all(uname.parent().unwrap()).unwrap();
        crate::fixture_script::write(&uname, &format!("#!/bin/sh\necho {platform}\n"), false);
        let machine = tree.path(folder);
        let bin = machine.join("current/bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::os::unix::fs::symlink(BIN, bin.join("symphony")).unwrap();
        crate::fixture_script::write(
            &bin.join("tasks"),
            "#!/bin/sh\nprintf '%s\\n' \"$*\" > \"$0.argv\"\ncat > \"$0.stdin\"\n",
            false,
        );
        let run = |hook: &str, raw: &str| {
            let mut shell = Command::new("sh");
            shell
                .args(["-c", hook])
                .current_dir(&tree.root)
                .env_clear()
                .env(
                    "PATH",
                    format!("{}:/usr/bin:/bin", tree.path("tools").display()),
                )
                .env("HOME", tree.path("home"))
                .env("CLAUDE_PROJECT_DIR", &tree.root)
                // uname steers the shell's platform; the Rust child uses the host it was built for.
                .env("TASKS_BIN", bin.join("tasks"))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if let Some(explicit) = explicit {
                shell.env("SYMPHONY_MACHINE_DIR", tree.path(explicit));
            }
            if let Some(xdg) = xdg {
                shell.env(
                    "XDG_DATA_HOME",
                    if xdg == "relative" {
                        std::path::PathBuf::from(xdg)
                    } else {
                        tree.path(xdg)
                    },
                );
            }
            retain_coverage_env(&mut shell);
            spawn(shell, raw)
        };
        let raw = json!({"agent_id":"app-only", "cwd":tree.root, "tool_input":{"command":"ls"}})
            .to_string();
        let done = run(beat, &raw);
        assert_eq!(
            (done.code, done.stdout.as_str(), done.stderr.as_str()),
            (0, "", ""),
            "{folder}"
        );
        assert_eq!(
            std::fs::read_to_string(bin.join("tasks.argv")).unwrap(),
            "beat\n"
        );
        assert_eq!(
            std::fs::read_to_string(bin.join("tasks.stdin")).unwrap(),
            raw
        );
        let write = json!({"tool_name":"Write", "tool_input":{"file_path":"/home/test/.claude/projects/repo/memory/rule.md"}}).to_string();
        let mut direct = Command::new(BIN);
        direct
            .args(["hook", "memory-guard"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        retain_coverage_env(&mut direct);
        let direct = spawn(direct, &write);
        assert_eq!(direct.code, 2);
        let done = run(guard, &write);
        assert_eq!(
            (done.code, done.stdout.as_str(), done.stderr.as_str()),
            (2, "", direct.stderr.as_str())
        );
        let done = run(
            guard,
            &json!({"tool_name":"Write", "tool_input":{"file_path":"docs/rules.md"}}).to_string(),
        );
        assert_eq!(
            (done.code, done.stdout.as_str(), done.stderr.as_str()),
            (0, "", "")
        );
        std::fs::remove_file(bin.join("symphony")).unwrap();
    }
}

#[test]
fn the_installed_guard_passes_on_its_own_refusal_alone() {
    let tree = Tree::checkout();
    let done = Command::new(BIN)
        .args(["init", "--root"])
        .arg(&tree.root)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
    let settings: serde_json::Value =
        serde_json::from_str(&tree.read(".claude/settings.json")).unwrap();
    let mut guard = hook_commands(&settings, "PreToolUse");
    guard.retain(|(_, command)| command.contains("memory-guard"));
    assert_eq!(guard.len(), 1, "{guard:?}");
    let (matcher, guard) = &guard[0];
    assert_eq!(matcher, "Write|Edit|MultiEdit|NotebookEdit|Bash");

    let memory = "/Users/someone/.claude/projects/-Users-someone-repo/memory";
    let bash = |command: String| {
        json!({"tool_name": "Bash", "tool_input": {"command": command}, "cwd": tree.root})
            .to_string()
    };
    let write = bash(format!("echo rule >> {memory}/MEMORY.md"));
    let read = bash(format!("cat {memory}/MEMORY.md"));
    let piped = || Stdio::piped();
    let installed = |raw: &str| {
        let mut shell = Command::new("sh");
        shell
            .args(["-c", guard])
            .current_dir(&tree.root)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("CLAUDE_PROJECT_DIR", &tree.root)
            .stdin(piped())
            .stdout(piped())
            .stderr(piped());
        retain_coverage_env(&mut shell);
        let done = spawn(shell, raw);
        (done.code, done.stdout, done.stderr)
    };
    let quiet = (0, String::new(), String::new());
    let link = tree.path(".target/bin/symphony");
    let link_to = |binary: &std::path::Path| {
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(binary, &link).unwrap();
    };

    // No binary linked: a guard that cannot run blocks the call.
    assert_eq!(installed(&write), (2, String::new(), MISSING_GUARD.into()));
    // A binary built before the guard refuses the hook's name with its usage, exit 2 as well: the
    // call is blocked with setup guidance.
    let older = tree.path("older-symphony");
    crate::fixture_script::write(
        &older,
        "#!/bin/sh\necho 'usage: symphony hook tasks-beat' >&2\nexit 2\n",
        false,
    );
    link_to(&older);
    assert_eq!(installed(&write), (2, String::new(), "Blocked: Symphony memory guard could not run. Install a current Symphony release and run symphony init. usage: symphony hook tasks-beat\n".into()));
    // The guard's own refusal is passed on whole: its exit and its one line.
    link_to(std::path::Path::new(BIN));
    let mut direct = Command::new(BIN);
    direct
        .args(["hook", "memory-guard"])
        .stdin(piped())
        .stdout(piped())
        .stderr(piped());
    retain_coverage_env(&mut direct);
    let direct = spawn(direct, &write);
    assert_eq!(direct.code, 2, "{direct:?}");
    assert!(direct.stderr.starts_with("Blocked: "), "{direct:?}");
    assert_eq!(direct.stderr.lines().count(), 1, "{direct:?}");
    assert_eq!(installed(&write), (2, String::new(), direct.stderr));
    assert_eq!(installed(&read), quiet);
}
