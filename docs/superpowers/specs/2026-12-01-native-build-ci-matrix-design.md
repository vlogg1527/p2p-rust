# Native Builds on Windows, Linux and macOS

## Goal

Make native release builds available on Windows, Linux and macOS and verify the platform-specific
build wrappers automatically in CI.

## Design

- Keep `build.bat` as the Windows wrapper and `build.sh` as the Linux/macOS wrapper. Each runs
  `cargo build --release -p wt-server` on the host OS and reports the native output path.
- Add a dedicated `Native Builds` GitHub Actions workflow with a matrix for `windows-latest`,
  `ubuntu-latest` and `macos-latest`. It runs for pull requests, pushes to `main` and manual dispatch.
  The Windows runner invokes `build.bat`; Linux and macOS invoke `sh build.sh`.
- Verify that the expected native executable exists after each wrapper completes. Windows expects
  `target/release/wt-tracker.exe`; Linux and macOS expect `target/release/wt-tracker`.
- Package each executable with `.env.example`, `README.md`, `LICENSE` and `NOTICE`, then upload
  it as `wt-tracker-<OS>-<architecture>` from the workflow run. One manual workflow run can then
  produce downloadable artifacts for all three operating systems.
- Keep linting and the full test suite in the existing Ubuntu job. This matrix checks release-build
  portability without multiplying unrelated test runtime.
- Document native builds and the artifact download path on each OS. Cross-compiling another OS's
  binary from one host is outside this change because it requires target-specific Rust toolchains,
  SDKs and linkers.

## Verification

- Run the Windows wrapper locally and the shell wrapper in Git Bash where available.
- Let the CI matrix verify native Windows, Linux and macOS artifacts.
- Confirm the existing Ubuntu format, Clippy and workspace-test job remains unchanged.
