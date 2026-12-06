#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("initru-php-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&path).expect("temporary directory should be created");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stub_command(bin_dir: &Path, name: &str, body: &str) {
    let path = bin_dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("stub command should be written");
    let mut permissions = fs::metadata(&path)
        .expect("stub command should exist")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("stub command should be executable");
}

fn run_initru(args: &[&str], cwd: &Path, bin_dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_InitRu"))
        .args(args)
        .current_dir(cwd)
        .env("PATH", bin_dir)
        .output()
        .expect("InitRu should run")
}

#[test]
fn php_creates_a_base_source_layout() {
    let temp = TestDir::new();
    let bin_dir = temp.path().join("bin");
    fs::create_dir_all(&bin_dir).expect("bin directory should be created");

    let output = run_initru(&["php", "hello_php"], temp.path(), &bin_dir);

    assert!(
        output.status.success(),
        "PHP generator should succeed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let project = temp.path().join("hello_php");
    assert_eq!(
        fs::read_to_string(project.join("src/main.php")).expect("main.php should exist"),
        "<?php\necho \"hola mundo\\n\";\n"
    );
    assert_eq!(
        fs::read_to_string(project.join("README.md")).expect("README should exist"),
        "hello this is my proyec"
    );
    assert!(!project.join(".gitignore").exists());
}

#[test]
fn php_accepts_project_names_with_spaces() {
    let temp = TestDir::new();
    let bin_dir = temp.path().join("bin");
    fs::create_dir_all(&bin_dir).expect("bin directory should be created");

    let output = run_initru(&["php", "My Project"], temp.path(), &bin_dir);

    assert!(
        output.status.success(),
        "PHP generator should accept names with spaces: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(temp.path().join("My Project/src/main.php").is_file());
}

#[test]
fn php_requires_a_project_name() {
    let temp = TestDir::new();
    let bin_dir = temp.path().join("bin");
    fs::create_dir_all(&bin_dir).expect("bin directory should be created");

    let output = run_initru(&["php"], temp.path(), &bin_dir);

    assert!(!output.status.success(), "php without a name should fail");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("required"),
        "stderr should report the missing name: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn php_gitignore_is_optional_and_requires_no_external_commands() {
    let temp = TestDir::new();
    let bin_dir = temp.path().join("bin");
    fs::create_dir_all(&bin_dir).expect("bin directory should be created");
    stub_command(&bin_dir, "git", "exit 0");

    let without_git = run_initru(&["php", "without_git"], temp.path(), &bin_dir);
    assert!(
        without_git.status.success(),
        "generation without -g should succeed: {}",
        String::from_utf8_lossy(&without_git.stderr)
    );
    assert!(!temp.path().join("without_git/.gitignore").exists());

    let with_git = run_initru(&["-g", "php", "with_git"], temp.path(), &bin_dir);
    assert!(
        with_git.status.success(),
        "generation with -g should succeed: {}",
        String::from_utf8_lossy(&with_git.stderr)
    );
    assert_eq!(
        fs::read_to_string(temp.path().join("with_git/.gitignore"))
            .expect(".gitignore should exist with -g"),
        ""
    );
}

#[test]
fn help_lists_php_and_its_alias_without_creating_files() {
    let temp = TestDir::new();
    let bin_dir = temp.path().join("bin");
    fs::create_dir_all(&bin_dir).expect("bin directory should be created");

    let output = run_initru(&["--help"], temp.path(), &bin_dir);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("php"), "help should list php: {stdout}");
    assert!(
        stdout.contains("[alias: ph]"),
        "help should list the ph alias: {stdout}"
    );
    let entries = fs::read_dir(temp.path())
        .expect("temporary directory should be readable")
        .count();
    assert_eq!(entries, 1, "help should create no project files");
}

#[test]
fn php_reports_git_failure_without_writing_gitignore() {
    let temp = TestDir::new();
    let bin_dir = temp.path().join("bin");
    fs::create_dir_all(&bin_dir).expect("bin directory should be created");
    stub_command(&bin_dir, "git", "exit 31");

    let output = run_initru(&["-g", "php", "git_failure"], temp.path(), &bin_dir);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("git"),
        "stderr should identify Git: {stderr}"
    );
    assert!(
        stderr.contains("31"),
        "stderr should include status 31: {stderr}"
    );
    assert!(!temp.path().join("git_failure/.gitignore").exists());
}
