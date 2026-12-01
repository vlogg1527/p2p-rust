//! `wt-tracker [.env]`: reads the given dotenv file, or `./.env`, or uses defaults.
//! SIGTERM / SIGINT: graceful shutdown (a second one stops at once).
//! SIGHUP: reload the TLS certificates.

use std::process::ExitCode;
use std::time::Duration;

use wt_server::{Config, event};

fn main() -> ExitCode {
    // The SIGHUP handler first: until a handler is installed, SIGHUP terminates the process, and
    // systemd sees that as a clean exit (`Restart=on-failure` would not start it again). A
    // SIGHUP during startup (e.g. `systemctl reload` right after a start) is kept and handled as
    // a reload once the server runs.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("signal runtime");
    let hangup = Hangup::install(&runtime);

    let path = std::env::args().nth(1).unwrap_or_else(|| ".env".into());
    let mut env = match read_dotenv(&path) {
        Ok(env) => env,
        Err(e) => {
            event!(Error, "config_read_failed", path = path, error = e);
            return ExitCode::FAILURE;
        }
    };
    // Values set by the service manager / container environment take precedence over .env.
    env.extend(std::env::vars());

    let config = match Config::from_env(&env) {
        Ok(config) => config,
        Err(e) => {
            event!(Error, "config_invalid", path = path, error = e);
            return ExitCode::FAILURE;
        }
    };
    // Validated by `from_env`.
    wt_server::logging::init(
        config
            .log_level()
            .unwrap_or(wt_server::logging::Level::Info),
    );
    for warning in config.warnings() {
        event!(Warn, "config_warning", message = warning);
    }
    let timeout = Duration::from_secs(config.shutdown_timeout);
    let placement = config.placement.clone().unwrap_or_else(|| "content".into());

    let server = match wt_server::start(config) {
        Ok(server) => server,
        Err(e) => {
            event!(Error, "start_failed", error = e);
            return ExitCode::FAILURE;
        }
    };
    for addr in server.local_addrs() {
        event!(Info, "listening", addr = addr);
    }
    if let Some(addr) = server.metrics_addr() {
        event!(Info, "metrics_listening", addr = addr);
    }
    event!(
        Info,
        "started",
        version = env!("CARGO_PKG_VERSION"),
        workers = server.workers(),
        placement = placement
    );

    runtime.block_on(async {
        reload_on_hangup(&server, hangup).await;
        event!(
            Info,
            "shutting_down",
            timeout_s = timeout.as_secs(),
            note = "closing connections; a second signal stops now"
        );
        let graceful = tokio::task::spawn_blocking(move || server.shutdown_gracefully(timeout));
        tokio::select! {
            _ = graceful => {
                event!(Info, "stopped");
                ExitCode::SUCCESS
            }
            _ = signal() => {
                event!(Warn, "stopped_without_waiting");
                // Not a return: dropping the runtime would wait for the graceful shutdown.
                std::process::exit(1)
            }
        }
    })
}

fn read_dotenv(path: &str) -> Result<std::collections::HashMap<String, String>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && path == ".env" => {
            return Ok(Default::default());
        }
        Err(e) => return Err(e.to_string()),
    };
    let mut values = std::collections::HashMap::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!(".env line {} must be KEY=VALUE", index + 1))?;
        let key = key.trim();
        if key.is_empty()
            || !key
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(format!(
                ".env line {} has an invalid variable name",
                index + 1
            ));
        }
        let value = value.trim();
        let value = if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            &value[1..value.len() - 1]
        } else {
            value.split_once(" #").map_or(value, |(v, _)| v).trim_end()
        };
        values.insert(key.to_owned(), value.to_owned());
    }
    Ok(values)
}

/// The SIGHUP handler (Unix), installed before anything else.
struct Hangup(#[cfg(unix)] tokio::signal::unix::Signal);

impl Hangup {
    fn install(runtime: &tokio::runtime::Runtime) -> Self {
        let _context = runtime.enter();
        Self(
            #[cfg(unix)]
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup())
                .expect("SIGHUP handler"),
        )
    }
}

/// Until SIGINT / SIGTERM: on Unix, every SIGHUP reloads the TLS certificates (spec §13.6).
async fn reload_on_hangup(server: &wt_server::Server, hangup: Hangup) {
    #[cfg(unix)]
    {
        let Hangup(mut hangup) = hangup;
        let stop = signal();
        tokio::pin!(stop);
        loop {
            tokio::select! {
                _ = &mut stop => return,
                _ = hangup.recv() => {
                    event!(Info, "reload_requested", signal = "SIGHUP");
                    server.request_tls_reload();
                }
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (server, hangup);
        signal().await;
    }
}

/// SIGINT (Ctrl-C) or, on Unix, SIGTERM (docker stop, systemd).
async fn signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate()).expect("SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}
