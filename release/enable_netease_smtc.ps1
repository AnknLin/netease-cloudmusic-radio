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

$deadline = (Get-Date).AddSeconds(45)
while ((Get-Date) -lt $deadline) {
    try {
        $targets = Invoke-RestMethod -Uri "$base/json" -TimeoutSec 1
        $page = @($targets) | Where-Object { $_.type -eq 'page' -and $_.webSocketDebuggerUrl } | Select-Object -First 1
        if ($page -and (Try-Enable $page)) {
            Write-Host "NetEase SMTC enabled."
            exit 0
        }
    } catch { }
    Start-Sleep -Milliseconds 700
}
Write-Host "Could not enable NetEase SMTC. Is NetEase running with --remote-debugging-port=9222?"
exit 1