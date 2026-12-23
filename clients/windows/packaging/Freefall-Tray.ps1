# Freefall for Windows - Native GUI, System Tray & Embedded Output Panel
# Uses built-in .NET Windows Forms (zero extra dependencies on Windows 10/11).
# Runs both the Brain server and Freefall client hidden (no CMD popups) and
# streams UTF-8 Thai/English output directly into the GUI log pane.

[CmdletBinding()]
param()

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()

$ScriptDir  = Split-Path -Parent $MyInvocation.MyCommand.Path
$ClientExe  = Join-Path $ScriptDir "bin\freefall-windows.exe"
$BrainCmd   = Join-Path $ScriptDir "freefall-brain.cmd"
$ConfigDir  = Join-Path $env:USERPROFILE ".config\freefall"
$ConfigFile = Join-Path $ConfigDir "config.toml"

$script:BrainProcess = $null
$script:TaskProcess  = $null

# Color palette (modern dark theme)
$BgDark    = [System.Drawing.Color]::FromArgb(20, 22, 28)
$BgSurface = [System.Drawing.Color]::FromArgb(30, 33, 42)
$BgInput   = [System.Drawing.Color]::FromArgb(38, 42, 54)
$Accent    = [System.Drawing.Color]::FromArgb(64, 132, 244)
$Green     = [System.Drawing.Color]::FromArgb(72, 199, 142)
$Red       = [System.Drawing.Color]::FromArgb(241, 70, 104)
$Amber     = [System.Drawing.Color]::FromArgb(255, 190, 92)
$TextMain  = [System.Drawing.Color]::FromArgb(240, 243, 248)
$TextMuted = [System.Drawing.Color]::FromArgb(156, 163, 175)

# Main GUI Window
$form = New-Object System.Windows.Forms.Form
$form.Text = "Freefall for Windows"
$form.Size = New-Object System.Drawing.Size(640, 560)
$form.MinimumSize = New-Object System.Drawing.Size(580, 480)
$form.StartPosition = "CenterScreen"
$form.TopMost = $false
$form.BackColor = $BgDark
$form.ForeColor = $TextMain
$form.Font = New-Object System.Drawing.Font("Segoe UI", 9.5)

# --- Header ---
$pnlHeader = New-Object System.Windows.Forms.Panel
$pnlHeader.Dock = "Top"
$pnlHeader.Height = 52
$pnlHeader.BackColor = $BgSurface
$form.Controls.Add($pnlHeader)

$lblTitle = New-Object System.Windows.Forms.Label
$lblTitle.Text = "Freefall"
$lblTitle.Font = New-Object System.Drawing.Font("Segoe UI", 14, [System.Drawing.FontStyle]::Bold)
$lblTitle.ForeColor = $TextMain
$lblTitle.Location = New-Object System.Drawing.Point(16, 11)
$lblTitle.AutoSize = $true
$pnlHeader.Controls.Add($lblTitle)

$lblSub = New-Object System.Windows.Forms.Label
$lblSub.Text = "Windows GUI · Gemini & ภาษาไทย"
$lblSub.Font = New-Object System.Drawing.Font("Segoe UI", 9)
$lblSub.ForeColor = $TextMuted
$lblSub.Location = New-Object System.Drawing.Point(108, 18)
$lblSub.AutoSize = $true
$pnlHeader.Controls.Add($lblSub)

$lblBrainBadge = New-Object System.Windows.Forms.Label
$lblBrainBadge.Text = "● Brain: ปิดอยู่"
$lblBrainBadge.Font = New-Object System.Drawing.Font("Segoe UI", 9, [System.Drawing.FontStyle]::Bold)
$lblBrainBadge.ForeColor = $TextMuted
$lblBrainBadge.Anchor = "Top,Right"
$lblBrainBadge.Location = New-Object System.Drawing.Point(450, 17)
$lblBrainBadge.Size = New-Object System.Drawing.Size(170, 22)
$lblBrainBadge.TextAlign = "MiddleRight"
$pnlHeader.Controls.Add($lblBrainBadge)

# --- Input Card ---
$pnlBody = New-Object System.Windows.Forms.Panel
$pnlBody.Dock = "Fill"
$pnlBody.Padding = New-Object System.Windows.Forms.Padding(16)
$form.Controls.Add($pnlBody)
$pnlBody.BringToFront()

$lblPrompt = New-Object System.Windows.Forms.Label
$lblPrompt.Text = "พิมพ์คำสั่งให้ Freefall ทำ (Ctrl+Enter เพื่อรัน · กด Esc สองครั้งเพื่อหยุดฉุกเฉิน)"
$lblPrompt.ForeColor = [System.Drawing.Color]::FromArgb(145, 195, 255)
$lblPrompt.Location = New-Object System.Drawing.Point(16, 12)
$lblPrompt.Size = New-Object System.Drawing.Size(590, 22)
$lblPrompt.Anchor = "Top,Left,Right"
$pnlBody.Controls.Add($lblPrompt)

$txtCommand = New-Object System.Windows.Forms.TextBox
$txtCommand.Location = New-Object System.Drawing.Point(16, 38)
$txtCommand.Size = New-Object System.Drawing.Size(590, 70)
$txtCommand.Multiline = $true
$txtCommand.ScrollBars = "Vertical"
$txtCommand.BackColor = $BgInput
$txtCommand.ForeColor = $TextMain
$txtCommand.BorderStyle = "FixedSingle"
$txtCommand.Anchor = "Top,Left,Right"
$txtCommand.Font = New-Object System.Drawing.Font("Segoe UI", 10.5)
$pnlBody.Controls.Add($txtCommand)

# Options row: Mode + Private App + TopMost
$lblMode = New-Object System.Windows.Forms.Label
$lblMode.Text = "โหมด:"
$lblMode.Location = New-Object System.Drawing.Point(16, 121)
$lblMode.Size = New-Object System.Drawing.Size(48, 22)
$pnlBody.Controls.Add($lblMode)

$cmbMode = New-Object System.Windows.Forms.ComboBox
$cmbMode.Location = New-Object System.Drawing.Point(66, 118)
$cmbMode.Size = New-Object System.Drawing.Size(140, 24)
$cmbMode.DropDownStyle = "DropDownList"
$cmbMode.BackColor = $BgInput
$cmbMode.ForeColor = $TextMain
[void]$cmbMode.Items.AddRange(@("dry-run", "background", "guide", "drive"))
$cmbMode.SelectedIndex = 0
$pnlBody.Controls.Add($cmbMode)

$lblApp = New-Object System.Windows.Forms.Label
$lblApp.Text = "Private App:"
$lblApp.Location = New-Object System.Drawing.Point(222, 121)
$lblApp.Size = New-Object System.Drawing.Size(78, 22)
$pnlBody.Controls.Add($lblApp)

$txtApp = New-Object System.Windows.Forms.TextBox
$txtApp.Location = New-Object System.Drawing.Point(302, 118)
$txtApp.Size = New-Object System.Drawing.Size(150, 24)
$txtApp.BackColor = $BgInput
$txtApp.ForeColor = $TextMain
$txtApp.BorderStyle = "FixedSingle"
$pnlBody.Controls.Add($txtApp)

$chkTop = New-Object System.Windows.Forms.CheckBox
$chkTop.Text = "อยู่บนสุดเสมอ"
$chkTop.Location = New-Object System.Drawing.Point(472, 119)
$chkTop.Size = New-Object System.Drawing.Size(130, 22)
$chkTop.ForeColor = $TextMuted
$chkTop.Add_CheckedChanged({ $form.TopMost = $chkTop.Checked })
$pnlBody.Controls.Add($chkTop)

$lblHint = New-Object System.Windows.Forms.Label
$lblHint.Text = "dry-run = แค่แผนไม่คลิก | background = ต้องระบุ Private App (เช่น notepad) | drive = ควบคุมจริง (มีกล่องยืนยัน)"
$lblHint.Location = New-Object System.Drawing.Point(16, 149)
$lblHint.Size = New-Object System.Drawing.Size(590, 20)
$lblHint.Font = New-Object System.Drawing.Font("Segoe UI", 8)
$lblHint.ForeColor = $TextMuted
$lblHint.Anchor = "Top,Left,Right"
$pnlBody.Controls.Add($lblHint)

# Buttons row
$btnRun = New-Object System.Windows.Forms.Button
$btnRun.Text = "▶  Run Task"
$btnRun.Location = New-Object System.Drawing.Point(16, 176)
$btnRun.Size = New-Object System.Drawing.Size(128, 36)
$btnRun.BackColor = $Accent
$btnRun.ForeColor = [System.Drawing.Color]::White
$btnRun.FlatStyle = "Flat"
$btnRun.FlatAppearance.BorderSize = 0
$btnRun.Font = New-Object System.Drawing.Font("Segoe UI", 9.5, [System.Drawing.FontStyle]::Bold)
$pnlBody.Controls.Add($btnRun)

$btnStop = New-Object System.Windows.Forms.Button
$btnStop.Text = "■  Stop"
$btnStop.Location = New-Object System.Drawing.Point(152, 176)
$btnStop.Size = New-Object System.Drawing.Size(88, 36)
$btnStop.BackColor = $BgSurface
$btnStop.ForeColor = $Red
$btnStop.FlatStyle = "Flat"
$btnStop.Enabled = $false
$pnlBody.Controls.Add($btnStop)

$btnBrain = New-Object System.Windows.Forms.Button
$btnBrain.Text = "Start Brain"
$btnBrain.Location = New-Object System.Drawing.Point(252, 176)
$btnBrain.Size = New-Object System.Drawing.Size(116, 36)
$btnBrain.BackColor = $BgSurface
$btnBrain.ForeColor = $TextMain
$btnBrain.FlatStyle = "Flat"
$pnlBody.Controls.Add($btnBrain)

$btnConfig = New-Object System.Windows.Forms.Button
$btnConfig.Text = "Config"
$btnConfig.Location = New-Object System.Drawing.Point(376, 176)
$btnConfig.Size = New-Object System.Drawing.Size(96, 36)
$btnConfig.BackColor = $BgSurface
$btnConfig.ForeColor = $TextMain
$btnConfig.FlatStyle = "Flat"
$pnlBody.Controls.Add($btnConfig)

$btnClear = New-Object System.Windows.Forms.Button
$btnClear.Text = "ล้างผลลัพธ์"
$btnClear.Location = New-Object System.Drawing.Point(480, 176)
$btnClear.Size = New-Object System.Drawing.Size(126, 36)
$btnClear.BackColor = $BgSurface
$btnClear.ForeColor = $TextMuted
$btnClear.FlatStyle = "Flat"
$btnClear.Anchor = "Top,Right"
$pnlBody.Controls.Add($btnClear)

# Embedded Log Output (no CMD window popup!)
$lblLog = New-Object System.Windows.Forms.Label
$lblLog.Text = "ผลลัพธ์การทำงาน (Output):"
$lblLog.Location = New-Object System.Drawing.Point(16, 224)
$lblLog.Size = New-Object System.Drawing.Size(220, 20)
$lblLog.ForeColor = $TextMuted
$pnlBody.Controls.Add($lblLog)

$txtLog = New-Object System.Windows.Forms.RichTextBox
$txtLog.Location = New-Object System.Drawing.Point(16, 246)
$txtLog.Size = New-Object System.Drawing.Size(590, 210)
$txtLog.ReadOnly = $true
$txtLog.BackColor = [System.Drawing.Color]::FromArgb(14, 16, 21)
$txtLog.ForeColor = [System.Drawing.Color]::FromArgb(220, 226, 236)
$txtLog.Font = New-Object System.Drawing.Font("Consolas", 9.2)
$txtLog.BorderStyle = "FixedSingle"
$txtLog.Anchor = "Top,Bottom,Left,Right"
$pnlBody.Controls.Add($txtLog)

# Status Bar
$lblStatus = New-Object System.Windows.Forms.Label
$lblStatus.Text = "พร้อมใช้งาน · ปิดหน้าต่าง (X) เพื่อซ่อนลง System Tray"
$lblStatus.Location = New-Object System.Drawing.Point(16, 464)
$lblStatus.Size = New-Object System.Drawing.Size(590, 22)
$lblStatus.ForeColor = $Green
$lblStatus.Anchor = "Bottom,Left,Right"
$pnlBody.Controls.Add($lblStatus)

# Helper: thread-safe append to log
function Write-Log([string]$Line, [System.Drawing.Color]$Color = $TextMain) {
    if ($null -eq $Line) { return }
    $action = {
        $txtLog.SelectionStart = $txtLog.TextLength
        $txtLog.SelectionLength = 0
        $txtLog.SelectionColor = $Color
        $txtLog.AppendText("$Line`r`n")
        $txtLog.ScrollToCaret()
    }
    if ($txtLog.InvokeRequired) {
        $txtLog.BeginInvoke($action) | Out-Null
    } else {
        & $action
    }
}

function Set-Status([string]$Text, [System.Drawing.Color]$Color = $Green) {
    $action = {
        $lblStatus.Text = $Text
        $lblStatus.ForeColor = $Color
    }
    if ($lblStatus.InvokeRequired) {
        $lblStatus.BeginInvoke($action) | Out-Null
    } else {
        & $action
    }
}

function Update-BrainBadge {
    if ($script:BrainProcess -and -not $script:BrainProcess.HasExited) {
        $lblBrainBadge.Text = "● Brain: กำลังทำงาน"
        $lblBrainBadge.ForeColor = $Green
        $btnBrain.Text = "Stop Brain"
    } else {
        $lblBrainBadge.Text = "● Brain: ปิดอยู่"
        $lblBrainBadge.ForeColor = $TextMuted
        $btnBrain.Text = "Start Brain"
    }
}

function Toggle-FreefallBrain {
    if ($script:BrainProcess -and -not $script:BrainProcess.HasExited) {
        try {
            $script:BrainProcess.Kill()
            $script:BrainProcess = $null
            Write-Log "[brain] หยุด Brain Server แล้ว" $Amber
            Set-Status "หยุด Brain Server แล้ว" $Amber
        } catch {
            Write-Log "[brain] หยุดไม่สำเร็จ: $_" $Red
        }
        Update-BrainBadge
        return
    }
    if (-not (Test-Path $BrainCmd)) {
        Write-Log "[brain] ไม่พบ $BrainCmd กรุณาติดตั้งจาก MSI หรือรัน freefall serve ใน terminal" $Red
        Set-Status "ไม่พบไฟล์ freefall-brain.cmd" $Red
        return
    }
    try {
        $psi = New-Object System.Diagnostics.ProcessStartInfo
        $psi.FileName = "cmd.exe"
        $psi.Arguments = "/c `"$BrainCmd`" --only-named-hosted"
        $psi.UseShellExecute = $false
        $psi.CreateNoWindow = $true
        $psi.RedirectStandardOutput = $true
        $psi.RedirectStandardError = $true
        $psi.StandardOutputEncoding = [System.Text.Encoding]::UTF8
        $psi.StandardErrorEncoding = [System.Text.Encoding]::UTF8

        $proc = New-Object System.Diagnostics.Process
        $proc.StartInfo = $psi
        $proc.EnableRaisingEvents = $true

        $proc.Add_OutputDataReceived({
            if ($EventArgs.Data) { Write-Log "[brain] $($EventArgs.Data)" $TextMuted }
        })
        $proc.Add_ErrorDataReceived({
            if ($EventArgs.Data) { Write-Log "[brain] $($EventArgs.Data)" $Amber }
        })
        [void]$proc.Start()
        $proc.BeginOutputReadLine()
        $proc.BeginErrorReadLine()
        $script:BrainProcess = $proc
        Write-Log "[brain] เริ่มต้น Brain Server แล้ว (ซ่อนหน้าต่าง CMD)" $Green
        Set-Status "Brain Server กำลังทำงาน" $Green
    } catch {
        Write-Log "[brain] เริ่มไม่สำเร็จ: $_" $Red
        Set-Status "เริ่ม Brain ไม่สำเร็จ" $Red
    }
    Update-BrainBadge
}

function Run-FreefallTask {
    if ($script:TaskProcess -and -not $script:TaskProcess.HasExited) {
        Set-Status "มีคำสั่งกำลังทำงานอยู่ กด Stop ก่อน" $Amber
        return
    }
    $task = $txtCommand.Text.Trim()
    if ([string]::IsNullOrWhiteSpace($task)) {
        Set-Status "กรุณาพิมพ์คำสั่งก่อนกด Run Task" $Amber
        return
    }
    if (-not (Test-Path $ClientExe)) {
        Write-Log "[error] ไม่พบ $ClientExe" $Red
        Write-Log "        กรุณา build ด้วย cargo build --release หรือติดตั้งจาก Freefall MSI" $TextMuted
        Set-Status "ไม่พบ freefall-windows.exe" $Red
        return
    }
    $mode = $cmbMode.SelectedItem.ToString()
    $app  = $txtApp.Text.Trim()
    if ($mode -eq "background" -and [string]::IsNullOrWhiteSpace($app)) {
        Set-Status "โหมด background ต้องระบุ Private App (เช่น notepad)" $Amber
        return
    }

    $argsList = @("--mode", $mode, "--text", $task)
    if (-not [string]::IsNullOrWhiteSpace($app)) {
        $argsList += @("--private", $app)
    }
    if ($mode -eq "drive") {
        $argsList += "--accept-drive"
    }
    $argString = ($argsList | ForEach-Object {
        if ($_ -match '[\s"]') { "`"$($_ -replace '"','\"')`"" } else { $_ }
    }) -join " "

    Write-Log "──────────────────────────────" $TextMuted
    Write-Log "> ($mode) $task" ([System.Drawing.Color]::FromArgb(145, 195, 255))

    try {
        $psi = New-Object System.Diagnostics.ProcessStartInfo
        $psi.FileName = $ClientExe
        $psi.Arguments = $argString
        $psi.UseShellExecute = $false
        $psi.CreateNoWindow = $true
        $psi.RedirectStandardOutput = $true
        $psi.RedirectStandardError = $true
        $psi.StandardOutputEncoding = [System.Text.Encoding]::UTF8
        $psi.StandardErrorEncoding = [System.Text.Encoding]::UTF8

        $proc = New-Object System.Diagnostics.Process
        $proc.StartInfo = $psi
        $proc.EnableRaisingEvents = $true

        $proc.Add_OutputDataReceived({
            if ($EventArgs.Data) { Write-Log $EventArgs.Data $TextMain }
        })
        $proc.Add_ErrorDataReceived({
            if ($EventArgs.Data) { Write-Log $EventArgs.Data $Amber }
        })
        $proc.Add_Exited({
            $code = $Event.Sender.ExitCode
            $form.BeginInvoke([Action]{
                $btnRun.Enabled = $true
                $btnStop.Enabled = $false
                $script:TaskProcess = $null
                if ($code -eq 0) {
                    Set-Status "เสร็จสิ้น (exit 0)" $Green
                } else {
                    Set-Status "จบการทำงาน (exit $code)" $Amber
                }
            }) | Out-Null
        })

        [void]$proc.Start()
        $proc.BeginOutputReadLine()
        $proc.BeginErrorReadLine()
        $script:TaskProcess = $proc
        $btnRun.Enabled = $false
        $btnStop.Enabled = $true
        Set-Status "กำลังรันคำสั่ง ($mode)..." $Amber
    } catch {
        Write-Log "[error] $_" $Red
        Set-Status "รันคำสั่งไม่สำเร็จ" $Red
    }
}

function Stop-FreefallTask {
    if ($script:TaskProcess -and -not $script:TaskProcess.HasExited) {
        try {
            $script:TaskProcess.Kill()
            Write-Log "[stopped] หยุดคำสั่งแล้ว" $Amber
            Set-Status "หยุดคำสั่งแล้ว" $Amber
        } catch {
            Write-Log "[error] หยุดไม่สำเร็จ: $_" $Red
        }
    }
}

function Open-FreefallConfig {
    if (-not (Test-Path $ConfigDir)) {
        New-Item -ItemType Directory -Path $ConfigDir -Force | Out-Null
    }
    if (-not (Test-Path $ConfigFile)) {
        $tpl = Join-Path $ScriptDir "config.gemini-windows.toml"
        if (Test-Path $tpl) { Copy-Item $tpl $ConfigFile }
    }
    if (Test-Path $ConfigFile) {
        Start-Process "notepad.exe" -ArgumentList "`"$ConfigFile`""
    }
}

# Wire up controls
$btnRun.Add_Click({ Run-FreefallTask })
$btnStop.Add_Click({ Stop-FreefallTask })
$btnBrain.Add_Click({ Toggle-FreefallBrain })
$btnConfig.Add_Click({ Open-FreefallConfig })
$btnClear.Add_Click({ $txtLog.Clear() })

# Ctrl+Enter to run task quickly
$txtCommand.Add_KeyDown({
    if ($_.Control -and $_.KeyCode -eq "Return") {
        $_.SuppressKeyPress = $true
        Run-FreefallTask
    }
})

# Periodic brain status check
$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 2000
$timer.Add_Tick({ Update-BrainBadge })
$timer.Start()

# System Tray Icon
$notify = New-Object System.Windows.Forms.NotifyIcon
$notify.Icon = [System.Drawing.SystemIcons]::Application
$notify.Text = "Freefall (Windows GUI)"
$notify.Visible = $true

$menu = New-Object System.Windows.Forms.ContextMenuStrip
$miOpen   = $menu.Items.Add("Open Freefall GUI")
$miBrain  = $menu.Items.Add("Start / Stop Brain")
$miConfig = $menu.Items.Add("Open Config (config.toml)")
$null     = $menu.Items.Add("-")
$miExit   = $menu.Items.Add("Exit")

$miOpen.Add_Click({
    $form.Show()
    $form.WindowState = "Normal"
    $form.Activate()
})
$miBrain.Add_Click({ Toggle-FreefallBrain })
$miConfig.Add_Click({ Open-FreefallConfig })
$miExit.Add_Click({
    $timer.Stop()
    Stop-FreefallTask
    if ($script:BrainProcess -and -not $script:BrainProcess.HasExited) {
        try { $script:BrainProcess.Kill() } catch {}
    }
    $notify.Visible = $false
    $notify.Dispose()
    $form.Tag = "exit"
    $form.Close()
})
$notify.ContextMenuStrip = $menu
$notify.Add_DoubleClick({
    $form.Show()
    $form.WindowState = "Normal"
    $form.Activate()
})

$form.Add_FormClosing({
    if ($form.Tag -ne "exit") {
        $_.Cancel = $true
        $form.Hide()
        $notify.ShowBalloonTip(1800, "Freefall", "ซ่อนไว้ที่ System Tray แล้ว ดับเบิลคลิกไอคอนเพื่อเปิดใหม่", [System.Windows.Forms.ToolTipIcon]::Info)
    }
})

# Startup hint inside GUI log
if ($env:GEMINI_API_KEY) {
    Write-Log "[ready] พบ GEMINI_API_KEY ในระบบแล้ว" $Green
} else {
    Write-Log "[info] ยังไม่ได้ตั้ง GEMINI_API_KEY (ตั้งได้ด้วย: setx GEMINI_API_KEY `"YOUR_KEY`")" $Amber
}
Write-Log "[info] Freefall GUI พร้อมใช้งาน — ไม่มีหน้าต่าง CMD รบกวน" $TextMuted

[System.Windows.Forms.Application]::Run($form)
