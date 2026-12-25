# Cleans made-up files on small test volumes. Only for a throwaway Windows computer: it uses the real Recycle Bin and changes its settings.
if ($env:GITHUB_ACTIONS -ne 'true') { Write-Output "Only for GitHub's throwaway computers."; exit 2 }
$failed = 0
# Each volume is a file that acts as a disk.
function Add-Volume($letter, $fs, $mb) {
  $file = "$env:RUNNER_TEMP\$letter.vhdx"
  "create vdisk file=`"$file`" maximum=$mb type=expandable`nselect vdisk file=`"$file`"`nattach vdisk`ncreate partition primary`nassign letter=$letter" | Out-File "$file.txt" -Encoding ascii
  diskpart /s "$file.txt" | Out-Null
  try { Format-Volume -DriveLetter $letter -FileSystem $fs -Confirm:$false -ErrorAction Stop | Out-Null; $true }
  catch { Write-Host "$fs could not be made here: $($_.Exception.Message)"; $false }
}
function Test-Volume($at, $expect, $title) {
  $env:PHCLEAN_TEST_VOLUME = $at; $env:PHCLEAN_TEST_EXPECT = $expect
  cargo test -q --release --locked -p phclean-clean --test volume -- --nocapture | Out-Host
  if ($LASTEXITCODE -eq 0) { Write-Host "PASS $title, $expect" } else { Write-Host "FAIL $title, $expect"; $script:failed = 1 }
}
if (Add-Volume T NTFS 2000) { Test-Volume 'T:\' clean NTFS }
if (Add-Volume V FAT32 500) { Test-Volume 'V:\' clean FAT32 }
if (Add-Volume X exFAT 500) { Test-Volume 'X:\' clean exFAT }
if (Add-Volume R ReFS 4000) { Test-Volume 'R:\' clean ReFS }
if (Add-Volume U NTFS 500) {
  $guid = (Get-Volume -DriveLetter U).UniqueId -replace '.*(\{.*\}).*', '$1'
  $key = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\$guid"
  New-Item $key -Force | Out-Null
  Set-ItemProperty $key MaxCapacity 50 -Type DWord
  Set-ItemProperty $key NukeOnDelete 1 -Type DWord
  Test-Volume 'U:\' refuse 'Recycle Bin switched off'
}
New-Item -ItemType Directory "$env:RUNNER_TEMP\share" | Out-Null
try {
  New-SmbShare -Name phcleantest -Path "$env:RUNNER_TEMP\share" -FullAccess $env:USERNAME -ErrorAction Stop | Out-Null
  Test-Volume '\\localhost\phcleantest' stay 'Network share'
} catch { Write-Host "No network share here: $($_.Exception.Message)" }
exit $failed
