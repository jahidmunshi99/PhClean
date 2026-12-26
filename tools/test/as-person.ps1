# Runs a program as a new Windows user without administrator rights, and shows what it writes.
# GitHub's Windows computers always work with administrator rights, and PhClean then only looks. "runas /trustlevel" is not
# enough: Windows still calls such a program elevated.
param([Parameter(Mandatory)][string]$Command)
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:PHCLEAN_THROWAWAY -ne 'true') { Write-Output "Only for GitHub's throwaway computers."; exit 2 }
$name = 'person'
$work = 'C:\person-test'
$password = ConvertTo-SecureString "Aa1!$([guid]::NewGuid())" -AsPlainText -Force
if (Get-LocalUser $name -ErrorAction SilentlyContinue) { Set-LocalUser $name -Password $password }
else {
  New-LocalUser $name -Password $password | Out-Null
  Add-LocalGroupMember -SID S-1-5-32-545 -Member $name
}
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
New-Item -ItemType Directory $work | Out-Null
icacls $work /grant "${name}:(OI)(CI)F" /q | Out-Null
# The repository and the tools of Rust belong to the other user. This one may read and start them.
$rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { "$env:USERPROFILE\.rustup" }
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
foreach ($folder in "$PWD", $rustup, "$cargo\bin") { icacls $folder /grant "${name}:(OI)(CI)RX" /q | Out-Null }
$mine = "C:\Users\$name"
@"
@echo off
set USERNAME=$name
set USERPROFILE=$mine
set HOMEDRIVE=C:
set HOMEPATH=\Users\$name
set APPDATA=$mine\AppData\Roaming
set LOCALAPPDATA=$mine\AppData\Local
set TEMP=$mine\AppData\Local\Temp
set TMP=$mine\AppData\Local\Temp
set CARGO_HOME=
set RUSTUP_HOME=$rustup
set GITHUB_ACTIONS=true
set PHCLEAN_THROWAWAY=true
set PYTHONUTF8=1
set GITHUB_STEP_SUMMARY=$work\summary.md
set PATH=$env:PATH
cd /d "$PWD"
$Command > "$work\log.txt" 2>&1
echo %errorlevel% > "$work\end.txt"
"@ | Out-File "$work\run.cmd" -Encoding ascii
Start-Process cmd.exe "/c $work\run.cmd" -Credential ([pscredential]::new($name, $password)) -LoadUserProfile -WorkingDirectory $work -WindowStyle Hidden
$shown = 0
for ($n = 0; $n -lt 1800 -and -not (Test-Path "$work\end.txt"); $n++) {
  Start-Sleep 1
  if (Test-Path "$work\log.txt") {
    $lines = @(Get-Content "$work\log.txt")
    for (; $shown -lt $lines.Count; $shown++) { Write-Host $lines[$shown] }
  }
}
Start-Sleep 1
if (Test-Path "$work\log.txt") { Get-Content "$work\log.txt" | Select-Object -Skip $shown }
if (Test-Path "$work\summary.md") { Get-Content "$work\summary.md" | Out-File $env:GITHUB_STEP_SUMMARY -Append -Encoding utf8 }
if (-not (Test-Path "$work\end.txt")) { Write-Host 'The test did not end.'; exit 1 }
exit [int](Get-Content "$work\end.txt")
