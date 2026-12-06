# InitRu

A fast and simple project scaffolding CLI tool written in Rust.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024_Edition-orange.svg)](https://www.rust-lang.org/)

**Languages:** **English** | [Español](README.es.md)

---

## Overview

InitRu is a lightweight command-line tool built with Rust designed to automate project initialization and boilerplate generation. It streamlines creating structured projects with appropriate toolchains and optional Git repository setup with a single command.

---

## Features

- **Fast Scaffolding:** Quickly generates clean project foundations.
- **C Support:**
  - Creates `src/`, `src/main.c`, `README.md`, and a `Makefile`.
  - Compiles the generated program with `gcc`.
- **Go Support:**
  - Creates `src/`, `src/main.go`, `go.sum`, and initializes a Go module.
  - Runs `go mod tidy` and `go fmt ./...`.
- **PHP Support:**
  - Creates `src/` and `src/main.php` with a "hello world" script.
  - Requires PHP only to run the generated script; generation uses no external tools.
- **Python Support:**
  - Standard directory hierarchy and starter files.
  - Automatic virtual environment setup (`python3 -m venv .venv`).
- **Django Support:**
  - Creates `<name>/manage.py` and the Django package at `<name>/<name>/`.
  - Creates an isolated `.venv`, installs Django, and runs its `startproject` command.
  - Requires Python 3 and access to Python packages; the name must be a valid Python identifier.
  - With `-g`, initializes Git and ignores the virtual environment, Python cache files, and default SQLite database.
- **Bash Support:**
  - Creates `src/` directory and an executable `src/main.sh` script.
- **Rust Support:**
  - Creates `src/` directory, `Cargo.toml`, and `src/main.rs`.
  - Builds the project with `cargo build`.
- **JavaScript Support:**
  - Creates `src/` directory, `package.json` (ES modules, `start` script), and `src/main.js`.
- **TypeScript Support:**
  - Creates a Node.js TypeScript project with `src/main.ts`, strict `tsconfig.json`, and npm build/start scripts.
  - Installs TypeScript and compiles the project to `dist/`.
- **React Support:**
  - Creates a Vite-based React project (`index.html`, `vite.config.js`, `src/main.jsx`, `src/App.jsx`).
  - Installs `react`, `react-dom`, `vite`, and `@vitejs/plugin-react` automatically (`npm install`).
- **Optional Git Integration (`-g`):**
  - Initializes a Git repository (`git init`).
  - Automatically creates a `.gitignore` pre-configured for the selected language.

---


## Usage

```text
Usage: InitRu [OPTIONS] [COMMAND]

Commands:
  c           Scaffold a C project
  python  Scaffold a Python project
  bash    Scaffold a Bash project
  rust    Scaffold a Rust project
  javascript  Scaffold a JavaScript project
  typescript  Scaffold a TypeScript project
  golang  Scaffold a Go project
  php     Scaffold a PHP project
  help    Print this message or the help of the given subcommand(s)

Options:
  -g          initialize a git repo
  -h, --help  Print help
```

Command aliases: `c`, `py`, `sh`, `rs`, `js`, `ty`, `go`, and `ph`.
Framework aliases: `dj` for `python django` and `rt` for `javascript react`.

### Examples

1. **Create a Go project:**
   ```bash
   InitRu golang my_module
   ```

2. **Create a Go project with Git initialization:**
   ```bash
   InitRu -g golang my_module
   ```

3. **Create a standard Python project:**
   ```bash
   InitRu python my_project
   ```

4. **Create a Python project with Git initialization:**
   ```bash
   InitRu -g python my_project
   ```

5. **Create a Bash project:**
   ```bash
   InitRu bash my_script
   ```

6. **Create a Bash project with Git initialization:**
   ```bash
   InitRu -g bash my_script
   ```

7. **Create a Rust project:**
   ```bash
   InitRu rust my_crate
   ```

8. **Create a Rust project with Git initialization:**
   ```bash
   InitRu -g rust my_crate
   ```

9. **Create a JavaScript project:**
   ```bash
   InitRu javascript my_app
   ```

10. **Create a JavaScript project with Git initialization:**
   ```bash
   InitRu -g javascript my_app
   ```

11. **Create a React project:**
   ```bash
   InitRu javascript react my_app
   ```

12. **Create a TypeScript project:**
    ```bash
    InitRu typescript my_app
    ```

13. **Create a React project with Git initialization:**
    ```bash
    InitRu -g javascript react my_app
    ```

14. **Create a Django project:**
    ```bash
    InitRu python django my_site
    ```

15. **Create a Django project with Git initialized:**
    ```bash
    InitRu -g python django my_site
    ```

16. **Create a PHP project:**
    ```bash
    InitRu php my_site
    ```

17. **Create a PHP project with Git initialization:**
    ```bash
    InitRu -g php my_site
    ```

18. **Display help:**
    ```bash
    InitRu -h
    InitRu python -h
    InitRu python django -h
    InitRu bash -h
    InitRu rust -h
    InitRu javascript -h
    InitRu javascript react -h
    InitRu typescript -h
    InitRu golang -h
    InitRu php -h
    ```

---


## License

This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for complete details.

Copyright (c) 2026 fonta81.
