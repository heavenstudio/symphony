//! What an agent's own tooling leaves running under it, which keeps no finished session's pane: a
//! language server by its name, and a board command in the forms `board` does not read. A build, a
//! test or any other command still is work.

use super::all;
use symphony_board::launch::procs::{
    board, board_elsewhere, finished_busy_reason, language_server, reap_busy_reason, tooling,
};

/// The Bash tool's shell running `body`, as `ps` shows it under Claude Code.
fn bash_tool(body: &str) -> String {
    format!(
        "/bin/zsh -c source /Users/me/.claude/shell-snapshots/snapshot-zsh-1-x.sh 2>/dev/null || \
         true && \\builtin setopt NO_EXTENDED_GLOB 2>/dev/null || true && eval '{body}' < /dev/null \
         && pwd -P >| /tmp/claude-7055-cwd"
    )
}

#[test]
fn a_language_server_is_named_by_its_program_or_the_script_its_interpreter_runs() {
    for yes in [
        "/Library/Developer/CommandLineTools/usr/bin/clangd --background-index",
        "clangd",
        "gopls",
        "/opt/jdtls/bin/jdtls -data /tmp/x",
        "/Users/me/.dotnet/tools/csharp-ls",
        "/Users/me/.rustup/toolchains/stable/bin/rust-analyzer",
        "/Users/me/.rustup/toolchains/stable/libexec/rust-analyzer-proc-macro-srv",
        "/opt/homebrew/bin/lua-language-server",
        "sourcekit-lsp",
        "/opt/kotlin/bin/kotlin-lsp --stdio",
        "node /opt/homebrew/bin/typescript-language-server --stdio",
        "/usr/local/bin/node --max-old-space-size=3072 /x/typescript/lib/tsserver.js --serverMode partialSemantic",
        "node /x/typescript/lib/typingsInstaller.js --globalTypingsCacheLocation /tmp",
        "node /x/bin/pyright-langserver --stdio",
        "node /x/bin/intelephense --stdio",
        "ruby /x/bin/ruby-lsp",
        "python3 /opt/jdtls/bin/jdtls",
        "bun /x/vscode-json-language-server --stdio",
        "dotnet /x/csharp-ls",
        // Node's options that take a value apart take the next word, and the script follows.
        "node --require /x/register.js /x/typescript-language-server --stdio",
        "node -r ./hook.js --max-old-space-size=3072 /x/typescript/lib/tsserver.js",
        "node -- /x/bin/pyright-langserver --stdio",
    ] {
        assert!(language_server(yes), "{yes:?}");
    }
    for no in [
        "",
        "cargo build -p tower-lsp",
        "cargo test --test lsp",
        "just test-rs -p symphony-lsp",
        "node /x/vitest.mjs run lsp.test.ts",
        "node /x/pyright/langserver.index.js",
        "node -e require('/x/typescript-language-server')",
        "python3 -c import clangd",
        "python3 -m pylsp-lsp",
        "node --eval x /x/gopls",
        "node",
        "node --inspect",
        "/bin/zsh -c clangd",
        "bash /x/kotlin-lsp --stdio",
        "-lsp",
        "/x/-lsp",
        "clangd-format",
        "/usr/bin/clang -c x.c",
        "make lsp",
        // An option's value is no script, and an empty argv word or `-` is the script.
        "node --require /x/gopls server.js",
        "node --title /x/tsserver.js server.js",
        "node  /x/typescript-language-server --stdio",
        "node - /x/gopls",
        " gopls",
    ] {
        assert!(!language_server(no), "{no:?}");
    }
}

#[test]
fn a_board_command_is_read_quoted_in_the_agents_shell_and_installed_anywhere() {
    for yes in [
        bash_tool("just tasks wait --timeout 1800 --as coral-badger-11"),
        bash_tool("just tasks-attach --kind worker"),
        "/bin/sh -c \"just tasks inbox --as x\"".into(),
        "/Users/me/repo/.target/rs-bin/tasks wait --timeout 1800 --as coral-badger-11".into(),
        "/Users/me/Library/Application Support/Symphony/current/bin/tasks wait --timeout 3000"
            .into(),
        "/usr/local/bin/tasks".into(),
        ".target/bin/tasks callback --as x".into(),
        "./tasks inbox".into(),
    ] {
        assert!(board_elsewhere(&yes), "{yes:?}");
        assert!(tooling(&yes), "{yes:?}");
    }
    // What `board` already reads it still reads; the quoted and installed forms are new to it.
    assert!(!board(&bash_tool(
        "just tasks wait --timeout 1800 --as coral-badger-11"
    )));
    assert!(!board(
        "/Users/me/repo/.target/rs-bin/tasks wait --timeout 1800 --as coral-badger-11"
    ));
    for no in [
        bash_tool("just tasksx"),
        bash_tool("just test-rs -p symphony-board"),
        "'just tasksy".into(),
        "cargo test -p x /tmp/tasks".into(),
        "/usr/bin/env -S /x/tasks wait".into(),
        "/x/tasks-list".into(),
        "/x/tasks/run.sh".into(),
        "/x/mytasks wait".into(),
        "tasks wait".into(),
        "ls /x/tasks".into(),
        // A path to the board's binary that is not the line's program, but one of its arguments.
        "/bin/ls /x/tasks".into(),
        "/usr/bin/cp target/release/tasks /tmp".into(),
        "/bin/rm .target/rs-bin/tasks".into(),
        // A path with a space in it other than `Application Support` is not read as the program's.
        "/Users/me/My Tools/tasks wait".into(),
        "/Users/me/Library/Application Supportx/tasks wait".into(),
    ] {
        assert!(!board_elsewhere(&no), "{no:?}");
    }
}

#[test]
fn a_finished_sessions_tooling_is_not_work_but_a_build_or_a_test_still_is() {
    let wait = bash_tool("just tasks wait --timeout 1800 --as x");
    // The live board's: a `tasks wait` the Bash tool left, with the recipe's shell and the binary.
    let waiting = all(&[
        "caffeinate -i -t 300",
        "/Library/Developer/CommandLineTools/usr/bin/clangd --background-index",
        &wait,
        "just tasks wait --timeout 1800 --as x",
        // The board recipe's own shell quotes it too, in its refusal of the recorder.
        "sh -cu symphony_board() { if [ \"${1-}\" = run ]; then echo \"just tasks refuses run: the \
         recorder runs any command\" >&2; exit 2; fi; }; symphony_board \"$@\"; export \
         SYMPHONY_UNASKED=1; tools/rs-bin.sh tasks \"$@\" tasks wait --timeout 1800 --as x",
        "/Users/me/repo/.target/rs-bin/tasks wait --timeout 1800 --as x",
    ]);
    assert_eq!(finished_busy_reason(&waiting), None);
    // Open work keeps today's reading: the shell and the binary are work there.
    assert_eq!(
        reap_busy_reason(&waiting),
        Some("runs /Library/Developer/CommandLineTools/usr/bin/clangd --backgro".into())
    );
    for work in [
        "cargo test -p symphony-board",
        "/Users/me/.rustup/toolchains/stable/bin/cargo check --message-format=json",
        "sleep 30",
        "node /x/vitest.mjs run",
    ] {
        let mut commands = waiting.clone();
        commands.push(work.into());
        assert_eq!(
            finished_busy_reason(&commands),
            Some(format!(
                "runs {}",
                work.chars().take(60).collect::<String>()
            )),
            "{work:?}"
        );
    }
    // A board command and a build in one shell: the shell is not work, the build is.
    let both = all(&[
        &bash_tool("just tasks say x done --as y; cargo test"),
        "cargo test",
    ]);
    assert_eq!(finished_busy_reason(&both), Some("runs cargo test".into()));
    // A shell running anything but a board command is work, and what a pane must never lose comes
    // first.
    assert_eq!(
        finished_busy_reason(&all(&[&bash_tool("sleep 600")])),
        Some(format!(
            "runs {}",
            bash_tool("sleep 600").chars().take(60).collect::<String>()
        ))
    );
    assert_eq!(
        finished_busy_reason(&all(&["clangd", "just verify"])),
        Some("runs a verify (just verify)".into())
    );
    assert_eq!(
        finished_busy_reason(&all(&["clangd", "codex exec fix it"])),
        Some("runs codex exec fix it".into())
    );
}
