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
        let path = std::env::temp_dir().join(format!(
            "initru-base-languages-{}-{nonce}",
            std::process::id()
        ));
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

fn run_initru(args: &[&str], cwd: &Path, bin_dir: &Path, python_calls: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_InitRu"))
        .args(args)
        .current_dir(cwd)
        .env("PATH", bin_dir)
        .env("INITRU_BASE_PYTHON_CALLS", python_calls)
        .output()
        .expect("InitRu should run")
}

#[test]
fn base_language_commands_still_reach_their_generators() {
    let temp = TestDir::new();
    let bin_dir = temp.path().join("bin");
    let python_calls = temp.path().join("python-calls");
    fs::create_dir_all(&bin_dir).expect("bin directory should be created");
    stub_command(
        &bin_dir,
        "python3",
        "printf '%s\\n' \"$*\" >> \"$INITRU_BASE_PYTHON_CALLS\"",
    );

    let python = run_initru(
        &["python", "PyProject"],
        temp.path(),
        &bin_dir,
        &python_calls,
    );
    assert!(
        python.status.success(),
        "Python generator should succeed: {}",
        String::from_utf8_lossy(&python.stderr)
    );
    assert!(temp.path().join("PyProject/src/main.py").is_file());
    assert_eq!(
        fs::read_to_string(&python_calls).expect("Python call should be recorded"),
        "-m venv PyProject/.venv\n"
    );

    let javascript = run_initru(
        &["javascript", "JsProject"],
        temp.path(),
        &bin_dir,
        &python_calls,
    );
    assert!(
        javascript.status.success(),
        "JavaScript generator should succeed: {}",
        String::from_utf8_lossy(&javascript.stderr)
    );
    assert!(temp.path().join("JsProject/src/main.js").is_file());
    let package_json =
        fs::read_to_string(temp.path().join("JsProject/package.json")).expect("package exists");
    assert!(package_json.contains("\"start\": \"node src/main.js\""));
}
