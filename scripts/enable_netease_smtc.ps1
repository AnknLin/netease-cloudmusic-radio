# Enable NetEase Cloud Music's SMTC (Windows media controls) session.
# NetEase 3.x gates SMTC behind an A/B test; some accounts get it off. This calls its own
# native method directly. NetEase must run with --remote-debugging-port=9222
# (the launcher cmd does that).
$ErrorActionPreference = 'Stop'
$port = 9222
$base = "http://127.0.0.1:$port"
$expr = '(async()=>{try{await window.legacyNativeCmder.call("player.setSMTCEnable",true);return "ok"}catch(e){return "err "+e}})()'

function Try-Enable($page) {
    $ws = New-Object System.Net.WebSockets.ClientWebSocket
    $ct = [System.Threading.CancellationToken]::None
    try {
        $ws.ConnectAsync([Uri]$page.webSocketDebuggerUrl, $ct).Wait(8000) | Out-Null
        if ($ws.State -ne [System.Net.WebSockets.WebSocketState]::Open) { return $false }
        $msg = @{ id = 1; method = 'Runtime.evaluate'; params = @{ expression = $expr; awaitPromise = $true; returnByValue = $true } } | ConvertTo-Json -Depth 6 -Compress
        $bytes = [Text.Encoding]::UTF8.GetBytes($msg)
        $ws.SendAsync((New-Object 'System.ArraySegment[byte]' -ArgumentList @(,$bytes)), [System.Net.WebSockets.WebSocketMessageType]::Text, $true, $ct).Wait(8000) | Out-Null
        $buf = New-Object byte[] 65536
        $sb = New-Object Text.StringBuilder
        $deadline = (Get-Date).AddSeconds(8)
        do {
            $r = $ws.ReceiveAsync((New-Object 'System.ArraySegment[byte]' -ArgumentList @(,$buf)), $ct).Result
            if ($r.Count -gt 0) { [void]$sb.Append([Text.Encoding]::UTF8.GetString($buf, 0, $r.Count)) }
        } while (-not $r.EndOfMessage -and (Get-Date) -lt $deadline)
        return ($sb.ToString() -match '"value"\s*:\s*"ok"')
    } catch {
        return $false
    } finally {
        try {
            if ($ws.State -eq [System.Net.WebSockets.WebSocketState]::Open) {
                $ws.CloseAsync([System.Net.WebSockets.WebSocketCloseStatus]::NormalClosure, 'done', $ct).Wait(1000) | Out-Null
            }
        } catch { }
        $ws.Dispose()
    }
}

# After the method returns, check Windows' own media session list. The method can report success before the session is
# registered (seen when NetEase was started after the game); only a visible session helps the radio.
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType = WindowsRuntime]
$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]
function Get-SmtcCount {
    try {
        $task = $asTask.MakeGenericMethod([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]).Invoke($null, @(
            [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()))
        $task.Wait()
        $mgr = $task.Result
        $n = 0
        foreach ($s in $mgr.GetSessions()) {
            $id = [string]$s.SourceAppUserModelId
            if ($id -match 'cloudmusic|netease') { $n++ }
        }
        return $n
    } catch { return 0 }
}

# Cold start can take ~10 s before the session shows (seen), plus 4 s of stability. The launcher runs this again
# while the session stays missing, so a short deadline keeps the runs from piling up.
$deadline = (Get-Date).AddSeconds(18)
$okCount = 0
while ((Get-Date) -lt $deadline) {
    try {
        $targets = Invoke-RestMethod -Uri "$base/json" -TimeoutSec 1
        $page = @($targets) | Where-Object { $_.type -eq 'page' -and $_.webSocketDebuggerUrl } | Select-Object -First 1
        if ($page -and (Try-Enable $page)) {
            $okCount++
            Write-Host "NetEase SMTC enabled ($okCount)."
            # The method can return before the session is registered; wait and check Windows' list.
            Start-Sleep -Milliseconds 500
            $count = Get-SmtcCount
            if ($count -gt 0) {
                Write-Host "NetEase SMTC session is visible ($count); checking stability."
                $stable = 0
                for ($i = 0; $i -lt 4; $i++) {
                    Start-Sleep -Seconds 1
                    if ((Get-SmtcCount) -gt 0) { $stable++ } else { break }
                }
                if ($stable -ge 4) {
                    Write-Host "NetEase SMTC session is stable (4 s)."
                    exit 0
                }
                Write-Host "NetEase SMTC session disappeared; retrying."
            } else {
                Write-Host "NetEase SMTC session is not visible yet; retrying."
            }
            continue
        }
    } catch { }
    Start-Sleep -Milliseconds 700
}
Write-Host "Could not enable NetEase SMTC. Is NetEase running with --remote-debugging-port=9222?"
exit 1
