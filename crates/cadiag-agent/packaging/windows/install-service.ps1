<#
.SYNOPSIS
Installs the CADiag agent as a least-privilege Windows service (silent).

.DESCRIPTION
Creates the Windows service CADiagAgent running "cadiag.exe agent run" under
the built-in NT AUTHORITY\LocalService account. The agent data folder is
limited to Administrators and LocalService. No prompts are used; this script is
meant for the machine owner and must be run from an elevated PowerShell. It
does not install drivers or run the agent itself.

.PARAMETER BinaryPath
Path to cadiag.exe. Defaults to cadiag.exe next to this script.

.PARAMETER DataDir
Agent data folder. Defaults to %ProgramData%\CADiag\agent.

.PARAMETER NoStart
Register the service without starting it.
#>
[CmdletBinding()]
param(
    [string]$BinaryPath = (Join-Path $PSScriptRoot "cadiag.exe"),
    [string]$DataDir = (Join-Path $env:ProgramData "CADiag\agent"),
    [switch]$NoStart
)

$ErrorActionPreference = "Stop"
$ServiceName = "CADiagAgent"
$DisplayName = "CADiag Agent"
$Description = "CADiag agent: read-only hardware diagnostics reporter"
# Built-in least-privilege account; SIDs avoid localized account names.
$Account = "NT AUTHORITY\LocalService"
$SidAdministrators = "*S-1-5-32-544"
$SidLocalService = "*S-1-5-19"

function Test-IsAdministrator {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

if (-not (Test-IsAdministrator)) {
    Write-Error "install-service.ps1: administrator rights are required (run from an elevated PowerShell)."
    exit 1
}
if (-not (Test-Path -LiteralPath $BinaryPath -PathType Leaf)) {
    Write-Error "install-service.ps1: binary not found: $BinaryPath"
    exit 2
}
if (Get-Service -Name $ServiceName -ErrorAction SilentlyContinue) {
    Write-Error "install-service.ps1: service $ServiceName is already installed; run uninstall-service.ps1 first."
    exit 3
}

$ResolvedBinary = (Resolve-Path -LiteralPath $BinaryPath).Path
New-Item -ItemType Directory -Force -Path $DataDir | Out-Null
& icacls.exe $DataDir /inheritance:r /grant:r "${SidAdministrators}:(OI)(CI)F" "${SidLocalService}:(OI)(CI)M" | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Error "install-service.ps1: icacls failed on $DataDir"
    exit 4
}

$BinaryCommand = "`"$ResolvedBinary`" agent run"
New-Service -Name $ServiceName -BinaryPathName $BinaryCommand -DisplayName $DisplayName -Description $Description -StartupType Automatic | Out-Null
if ($null -eq (Get-Service -Name $ServiceName -ErrorAction SilentlyContinue)) {
    Write-Error "install-service.ps1: New-Service did not create $ServiceName"
    exit 5
}

& sc.exe config $ServiceName obj= $Account | Out-Null
if ($LASTEXITCODE -ne 0) {
    & sc.exe delete $ServiceName | Out-Null
    Write-Error "install-service.ps1: could not set the service account to $Account"
    exit 6
}
& sc.exe failure $ServiceName reset= 86400 actions= restart/5000/restart/30000/restart/60000 | Out-Null
& sc.exe description $ServiceName $Description | Out-Null

if (-not $NoStart) {
    Start-Service -Name $ServiceName
    Write-Output "CADiagAgent installed and started (account: $Account, data: $DataDir)."
} else {
    Write-Output "CADiagAgent installed and not started (account: $Account, data: $DataDir)."
}
exit 0
