param([switch]$Build)
$ErrorActionPreference = 'Stop'
$destination = 'C:\workspace\Drift'
$project = $PSScriptRoot
$source = Join-Path $project 'source'
if (!(Test-Path -LiteralPath (Join-Path $source 'main.rs'))) { $source = $project }
$settings = Join-Path $destination '.drift-install'
$installId = 'DriftNotch-local-1'
if (Test-Path -LiteralPath $destination) {
    $existing = Get-Item -LiteralPath $destination -Force
    if (!$existing.PSIsContainer -or ($existing.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unexpected installation path.' }
    if (!(Test-Path -LiteralPath $settings) -or (Get-Content -LiteralPath $settings -Raw).Trim() -ne $installId) { throw 'Destination is not a managed Drift folder.' }
} else {
    New-Item -ItemType Directory -Path $destination | Out-Null
    Set-Content -LiteralPath $settings -Value $installId -Encoding ASCII
}
$targetSource = Join-Path $destination 'source'
if (!(Test-Path -LiteralPath $targetSource)) {New-Item -ItemType Directory -Path $targetSource | Out-Null}
if ((Get-Item -LiteralPath $targetSource).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected source path.' }
if ($Build -or $source -eq $targetSource) {
    & (Join-Path $source 'build.ps1') -Test
    $exe = Join-Path $source 'Drift.exe'
} else {
    $exe = Join-Path $project 'Drift.exe'
}
$target = Join-Path $destination 'Drift.exe'
$expected = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
if (Test-Path -LiteralPath $target) {
    if ((Get-Item -LiteralPath $target).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected executable path.' }
    $old = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash
    if ($old -ne $expected -and $old -ne (Get-Content -LiteralPath (Join-Path $destination 'release.sha256') -Raw).Trim()) { throw 'Local build changed. Check before replacing it.' }
}
if ($old -ne $expected) {
    $stage = Join-Path $destination ('Drift-' + [Guid]::NewGuid().ToString('N') + '.tmp')
    Copy-Item -LiteralPath $exe -Destination $stage
    if ((Get-FileHash -LiteralPath $stage).Hash -ne $expected) {throw 'Staged executable does not match the build.'}
    if (Test-Path -LiteralPath $target) {
        $backup = Join-Path $destination ('Drift-previous-' + [Guid]::NewGuid().ToString('N') + '.bak')
        [IO.File]::Replace($stage,$target,$backup)
    } else { [IO.File]::Move($stage,$target) }
}
if ((Get-FileHash -LiteralPath $target).Hash -ne $expected) {throw 'Unexpected installation hash.'}
Set-Content -LiteralPath (Join-Path $destination 'release.sha256') -Value $expected -Encoding ASCII
if ($source -ne $targetSource) {
    foreach($name in 'main.rs','win.rs','media.rs','bluetooth.rs','ui.rs','paint.rs','drop.rs','data.rs','build.ps1'){
        Copy-Item -LiteralPath (Join-Path $source $name) -Destination $targetSource -Force
    }
}
if ($project -ne $destination) {
    foreach($name in 'README.md','publish-local.ps1') {
        Copy-Item -LiteralPath (Join-Path $project $name) -Destination $destination -Force
    }
}
Write-Output "Verified $target"

