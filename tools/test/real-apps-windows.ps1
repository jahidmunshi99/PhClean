# Runs real-apps.py without administrator rights. GitHub's Windows computers always have them, and PhClean then only looks.
param([string]$Bridge, [string]$Names = '')
if ($env:GITHUB_ACTIONS -ne 'true') { Write-Output "Only for GitHub's throwaway computers."; exit 2 }
$work = "$env:RUNNER_TEMP\apps"
New-Item -ItemType Directory -Force $work | Out-Null
$python = (Get-Command python).Source
# The new program gets a fresh set of variables, so it needs the important ones again.
@"
@echo off
set GITHUB_ACTIONS=true
set PHCLEAN_THROWAWAY=true
set PYTHONUTF8=1
set GITHUB_STEP_SUMMARY=$work\summary.md
set PATH=$env:PATH
"$python" "$PSScriptRoot\real-apps.py" "$Bridge" $Names > "$work\log.txt" 2>&1
echo %errorlevel% > "$work\end.txt"
"@ | Out-File "$work\run.cmd" -Encoding ascii
runas /trustlevel:0x20000 "cmd /c $work\run.cmd"
$shown = 0
for ($n = 0; $n -lt 900 -and -not (Test-Path "$work\end.txt"); $n++) {
  Start-Sleep 2
  if (Test-Path "$work\log.txt") {
    $lines = @(Get-Content "$work\log.txt")
    for (; $shown -lt $lines.Count; $shown++) { Write-Host $lines[$shown] }
  }
}
if (Test-Path "$work\log.txt") { Get-Content "$work\log.txt" | Select-Object -Skip $shown }
if (Test-Path "$work\summary.md") { Get-Content "$work\summary.md" | Out-File $env:GITHUB_STEP_SUMMARY -Append -Encoding utf8 }
if (-not (Test-Path "$work\end.txt")) { Write-Host 'The test did not end.'; exit 1 }
exit [int](Get-Content "$work\end.txt")
