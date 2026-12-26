# Sums private working set over ytmr-host and every process it started.
param([string]$Name = 'ytmr-host')
$all = Get-CimInstance Win32_Process
$ids = @(($all | Where-Object Name -eq "$Name.exe").ProcessId)
if (-not $ids) { throw "$Name is not running" }
do {
    $more = @(($all | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids }).ProcessId)
    $ids += $more
} while ($more)
$rows = Get-CimInstance Win32_PerfRawData_PerfProc_Process |
    Where-Object { $_.IDProcess -in $ids } |
    ForEach-Object {
        $process = $_
        $cmd = ($all | Where-Object ProcessId -eq $process.IDProcess).CommandLine
        $kind = if ($cmd -match '--type=(\S+)') { $Matches[1] } else { 'main' }
        if ($cmd -match '--utility-sub-type=(\S+)') { $kind = $Matches[1] }
        [pscustomobject]@{ Process = $_.Name; Kind = $kind; PrivateMB = [math]::Round($_.WorkingSetPrivate / 1MB, 1) }
    }
$rows | Sort-Object PrivateMB -Descending | Format-Table -AutoSize
'Total: {0:n1} MB' -f ($rows | Measure-Object PrivateMB -Sum).Sum
