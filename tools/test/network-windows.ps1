# Starts a program with the window and writes down every connection that it or its web view asks for, with the log of
# the Windows kernel. Needs administrator rights, so only for throwaway computers.
# Usage: network-windows.ps1 program [arguments]
param([Parameter(Mandatory)][string]$Program, [string[]]$Arguments = @())
$ErrorActionPreference = 'Stop'
$log = Join-Path $env:TEMP "phclean-network-$([guid]::NewGuid())"
New-Item -ItemType Directory $log | Out-Null
# The start of every process too, because a short one could be over before the loop below sees it.
@'
"Microsoft-Windows-Kernel-Network" 0xffffffffffffffff 5
"Microsoft-Windows-Kernel-Process" 0x10 5
'@ | Out-File "$log\sources.txt" -Encoding ascii
$answer = logman create trace phclean-network -pf "$log\sources.txt" -o "$log\net.etl" -ets
if ($LASTEXITCODE) { throw "the connections cannot be watched: $answer" }
$names = @{}
try {
    $options = @{ FilePath = $Program; PassThru = $true; RedirectStandardOutput = "$log\out" }
    if ($Arguments) { $options.ArgumentList = $Arguments }
    $started = Start-Process @options
    $null = $started.Handle # Without this, the exit code gets lost.
    $names[$started.Id] = 'program'
    do {
        # The program and everything it started. The number of a process can be used again, but not within this minute.
        $all = Get-CimInstance Win32_Process
        do {
            $new = $all | Where-Object { $names.ContainsKey([int]$_.ParentProcessId) -and -not $names.ContainsKey([int]$_.ProcessId) }
            $new | ForEach-Object { $names[[int]$_.ProcessId] = "$($_.Name) $(([regex]'--utility-sub-type=\S+|--type=\S+').Match([string]$_.CommandLine))" }
        } while ($new)
    } while (-not $started.WaitForExit(200))
} finally {
    logman stop phclean-network -ets | Out-Null
}
Get-Content "$log\out" | Select-Object -Last 3
if ($started.ExitCode) { throw "the program ended with $($started.ExitCode)" }
$outside = @{}
$events = 0
Get-WinEvent -Path "$log\net.etl" -Oldest | ForEach-Object {
    $data = @{}
    ([xml]$_.ToXml()).Event.EventData.Data | Where-Object { $_.Name } | ForEach-Object { $data[$_.Name] = $_.'#text' }
    if ($_.ProviderName -eq 'Microsoft-Windows-Kernel-Process') {
        $new = [int]$data['ProcessID']
        if ($_.Id -eq 1 -and $names.ContainsKey([int]$data['ParentProcessID']) -and -not $names.ContainsKey($new)) {
            $names[$new] = Split-Path -Leaf ([string]$data['ImageName'])
        }
        return
    }
    $events++
    if (-not $data['PID']) { return }
    $process = [int]$data['PID']
    if (-not $names.ContainsKey($process)) { return }
    $to = $data['daddr']
    # Addresses with 128 bits come as 32 hexadecimal digits. 1 at the end of zeros is this computer itself.
    if ($to -match '^(0x)?[0-9A-Fa-f]{32}$') { $to = ([System.Net.IPAddress]::new([Convert]::FromHexString($to -replace '^0x'))).ToString() }
    # The older kind of address is a number with its bytes in the order of the network.
    elseif ($to -match '^\d+$') { $to = ([System.Net.IPAddress][System.BitConverter]::GetBytes([uint32]$to)).ToString() }
    if ($to -match '^(127\.|::1$|0\.0\.0\.0$|::$)') { return }
    $outside["event $($_.Id), $($data['size']) bytes, address $($data['daddr']): $($names[$process]) to ${to}:$([System.Net.IPAddress]::NetworkToHostOrder([int16][System.BitConverter]::ToInt16([System.BitConverter]::GetBytes([uint16]$data['dport']), 0)) -band 0xffff)"]++
}
"$($names.Count) processes, $events events of the whole computer"
if ($outside.Count) {
    "| Windows | **FAIL** | connections to other computers |"
    $outside.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First 25 | ForEach-Object { "$($_.Value) x $($_.Key)" }
    # Which names Windows was asked for tells more than the numbers.
    Get-DnsClientCache | Select-Object -ExpandProperty Entry -Unique | Sort-Object
    exit 1
}
"| Windows | PASS | No connection to another computer. $($names.Count) processes watched |"
