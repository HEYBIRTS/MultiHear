# MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
param([string] $ReleaseDirectory)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = Split-Path -Parent $PSScriptRoot
if (!$ReleaseDirectory) { $ReleaseDirectory = Join-Path $root 'target/x86_64-pc-windows-msvc/release' }
$release = (Resolve-Path -LiteralPath $ReleaseDirectory).Path
$source = Join-Path $root 'apps/setup'
$version = (Get-Content (Join-Path $root 'apps/desktop/src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$') { throw 'Setup requires a SemVer application version.' }
$numericVersion = $version.Split('-')[0]
$installer = (Resolve-Path -LiteralPath (Join-Path $release "bundle/nsis/MultiHear_${version}_x64-setup.exe")).Path
$app = (Resolve-Path -LiteralPath (Join-Path $release 'multihear-desktop.exe')).Path
$framework = Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$wpf = Join-Path $framework 'WPF'
$compiler = Join-Path $framework 'csc.exe'
if (!(Test-Path -LiteralPath $compiler)) { throw 'The Windows .NET Framework compiler was not found.' }

$work = (New-Item -ItemType Directory -Force (Join-Path $root 'target/setup-build')).FullName
$metadata = Join-Path $work 'BuildInfo.cs'
$maintenance = Join-Path $work 'multihear-cleanup.gz'
@"
using System.Reflection;
[assembly: AssemblyTitle("MultiHear Setup")]
[assembly: AssemblyProduct("MultiHear")]
[assembly: AssemblyFileVersion("$numericVersion.0")]
[assembly: AssemblyInformationalVersion("$version")]
namespace MultiHearSetup { static class BuildInfo { internal const string Version = "$version"; } }
"@ | Set-Content -LiteralPath $metadata -Encoding utf8
$portableStream = [IO.File]::OpenRead($app)
try {
    $output = [IO.File]::Create($maintenance)
    try {
        $zip = [IO.Compression.GZipStream]::new($output, [IO.Compression.CompressionLevel]::Optimal, $true)
        try { $portableStream.CopyTo($zip) } finally { $zip.Dispose() }
    } finally { $output.Dispose() }
} finally { $portableStream.Dispose() }

$setup = Join-Path $release 'MultiHear Setup.exe'
$compilerArgs = @(
    '/nologo', '/target:winexe', '/platform:x64', '/optimize+', '/warnaserror+', '/codepage:65001',
    "/out:$setup", "/win32manifest:$(Join-Path $source 'setup.manifest')",
    "/win32icon:$(Join-Path $root 'apps/desktop/src-tauri/icons/icon.ico')",
    "/reference:$(Join-Path $framework 'System.Xaml.dll')",
    "/reference:$(Join-Path $framework 'System.Windows.Forms.dll')",
    "/reference:$(Join-Path $framework 'System.Drawing.dll')",
    "/reference:$(Join-Path $wpf 'WindowsBase.dll')",
    "/reference:$(Join-Path $wpf 'PresentationCore.dll')",
    "/reference:$(Join-Path $wpf 'PresentationFramework.dll')",
    "/resource:$installer,MultiHear.Nsis.exe",
    "/resource:$maintenance,MultiHear.Cleanup.gz",
    "/resource:$(Join-Path $root 'brand/png/256.png'),MultiHear.Icon.png",
    "/resource:$(Join-Path $source 'fonts/Inter-Regular.ttf'),Inter-Regular.ttf",
    "/resource:$(Join-Path $source 'fonts/Inter-SemiBold.ttf'),Inter-SemiBold.ttf",
    "/resource:$(Join-Path $source 'fonts/LICENSE.txt'),Inter-OFL.txt",
    "/resource:$(Join-Path $root 'LICENSE'),MultiHear.LICENSE",
    "/resource:$(Join-Path $root 'LICENSE-EXCEPTION.md'),MultiHear.LICENSE-EXCEPTION",
    $metadata
)
$compilerArgs += (Get-ChildItem -LiteralPath $source -Filter '*.cs').FullName
& $compiler @compilerArgs
Get-Item -LiteralPath $setup | Select-Object Name, Length
