#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("initru-react-{}-{nonce}", std::process::id()));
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

#[test]
fn react_creates_project_and_installs_dependencies() {
    let temp = TestDir::new();
    let bin_dir = temp.path().join("bin");
    let npm_calls = temp.path().join("npm-calls");
    let project = temp.path().join("Demo");
    fs::create_dir_all(&bin_dir).expect("bin directory should be created");
    stub_command(
        &bin_dir,
        "npm",
        "printf '%s\\n' \"$*\" >> \"$INITRU_REACT_NPM_CALLS\"",
    );

    let output = Command::new(env!("CARGO_BIN_EXE_InitRu"))
        .args(["javascript", "react", "Demo"])
        .current_dir(temp.path())
        .env("PATH", &bin_dir)
        .env("INITRU_REACT_NPM_CALLS", &npm_calls)
        .output()
        .expect("InitRu should run");

    assert!(
        output.status.success(),
        "React generator should succeed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(project.join("index.html").is_file());
    assert!(project.join("src/main.jsx").is_file());
    assert!(project.join("src/App.jsx").is_file());
    assert_eq!(
        fs::read_to_string(npm_calls).expect("npm calls should be recorded"),
        "install react react-dom\ninstall -D vite @vitejs/plugin-react\n"
    );
}
