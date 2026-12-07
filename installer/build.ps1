# Builds the Chronos installer: installer\Output\Chronos-<version>-setup.exe
#
# Needs the .NET 10 SDK, Rust (MSVC) and Inno Setup 6 (winget install JRSoftware.InnoSetup).

$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot -Parent
$project = Join-Path $root 'app\Chronos.App\Chronos.App.csproj'
$publishDir = Join-Path $PSScriptRoot 'publish'

$version = ([xml](Get-Content $project)).Project.PropertyGroup.Version | Where-Object { $_ } | Select-Object -First 1
if (-not $version) {
    throw "No <Version> found in $project"
}

$iscc = (Get-Command iscc -ErrorAction SilentlyContinue).Source
if (-not $iscc) {
    $iscc = @(
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $iscc) {
    throw 'Inno Setup 6 not found. Install it with: winget install JRSoftware.InnoSetup'
}

if (Test-Path $publishDir) {
    Remove-Item $publishDir -Recurse -Force
}

# Self-contained, so the target PC doesn't need the .NET runtime. keychron_core.dll
# stays next to Chronos.exe (copied by the PublishRustCore target) rather than being
# packed into the exe, which would make .NET extract it to %TEMP% on every start.
dotnet publish $project -c Release -r win-x64 --self-contained `
    -p:PublishSingleFile=true -p:DebugType=none -o $publishDir
if ($LASTEXITCODE -ne 0) {
    throw "dotnet publish failed ($LASTEXITCODE)"
}

& $iscc "/DAppVersion=$version" (Join-Path $PSScriptRoot 'chronos.iss')
if ($LASTEXITCODE -ne 0) {
    throw "ISCC failed ($LASTEXITCODE)"
}

Write-Host "Installer: $(Join-Path $PSScriptRoot "Output\Chronos-$version-setup.exe")"
