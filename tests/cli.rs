use std::process::{Command, Output};

fn run_initru(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_InitRu"))
        .args(args)
        .output()
        .expect("InitRu should run")
}

#[test]
fn help_lists_commands_and_aliases() {
    let output = run_initru(&["--help"]);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let commands = stdout
        .split("Commands:")
        .nth(1)
        .and_then(|section| section.split("Options:").next())
        .expect("help should contain a command table");
    for expected in [
        "c",
        "python",
        "py",
        "bash",
        "sh",
        "rust",
        "rs",
        "javascript",
        "js",
        "typescript",
        "ty",
        "golang",
        "go",
        "php",
        "[alias: ph]",
        "-g",
    ] {
        assert!(
            stdout.contains(expected),
            "help should include {expected}: {stdout}"
        );
    }
    for removed in ["react", "rt", "django", "dj"] {
        assert!(
            !commands
                .lines()
                .any(|line| line.split_whitespace().next() == Some(removed)),
            "root command table should not include {removed}: {commands}"
        );
    }
}

#[test]
fn framework_help_is_scoped_to_its_language() {
    let python = run_initru(&["python", "--help"]);
    assert!(python.status.success());
    let python_help = String::from_utf8_lossy(&python.stdout);
    assert!(python_help.contains("django"), "{python_help}");
    assert!(python_help.contains("dj"), "{python_help}");
    assert!(!python_help.contains("react"), "{python_help}");

    let javascript = run_initru(&["javascript", "--help"]);
    assert!(javascript.status.success());
    let javascript_help = String::from_utf8_lossy(&javascript.stdout);
    assert!(javascript_help.contains("react"), "{javascript_help}");
    assert!(javascript_help.contains("rt"), "{javascript_help}");
    assert!(!javascript_help.contains("django"), "{javascript_help}");
}

#[test]
fn frameworks_are_rejected_under_the_wrong_language() {
    for args in [
        ["python", "react", "Demo"],
        ["javascript", "django", "Demo"],
    ] {
        let output = run_initru(&args);
        assert!(!output.status.success(), "expected {args:?} to be rejected");
    }
}

#[test]
fn legacy_framework_root_commands_are_rejected() {
    for args in [["react", "--help"], ["django", "--help"]] {
        let output = run_initru(&args);
        assert!(
            !output.status.success(),
            "expected root command {args:?} to be rejected"
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("unrecognized subcommand"),
            "expected an unknown-subcommand error for {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn language_requires_a_name_when_no_framework_is_selected() {
    for language in ["python", "javascript"] {
        let output = run_initru(&[language]);
        assert!(
            !output.status.success(),
            "expected {language} without a name or framework to fail"
        );
        let expected = match language {
            "python" => "Debe indicar un nombre de proyecto para Python.",
            "javascript" => "Debe indicar un nombre de proyecto para JavaScript.",
            _ => unreachable!(),
        };
        assert_eq!(String::from_utf8_lossy(&output.stderr).trim(), expected);
    }
}

#[test]
fn language_rejects_base_name_and_framework_together() {
    let python = run_initru(&["python", "Base", "django", "Site"]);
    assert_eq!(
        String::from_utf8_lossy(&python.stderr).trim(),
        "No combine un nombre de proyecto con un framework de Python."
    );

    let javascript = run_initru(&["javascript", "Base", "react", "App"]);
    assert_eq!(
        String::from_utf8_lossy(&javascript.stderr).trim(),
        "No combine un nombre de proyecto con un framework de JavaScript."
    );
}

#[test]
fn no_subcommand_prints_help_hint() {
    let output = run_initru(&[]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "run -h for help"
    );
}
