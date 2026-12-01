[![Build Status](https://github.com/Novage/wt-tracker-rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Novage/wt-tracker-rust/actions/workflows/ci.yml?query=branch%3Amain)

# wt-tracker-rust

A multi-core [WebTorrent](https://webtorrent.io/) tracker in Rust: a port of
[wt-tracker](https://github.com/Novage/wt-tracker) (Node.js + uWebSockets.js), built for
[p2p-media-loader](https://github.com/Novage/p2p-media-loader) and other WebTorrent clients.

- **Wire-compatible with the JS tracker:** same wire protocol (replies are
  byte-identical to the JS tracker's, checked by a differential test).
- **Observable:** Prometheus `/metrics` on a separate listener, optionally HTTPS with a password
  (traffic, compression, closes and rejected messages by reason, CPU per worker, per worker),
  logfmt logs on stderr, and a ready Grafana dashboard with alert rules in
  [`monitoring/`](monitoring/README.md) (free with Grafana Cloud).
- **Multi-core without cross-thread traffic:** one tracker shard per core. The swarms of one piece
  of content (video, audio, every quality) share a shard, and a connection moves to that shard at
  its first announce, so its requests are handled on one core.
- **Own WebSocket implementation:** RFC 6455 framing that reads every connection into one buffer
  per worker thread, as uWebSockets does. TLS (rustls) works on the same buffers, and
  permessage-deflate is negotiated like the JS tracker's default. It passes all 517 cases of the
  Autobahn testsuite over ws and wss.
- **Low memory:** 6–7 KiB per connection under load (about 12 KiB with TLS), against 27–37 KiB
  for the JS tracker.

**Status:** in production since October 2026 at `wss://tracker.novage.com.ua` (Oracle Cloud
Ampere A1, 2 cores, Always Free). How it was ported and how it runs for free:
[100k P2P Video Peers on the Oracle Cloud Always Free Tier](https://novage.com.ua/blog/100k-p2p-video-peers-on-the-oracle-cloud-always-free-tier).
Development continues; open items are listed in
[§12 of the specification](docs/SPEC.md#12-open-items).

## Performance

Load test on an Apple M1: client and server on the same machine, 100 swarms, 10 offers per
announce, every offer answered (`loadtest/run.sh`; full table in
[spec §11](docs/SPEC.md#11-performance-results)).

| Profile | Server | CPU µs / message | KiB / connection | RTT p50 |
|---|---|---:|---:|---:|
| 3000 connections, announce every 5 s | JS tracker | 21.4 | 35.4 | 0.50 ms |
| | Rust, 1 worker | **10.4** | **5.8** | **0.24 ms** |
| 4000 connections, 128k messages/s | JS tracker | 5.5 | 27.5 | 0.58 ms |
| | Rust, 1 worker | **3.6** | **6.3** | **0.27 ms** |
| | Rust, all cores | 4.8 | 6.7 | 0.29 ms |

**In production** at `wss://tracker.novage.com.ua` (Oracle Ampere A1, 2 cores, real
p2p-media-loader peers, ~42k connections): 0.35 cores and 590 MiB, against 1.46 cores and 1.9 GiB
for aquatic_ws on the same host and load; compressing outgoing offers cut egress by ~25% at no
measurable CPU cost ([spec §12](docs/SPEC.md#12-open-items)). The free server handles about 120k
peers on average within its free 10 TB of monthly egress and more than 200k with its 2 cores.

Against [aquatic_ws](https://github.com/greatest-ape/aquatic) (Rust, io_uring) in a Linux
container, for the same traffic, this server uses 1.8–5.4× less CPU and 4–14 KiB per connection
instead of 75–102 KiB (`loadtest/aquatic.sh`).

## Quick start

Requires Rust 1.98 or newer.

```bash
cargo build --release -p wt-server
cp .env.example .env
./target/release/wt-tracker
```

On Windows, use PowerShell:

```powershell
./build.bat
Copy-Item .env.example .env
./target/release/wt-tracker.exe
```

On Linux and macOS, `sh build.sh` builds the native release binary for that OS. CI verifies
native release builds on Windows, Linux and macOS; these wrappers do not cross-compile for another
operating system. To download all three builds from one run, open a PR, push to `main`, or run
**Native Builds** manually from GitHub Actions; each OS job uploads a package with the binary and
`.env.example`.

**Production on Oracle Cloud's Always Free Ampere A1 with Let's Encrypt** (ports, stateless
network rules, certbot renewals without a restart, systemd):
[docs/install-oracle-ampere-a1.md](docs/install-oracle-ampere-a1.md).

Run the prebuilt binary as a background service on aaPanel/Linux, macOS or Windows:
[docs/deploy.md](docs/deploy.md).

Without an argument it reads `./.env` if present, else listens on `ws://0.0.0.0:8000` with
the defaults. Clients connect to `ws://host:8000/` (any path by default). SIGTERM or Ctrl-C
closes every connection with 1001 (Going Away) and exits within `shutdownTimeout` seconds; a
second signal exits at once. SIGHUP reloads the TLS certificates without dropping connections
(have your renewal tool send it, e.g. `systemctl reload`).

## Configuration

The binary reads `KEY=VALUE` settings from `.env`; pass a different dotenv file as its first
argument. Variables already set by the process environment override `.env`. For a fresh checkout,
copy `.env.example` to `.env`. The dotenv file configures one WebSocket listener; metrics can be
enabled on a separate listener. For example:

```dotenv
HOST=0.0.0.0
PORT=443
TLS_CERT_FILE=/etc/wt-tracker/tls/fullchain.pem
TLS_KEY_FILE=/etc/wt-tracker/tls/privkey.pem
WORKERS=8
ALLOW_ORIGINS=https://example.com
METRICS_ENABLED=true
METRICS_HOST=127.0.0.1
METRICS_PORT=9100
```

The complete list and defaults are in [.env.example](.env.example). Origin lists are comma-separated.
Metrics are off unless `METRICS_ENABLED=true`. Keep secrets such as `METRICS_PASSWORD` in the
untracked `.env` or the process environment.

Settings this server adds (all optional):

| Setting | Default | Meaning |
|---|---|---|
| `WORKERS` | number of cores | worker threads (1–64), one tracker shard each |
| `PLACEMENT` | `content` | `content`: swarms follow the content and connections move to them (except Windows, where socket connections stay on worker 0); `hash`: shard by `hash(info_hash)` |
| `REUSE_PORT` | `false` | Linux: one `SO_REUSEPORT` listening socket per worker |
| `MAX_BACKPRESSURE` | 1 MiB | queued outgoing bytes per connection before messages to it are dropped |
| `INDEX_HTML` | `./index.html` if present | page served at `GET /` |
| `SHUTDOWN_TIMEOUT` | `5` | seconds to wait for connections to close on SIGTERM / SIGINT |
| `LOG_LEVEL` | `info` | `error`, `warn`, `info` or `debug` (every connection close with its reason) |
| `METRICS_*` | off | Set `METRICS_ENABLED=true` to expose Prometheus routes; configure HTTPS and basic auth with the corresponding TLS and credential variables |
| `COMPRESS_OUTGOING_MIN_SIZE` | `1024` | with permessage-deflate, compress outgoing messages at least this long (0 = never, like the JS tracker) |
| `OFFER_SELECTION` | `sample` | how offers pick peers: `sample`, `window` or `round_robin` |

Every setting and its exact behaviour: [spec §13.1](docs/SPEC.md#131-binary-configuration-env).
On Windows, socket I/O runs on worker 0 while tracker shard requests still route across `WORKERS`.
Deliberate differences from the JS tracker: [spec §8](docs/SPEC.md#8-differences-from-the-js-fasttracker).

HTTP routes: the WebSocket upgrade on `websockets.path`, `GET /stats.json` (torrents, peers,
connections per listener, memory, workers, uptime; `?infoHash=<hex>` for one swarm) and `GET /`.
With `metrics` set, `GET /metrics` on that listener: Prometheus metrics per worker (messages and
bytes sent / received per kind, rejected messages and closed connections by reason, socket and
compression bytes, placement counters, process and per-worker CPU, file descriptors), `GET
/swarms?top=100`: the largest swarms with their hex info_hash, peers and worker, `GET
/origins?top=100`: open connections per website (`Origin` header), and `GET /stats.json`
([spec §13.7](docs/SPEC.md#137-metrics-swarms-and-origins)). Dashboard, alerts and setup:
[`monitoring/`](monitoring/README.md).

Logs: one logfmt line per event on stderr, e.g. `level=info event=listening addr=0.0.0.0:443`
(no timestamp under systemd / journald; [spec §13.8](docs/SPEC.md#138-logging)).

## Repository

| Path | What |
|---|---|
| `crates/wt-core` | tracker logic (peers, swarms, offer routing), sans-IO |
| `crates/wt-proto` | zero-copy JSON wire protocol, byte-compatible with the JS tracker |
| `crates/wt-server` | the server (binary `wt-tracker`): workers, placement, WebSocket, TLS, compression |
| `crates/wt-bench`, `bench/` | benchmarks, with identical JS benchmarks against `../wt-tracker` |
| `crates/wt-difftest`, `difftest/` | differential test against the JS tracker |
| `crates/wt-loadgen`, `loadtest/` | load generator, load tests (vs JS and aquatic), Autobahn |
| `docs/SPEC.md` | the specification: behaviour, protocol, server, tests, performance |
| `docs/install-oracle-ampere-a1.md` | install guide: Oracle Cloud Ampere A1, certbot, systemd |

## Development

[`docs/SPEC.md`](docs/SPEC.md) is the source of truth for behaviour, and every code change updates
it. [`AGENTS.md`](AGENTS.md) has the rules for people and coding agents. Before a pull request:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
node difftest/run.ts          # needs ../wt-tracker with node_modules
./scripts/check-spec.sh
```

CI runs these on every pull request and push to `main`, with a short fuzzing run of every fuzz
target (`fuzz/`, cargo-fuzz on nightly Rust), plus the Autobahn testsuite on `main`; every
night it runs all of them with 20 minutes of fuzzing per target.
Benchmarks (`bench/run.sh`) and load tests (`loadtest/run.sh`, `loadtest/aquatic.sh`) are run by
hand on an idle machine; they regenerate the tables in spec §11.

## Security

See [SECURITY.md](SECURITY.md).

## License

Apache License 2.0; see [LICENSE](LICENSE) and [NOTICE](NOTICE).
#   p 2 p - r u s t  
 