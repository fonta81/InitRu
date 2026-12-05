# Flatten CLI Dispatch Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Simplify `src/cli/run.rs` by replacing the nested Python/JavaScript matches with one explicit command-dispatch match.

**Architecture:** Keep `run()` as the CLI's central dispatcher and retain its direct calls to `make::*`. Represent each Python and JavaScript path as a top-level pattern arm, preserving the existing validation errors and generator routes.

**Tech Stack:** Rust 2024, Clap 4 derive, Cargo integration tests.

**Spec:** `docs/superpowers/specs/2026-12-05-flatten-cli-dispatch-design.md`

**Work Branch:** `refactor/Django-React-subcommands`

## Global Constraints

- Use one top-level `match` over `cli.command`; do not nest a `match` inside a command arm.
- Preserve the current routes for base Python/JavaScript scaffolds, Django, React, and all other commands.
- Preserve the current Python/JavaScript missing-name and mixed-name/framework validation messages.
- Keep argument parsing, global Git flag forwarding, generators, and final `InitError` handling unchanged.

## Review Focus

- A named Python invocation still calls `make::python` — pin with `base_language_commands_still_reach_their_generators` in Task 1.
- A named JavaScript invocation still calls `make::javascript` — pin with the same Task 1 test.
- Nested Django and React invocations still reach their matching generators — retain the Django and React integration tests in Task 1.
- Missing names and simultaneous base/framework inputs still fail — retain the missing-name test and add `language_rejects_base_name_and_framework_together` in Task 1.
- Other commands and no-command behavior remain unchanged — run the full Cargo suite in Task 1.

---

### Task 1: Flatten the command dispatcher

**Files:**
- Modify: `src/cli/run.rs`
- Modify: `tests/cli.rs`
- Create: `tests/base_languages.rs`

**Interfaces:**
- Consumes: `Cli.command: Option<Commands>`, `Cli.git: bool`, and the existing Python/JavaScript framework enums.
- Produces: the same `Result<(), InitError>` dispatch outcomes and messages as the current `run()`.

- [ ] **Step 1: Add behavior-characterization tests**

Add `base_language_commands_still_reach_their_generators` in `tests/base_languages.rs`. Invoke `python PyProject` with a stub `python3` that records arguments and exits successfully; assert `PyProject/src/main.py` exists and the call log is exactly `-m venv PyProject/.venv\n`. Then invoke `javascript JsProject`; assert `JsProject/src/main.js` exists and `package.json` contains `"start": "node src/main.js"`.

Extend `language_requires_a_name_when_no_framework_is_selected` in `tests/cli.rs` to assert the Python and JavaScript validation messages remain unchanged. Add `language_rejects_base_name_and_framework_together`; assert `python Base django Site` fails with `No combine un nombre de proyecto con un framework de Python.` and `javascript Base react App` fails with `No combine un nombre de proyecto con un framework de JavaScript.`.

- [ ] **Step 2: Run the characterization tests before refactoring**

Run: `cargo test --test base_languages --test cli --test django --test react`
Expected: PASS against the current implementation. This is a behavior-preserving refactor; these tests characterize existing behavior rather than introduce new behavior.

- [ ] **Step 3: Flatten the dispatch match in `src/cli/run.rs`**

Keep a single `match cli.command` and replace each nested Python/JavaScript match with direct arms for: `(Some(name), None)` base generation, `(None, Some(Django/React { name }))` framework generation, `(None, None)` missing-name validation, and `(Some(_), Some(_))` mixed-input validation. Preserve the existing error strings exactly and leave the other command arms and final error handling unchanged.

- [ ] **Step 4: Run formatting and the full test suite**

Run: `cargo fmt --check && cargo test`
Expected: PASS with all integration tests green.

- [ ] **Step 5: Verify the structural requirement**

Inspect `src/cli/run.rs` and confirm command dispatch contains one `match cli.command` and no nested `match` expressions.

- [ ] **Step 6: Commit the refactor and its design artifacts**

```bash
git add src/cli/run.rs tests/cli.rs tests/base_languages.rs
git add -f docs/superpowers/specs/2026-12-05-flatten-cli-dispatch-design.md docs/superpowers/plans/2026-12-05-flatten-cli-dispatch.md
git commit -m "refactor: flatten CLI command dispatch"
```
