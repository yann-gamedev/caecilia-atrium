#Requires -Version 7.0
<#
.SYNOPSIS
Mengukur RAM dan CPU process group Caecilia Atrium, termasuk WebView2 (NFR-001, NFR-002, NFR-004).

.EXAMPLE
pwsh scripts/perf/measure-process-group.ps1 -Mode tray -Minutes 10
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidateSet('tray', 'dashboard')]
    [string] $Mode,

    [ValidateRange(0.1, 1440)]
    [double] $Minutes = 10,

    # Nama proses utama, tanpa .exe.
    [string] $Exe = 'caecilia-atrium',

    [string] $OutFile = (Join-Path $PSScriptRoot "../../target/perf/$Mode-$(Get-Date -Format 'yyyyMMdd-HHmmss').csv")
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$intervalSeconds = 5
$ramTargetMiB = @{ tray = 100; dashboard = 300 }[$Mode]
$cpuTargetPercent = 0.5
$cores = [Environment]::ProcessorCount
$invariant = [cultureinfo]::InvariantCulture

function Get-ProcessGroup {
    $properties = 'ProcessId', 'ParentProcessId', 'Name', 'CreationDate', 'WorkingSetSize', 'KernelModeTime', 'UserModeTime'
    $all = @(Get-CimInstance Win32_Process -Property $properties)
    $named = @($all | Where-Object Name -EQ "$Exe.exe")
    $roots = @($named | Where-Object ParentProcessId -NotIn @($named | ForEach-Object ProcessId))
    if ($roots.Count -ne 1) {
        throw "Harus ada tepat satu proses utama '$Exe.exe', ditemukan $($roots.Count)."
    }

    $children = $all | Group-Object ParentProcessId -AsHashTable
    $group = [Collections.Generic.List[object]]::new()
    $queue = [Collections.Generic.Queue[object]]::new()
    $queue.Enqueue($roots[0])
    while ($queue.Count -gt 0) {
        $process = $queue.Dequeue()
        $group.Add($process)
        foreach ($child in @($children[$process.ProcessId])) {
            # PID dipakai ulang oleh Windows: anak asli tidak mungkin lebih tua dari induknya.
            if ($child -and $child.CreationDate -ge $process.CreationDate) { $queue.Enqueue($child) }
        }
    }
    return $group
}

function Get-CpuTime($group) {
    $times = @{}
    foreach ($process in $group) {
        # Satuan 100 ns, sama dengan TotalProcessorTime.
        $key = "$($process.ProcessId)@$($process.CreationDate.Ticks)"
        $times[$key] = [double]($process.KernelModeTime + $process.UserModeTime) / 1e7
    }
    return $times
}

function Get-Summary([double[]] $values) {
    $sorted = @($values | Sort-Object)
    [pscustomobject]@{
        Average = ($values | Measure-Object -Average).Average
        P95     = $sorted[[math]::Ceiling(0.95 * $sorted.Count) - 1]
        Max     = $sorted[-1]
    }
}

function Format-Number([double] $value, [string] $format) { $value.ToString($format, $invariant) }

$OutFile = [IO.Path]::GetFullPath($OutFile, $PWD.Path)
$null = New-Item -ItemType Directory -Force (Split-Path $OutFile)

$group = Get-ProcessGroup
$rootId = $group[0].ProcessId
if ($Mode -eq 'tray' -and $group.Name -contains 'msedgewebview2.exe') {
    Write-Warning 'WebView2 sedang berjalan. Untuk mode tray, mulai aplikasi dengan --minimized dan jangan buka dashboard.'
}
Write-Host "Mengukur $($group.Count) proses (PID utama $rootId), mode $Mode, $Minutes menit."

$clock = [Diagnostics.Stopwatch]::StartNew()
$previousTime = $clock.Elapsed.TotalSeconds
$previousCpu = Get-CpuTime $group
$count = [math]::Max(1, [int][math]::Round($Minutes * 60 / $intervalSeconds))
$samples = foreach ($index in 1..$count) {
    Start-Sleep -Milliseconds ([math]::Max(0, [int](($index * $intervalSeconds - $clock.Elapsed.TotalSeconds) * 1000)))
    $group = Get-ProcessGroup
    if ($group[0].ProcessId -ne $rootId) { throw 'Aplikasi dimulai ulang saat diukur. Ulangi pengukuran.' }

    $now = $clock.Elapsed.TotalSeconds
    $cpu = Get-CpuTime $group
    # Proses baru dihitung sejak nol; proses yang sudah berakhir tidak lagi terbaca.
    $used = 0.0
    foreach ($key in $cpu.Keys) {
        $used += $cpu[$key] - $(if ($previousCpu.ContainsKey($key)) { $previousCpu[$key] } else { 0 })
    }
    [pscustomobject]@{
        Timestamp     = Get-Date -Format 'o'
        Processes     = $group.Count
        WorkingSetMiB = ($group | Measure-Object WorkingSetSize -Sum).Sum / 1MB
        CpuPercent    = 100 * $used / ($now - $previousTime) / $cores
    }
    $previousTime = $now
    $previousCpu = $cpu
}

$samples |
    Select-Object Timestamp, Processes,
        @{ Name = 'WorkingSetMiB'; Expression = { Format-Number $_.WorkingSetMiB 'F2' } },
        @{ Name = 'CpuPercent'; Expression = { Format-Number $_.CpuPercent 'F4' } } |
    Export-Csv -Path $OutFile -Encoding utf8

$ram = Get-Summary $samples.WorkingSetMiB
$cpu = Get-Summary $samples.CpuPercent
@(
    [pscustomobject]@{
        Metrik = 'RAM (MiB)'; 'Rata-rata' = Format-Number $ram.Average 'F1'; P95 = Format-Number $ram.P95 'F1'; Maks = Format-Number $ram.Max 'F1'
        Target = "P95 <= $ramTargetMiB"; Hasil = $ram.P95 -le $ramTargetMiB ? 'LULUS' : 'GAGAL'
    }
    [pscustomobject]@{
        Metrik = 'CPU (%)'; 'Rata-rata' = Format-Number $cpu.Average 'F3'; P95 = Format-Number $cpu.P95 'F3'; Maks = Format-Number $cpu.Max 'F3'
        Target = "rata-rata <= $(Format-Number $cpuTargetPercent 'F1')"; Hasil = $cpu.Average -le $cpuTargetPercent ? 'LULUS' : 'GAGAL'
    }
) | Format-Table | Out-String | Write-Host
Write-Host "$($samples.Count) sampel: $OutFile"
