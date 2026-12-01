@echo off
setlocal
cd /d "%~dp0"
cargo build --release -p wt-server
if errorlevel 1 exit /b %errorlevel%
echo Build complete: target\release\wt-tracker.exe
