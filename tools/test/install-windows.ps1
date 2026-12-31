# Installs the full version, starts it, updates it, removes it, and looks at what is left. Then the same with the ZIP, which is
# not installed at all.
param([string]$Setup, [string]$Next = '', [string]$Zip = '')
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

# Does a program have the notes open? Notes of an earlier start prove nothing. Windows refuses to open them alone while it does.
function Test-Engine {
  if (-not (Test-Path "$folder\phclean.db")) { return $false }
  try { [IO.File]::Open("$folder\phclean.db", 'Open', 'Read', 'None').Close(); return $false } catch [IO.IOException] { return $true }
}

# Starts the program, waits for its engine and its window, and closes it like a person does.
function Try-Program($program) {
  Start-Process $program
  for ($n = 0; $n -lt 60 -and -not (Test-Engine); $n++) { Start-Sleep -Milliseconds 500 }
  if (-not (Test-Engine)) { Fail 'it did not start' }
  Start-Sleep 3
  $running = Get-Process phclean -ErrorAction SilentlyContinue
  if (-not $running) { Fail 'it ended by itself' }
  # The engine starts first, the window can need longer on a busy computer.
  for ($n = 0; $n -lt 60 -and $running.MainWindowHandle -eq 0; $n++) { Start-Sleep -Milliseconds 500; $running.Refresh() }
  $title = $running.MainWindowTitle
  # On the very first start, Windows still sets up its web view while the window is there. A request to close waits for that.
  # So this waits for the process that draws the page, and writes down how long a new user looks at an empty window.
  $page = { Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" | Where-Object { $_.CommandLine -match 'phclean' -and $_.CommandLine -match '--type=renderer' } }
  for ($n = 0; $n -lt 240 -and -not (& $page); $n++) { Start-Sleep -Milliseconds 500 }
  if (-not (& $page)) { Fail 'the page did not appear within two minutes' }
  Say "the page appeared after $([math]::Round(((Get-Date) - $running.StartTime).TotalSeconds)) s"
  if (-not $running.CloseMainWindow()) { Fail 'it shows no window' }
  if (-not $running.WaitForExit(15000)) {
    # What is it doing? A window that stayed did not get the message. Without one, the program waits for something.
    $running.Refresh()
    Write-Host "Window: $($running.MainWindowHandle), answers: $($running.Responding), processor time: $($running.TotalProcessorTime)"
    $running.Threads | Group-Object ThreadState, WaitReason | ForEach-Object { Write-Host "$($_.Count) threads: $($_.Name)" }
    if ($running.WaitForExit(60000)) { Write-Host 'It closed within another minute' }
    Fail 'it did not close'
  }
  return $title
}
$title = Try-Program $program
if ($Next) {
  $made = (Get-Item "$folder\phclean.db").CreationTimeUtc
  Start-Process $Next '/S' -Wait
  $entry = Get-ItemProperty $apps | Where-Object DisplayName -eq 'PhClean'
  $version = ((Split-Path $Next -Leaf) -split '_')[1]
  if (@($entry).Count -ne 1 -or $entry.DisplayVersion -ne $version) { Fail "after the update, Windows lists $($entry.DisplayVersion), not $version" }
  $null = Try-Program $program
  if ((Get-Item "$folder\phclean.db").CreationTimeUtc -ne $made) { Fail 'the update replaced the notes of the user' }
  Say "PASS: updated to $version, the notes of the user stayed"
}
Start-Process ($entry.UninstallString.Trim('"')) '/S' -Wait
for ($n = 0; $n -lt 40 -and (Test-Path $program); $n++) { Start-Sleep -Milliseconds 500 }
if (Test-Path $program) { Fail 'the program is left' }
if (Get-ItemProperty $apps | Where-Object DisplayName -eq 'PhClean') { Fail 'Windows still lists it' }
$links = Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu", "$env:USERPROFILE\Desktop" -Recurse -Filter '*PhClean*.lnk' -ErrorAction SilentlyContinue
if ($links) { Fail "left: $links" }
if (-not (Test-Path "$folder\phclean.db")) { Fail 'the notes of the user are gone' }
$web = if (Test-Path "$env:LOCALAPPDATA\org.phclean.app") { ', and from the web view: AppData\Local\org.phclean.app' }
Say "PASS: installed, started with the window `"$title`", removed. Left: the notes of the user$web"
if ($Zip) {
  $name = Split-Path $Zip -Leaf
  $place = Join-Path $env:TEMP 'PhClean from the ZIP'
  Expand-Archive $Zip $place
  # A ZIP is often unpacked in "Downloads", beside files of others. None of these may be taken for a part of Windows.
  foreach ($part in 'dwmapi', 'uxtheme', 'propsys', 'version', 'bcrypt', 'cryptbase', 'secur32', 'userenv', 'wtsapi32', 'winmm', 'profapi', 'iphlpapi') {
    Set-Content "$place\$part.dll" 'This is not a library. A program that loads it cannot start.'
  }
  $title = Try-Program "$place\phclean.exe"
  Remove-Item -Recurse -Force $place
  if (Get-ItemProperty $apps | Where-Object DisplayName -eq 'PhClean') { Fail 'Windows lists it as installed' }
  Say "PASS: started from the ZIP with the window `"$title`", nothing installed, and foreign files beside it not loaded"
}
