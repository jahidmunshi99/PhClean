param($step)
$file = "$env:RUNNER_TEMP\watch.json"
$now = @{}
Get-CimInstance Win32_PerfRawData_PerfProc_Process | Where-Object Name -NotIn '_Total','Idle' | ForEach-Object { $now["cpu $($_.Name)"] = [double]$now["cpu $($_.Name)"] + $_.PercentProcessorTime / 1e7 }
Get-CimInstance Win32_PerfRawData_PerfDisk_PhysicalDisk | Where-Object Name -ne '_Total' | ForEach-Object {
  $now["disk $($_.Name) reads"] = [double]$_.DiskReadsPersec; $now["disk $($_.Name) read MB"] = $_.DiskReadBytesPersec / 1e6
  $now["disk $($_.Name) writes"] = [double]$_.DiskWritesPersec; $now["disk $($_.Name) write MB"] = $_.DiskWriteBytesPersec / 1e6 }
if ($step -eq 'start') { $now | ConvertTo-Json | Out-File $file; exit }
$old = Get-Content $file | ConvertFrom-Json -AsHashtable
$now.Keys | ForEach-Object { [pscustomobject]@{ k = $_; v = $now[$_] - [double]$old[$_] } } | Where-Object { $_.v -gt 1 } | Sort-Object k | ForEach-Object { "  {0}: {1:n0}" -f $_.k, $_.v }
