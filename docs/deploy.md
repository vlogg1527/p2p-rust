# Run the prebuilt server as a service

This guide installs the prebuilt `wt-tracker` binary as a long-running service. The server needs
no Rust, Cargo, Node.js or PM2 on the host. Download the package for the host OS from the
[Native Builds workflow](https://github.com/vlogg1527/p2p-rust/actions/workflows/native-build.yml),
then extract the binary and `.env.example` into the directory shown for that OS.

The current packages are `wt-tracker-Windows-X64`, `wt-tracker-Linux-X64` and
`wt-tracker-macOS-ARM64`. Each package contains the binary, `.env.example`, `README.md`, `LICENSE`
and `NOTICE`.

The server keeps peers and swarms in memory. It does not use SQLite or write tracker state to disk.
The Linux `StateDirectory` below asks systemd to provision a persistent service directory; this
binary does not currently read or write it.

## Linux: aaPanel or another systemd server

Extract `wt-tracker-Linux-X64` so the executable is `/home/wt/wt-tracker` and the template is
`/home/wt/.env.example`. Create the local settings file and make the binary executable:

```bash
cd /home/wt
cp .env.example .env
chmod 755 /home/wt/wt-tracker
chmod 600 /home/wt/.env
```

Ensure `/home` and `/home/wt` allow directory traversal so the dynamic service account can execute
the binary. The `.env` file can remain private because systemd reads it before starting the process.

Edit `/home/wt/.env` before starting the service. Use plain `KEY=VALUE` assignments. The example
below lets systemd read settings from `.env` as root while the tracker runs with a temporary,
unprivileged user. `ExecStart` passes `/dev/null` as the binary's dotenv path so the process does not
need read access to the potentially private `/home/wt/.env`; systemd supplies those settings through
its process environment.

Create `/etc/systemd/system/wt-tracker.service`:

```ini
[Unit]
Description=WT Tracker Rust
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
WorkingDirectory=/home/wt
ExecStart=/home/wt/wt-tracker /dev/null
EnvironmentFile=-/home/wt/.env
DynamicUser=yes
StateDirectory=wt-tracker
Restart=always
RestartSec=3
LimitNOFILE=262144
NoNewPrivileges=true

[Install]
WantedBy=multi-user.target
```

Enable it now and at boot:

```bash
systemctl daemon-reload
systemctl enable --now wt-tracker
systemctl status wt-tracker --no-pager
```

Install a short `wt` command for common operations:

```bash
cat > /usr/local/bin/wt <<'EOF'
#!/bin/sh
case "$1" in
  start)   systemctl start wt-tracker ;;
  stop)    systemctl stop wt-tracker ;;
  restart) systemctl restart wt-tracker ;;
  status)  systemctl status wt-tracker --no-pager ;;
  logs)    journalctl -u wt-tracker -f ;;
  port)    ss -lntp | grep -F 'wt-tracker' || true ;;
  *) echo "Usage: wt {start|stop|restart|status|logs|port}"; exit 2 ;;
esac
EOF
chmod 755 /usr/local/bin/wt
```

Use `wt start`, `wt stop`, `wt restart`, `wt status`, `wt logs` or `wt port`. The listener defaults
to port `8000`; change `PORT` in `.env` to use another port. Allow the selected port in the server
firewall and aaPanel security rules.

To update, stop the service, replace `/home/wt/wt-tracker` with the binary from the new Linux
artifact, then run `chmod 755 /home/wt/wt-tracker && wt start && wt status`. Keep a copy of the
previous binary if you need to roll back.

## macOS: launchd system service

Extract `wt-tracker-macOS-ARM64` into a directory owned by an existing standard macOS account; this
artifact targets Apple Silicon. The service starts at boot and runs as that account, not as root.
For example, use `/Users/USERNAME/wt-tracker`, replacing `USERNAME` below with the account's actual
short name. Copy `.env.example` to `.env`, edit it, and set file permissions:

```bash
cd /Users/USERNAME/wt-tracker
cp .env.example .env
chmod 755 wt-tracker
chmod 600 .env
mkdir -p /Users/USERNAME/Library/Logs
```

Create `/Library/LaunchDaemons/com.wt-tracker.plist`, replacing `USERNAME` in every path:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.wt-tracker</string>
  <key>ProgramArguments</key>
  <array>
    <string>/Users/USERNAME/wt-tracker/wt-tracker</string>
    <string>/Users/USERNAME/wt-tracker/.env</string>
  </array>
  <key>UserName</key><string>USERNAME</string>
  <key>WorkingDirectory</key><string>/Users/USERNAME/wt-tracker</string>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardOutPath</key><string>/Users/USERNAME/Library/Logs/wt-tracker.log</string>
  <key>StandardErrorPath</key><string>/Users/USERNAME/Library/Logs/wt-tracker.log</string>
</dict>
</plist>
```

Register and start it at boot:

```bash
sudo chown root:wheel /Library/LaunchDaemons/com.wt-tracker.plist
sudo chmod 644 /Library/LaunchDaemons/com.wt-tracker.plist
sudo launchctl bootstrap system /Library/LaunchDaemons/com.wt-tracker.plist
sudo launchctl print system/com.wt-tracker
```

launchd starts it at boot and restarts it if it exits. Control and inspect it with:

```bash
sudo launchctl kickstart -k system/com.wt-tracker  # restart
sudo launchctl bootout system/com.wt-tracker       # stop and unload
tail -f /Users/USERNAME/Library/Logs/wt-tracker.log # logs
```

## Windows: Task Scheduler

Extract `wt-tracker-Windows-X64` into `C:\wt`, copy `.env.example` to `.env`, and edit the settings:

```powershell
New-Item -ItemType Directory -Force C:\wt | Out-Null
Copy-Item .env.example C:\wt\.env
```

Create `C:\wt\start-wt-tracker.cmd` so the process runs from the directory containing `.env` and
logs are written to a file. The wrapper restarts the tracker three seconds after it exits:

```bat
@echo off
cd /d C:\wt
:restart
wt-tracker.exe 2>>C:\wt\wt-tracker.log
timeout /t 3 /nobreak >nul
goto restart
```

In an elevated PowerShell window, register a startup task. Task Scheduler retries the wrapper up
to three times if the wrapper itself fails:

```powershell
$action = New-ScheduledTaskAction `
  -Execute "$env:WINDIR\System32\cmd.exe" `
  -Argument '/c "C:\wt\start-wt-tracker.cmd"' `
  -WorkingDirectory 'C:\wt'
$trigger = New-ScheduledTaskTrigger -AtStartup
$settings = New-ScheduledTaskSettingsSet `
  -RestartCount 3 `
  -RestartInterval (New-TimeSpan -Minutes 1) `
  -StartWhenAvailable `
  -MultipleInstances IgnoreNew
Register-ScheduledTask -TaskName 'wt-tracker' -Action $action -Trigger $trigger `
  -Settings $settings -User 'SYSTEM' -RunLevel Highest
Start-ScheduledTask -TaskName 'wt-tracker'
```

Control it from elevated PowerShell:

```powershell
Start-ScheduledTask -TaskName 'wt-tracker'
Stop-ScheduledTask -TaskName 'wt-tracker'
Get-ScheduledTaskInfo -TaskName 'wt-tracker'
Get-Content C:\wt\wt-tracker.log -Tail 50 -Wait
Get-NetTCPConnection -State Listen -LocalPort 8000
```

To restart it, run `Stop-ScheduledTask -TaskName 'wt-tracker'` followed by
`Start-ScheduledTask -TaskName 'wt-tracker'`. The task starts at Windows boot. Restrict access to
`C:\wt\.env` if it contains credentials.
