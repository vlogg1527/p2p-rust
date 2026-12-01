# Cross-platform Build and Environment Configuration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the server with Windows and Unix scripts and configure its binary from dotenv/environment variables.

**Architecture:** Keep the library's typed `Config` API intact while adding a binary-facing dotenv loader and environment-to-config mapping. Add native build wrappers and update all operator documentation to use `.env`.

**Tech Stack:** Rust 1.98.1, Cargo, Windows batch, POSIX shell, dotenv key/value format.

## Global Constraints

- `docs/SPEC.md` is the source of truth and changes with behavior.
- Keep `Config::from_json` for library and test compatibility.
- Process environment values take precedence over dotenv file values.
- Use `build.bat` for Windows and `build.sh` for Linux/macOS.
- Never hand-edit generated performance tables in §11.

---

### Task 1: Load binary configuration from dotenv and environment

**Files:** `crates/wt-server/src/main.rs`, `crates/wt-server/src/config.rs`

- [x] Add dotenv parsing with line-numbered errors, comments, optional matching quotes, and process-environment precedence.
- [x] Map documented environment keys to the existing typed configuration fields and retain defaults for omitted values.
- [x] Make the binary accept an optional dotenv path, defaulting to `.env`; report file/parse/validation failures through existing log events.
- [x] Keep library JSON parsing unchanged.

### Task 2: Add cross-platform build scripts and environment template

**Files:** `build.bat`, `build.sh`, `.env.example`, `.gitignore`, delete `config.json`

- [x] Build `wt-server` in release mode using Cargo from both scripts and propagate its exit status.
- [x] Document all binary environment keys and safe defaults in `.env.example`; ignore the real `.env` file.
- [x] Remove the old JSON sample after the replacement template is complete.

### Task 3: Update operator documentation and specification

**Files:** `README.md`, `CHANGELOG.md`, `docs/SPEC.md`, `docs/install-oracle-ampere-a1.md`

- [x] Replace binary usage and deployment examples with dotenv instructions.
- [x] Describe defaults, override order, supported keys, and parse errors in server spec §13.1.
- [x] Add the user-visible configuration/build change under Unreleased.

### Task 4: Verify the change

**Files:** none

- [x] Run `cargo fmt --all --check`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings`.
- [x] Run `node difftest/run.ts` against the CI-pinned JS tracker ref (`fe54783c4f3b82c8cdb38a535185fe0f81c497dd`) using `WT_TRACKER_DIR`.
- [x] Run the Windows release server with `.env` plus process overrides (`WORKERS=4`, `PORT=18999`) and complete `wt-loadgen smoke` including offers, answers, scrapes and deflate.
- [x] Compare the same `wt-loadgen smoke` transcript against the JS tracker and Rust server on Windows; received messages and deflate results match.
- [x] Exercise `loadtest/run.sh` with reduced load (2 connections per profile, 1 s duration) in a temporary clone; all 25 runs completed and its wire smoke comparison reported `same messages`. Results were kept out of the project benchmark table.
- [x] Fix `loadtest/run.sh` to launch Rust targets with generated `.env` files rather than the retired JSON CLI, and document the test configuration in SPEC §14.
- [x] Run `build.bat` and `build.sh` through Git Bash on Windows; both invoked Cargo successfully and returned success.
- [x] Run `./scripts/check-spec.sh main` in a temporary clone of the official repository because this archive has no Git metadata; it reported `check-spec: ok (docs/SPEC.md updated)`.
- [ ] Run the full default `loadtest/run.sh` on an idle Linux host and regenerate §11; this Windows host is busy and WSL cannot attach its missing Ubuntu `ext4.vhdx`. The reduced 25-run script validation above is not a performance benchmark.
