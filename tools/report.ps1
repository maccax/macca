# Writes macca-report.txt: what we need to understand a bug or a crash. Nothing is sent: read the file, then paste it in
# your issue.
#
#   powershell -ExecutionPolicy Bypass -File tools\report.ps1 [-Data <folder of the server>] [-Lines 150]
#
# Addresses, keys, identifiers, e-mails, the name of this PC and of its user are removed. Names of players and messages
# written by scripts may remain: remove them yourself.
param([string]$Data = '', [int]$Lines = 150)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent

function Hide-Private([string]$text) {
    foreach ($own in @($env:USERPROFILE, $env:USERNAME, $env:COMPUTERNAME, $env:USERDOMAIN)) {
        if ($own -and $own.Length -ge 3) { $text = [regex]::Replace($text, [regex]::Escape($own), '<me>', 'IgnoreCase') }
    }
    $text = [regex]::Replace($text, '[\w.+-]+@[\w-]+\.[\w.-]+', '<e-mail>')
    $text = [regex]::Replace($text, '(?i)\bmacca:[0-9a-f]{32}\b', 'macca:<identifier>')
    $text = [regex]::Replace($text, '(?i)(?<![0-9a-f])[0-9a-f]{40,}(?![0-9a-f])', '<key>')
    $text = [regex]::Replace($text, '(?<![\d.])(?!127\.0\.0\.1(?!\d))(?!0\.0\.0\.0(?!\d))(?:\d{1,3}\.){3}\d{1,3}(?![\d.]*\d)', '<address>')
    [regex]::Replace($text, '(?i)(?<![0-9a-z:])(?:[0-9a-f]{1,4}:){3,7}(?::?[0-9a-f]{1,4})(?![0-9a-z:])', '<address>')
}

# The first line a program writes, or nothing if it is missing or fails.
function Get-Output([string]$program, [string[]]$arguments) {
    $ErrorActionPreference = 'SilentlyContinue'
    if (Get-Command $program -ErrorAction SilentlyContinue) { & $program @arguments 2>$null | Select-Object -First 1 }
}

function Get-Last([string]$folder, [string]$filter) {
    if (Test-Path -LiteralPath $folder) {
        Get-ChildItem -LiteralPath $folder -Filter $filter -File | Sort-Object LastWriteTime | Select-Object -Last 1
    }
}

$out = New-Object System.Collections.Generic.List[string]
$commit = Get-Output 'git' @('-C', $repo, 'rev-parse', '--short', '--verify', '-q', 'HEAD')
$sdk = ([System.IO.File]::ReadAllText((Join-Path $repo 'sdk.json')) | ConvertFrom-Json).version
$system = Get-CimInstance Win32_OperatingSystem
$out.Add("Macca: commit $(if ($commit) { $commit } else { 'unknown' }), SDK $sdk")
$out.Add("Windows: $($system.Caption) $($system.Version)")
$out.Add("Processor: $((Get-CimInstance Win32_Processor | Select-Object -First 1).Name.Trim())")
$out.Add("Memory: $([math]::Round($system.TotalVisibleMemorySize / 1MB)) GB, $([math]::Round($system.FreePhysicalMemory / 1MB)) GB free")
foreach ($card in Get-CimInstance Win32_VideoController) { $out.Add("Graphics: $($card.Name), driver $($card.DriverVersion)") }
$rust = Get-Output 'rustc' @('--version')
if ($rust) { $out.Add("Rust: $rust") }

$files = @()
if ($Data) {
    if (-not (Test-Path -LiteralPath $Data -PathType Container)) { throw "Folder not found: $Data" }
    $files += Get-Last (Join-Path $Data 'logs\crashes') 'crash-*.txt'
    $files += Get-Last (Join-Path $Data 'logs') 'server-*.log'
}
if ($env:LOCALAPPDATA) {
    $logs = Join-Path $env:LOCALAPPDATA 'MaccaLauncher\logs'
    $files += Get-Last $logs 'bridge-*.log'
    $files += Get-Last $logs 'attach.log'
}
foreach ($file in $files | Where-Object { $_ }) {
    $out.Add('')
    $out.Add("--- $($file.Name), last $Lines lines ---")
    foreach ($line in Get-Content -LiteralPath $file.FullName -Tail $Lines -Encoding UTF8) { $out.Add($line) }
}
$path = Join-Path (Get-Location).Path 'macca-report.txt'
[System.IO.File]::WriteAllText($path, (Hide-Private ($out -join "`r`n")) + "`r`n", (New-Object System.Text.UTF8Encoding $false))
Write-Host "Written: $path"
Write-Host 'Read it before you send it: names of players may remain.'
