# SPDX-License-Identifier: MIT OR Apache-2.0
# Drive configurant-gui by keyboard with NVDA running, and check what NVDA says.
# NVDA is downloaded from NV Access (GPL v2, https://www.nvaccess.org/), pinned by hash, run as a test tool
# only and never redistributed. Its "silence" synthesizer still logs every utterance as text.
# CI only: it starts a screen reader and sends keys to whatever has focus.
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'refusing to run outside CI' }
$version = '2026.3.2'
$sha256 = 'DAF2ABFE6F94BA4CB842D39F1A65224A6C6954AD1CB965332D554B70169BD13E'
$canary = 'zq7-canary-secret-4411'

$work = Join-Path $env:RUNNER_TEMP 'nvda'
New-Item -ItemType Directory -Force "$work/config" | Out-Null
Invoke-WebRequest "https://download.nvaccess.org/releases/$version/nvda_$version.exe" -OutFile "$work/setup.exe"
$hash = (Get-FileHash "$work/setup.exe" -Algorithm SHA256).Hash
if ($hash -ne $sha256) { throw "NVDA installer hash is $hash, expected $sha256" }
$p = Start-Process "$work/setup.exe" -ArgumentList '--create-portable-silent', "--portable-path=$work\portable" -PassThru
if (-not $p.WaitForExit(240000)) { throw 'creating the portable NVDA timed out' }

@'
[speech]
    synth = silence
[general]
    showWelcomeDialogAtStartup = False
[update]
    autoCheck = False
    askedAllowUsageStats = True
'@ | Set-Content "$work/config/nvda.ini"
@'
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[value]]
key = "db.password"
type = "string"
secret = true
description = "database password"
env = "DEMO_DB_PASSWORD"

[[value]]
key = "server.port"
type = "int"
default = 8080
min = 1
max = 65535
description = "listen port"
'@ | Set-Content "$work/schema.toml"

$log = "$work\nvda.log"
function Get-Speech {
    if (-not (Test-Path $log)) { return @() }
    $stream = [IO.File]::Open($log, 'Open', 'Read', 'ReadWrite')
    try { $text = [IO.StreamReader]::new($stream).ReadToEnd() } finally { $stream.Dispose() }
    @($text -split "`r?`n" | Where-Object { $_.StartsWith('Speaking ') })
}
# Send keys (if any), then wait until something NVDA says after them matches the pattern.
function Assert-Spoken([string]$step, [string]$keys, [string]$pattern) {
    $before = @(Get-Speech).Count
    if ($keys) { $shell.SendKeys($keys) }
    $deadline = (Get-Date).AddSeconds(20)
    do {
        Start-Sleep -Milliseconds 500
        $new = @(Get-Speech | Select-Object -Skip $before)
        if (($new -join "`n") -match $pattern) {
            "ok: $step"
            Start-Sleep -Seconds 1
            return
        }
    } while ((Get-Date) -lt $deadline)
    "---- everything NVDA said ----"
    Get-Speech
    throw "FAILED: $step (nothing new matched /$pattern/)"
}

$shell = New-Object -ComObject WScript.Shell
$gui = $null
try {
    Start-Process "$work/portable/nvda.exe" -ArgumentList '-m', '-c', "$work\config", '-f', $log, '-l', '12'
    $deadline = (Get-Date).AddSeconds(60)
    while (@(Get-Speech).Count -eq 0) {
        if ((Get-Date) -gt $deadline) { throw 'NVDA said nothing within 60 s of starting' }
        Start-Sleep 1
    }
    Start-Sleep 5

    $env:DEMO_DB_PASSWORD = $canary
    $before = @(Get-Speech).Count
    $gui = Start-Process target/debug/configurant-gui.exe -ArgumentList "$work\schema.toml", '--file', "$work\config.toml" -PassThru -RedirectStandardError "$work/gui.err"
    Start-Sleep 15
    if ($gui.HasExited) { Get-Content "$work/gui.err"; throw 'the window did not stay open' }
    if (-not $shell.AppActivate($gui.Id)) { throw 'could not focus the window' }
    Start-Sleep 3
    $opening = (@(Get-Speech | Select-Object -Skip $before)) -join "`n"
    # NVDA sometimes says the title without the 'window' role; only the title is the bare word.
    if ($opening -notmatch "'ConfigurAnt'") { Get-Speech; throw 'FAILED: the window title was not spoken' }
    'ok: the window title'

    # Nothing has focus until the first Tab, which lands on the first row: the secret.
    Assert-Spoken 'the secret row is read as redacted' '{TAB}' "db\.password.*redacted.*button"
    Assert-Spoken 'Tab reads the next row and its value' '{TAB}' "server\.port\s+8080.*button"
    Assert-Spoken 'Tab reads the Edit button' '{TAB}' "'Edit', 'button'"
    Assert-Spoken 'the edit box is read with its label' '{ENTER}' "New value"
    $shell.SendKeys('abc')
    Start-Sleep 2
    Assert-Spoken 'a refused value is announced' '{ENTER}' "server\.port"
    $shell.SendKeys('^a')
    $shell.SendKeys('9090')
    Start-Sleep 2
    $shell.SendKeys('{ENTER}')
    Start-Sleep 3
    $found = $false
    foreach ($i in 1..12) {
        $before = @(Get-Speech).Count
        $shell.SendKeys('{TAB}')
        Start-Sleep 2
        if ((@(Get-Speech | Select-Object -Skip $before) -join "`n") -match "'Review and confirm', 'button'") { $found = $true; break }
    }
    if (-not $found) { Get-Speech; throw 'FAILED: Review and confirm was never read' }
    'ok: Review and confirm is reached and read'
    Assert-Spoken 'the review reads the change' '{ENTER}' "server\.port: 8080 -> 9090"
    Assert-Spoken 'Tab reaches the confirm button' '{TAB}' "'Write the file', 'button'"
    Assert-Spoken 'the result is read' '{ENTER}' "1 change\(s\) written"

    if ((Get-Content $log -Raw).Contains($canary)) { throw 'FAILED: the secret value is in the NVDA log' }
    'ok: the secret value was never spoken or logged'
    "---- everything NVDA said ----"
    Get-Speech
}
finally {
    if ($gui -and -not $gui.HasExited) { Stop-Process -Id $gui.Id }
    Stop-Process -Name nvda -ErrorAction SilentlyContinue
}
