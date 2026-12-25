# Runs all file checks on a throwaway Windows computer. Needs an administrator, only to make small test volumes.
if ($env:GITHUB_ACTIONS -ne 'true') { Write-Output "Only for GitHub's throwaway computers. See poc/README.md."; exit 2 }
Set-Location "$PSScriptRoot/../files"
$poc = Resolve-Path 'target/release/phclean-poc-files.exe'
$out = "$PWD/results.md"
$failed = 0
[Console]::OutputEncoding = [Text.Encoding]::UTF8
function Run {
  # A call into Windows can wait for a dialog that nobody sees, so every run has a time limit.
  $list = $args | ForEach-Object { if ("$_" -match ' |\\$') { '"' + ("$_" -replace '\\$', '\\') + '"' } else { "$_" } }
  Write-Host "$(Get-Date -Format HH:mm:ss) $list"
  $one = "$env:RUNNER_TEMP\one.txt"
  $p = Start-Process $poc -ArgumentList $list -PassThru -NoNewWindow -RedirectStandardOutput $one
  $null = $p.Handle
  if (-not $p.WaitForExit(600000)) {
    $p.Kill(); $p.WaitForExit()
    "**Stopped after 10 minutes:** $list`n" | Out-File $out -Append -Encoding utf8
    $script:failed = 1
  } elseif ($p.ExitCode -ne 0) { $script:failed = 1 }
  Get-Content $one -Encoding utf8 | Out-File $out -Append -Encoding utf8
}
$os = Get-CimInstance Win32_OperatingSystem
"# $($os.Caption) $($os.Version), $($env:PROCESSOR_ARCHITECTURE)`n" | Out-File $out -Encoding utf8

# Each volume is a file that acts as a disk.
function Add-Volume($letter, $fs, $mb) {
  $file = "$env:RUNNER_TEMP\$letter.vhdx"
  "create vdisk file=`"$file`" maximum=$mb type=expandable`nselect vdisk file=`"$file`"`nattach vdisk`ncreate partition primary`nassign letter=$letter" | Out-File "$file.txt" -Encoding ascii
  diskpart /s "$file.txt" | Out-Null
  try { Format-Volume -DriveLetter $letter -FileSystem $fs -Confirm:$false -ErrorAction Stop | Out-Null; $true }
  catch { "$fs could not be made here: $($_.Exception.Message)`n" | Out-File $out -Append -Encoding utf8; $false }
}
function Set-Bin($letter, $mb, $off) {
  $guid = (Get-Volume -DriveLetter $letter).UniqueId -replace '.*(\{.*\}).*', '$1'
  $key = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\$guid"
  New-Item $key -Force | Out-Null
  Set-ItemProperty $key MaxCapacity $mb -Type DWord
  Set-ItemProperty $key NukeOnDelete $off -Type DWord
}
$ntfs = Add-Volume T NTFS 2000
$off = Add-Volume U NTFS 500
$refs = Add-Volume R ReFS 4000
$fat = Add-Volume V FAT32 500
$exfat = Add-Volume X exFAT 500

Run moves --title "NTFS, main disk" --other 'T:\'
Run race --title "NTFS, main disk"
if ($refs) { Run moves --at 'R:\' --title ReFS; Run race --at 'R:\' --title ReFS }
if ($fat) { Run moves --at 'V:\' --title FAT32 }
if ($exfat) { Run moves --at 'X:\' --title exFAT }

Run trash --real-trash yes --expect recycle --title "main disk"
if ($ntfs) {
  Set-Bin T 50 0
  $env:PHCLEAN_POC_BIG_MB = 200
  Run trash --real-trash yes --expect recycle --at 'T:\' --title "volume whose bin holds 50 MB"
  Remove-Item Env:PHCLEAN_POC_BIG_MB
}
if ($off) { Set-Bin U 50 1; Run trash --real-trash yes --expect refuse --at 'U:\' --title "bin switched off for the volume" }
if ($fat) { Run trash --real-trash yes --expect recycle --at 'V:\' --title "FAT32 volume" }
New-Item -ItemType Directory "$env:RUNNER_TEMP\share" | Out-Null
try {
  New-SmbShare -Name phcleantest -Path "$env:RUNNER_TEMP\share" -FullAccess $env:USERNAME -ErrorAction Stop | Out-Null
  Run trash --real-trash yes --expect refuse --at '\\localhost\phcleantest' --title "network share"
} catch { "No network share here: $($_.Exception.Message)`n" | Out-File $out -Append -Encoding utf8 }

Run cloud
Run crash
Run speed --title "NTFS" --n 200000

$programs = @(
  @("$env:ProgramFiles\Google\Chrome\Application\chrome.exe", '--no-first-run', '--no-default-browser-check'),
  @("${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe", '--no-first-run', '--no-default-browser-check'),
  @("$env:ProgramFiles\Mozilla Firefox\firefox.exe", '-new-window'))
foreach ($p in $programs) { if (Test-Path $p[0]) { Start-Process $p[0] -ArgumentList ($p[1..9] + 'https://example.com/') } }
Start-Sleep 40
Run browsers --expect running
Stop-Process -Name chrome, msedge, firefox -Force -ErrorAction SilentlyContinue
Start-Sleep 5
Run browsers --expect closed
exit $failed
