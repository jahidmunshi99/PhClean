# Installs the full version, starts it, removes it, and looks at what is left.
param([string]$Setup)
if ($env:PHCLEAN_THROWAWAY -ne 'true') { Write-Output 'Only for throwaway computers.'; exit 2 }
$name = Split-Path $Setup -Leaf
function Say($text) { $line = "| $name | $text |"; Write-Host $line; if ($env:GITHUB_STEP_SUMMARY) { $line | Out-File $env:GITHUB_STEP_SUMMARY -Append -Encoding utf8 } }
function Fail($text) { Say "**FAIL**, $text"; exit 1 }
$folder = "$env:LOCALAPPDATA\PhClean Data"  # notes of the engine
$apps = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
Start-Process $Setup '/S' -Wait
$entry = Get-ItemProperty $apps | Where-Object DisplayName -eq 'PhClean'
if (-not $entry) { Fail 'Windows does not list it as an app' }
$place = $entry.InstallLocation.Trim('"')
$program = "$place\phclean.exe"
if (-not (Test-Path $program)) { Fail "no program in $place" }
Write-Host "Installed in $place"
Start-Process $program
for ($n = 0; $n -lt 60 -and -not (Test-Path "$folder\phclean.db"); $n++) { Start-Sleep -Milliseconds 500 }
if (-not (Test-Path "$folder\phclean.db")) { Fail 'it did not start' }
Start-Sleep 3
$running = Get-Process phclean -ErrorAction SilentlyContinue
if (-not $running) { Fail 'it ended by itself' }
# The engine starts first, the window can need longer on a busy computer.
for ($n = 0; $n -lt 60 -and $running.MainWindowHandle -eq 0; $n++) { Start-Sleep -Milliseconds 500; $running.Refresh() }
$title = $running.MainWindowTitle
if (-not $running.CloseMainWindow()) { Fail 'it shows no window' }
if (-not $running.WaitForExit(15000)) { Fail 'it did not close' }
Start-Process ($entry.UninstallString.Trim('"')) '/S' -Wait
for ($n = 0; $n -lt 40 -and (Test-Path $program); $n++) { Start-Sleep -Milliseconds 500 }
if (Test-Path $program) { Fail 'the program is left' }
if (Get-ItemProperty $apps | Where-Object DisplayName -eq 'PhClean') { Fail 'Windows still lists it' }
$links = Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu", "$env:USERPROFILE\Desktop" -Recurse -Filter '*PhClean*.lnk' -ErrorAction SilentlyContinue
if ($links) { Fail "left: $links" }
if (-not (Test-Path "$folder\phclean.db")) { Fail 'the notes of the user are gone' }
$web = if (Test-Path "$env:LOCALAPPDATA\org.phclean.app") { ', and from the web view: AppData\Local\org.phclean.app' }
Say "PASS: installed, started with the window `"$title`", removed. Left: the notes of the user$web"
