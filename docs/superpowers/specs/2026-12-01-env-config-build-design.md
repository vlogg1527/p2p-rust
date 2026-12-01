# Cross-platform Build and Environment Configuration Design

## Goal

Build the `wt-tracker` binary on Windows, Linux, and macOS with platform-native scripts, and replace the binary's `config.json` file input with a `.env` file and process environment variables.

## Design

- `build.bat` and `build.sh` both invoke `cargo build --release -p wt-server` and report the platform-native output path.
- The binary reads `.env` by default; an optional first argument selects another dotenv file. Process environment values override values in the file.
- Environment keys configure one primary WebSocket listener and its TLS/WebSocket settings, tracker behavior, access rules, worker settings, and the optional metrics listener. Comma-separated origin lists support the existing origin filters.
- Missing keys retain existing `Config` defaults. Invalid values or invalid combinations fail startup with a configuration error.
- Internal `Config::from_json` remains available for library callers and tests; the standalone binary no longer reads `config.json`.
- `.env.example` documents deployable settings; `.env` is ignored by Git. README, changelog, server spec, and the Oracle install guide describe the new workflow.
- `loadtest/run.sh` keeps JSON for the JS trackers and generates a per-target, per-protocol `.env` for the standalone Rust binary, including TLS and metrics settings.

## Verification

Run the repository's Rust format, workspace tests, Clippy, spec check, and differential test where its JS dependency is available. Inspect both build scripts and their platform-specific invocation paths.
