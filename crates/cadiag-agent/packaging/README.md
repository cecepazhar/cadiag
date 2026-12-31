# Service Agent Packaging

Scripts for the machine owner to install and remove the CADiag agent as a
service. They are **not run automatically** by the build or test suite, and no
service is installed on the development machine. Every script is silent
(non-interactive) and needs administrator/root rights on the target machine.

| OS | Install | Remove | Service name |
|---|---|---|---|
| Windows | `windows/install-service.ps1` | `windows/uninstall-service.ps1` | `CADiagAgent` |
| Linux | `linux/install-service.sh` | `linux/uninstall-service.sh` | `cadiag-agent` (systemd) |

## Windows

Run from an elevated PowerShell; pass `-BinaryPath` and optionally
`-DataDir`/`-NoStart`:

```powershell
.\install-service.ps1 -BinaryPath C:\Path\To\cadiag.exe
.\uninstall-service.ps1            # keeps agent data
.\uninstall-service.ps1 -RemoveData
```

- Service command: `"<cadiag.exe>" agent run`
- Account: `NT AUTHORITY\LocalService` (least privilege, built-in SID)
- Data: `%ProgramData%\CADiag\agent` (Administrators full, LocalService
  modify; no other users). Configuration and key files inherit this ACL.
- Restart on failure: `sc.exe failure` with 5 s / 30 s / 60 s backoff.

## Linux

Run as root after placing the binary (or pass `--binary` to install it to
`/usr/bin/cadiag`):

```sh
sudo ./install-service.sh --binary ./cadiag
sudo ./uninstall-service.sh          # keeps data and user
sudo ./uninstall-service.sh --purge  # also removes data and user
```

- Unit: `cadiag-agent.service`, `User=cadiag-agent`, `Group=cadiag-agent`
  (system user created by the script).
- Data: `/var/lib/cadiag/agent` (0700, owned by `cadiag-agent`); key/config
  files 0600 via agent and `UMask=0077`.
- Hardening: `NoNewPrivileges=yes`, empty `CapabilityBoundingSet`,
  `ProtectSystem=strict`, `ProtectHome=yes`, `ReadWritePaths` limited to the
  agent data folder, `PrivateTmp=yes`, `ProtectKernel*`, `RestrictAddressFamilies`,
  `RestrictNamespaces`, `MemoryDenyWriteExecute`, `SystemCallFilter=@system-service`.

## Windows MSI (silent)

`windows/cadiag-agent.wxs` (WiX v3) and `windows/build-msi.ps1` build
`cadiag-agent-0.1.0-x64.msi`. The MSI is per-machine, has no UI pages, and:

- installs `%ProgramFiles%\CADiag\Agent\cadiag.exe` (no driver, no WinRing0);
- registers the service `CADiagAgent` with command line
  `"<cadiag.exe>" agent run`, account `NT AUTHORITY\LocalService`, automatic
  start, started on install and stopped/removed on uninstall;
- creates `%ProgramData%\CADiag\agent` limited to `Administrators` (full) and
  `LocalService` (modify), matching `install-service.ps1`.

Build (needs WiX v3.14 `candle.exe`/`light.exe`; the script installs nothing):

```powershell
.\build-msi.ps1 -BinaryPath C:\Path\To\cadiag.exe -WixToolsDir C:\Path\To\WixTools314
```

Silent install/uninstall as the machine owner from an elevated prompt:

```powershell
msiexec /i cadiag-agent-0.1.0-x64.msi /qn
msiexec /i cadiag-agent-0.1.0-x64.msi /l*v install.log /qn   # with log
msiexec /x cadiag-agent-0.1.0-x64.msi /qn                   # keeps data
```

Differences from `install-service.ps1`: the MSI keeps agent data on uninstall
(no `-RemoveData` equivalent) and does not set `sc.exe failure` recovery
actions (5 s / 30 s / 60 s); use `install-service.ps1` when recovery actions
are required.

## Validation

The unit file and shell scripts are checked statically by the CORE test
`crates/cadiag-agent/tests/kemasan_layanan.rs`; Windows PowerShell scripts are
parsed with the PowerShell AST parser without executing them (`bash -n` for
Linux scripts). The MSI definition `cadiag-agent.wxs` and `build-msi.ps1` are
checked the same static way (service name, arguments, account, data folder
ACLs, no driver, no owner paths); installing the MSI or the service is a
target-machine owner step.

## Linux packages (CI)

The Linux packages built by `.github/workflows/paket-linux.yml` ship the same
Linux files without enabling or starting the service automatically:

| Path in package | Content |
|---|---|
| `/usr/bin/cadiag` | CLI and agent binary (`cadiag agent run` is the service command) |
| `/usr/lib/systemd/system/cadiag-agent.service` | systemd unit |
| `/usr/share/cadiag/packaging/` | Copy of the unit plus `install-service.sh` and `uninstall-service.sh` so the owner can run the installer standalone |

The `tar.gz` archive keeps the `packaging/linux/` layout from this folder.
Validation of package contents runs in CI with `dpkg-deb`, `rpm`, and `tar`.
