# Native Build CI Matrix Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Verify native release builds on Windows, Linux and macOS using the repository's existing platform-specific wrappers.

**Architecture:** Keep `build.bat` and `build.sh` as thin wrappers around Cargo. Add a dedicated `Native Builds` GitHub Actions workflow that invokes the correct wrapper, checks the native artifact and uploads a package per OS; leave the existing `Build & Test` workflow focused on quality checks.

**Tech Stack:** Rust 1.98.1, Cargo, GitHub Actions, Windows PowerShell, POSIX shell.

## Global Constraints

- Build `wt-server` in release mode with `cargo build --release -p wt-server`.
- Windows output is `target/release/wt-tracker.exe`; Linux and macOS output is `target/release/wt-tracker`.
- Native builds only; cross-compilation requires external target linkers and SDKs and is outside this plan.
- Keep the existing Ubuntu format, Clippy, workspace tests and other CI jobs unchanged.
- This archive has no Git metadata, so changes cannot be committed here.

---

### Task 1: Add native build CI matrix

**Files:**
- Create: `.github/workflows/native-build.yml`
- Modify: `.github/workflows/ci.yml`

- [x] Add a `native-build` job with matrix `ubuntu-latest`, `windows-latest`, `macos-latest`.
- [x] Check out the repository and install the pinned Rust toolchain with `actions-rust-lang/setup-rust-toolchain@v1`.
- [x] On Windows run `./build.bat` with PowerShell; on Linux and macOS run `sh ./build.sh` with Bash.
- [x] Verify `target/release/wt-tracker.exe` on Windows and executable `target/release/wt-tracker` on Linux/macOS.
- [x] Package each native binary with `.env.example`, README, LICENSE and NOTICE and upload it as an OS/architecture-specific workflow artifact.
- [x] Keep the existing Ubuntu `check`, spec, differential, fuzz and Autobahn jobs unchanged.

### Task 2: Clarify native build instructions

**Files:**
- Modify: `README.md`
- Modify: `CHANGELOG.md`
- Modify: `docs/SPEC.md`
- Modify: `docs/superpowers/specs/2026-12-01-native-build-ci-matrix-design.md`
- Modify: `docs/superpowers/plans/2026-12-01-native-build-ci-matrix.md`

- [x] State that `build.bat` is the Windows native wrapper and `build.sh` is the Linux/macOS native wrapper.
- [x] State that the CI matrix checks and uploads all three native packages and that cross-compilation from one OS to another is not provided.

### Task 3: Verify the change

**Files:** none

- [x] Run `build.bat` on Windows and `build.sh` in Git Bash to verify both wrappers and output paths.
- [x] Check the workflow syntax and matrix; existing Ubuntu quality job and test matrix remain present and unchanged.
- [x] Note that native Linux/macOS builds are delegated to the CI runners; this Windows archive cannot execute those runners locally.
