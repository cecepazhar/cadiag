<#
.SYNOPSIS
Builds the silent per-machine MSI of the CADiag agent from cadiag-agent.wxs.

.DESCRIPTION
Runs WiX v3 (candle.exe + light.exe) on cadiag-agent.wxs and writes
cadiag-agent-<version>-x64.msi. Does not install anything and does not
register the service; installation is an owner step (silent: msiexec /i ...
/qn). Tools are taken from -WixToolsDir, then $env:WIX (bin), then PATH; WiX
is not installed or downloaded by this script.

.PARAMETER BinaryPath
Path to the release cadiag.exe (default: cadiag.exe next to this script).

.PARAMETER WixToolsDir
Folder containing candle.exe, light.exe and WixUtilExtension.dll. Optional.

.PARAMETER OutDir
Output folder for the MSI and intermediate .wixobj files (default: .\out).
#>
[CmdletBinding()]
param(
    [string]$BinaryPath = (Join-Path $PSScriptRoot "cadiag.exe"),
    [string]$WixToolsDir = "",
    [string]$OutDir = (Join-Path $PSScriptRoot "out")
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $BinaryPath -PathType Leaf)) {
    Write-Error "build-msi.ps1: binary not found: $BinaryPath"
    exit 2
}
$ResolvedBinary = (Resolve-Path -LiteralPath $BinaryPath).Path

function Find-WixTool([string]$Name) {
    $candidates = @()
    if ($WixToolsDir) { $candidates += (Join-Path $WixToolsDir $Name) }
    if ($env:WIX) { $candidates += (Join-Path (Join-Path $env:WIX "bin") $Name) }
    $candidates += $Name
    foreach ($c in $candidates) {
        $cmd = Get-Command $c -ErrorAction SilentlyContinue
        if ($cmd -and $cmd.Source) { return $cmd.Source }
    }
    return $null
}

$Candle = Find-WixTool "candle.exe"
$Light = Find-WixTool "light.exe"
if (-not $Candle -or -not $Light) {
    Write-Error "build-msi.ps1: WiX v3 (candle.exe/light.exe) not found; pass -WixToolsDir or set WIX."
    exit 3
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$ResolvedOut = (Resolve-Path -LiteralPath $OutDir).Path
$Source = Join-Path $PSScriptRoot "cadiag-agent.wxs"
$Obj = Join-Path $ResolvedOut "cadiag-agent.wixobj"
$Msi = Join-Path $ResolvedOut "cadiag-agent-0.1.0-x64.msi"

& $Candle -nologo -arch x64 -ext WixUtilExtension "-dCadiagExe=$ResolvedBinary" -out $Obj $Source
if ($LASTEXITCODE -ne 0) {
    Write-Error "build-msi.ps1: candle failed with exit code $LASTEXITCODE"
    exit 4
}
& $Light -nologo -ext WixUtilExtension -out $Msi $Obj
if ($LASTEXITCODE -ne 0) {
    Write-Error "build-msi.ps1: light failed with exit code $LASTEXITCODE"
    exit 5
}
Write-Output "MSI built: $Msi"
exit 0
