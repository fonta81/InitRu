# PHP Base Language Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add PHP as a first-class base language command (`InitRu php <nombre>`) that scaffolds a minimal PHP project without Composer or external commands.

**Architecture:** Add one generator module `src/make/php.rs` following the existing `bash`/`rust` pattern, expose it through a new root Clap variant with alias `ph`, and dispatch it from `src/cli/run.rs`. Cover it with Unix integration tests and document it in both READMEs.

**Tech Stack:** Rust 2024, Clap 4 derive, Cargo integration tests.

**Spec:** `docs/superpowers/specs/2026-12-06-php-base-language-design.md`

**Work Branch:** `feat/add-php`

## Global Constraints

- Do not use Composer, `composer.json`, or any PHP framework.
- Generation must run no external command and must not require a `php` binary.
- Generated layout is `src/main.php` plus `README.md`, matching the `src/main.<ext>` convention of the other base generators.
- Use the existing helpers `crear_carpeta`, `crear_archivo`, and `inicializar_git` from `src/utils/general.rs`.
- With `-g`, run `git init` and write an empty `.gitignore`; without `-g`, write no `.gitignore`.
- Do not change the behavior of any existing language generator or command.
- Keep prose in Spanish in the Spanish README and in English in the English README.

## Review Focus

- `InitRu php` with no project name must fail with Clap's missing-argument error and create nothing (Task 1 test).
- `-g` with a failing `git init` must exit nonzero, name Git and the status in stderr, and write no `.gitignore` (Task 1 test).
- Project names containing spaces must create the named directory without crashing (Task 1 test).
- Generating without `-g` in an environment with no `php` binary must succeed (Task 1 test uses a `PATH` containing only stubs).
- `--help` must list `php` and `ph` without generating anything (Task 1 `tests/cli.rs` update).

---

### Task 1: Add the PHP generator and CLI command

**Files:**
- Create: `src/make/php.rs`
- Modify: `src/make/mod.rs`
- Modify: `src/cli/commands.rs`
- Modify: `src/cli/run.rs`
- Create: `tests/php.rs`
- Modify: `tests/cli.rs`

**Interfaces:**
- Consumes: `crate::utils::general::{InitError, crear_archivo, crear_carpeta, inicializar_git}`.
- Produces: `pub fn php(nombre: &str, git: bool) -> Result<(), InitError>` in `src/make/php.rs`, re-exported as `make::php`.

- [ ] **Step 1: Write the failing PHP integration tests**

Create `tests/php.rs` with the Unix stub pattern used by `tests/c.rs`:

```rust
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
            "initru-php-{}-{nonce}",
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
```

- [ ] **Step 2: Run the PHP tests to verify they fail**

Run: `cargo test --test php`
Expected: FAIL because the `php` subcommand is not yet recognized.

- [ ] **Step 3: Add PHP to the CLI help test**

In `tests/cli.rs`, extend the `expected` array in `help_lists_commands_and_aliases` with `"php"` and `"ph"`:

```rust
        "golang",
        "go",
        "php",
        "ph",
        "-g",
```

- [ ] **Step 4: Run the CLI test to verify it fails**

Run: `cargo test --test cli help_lists_commands_and_aliases`
Expected: FAIL because `php` and `ph` are not in the help output.

- [ ] **Step 5: Implement the generator in `src/make/php.rs`**

Create the file with this exact content:

```rust
use crate::utils::general::{InitError, crear_archivo, crear_carpeta, inicializar_git};

// PHP
pub fn php(nombre: &str, git: bool) -> Result<(), InitError> {
    // carpeta principal
    crear_carpeta(nombre, "src");

    // archivos
    crear_archivo(nombre, "README.md", "hello this is my proyec");
    crear_archivo(
        &format!("{}/src", nombre),
        "main.php",
        "<?php\necho \"hola mundo\\n\";\n",
    );

    if git {
        inicializar_git(nombre)?;
        crear_archivo(nombre, ".gitignore", "");
    }

    Ok(())
}
```

- [ ] **Step 6: Register the module in `src/make/mod.rs`**

Add `mod php;` to the module list (before `mod python;`) and `pub use php::php;` to the re-exports (before `pub use python::python;`).

- [ ] **Step 7: Add the root command in `src/cli/commands.rs`**

Append this variant to the `Commands` enum, after `Golang`:

```rust
    #[command(visible_alias = "ph")]
    Php {
        name: String,
    },
```

- [ ] **Step 8: Dispatch the command in `src/cli/run.rs`**

Add this arm after the Golang arm and before `None`:

```rust
    // commands of PHP
        Some(Commands::Php {
            name
            }) => make::php(&name, cli.git),
```

- [ ] **Step 9: Check formatting on the new files and run the focused tests**

Run: `rustfmt --check src/make/php.rs tests/php.rs && cargo test --test php --test cli`
Expected: PASS. `cargo fmt --check` on the whole repo is not used because existing files already deviate from rustfmt; do not reformat them as part of this change.

- [ ] **Step 10: Run the full test suite**

Run: `cargo test`
Expected: PASS for all tests.

- [ ] **Step 11: Commit**

```bash
git add src/make/php.rs src/make/mod.rs src/cli/commands.rs src/cli/run.rs tests/php.rs tests/cli.rs
git commit -m "feat: add PHP base language generator"
```

---

### Task 2: Document PHP in both READMEs

**Files:**
- Modify: `README.md`
- Modify: `README.es.md`

**Interfaces:**
- Consumes: Task 1's command `InitRu php <nombre>` with alias `ph` and `-g` behavior.
- Produces: English and Spanish feature bullets, command table rows, alias entries, examples, and help entries that match the real CLI.

- [ ] **Step 1: Update the English README**

In `README.md`:

- After the `Go Support` bullet, add:

```markdown
- **PHP Support:**
  - Creates `src/` and `src/main.php` with a "hello world" script.
  - Requires PHP only to run the generated script; generation uses no external tools.
```

- In the usage command table, add this row before `help`:

```text
  php     Scaffold a PHP project
```

- Change the alias sentence to:

```markdown
Command aliases: `c`, `py`, `sh`, `rs`, `js`, `ty`, `go`, and `ph`.
```

- Add these examples after the Django-with-Git example, renumbering the help example to 19:

````markdown
17. **Create a PHP project:**
    ```bash
    InitRu php my_site
    ```

18. **Create a PHP project with Git initialization:**
    ```bash
    InitRu -g php my_site
    ```
````

- Add `InitRu php -h` to the help example's command list.

- [ ] **Step 2: Update the Spanish README**

In `README.es.md`, make the corresponding changes preserving Spanish prose:

- After the `Soporte para Go` bullet, add:

```markdown
- **Soporte para PHP:**
  - Crea el directorio `src/` y `src/main.php` con un script "hola mundo".
  - Solo requiere PHP para ejecutar el script generado; la generacion no usa herramientas externas.
```

- In the usage command table, add this row before `help`:

```text
  php     Crea un nuevo proyecto en PHP
```

- Change the alias sentence to:

```markdown
Alias de comandos: `c`, `py`, `sh`, `rs`, `js`, `ty`, `go` y `ph`.
```

- Add these examples after the Django-with-Git example, renumbering the help example to 19:

````markdown
17. **Crear un proyecto PHP:**
    ```bash
    InitRu php mi_sitio
    ```

18. **Crear un proyecto PHP con Git inicializado:**
    ```bash
    InitRu -g php mi_sitio
    ```
````

- Add `InitRu php -h` to the help example's command list.

- [ ] **Step 3: Verify the documentation matches the CLI**

Run:

```bash
cargo test --test cli help_lists_commands_and_aliases
rg -n 'Php|PHP|php' README.md README.es.md
```

Expected: the test passes and both READMEs show the PHP feature bullet, command row, alias, examples, and help entry.

- [ ] **Step 4: Commit**

```bash
git add README.md README.es.md
git add -f docs/superpowers/plans/2026-12-06-php-base-language.md
git commit -m "docs: document PHP base language"
```
