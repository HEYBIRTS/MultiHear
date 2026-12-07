# MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
# Run in PowerShell 7.4 or newer from the workspace root.
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string]$Executable,
    [Parameter(Mandatory)]
    [string]$OutputDirectory,
    [ValidateSet('off', 'high', 'hidden', 'minimized')]
    [string[]]$Case = @('off', 'high', 'off', 'high'),
    [ValidateRange(55, 70)]
    [int]$Seconds = 65
)

$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path -LiteralPath $Executable).Path
if (Get-Process multihear-desktop -ErrorAction SilentlyContinue) {
    throw 'Quit the existing MultiHear desktop and agent before profiling.'
}
if (Test-Path -LiteralPath $OutputDirectory) {
    throw 'Use a new output directory for each series.'
}
$root = (New-Item -ItemType Directory -Path $OutputDirectory).FullName

for ($index = 0; $index -lt $Case.Count; $index++) {
    $phase = $Case[$index]
    $quality = if ($phase -eq 'off') { 'off' } else { 'high' }
    $run = (New-Item -ItemType Directory -Path (Join-Path $root "$($index + 1)-$phase")).FullName
    $profile = Join-Path $run 'profile'
    $config = (New-Item -ItemType Directory -Force -Path (Join-Path $profile 'MultiHear')).FullName
    @{
        language = 'en'
        theme = 'dark'
        visualQuality = $quality
        ambientMotion = $true
    } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $config 'settings.json') -Encoding utf8
    $trace = Join-Path $run 'webview.jsonl'
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $app = Start-Process -FilePath $exe -PassThru -Environment @{
        LOCALAPPDATA = $profile
        WEBVIEW2_USER_DATA_FOLDER = Join-Path $run 'webview'
        MULTIHEAR_PROFILE = $trace
        MULTIHEAR_PROFILE_WINDOW = $phase
    }
    $rows = [Collections.Generic.List[object]]::new()

    try {
        while ($clock.Elapsed.TotalSeconds -lt $Seconds -and !$app.HasExited) {
            $processes = Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe' OR Name = 'multihear-desktop.exe'"
            $descendants = [Collections.Generic.HashSet[long]]::new()
            $null = $descendants.Add($app.Id)
            do {
                $added = $false
                foreach ($process in $processes) {
                    if ($descendants.Contains($process.ParentProcessId) -and $descendants.Add($process.ProcessId)) {
                        $added = $true
                    }
                }
            } while ($added)
            $engines = Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -ErrorAction SilentlyContinue

            foreach ($process in $processes) {
                if (!$descendants.Contains($process.ProcessId)) { continue }
                $sample = Get-Process -Id $process.ProcessId -ErrorAction SilentlyContinue
                if (!$sample) { continue }
                $role = if ($sample.Id -eq $app.Id) { 'rust-ui' }
                    elseif ($process.Name -eq 'multihear-desktop.exe') { 'rust-agent' }
                    elseif ($process.CommandLine -match '--type=([^ "]+)') { $Matches[1] }
                    else { 'webview-browser' }
                $processEngines = $engines | Where-Object Name -like "pid_$($sample.Id)_*"
                $rows.Add([pscustomobject]@{
                    Sec = $clock.Elapsed.TotalSeconds
                    Role = $role
                    PID = $sample.Id
                    CPU = $sample.CPU
                    WorkingMiB = $sample.WorkingSet64 / 1MB
                    PrivateMiB = $sample.PrivateMemorySize64 / 1MB
                    PeakGpu = ($processEngines | Measure-Object UtilizationPercentage -Maximum).Maximum
                })
            }
            Start-Sleep -Seconds 2
        }
        if ($app.HasExited) { throw "Profiled app exited with $($app.ExitCode)." }
        if (!(Test-Path -LiteralPath $trace)) { throw 'Build the executable with native-profile.' }
    } finally {
        $rows | Export-Csv -LiteralPath (Join-Path $run 'process.csv')
        if (!$app.HasExited) {
            if (!$app.CloseMainWindow() -or !$app.WaitForExit(8000)) {
                Stop-Process -InputObject $app -ErrorAction SilentlyContinue
            }
        }
        $stop = Start-Process -FilePath $exe -ArgumentList '--stop-agent' -WindowStyle Hidden -Wait -PassThru
        if ($stop.ExitCode) { throw 'The profiling agent did not shut down cleanly.' }
    }
    Write-Output "$phase completed with $($rows.Count) process samples."
}
