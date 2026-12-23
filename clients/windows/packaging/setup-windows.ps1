# Freefall Windows Setup Helper (Gemini + Thai + Optional Desktop Shortcut)
# Usage:
#   powershell -ExecutionPolicy Bypass -File .\setup-windows.ps1 [-CreateShortcut]

[CmdletBinding()]
param(
    [switch]$CreateShortcut
)

$ErrorActionPreference = "Stop"
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ConfigDir = Join-Path $env:USERPROFILE ".config\freefall"
$ConfigFile = Join-Path $ConfigDir "config.toml"
$Template = Join-Path $ScriptDir "config.gemini-windows.toml"

Write-Host "=== Freefall Windows Setup (Gemini + Thai) ===" -ForegroundColor Cyan

# 1. Create config from template if not present
if (-not (Test-Path $ConfigDir)) {
    New-Item -ItemType Directory -Path $ConfigDir -Force | Out-Null
}
if (-not (Test-Path $ConfigFile)) {
    if (Test-Path $Template) {
        Copy-Item $Template $ConfigFile
        Write-Host "[OK] Created config: $ConfigFile" -ForegroundColor Green
    } else {
        Write-Host "[WARN] Template not found: $Template" -ForegroundColor Yellow
    }
} else {
    Write-Host "[OK] Existing config kept: $ConfigFile" -ForegroundColor Green
}

# 2. Check GEMINI_API_KEY (never prints the value)
if ($env:GEMINI_API_KEY) {
    Write-Host "[OK] GEMINI_API_KEY is set." -ForegroundColor Green
} else {
    Write-Host "[INFO] GEMINI_API_KEY is not set yet." -ForegroundColor Yellow
    Write-Host "       Run in PowerShell: setx GEMINI_API_KEY `"YOUR_KEY_HERE`"" -ForegroundColor Gray
    Write-Host "       Then open a new terminal window." -ForegroundColor Gray
}

# 3. Check Python / uv
$python = Get-Command python -ErrorAction SilentlyContinue
if ($python) {
    Write-Host "[OK] Python found: $($python.Source)" -ForegroundColor Green
} else {
    Write-Host "[WARN] Python not found on PATH (needed only if running from source)." -ForegroundColor Yellow
}

# 4. Optional Desktop shortcut for Tray GUI
if ($CreateShortcut) {
    $guiLauncher = Join-Path $ScriptDir "Freefall.vbs"
    if (-not (Test-Path $guiLauncher)) {
        $guiLauncher = Join-Path $ScriptDir "freefall-gui.cmd"
    }
    if (Test-Path $guiLauncher) {
        $desktop = [Environment]::GetFolderPath("Desktop")
        $lnkPath = Join-Path $desktop "Freefall.lnk"
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut($lnkPath)
        $shortcut.TargetPath = $guiLauncher
        $shortcut.WorkingDirectory = $ScriptDir
        $shortcut.Description = "Freefall Windows GUI & System Tray"
        $shortcut.Save()
        Write-Host "[OK] Desktop shortcut created: $lnkPath" -ForegroundColor Green
    }
}

Write-Host "`nDone! Run .\freefall-gui.cmd to open the System Tray panel." -ForegroundColor Cyan
