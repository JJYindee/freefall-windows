' Launch Freefall Windows GUI completely silently (no black CMD flash).
Set shell = CreateObject("WScript.Shell")
Set fso = CreateObject("Scripting.FileSystemObject")
here = fso.GetParentFolderName(WScript.ScriptFullName)
cmd = "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File """ & here & "\Freefall-Tray.ps1"""
shell.Run cmd, 0, False
