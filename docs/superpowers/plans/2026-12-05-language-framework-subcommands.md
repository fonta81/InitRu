# Language Framework Subcommands Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make InitRu's first-level commands languages and expose Django and React as nested framework commands.

**Architecture:** Keep root language commands in `src/cli/commands.rs`, define Python and JavaScript framework subcommands in a new `src/cli/frameworks.rs`, and route the nested choices through the existing `src/cli/run.rs` dispatch. Keep base Python and JavaScript scaffolds available directly beneath their language commands.

**Tech Stack:** Rust 2024, Clap 4 derive, Cargo integration tests.

**Spec:** `docs/superpowers/specs/2026-12-05-language-framework-subcommands-design.md`

**Work Branch:** `refactor/Django-React-subcommands`

## Global Constraints

- The first-level commands must be only the languages already supported by InitRu.
- Preserve `initRu python <nombre>` and `initRu javascript <nombre>` for base scaffolds.
- Invoke Django as `initRu python django <nombre>` and React as `initRu javascript react <nombre>`.
- Remove `django`/`dj` and `react`/`rt` as root-level commands; preserve `dj` and `rt` only as aliases within their respective nested framework commands.
- Keep Clap, existing generator functions, and generated project contents unchanged.
- Update CLI tests and both English and Spanish README files.

## Review Focus

- A base Python or JavaScript invocation still reaches its existing generator — cover with existing command tests and root-level CLI checks in Task 1.
- Django and React are available only under their matching languages — cover nested help and reject cross-language framework names in Task 1.
- Existing Django generation and `-g` behavior survive the new path — migrate the existing Django integration invocations in Task 1.
- React's nested route reaches the React generator and keeps its output — add a stubbed npm integration test in Task 1.
- Removed framework root commands do not parse as valid commands — cover both legacy spellings in Task 1.

---

### Task 1: Nest framework commands under languages

**Files:**
- Create: `src/cli/frameworks.rs`
- Modify: `src/cli/commands.rs`
- Modify: `src/cli/mod.rs`
- Modify: `src/cli/run.rs`
- Modify: `tests/cli.rs`
- Modify: `tests/django.rs`
- Create: `tests/react.rs`

**Interfaces:**
- `frameworks.rs` produces `PythonFramework::Django { name: String }` and `JavascriptFramework::React { name: String }`, both Clap subcommand enums; keep `dj` and `rt` as their nested visible aliases.
- `commands.rs` consumes those enums and represents Python and JavaScript with an optional base-project name plus an optional matching framework subcommand.
- `run.rs` dispatches base invocations to `make::python`/`make::javascript` and nested invocations to `make::django`/`make::react`, forwarding the existing global Git flag.
- A Python or JavaScript command with neither a project name nor a framework must fail rather than silently succeed.

- [ ] **Step 1: Add failing CLI hierarchy tests**

In `tests/cli.rs`, update `help_lists_commands_and_aliases` to assert current language commands and aliases remain listed, while the root command table excludes `react`, `rt`, `django`, and `dj`. Add:

- `framework_help_is_scoped_to_its_language`: `python --help` lists `django` and `dj` but not `react`; `javascript --help` lists `react` and `rt` but not `django`.
- `frameworks_are_rejected_under_the_wrong_language`: `python react Demo` and `javascript django Demo` both exit unsuccessfully.
- `legacy_framework_root_commands_are_rejected`: `react Demo` and `django Demo` both exit unsuccessfully.
- `language_requires_a_name_when_no_framework_is_selected`: `python` and `javascript` without arguments both exit unsuccessfully.

- [ ] **Step 2: Run the CLI tests to verify they fail**

Run: `cargo test --test cli`
Expected: FAIL because React and Django are still root commands and are not nested under their languages.

- [ ] **Step 3: Add failing generator-route integration tests**

In `tests/django.rs`, change every generator invocation in `django_creates_named_root_and_invokes_startproject_in_place`, validation/failure tests, and `django_gitignore_is_optional_and_covers_generated_artifacts` to `python django <name>`. Remove `help_lists_the_django_command` because nested help is covered in `tests/cli.rs`. Add `tests/react.rs` using the existing Unix stub-command pattern: `react_creates_project_and_installs_dependencies` runs `javascript react Demo`, stubs `npm` to record calls and exit successfully, asserts `Demo/index.html`, `Demo/src/main.jsx`, and `Demo/src/App.jsx` exist, and asserts recorded calls equal `install react react-dom\ninstall -D vite @vitejs/plugin-react\n`.

- [ ] **Step 4: Run the focused generator tests to verify the new paths fail**

Run: `cargo test --test django --test react`
Expected: FAIL because the nested command forms are not yet recognized.

- [ ] **Step 5: Define nested framework enums in `src/cli/frameworks.rs`**

Add Clap `Subcommand` enums for Python/Django and JavaScript/React, with each project's name as the framework argument and the existing `dj`/`rt` alias attached to its nested framework variant.

- [ ] **Step 6: Update root language command fields in `src/cli/commands.rs`**

Keep all language variants and their existing aliases. For Python and JavaScript, add an optional project-name positional field and an optional nested framework field using the matching enum from `frameworks.rs`. Remove the root React and Django variants and their root aliases.

- [ ] **Step 7: Register the framework module in `src/cli/mod.rs`**

Declare `frameworks` privately alongside `args`, `commands`, and `run`.

- [ ] **Step 8: Dispatch language defaults and nested frameworks in `src/cli/run.rs`**

Route the optional Python and JavaScript framework variants to their existing generator functions. When no framework is selected, route the supplied name to the existing base generator; if neither a name nor framework is supplied, return a user-visible error. Do not alter generator implementations or error handling for other commands.

- [ ] **Step 9: Run formatting and the focused CLI/generator tests**

Run: `cargo fmt --check && cargo test --test cli --test django --test react`
Expected: PASS, including root hierarchy, nested dispatch, old root command rejection, preserved Django behavior, and React output.

- [ ] **Step 10: Commit the CLI and test changes**

```bash
git add src/cli tests/cli.rs tests/django.rs tests/react.rs
git commit -m "feat: nest framework commands under languages"
```

### Task 2: Update bilingual CLI documentation

**Files:**
- Modify: `README.md`
- Modify: `README.es.md`

**Interfaces:**
- Consumes: Task 1's CLI paths: `python django <name>` and `javascript react <name>`.
- Produces: English and Spanish usage sections/examples that list only languages as root commands and demonstrate nested frameworks.

- [ ] **Step 1: Update the English usage and examples**

In `README.md`, remove Django and React from the root command table and root alias list. Change the React and Django examples and help commands to use `javascript react` and `python django`; keep the existing base Python and JavaScript examples unchanged.

- [ ] **Step 2: Update the Spanish usage and examples**

Make the corresponding changes in `README.es.md`, preserving the existing Spanish descriptions and updating framework invocations/help to their nested paths.

- [ ] **Step 3: Check the documented command paths**

Run: `rg -n 'InitRu (react|django)( |$)|^  (react|django) ' README.md README.es.md; test "$?" -eq 1`
Expected: no matches; framework examples use nested paths and root command tables contain only languages.

- [ ] **Step 4: Commit the documentation changes**

```bash
git add README.md README.es.md
git add -f docs/superpowers/specs/2026-12-05-language-framework-subcommands-design.md docs/superpowers/plans/2026-12-05-language-framework-subcommands.md
git commit -m "docs: document nested framework commands"
```
