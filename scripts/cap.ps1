# Dev helper: capture-window.ps1 with a hard timeout (a hung window would block PrintWindow).
param([string]$Title = "AQUA", [string]$Out = "$env:TEMP\aqua-win.png", [int]$Index = 0, [int]$Timeout = 10)
$script = Join-Path $PSScriptRoot 'capture-window.ps1'
$p = Start-Process powershell -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$script`"", '-Title', $Title, '-Out', "`"$Out`"", '-Index', $Index -PassThru -NoNewWindow -RedirectStandardOutput "$env:TEMP\cap-out.txt"
if (-not $p.WaitForExit($Timeout * 1000)) { $p.Kill(); "TIMEOUT: window '$Title' did not respond (hung?)"; exit 1 }
Get-Content "$env:TEMP\cap-out.txt"
