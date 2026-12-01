# wt-tracker-rust

[![Build & Test](https://github.com/vlogg1527/p2p-rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/vlogg1527/p2p-rust/actions/workflows/ci.yml?query=branch%3Amain)
[![Native Builds](https://github.com/vlogg1527/p2p-rust/actions/workflows/native-build.yml/badge.svg?branch=main)](https://github.com/vlogg1527/p2p-rust/actions/workflows/native-build.yml?query=branch%3Amain)

A high-performance, multi-core [WebTorrent](https://webtorrent.io/) tracker written in Rust. This
project is a Rust port of [wt-tracker](https://github.com/Novage/wt-tracker), built for
[p2p-media-loader](https://github.com/Novage/p2p-media-loader) and other WebTorrent clients.

## Highlights

- **Wire-compatible:** the protocol matches the JavaScript tracker; differential tests compare
  Rust and JavaScript behavior and wire messages.
- **Multi-core:** tracker state is sharded across workers. Swarms for the same content share a
  shard, and connections route to that shard after their first announce.
- **Efficient WebSockets:** the server implements RFC 6455 framing and permessage-deflate, with TLS
  provided by rustls. It passes all 517 Autobahn cases over both `ws` and `wss`.
- **Observable:** optional Prometheus metrics, logfmt events, and a Grafana dashboard with alert
  rules are available in [`monitoring/`](monitoring/README.md).
- **Low memory use:** benchmark runs measured 6–7 KiB per connection without TLS and about 12 KiB
  with TLS. See the workload and full results in [Performance](#performance) and
  [specification §11](docs/SPEC.md#11-performance-results).

## Performance

The following results were measured on an Apple M1 with the client and server on the same machine,
100 swarms, 10 offers per announce, and every offer answered. See
[`loadtest/run.sh`](loadtest/run.sh) and the full [results](docs/SPEC.md#11-performance-results).

| Workload | Server | CPU µs/message | KiB/connection | RTT p50 |
|---|---|---:|---:|---:|
| 3,000 connections; announce every 5 s | JavaScript tracker | 21.4 | 35.4 | 0.50 ms |
| | Rust, 1 worker | **10.4** | **5.8** | **0.24 ms** |
| 4,000 connections; 128k messages/s | JavaScript tracker | 5.5 | 27.5 | 0.58 ms |
| | Rust, 1 worker | **3.6** | **6.3** | **0.27 ms** |
| | Rust, all cores | 4.8 | 6.7 | 0.29 ms |

The reference production deployment and its operating details are described in
[100k P2P Video Peers on the Oracle Cloud Always Free Tier](https://novage.com.ua/blog/100k-p2p-video-peers-on-the-oracle-cloud-always-free-tier).

## Quick start

### Build from source

Requires Rust 1.98 or newer. The repository pins the tested toolchain in `rust-toolchain.toml`.

On Linux or macOS:

```sh
sh ./build.sh
cp .env.example .env
./target/release/wt-tracker
```

On Windows, from PowerShell:

```powershell
.\build.bat
Copy-Item .env.example .env
.\target\release\wt-tracker.exe
```

Each script builds a binary for the operating system where it runs. To build for Windows, Linux,
and macOS in one workflow, use [Native Builds](https://github.com/vlogg1527/p2p-rust/actions/workflows/native-build.yml).
It builds on native runners and publishes one downloadable package per OS; it does not cross-compile.

### Download a prebuilt binary

Open [Native Builds](https://github.com/vlogg1527/p2p-rust/actions/workflows/native-build.yml), select a
successful run, and download the matching artifact:

| Artifact | Platform |
|---|---|
| `wt-tracker-Windows-X64` | Windows x64 |
| `wt-tracker-Linux-X64` | Linux x64 |
| `wt-tracker-macOS-ARM64` | macOS on Apple Silicon |

Each package contains the executable, `.env.example`, `README.md`, `LICENSE`, and `NOTICE`. No Rust,
Cargo, Node.js, or PM2 is needed on the server when using a prebuilt binary.

## Configuration

The standalone binary reads `KEY=VALUE` settings from `.env` in its working directory. You can pass
another dotenv file as the first argument. Environment variables supplied by the process manager
override values in the file. Copy `.env.example` to `.env` and edit it for a new deployment; keep the
real `.env` out of version control.

For example, this configuration listens on port 8000 and exposes metrics only on localhost:

```dotenv
HOST=0.0.0.0
PORT=8000
WORKERS=4
METRICS_ENABLED=true
METRICS_HOST=127.0.0.1
METRICS_PORT=9100
```

The full setting list, accepted values, and defaults are in [.env.example](.env.example) and
[specification §13.1](docs/SPEC.md#131-binary-configuration-env). By default, the tracker listens
on `ws://0.0.0.0:8000`.

## Deployment and operations

- Run the prebuilt binary as a background service on [aaPanel/Linux, macOS, or Windows](docs/deploy.md).
- For an Oracle Cloud Ampere A1 setup with TLS certificates, firewall rules, and systemd, see the
  [Oracle deployment guide](docs/install-oracle-ampere-a1.md).
- View the embedded admin dashboard and Prometheus setup in the
  [monitoring guide](monitoring/README.md).

The main listener provides `GET /stats.json` and serves `GET /` when `INDEX_HTML` is configured.
When the metrics listener is enabled, it provides `/metrics`, `/swarms`, `/origins`, and
`/stats.json`. Its dashboard is served at `/` and `/dashboard` when metrics-listener Basic Auth is
configured.

Logs are logfmt records written to stderr, which systemd and other service managers can collect.
On Unix, `SIGTERM` and Ctrl-C initiate graceful shutdown. When TLS is configured, `SIGHUP` reloads
certificates without dropping existing connections.

## Project structure

| Path | Purpose |
|---|---|
| `crates/wt-core` | Sans-I/O tracker state and offer routing |
| `crates/wt-proto` | WebTorrent wire protocol parsing and encoding |
| `crates/wt-server` | Multi-core server, WebSockets, TLS, metrics, and dashboard |
| `crates/wt-bench`, `bench/` | Rust benchmarks and matching JavaScript benchmarks |
| `crates/wt-difftest`, `difftest/` | Differential testing against the JavaScript tracker |
| `crates/wt-loadgen`, `loadtest/` | Load generator, load tests, and Autobahn tests |
| `docs/SPEC.md` | Behavior and protocol specification |
| `docs/deploy.md` | Cross-platform deployment instructions |

## Development

[`docs/SPEC.md`](docs/SPEC.md) is the source of truth for tracker behavior. Update it with behavior
changes. Before opening a pull request, run:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node difftest/run.ts          # requires ../wt-tracker and its node_modules
./scripts/check-spec.sh
```

GitHub Actions runs the quality checks, differential test, fuzz targets, Autobahn suite, and native
build matrix. Benchmarks and load tests are run separately; they regenerate the performance tables
in the specification.

## Security

Please report vulnerabilities as described in [SECURITY.md](SECURITY.md).

## License

Licensed under Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
