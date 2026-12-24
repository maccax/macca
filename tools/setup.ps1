# Downloads the parts of Macca that come already built (listed in sdk.json) into sdk\, and checks each one.
# Run it once; it does nothing when everything is already there.
#
#   powershell -ExecutionPolicy Bypass -File tools\setup.ps1
#
# These parts are only for building and testing Macca (see LICENSE.md). MACCA_SDK_URL replaces the address of sdk.json:
# another address, or a folder of this PC.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = Split-Path $PSScriptRoot -Parent
$list = [System.IO.File]::ReadAllText((Join-Path $repo 'sdk.json')) | ConvertFrom-Json
$sdk = [System.IO.Path]::GetFullPath((Join-Path $repo 'sdk'))
$base = if ($env:MACCA_SDK_URL) { $env:MACCA_SDK_URL } else { $list.url }

function Test-Part($path, $part) {
    (Test-Path -LiteralPath $path -PathType Leaf) -and
        (Get-Item -LiteralPath $path).Length -eq $part.size -and
        (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -eq $part.sha256
}

$new = 0
foreach ($part in $list.files) {
    $path = [System.IO.Path]::GetFullPath((Join-Path $sdk $part.path))
    if (-not $path.StartsWith($sdk + [System.IO.Path]::DirectorySeparatorChar)) { throw "sdk.json: $($part.path) leaves sdk\" }
    if (Test-Part $path $part) { continue }
    if (-not $base) { throw 'sdk.json has no address yet: the built parts are not online.' }
    [void][System.IO.Directory]::CreateDirectory((Split-Path $path -Parent))
    $temp = "$path.part"
    # A GitHub release has no folders: data/peds.tsv is sdk-1.data.peds.tsv there. It holds a thousand files at most: sdk.json
    # names the release that has these.
    $release = if ($list.release) { $list.release } else { 'files' }
    $from = "$($base.TrimEnd('/', '\'))/$release/sdk-$($list.version).$($part.path.Replace('/', '.'))"
    Write-Host "Downloading $($part.path)..."
    if ($from -match '^https://') { Invoke-WebRequest -UseBasicParsing -Uri $from -OutFile $temp }
    elseif ($from -match '^[a-z]+://') { throw "Only https addresses are allowed: $from" }
    else { Copy-Item -LiteralPath $from -Destination $temp }
    if (-not (Test-Part $temp $part)) {
        Remove-Item -LiteralPath $temp
        throw "$($part.path): not the expected file, removed. Try again; if it goes on, open an issue."
    }
    Move-Item -LiteralPath $temp -Destination $path -Force
    $new++
}
# The next build takes the new lists: without them, it does not look for this folder (crates\macca-resources\build.rs).
if ($new) { (Get-Item -LiteralPath (Join-Path $repo 'crates\macca-resources\build.rs')).LastWriteTime = Get-Date }
Write-Host "Macca SDK $($list.version): ready ($($list.files.Count) files, $new new)."
