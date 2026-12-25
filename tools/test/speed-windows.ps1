# Measures the scan on a test disk that lies on the local SSD of a throwaway Windows computer.
# The usual temporary folder of these computers is on a disk that is reached over the network, which says nothing about a local SSD.
if ($env:GITHUB_ACTIONS -ne 'true') { Write-Output "Only for GitHub's throwaway computers."; exit 2 }
$file = "$env:RUNNER_TEMP\speed.vhdx"
"create vdisk file=`"$file`" maximum=16000 type=expandable`nselect vdisk file=`"$file`"`nattach vdisk`ncreate partition primary`nassign letter=V" | Out-File "$file.txt" -Encoding ascii
diskpart /s "$file.txt" | Out-Null
Format-Volume -DriveLetter V -FileSystem NTFS -Confirm:$false -ErrorAction Stop | Out-Null
cargo build --release --locked -p phclean-core --example speed
if ($LASTEXITCODE -ne 0) { exit 1 }
$env:PHCLEAN_SPEED_DISK = $file; $env:TEMP = 'V:\'; $env:TMP = 'V:\'
cargo run --release --locked -p phclean-core --example speed -- 1000000 | Tee-Object -FilePath $env:GITHUB_STEP_SUMMARY -Append
exit $LASTEXITCODE
