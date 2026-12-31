<#
.SYNOPSIS
Removes the CADiagAgent Windows service (silent).

.DESCRIPTION
Stops and deletes the CADiagAgent service. Agent data is kept unless
-RemoveData is passed. Must be run from an elevated PowerShell. No prompts.

.PARAMETER DataDir
Agent data folder. Defaults to %ProgramData%\CADiag\agent.

.PARAMETER RemoveData
Also delete the agent data folder (configuration, key, queue).
#>
[CmdletBinding()]
param(
    [string]$DataDir = (Join-Path $env:ProgramData "CADiag\agent"),
    [switch]$RemoveData
)

$ErrorActionPreference = "Stop"
$ServiceName = "CADiagAgent"

function Test-IsAdministrator {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

if (-not (Test-IsAdministrator)) {
    Write-Error "uninstall-service.ps1: administrator rights are required (run from an elevated PowerShell)."
    exit 1
}

$Service = Get-Service -Name $ServiceName -ErrorAction SilentlyContinue
if ($null -eq $Service) {
    Write-Output "CADiagAgent is not installed; nothing to remove."
    if ($RemoveData -and (Test-Path -LiteralPath $DataDir)) {
        Remove-Item -LiteralPath $DataDir -Recurse -Force
        Write-Output "Agent data folder removed: $DataDir"
    }
    exit 0
}

if ($Service.Status -ne "Stopped") {
    Stop-Service -Name $ServiceName -Force
}
& sc.exe delete $ServiceName | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Error "uninstall-service.ps1: sc.exe delete failed for $ServiceName"
    exit 2
}
if ($RemoveData -and (Test-Path -LiteralPath $DataDir)) {
    Remove-Item -LiteralPath $DataDir -Recurse -Force
    Write-Output "CADiagAgent removed and data folder deleted: $DataDir"
} else {
    Write-Output "CADiagAgent removed; agent data kept at $DataDir"
}
exit 0
