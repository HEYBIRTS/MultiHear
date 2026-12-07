# MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
# Read-only monitor for a running MultiHear agent and already-open test sources.
[CmdletBinding()]
param(
    [ValidateRange(1, 2880)]
    [int]$Minutes = 30,
    [ValidateRange(1, 8)]
    [int]$ExpectedSources = 1,
    [Parameter(Mandatory)]
    [string]$OutputFile
)

$ErrorActionPreference = 'Stop'
$file = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputFile)
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$session = [Diagnostics.Process]::GetCurrentProcess().SessionId
$pipeName = "MultiHear.v1.$sid.$session"

function Read-Bytes($Channel, [byte[]]$Buffer, $Token) {
    $offset = 0
    while ($offset -lt $Buffer.Length) {
        $read = $Channel.ReadAsync($Buffer, $offset, $Buffer.Length - $offset, $Token).GetAwaiter().GetResult()
        if (!$read) { throw 'MultiHear closed the response stream early.' }
        $offset += $read
    }
}

function Read-Snapshot {
    $channel = [IO.Pipes.NamedPipeClientStream]::new('.', $pipeName, [IO.Pipes.PipeDirection]::InOut,
        [IO.Pipes.PipeOptions]::CurrentUserOnly -bor [IO.Pipes.PipeOptions]::Asynchronous,
        [Security.Principal.TokenImpersonationLevel]::Identification)
    $deadline = [Threading.CancellationTokenSource]::new([TimeSpan]::FromSeconds(5))
    try {
        $channel.Connect(1800)
        $request = [Text.Encoding]::UTF8.GetBytes('{"type":"snapshot","epoch":"","revision":0}')
        $length = [BitConverter]::GetBytes([Net.IPAddress]::HostToNetworkOrder($request.Length))
        $channel.Write($length)
        $channel.Write($request)
        $channel.Flush()
        $header = [byte[]]::new(4)
        Read-Bytes $channel $header $deadline.Token
        $size = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($header))
        if ($size -le 0 -or $size -gt 1048576) { throw 'MultiHear returned an invalid response length.' }
        $body = [byte[]]::new($size)
        Read-Bytes $channel $body $deadline.Token
        $channel.WriteByte(6)
        $channel.Flush()
        $reply = [Text.Encoding]::UTF8.GetString($body) | ConvertFrom-Json
        if ($reply.type -ne 'snapshot') { throw 'The agent did not return a snapshot.' }
        $reply.snapshot
    } finally {
        $channel.Dispose()
        $deadline.Dispose()
    }
}

function Find-Agent {
    $agents = @(Get-CimInstance Win32_Process -Filter "Name = 'multihear-desktop.exe' AND SessionId = $session" |
        Where-Object CommandLine -match '(?:^|\s)--agent(?:\s|$)')
    if ($agents.Count -ne 1) { throw 'Exactly one MultiHear agent is required in the current session.' }
    Get-Process -Id $agents[0].ProcessId
}

$initial = Read-Snapshot
if ($initial.connected -ne $ExpectedSources) { throw "Expected $ExpectedSources open test connections." }
$initialIds = @($initial.devices | Where-Object state -eq 'connected' | ForEach-Object id)
$baselineEnd = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
$agent = Find-Agent
$agent.Refresh()
$watch = [Diagnostics.Stopwatch]::StartNew()
$stream = [IO.FileStream]::new($file, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::Read)
$writer = [IO.StreamWriter]::new($stream)
try {
    do {
        $elapsed = $watch.Elapsed.TotalSeconds
        $row = [ordered]@{ elapsedSeconds = [Math]::Round($elapsed, 2); utc = [DateTimeOffset]::UtcNow.ToString('o') }
        try {
            $snapshot = Read-Snapshot
            if ($agent.HasExited) { $agent = Find-Agent }
            $agent.Refresh()
            $row.agentPid = $agent.Id
            $row.sameAgentEpoch = $snapshot.epoch -eq $initial.epoch
            $row.workingSetBytes = $agent.WorkingSet64
            $row.privateBytes = $agent.PrivateMemorySize64
            $row.cpuSeconds = $agent.TotalProcessorTime.TotalSeconds
            $row.connected = $snapshot.connected
            $row.expectedSourceStates = @($initialIds | ForEach-Object {
                $id = $_
                $device = $snapshot.devices | Where-Object id -ceq $id | Select-Object -First 1
                if ($device) { $device.state } else { 'missing' }
            })
            $row.diagnosticsSinceStart = @($snapshot.diagnostics | Where-Object time -ge $baselineEnd |
                Select-Object time,event,code)
        } catch {
            $row.probeFailed = $true
            $row.probeErrorType = $_.Exception.GetType().Name
        }
        $writer.WriteLine(($row | ConvertTo-Json -Depth 5 -Compress))
        $writer.Flush()
        if ($elapsed -ge $Minutes * 60) { break }
        Start-Sleep -Seconds 10
    } while ($true)
} finally {
    $writer.Dispose()
    $stream.Dispose()
}
Write-Output "Physical soak finished. Local samples: $file"
