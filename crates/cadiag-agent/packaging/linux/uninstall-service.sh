#!/usr/bin/env bash
# Removes the CADiag agent systemd service (silent). Data and the system user
# are kept unless --purge is passed. Must be run as root on the target machine.
set -euo pipefail

UNIT_DEST="/etc/systemd/system/cadiag-agent.service"
DATA_DIR="/var/lib/cadiag/agent"
SERVICE_USER="cadiag-agent"
PURGE=0

while [ "$#" -gt 0 ]; do
    case "$1" in
        --purge)
            PURGE=1
            shift
            ;;
        -h|--help)
            echo "Usage: uninstall-service.sh [--purge]"
            exit 0
            ;;
        *)
            echo "uninstall-service.sh: unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

if [ "$(id -u)" -ne 0 ]; then
    echo "uninstall-service.sh: root rights are required" >&2
    exit 1
fi

if [ -f "$UNIT_DEST" ]; then
    systemctl disable --now cadiag-agent.service || true
    rm -f "$UNIT_DEST"
    systemctl daemon-reload
    echo "cadiag-agent service removed."
else
    echo "cadiag-agent service unit is not installed."
fi

if [ "$PURGE" -eq 1 ]; then
    rm -rf "$DATA_DIR"
    if id -u "$SERVICE_USER" >/dev/null 2>&1; then
        userdel "$SERVICE_USER" || true
    fi
    echo "Agent data and service user removed."
else
    echo "Agent data kept at $DATA_DIR (use --purge to remove it and the service user)."
fi
exit 0
