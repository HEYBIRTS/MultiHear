# MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

if (!$env:MULTIHEAR_UPDATE_PUBKEY -or !$env:TAURI_SIGNING_PRIVATE_KEY) {
    throw 'Configure the updater public key and signing key first.'
}
if ($env:MULTIHEAR_RELEASE_CHANNEL -cnotin @('stable', 'beta')) {
    throw 'Choose the stable or beta release channel.'
}

$root = Split-Path -Parent $PSScriptRoot
$desktop = Join-Path $root 'apps/desktop'
$verificationKey = (Get-Content -LiteralPath (Join-Path $desktop 'src-tauri/updater.pub') -Raw).Trim()
if ($env:MULTIHEAR_UPDATE_PUBKEY.Trim() -cne $verificationKey) {
    throw 'The release verification key must match the public key embedded in the application.'
}
$version = (Get-Content (Join-Path $desktop 'src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json).version
$frontendVersion = (Get-Content (Join-Path $desktop 'package.json') -Raw | ConvertFrom-Json).version
$workspace = Get-Content (Join-Path $root 'Cargo.toml') -Raw
$repository = 'HEYBIRTS/MultiHear'
if ($workspace -notmatch '(?m)^repository = "https://github\.com/HEYBIRTS/MultiHear"\r?$') {
    throw 'The repository in Cargo.toml must match the authorized release repository.'
}
if ($workspace -notmatch '(?m)^version = "([^"]+)"\r?$' -or $Matches[1] -cne $version -or $frontendVersion -cne $version) {
    throw 'Cargo, Tauri, and frontend versions must match.'
}
if ($env:MULTIHEAR_RELEASE_CHANNEL -ceq 'stable' -and $version -match '-') {
    throw 'The stable channel cannot ship a prerelease.'
}

$notesPath = Join-Path $root "docs/release-notes/$version.md"
$notes = Get-Content -LiteralPath $notesPath -Raw
$output = (New-Item -ItemType Directory -Force (Join-Path $root 'target/signed-release')).FullName
$overlay = Join-Path $output 'tauri-release-config.json'
@{
    bundle = @{ createUpdaterArtifacts = $true }
    plugins = @{ updater = @{ pubkey = $env:MULTIHEAR_UPDATE_PUBKEY; requireSignedVersion = $true } }
} | ConvertTo-Json -Depth 4 | Set-Content $overlay -Encoding utf8NoBOM
npm --prefix $desktop run tauri -- build --target x86_64-pc-windows-msvc --config $overlay -- --locked
Remove-Item -LiteralPath $overlay

$releaseBuild = Join-Path $root 'target/x86_64-pc-windows-msvc/release'
& (Join-Path $PSScriptRoot 'build-setup.ps1') -ReleaseDirectory $releaseBuild
$name = "MultiHear_${version}_x64-setup.exe"
foreach ($file in @($name, "$name.sig")) {
    Copy-Item -LiteralPath (Join-Path $releaseBuild "bundle/nsis/$file") -Destination $output
}
Copy-Item -LiteralPath (Join-Path $releaseBuild 'multihear-desktop.exe') -Destination $output
Copy-Item -LiteralPath (Join-Path $releaseBuild 'MultiHear Setup.exe') -Destination $output

$installer = Get-Item -LiteralPath (Join-Path $output $name)
$signature = (Get-Content -LiteralPath (Join-Path $output "$name.sig") -Raw).Trim()
$manifest = Join-Path $output 'latest.json'
$tag = "v$version"
[ordered]@{
    version = $version
    channel = $env:MULTIHEAR_RELEASE_CHANNEL
    title = "MultiHear $version"
    pub_date = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    size = $installer.Length
    notes = $notes
    platforms = @{
        'windows-x86_64' = @{
            url = "https://github.com/$repository/releases/download/$tag/$name"
            signature = $signature
        }
    }
} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $manifest -Encoding utf8NoBOM
npm --prefix $desktop run tauri -- signer sign --app-version $version $manifest

$files = @($name, "$name.sig", 'multihear-desktop.exe', 'MultiHear Setup.exe', 'latest.json', 'latest.json.sig')
$files | ForEach-Object {
    $hash = Get-FileHash -LiteralPath (Join-Path $output $_) -Algorithm SHA256
    "$($hash.Hash.ToLowerInvariant())  $_"
} | Set-Content -LiteralPath (Join-Path $output 'SHA256SUMS.txt') -Encoding ascii
