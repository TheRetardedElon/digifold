# Build a per-user Digifold installer. Does not pack wallets, keys, or datadirs.
$ErrorActionPreference = "Stop"
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Set-Location $Root

cargo build --release -p digifold-gui -p digifold-cli
if ($LASTEXITCODE -ne 0) { throw "cargo release failed" }

$Dist = Join-Path $Root "dist"
$Payload = Join-Path $Dist "payload"
New-Item -ItemType Directory -Force -Path $Payload | Out-Null
Copy-Item (Join-Path $Root "target\release\digifold-gui.exe") (Join-Path $Payload "digifold-gui.exe") -Force
Copy-Item (Join-Path $Root "target\release\digifold.exe") (Join-Path $Payload "digifold.exe") -Force
Copy-Item (Join-Path $Root "assets\digifold.ico") (Join-Path $Payload "digifold.ico") -Force
Copy-Item (Join-Path $Root "LICENSE") (Join-Path $Payload "LICENSE") -Force

$OutSetup = Join-Path $Dist "digifold-0.1.0-win64-setup.exe"
$Nsis = $null
foreach ($c in @(
    "${env:ProgramFiles(x86)}\NSIS\makensis.exe",
    "${env:ProgramFiles}\NSIS\makensis.exe"
)) {
    if (Test-Path $c) { $Nsis = $c; break }
}

if ($Nsis) {
    & $Nsis (Join-Path $Root "packaging\windows\digifold.nsi")
    if ($LASTEXITCODE -ne 0) { throw "makensis failed" }
} else {
    $Csc = Join-Path $env:WINDIR "Microsoft.NET\Framework64\v4.0.30319\csc.exe"
    if (-not (Test-Path $Csc)) {
        $Csc = Join-Path $env:WINDIR "Microsoft.NET\Framework\v4.0.30319\csc.exe"
    }
    if (-not (Test-Path $Csc)) { throw "No NSIS and no csc.exe; cannot build setup.exe" }
    $SetupCs = Join-Path $Root "packaging\windows\Setup.cs"
    $Ico = Join-Path $Root "assets\digifold.ico"
    & $Csc /nologo /target:winexe /optimize+ /reference:System.Windows.Forms.dll `
        /win32icon:$Ico `
        /resource:"$Payload\digifold-gui.exe,gui" `
        /resource:"$Payload\digifold.exe,cli" `
        /resource:"$Payload\digifold.ico,ico" `
        /resource:"$Payload\LICENSE,lic" `
        /out:$OutSetup `
        $SetupCs
    if ($LASTEXITCODE -ne 0) { throw "csc failed" }
}

Compress-Archive -Path (Join-Path $Payload "*") -DestinationPath (Join-Path $Dist "digifold-0.1.0-win64.zip") -Force
Write-Host "Installer: $OutSetup"
Get-FileHash $OutSetup -Algorithm SHA256 | Format-List
Get-FileHash (Join-Path $Dist "digifold-0.1.0-win64.zip") -Algorithm SHA256 | Format-List
