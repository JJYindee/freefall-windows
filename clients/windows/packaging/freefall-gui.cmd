@echo off
rem Launch Freefall Windows System Tray & Command Panel without a console window.
setlocal
set "HERE=%~dp0"
start "" powershell -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "%HERE%Freefall-Tray.ps1"
