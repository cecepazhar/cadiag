#!/usr/bin/env bash
# Installs the CADiag agent as a systemd service with a dedicated,
# least-privilege system user. Silent (no prompts); must be run as root on the
# target Linux machine by the owner. Does not install drivers or remote tools.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
UNIT_SRC="$SCRIPT_DIR/cadiag-agent.service"
UNIT_DEST="/etc/systemd/system/cadiag-agent.service"
DATA_DIR="/var/lib/cadiag/agent"
SERVICE_USER="cadiag-agent"
TARGET_BINARY="/usr/bin/cadiag"
BINARY_SRC=""
NO_START=0

usage() {
    cat <<'EOF'
Usage: install-service.sh [--binary PATH] [--no-start]
  --binary PATH  install this cadiag binary to /usr/bin/cadiag
  --no-start     enable the service without starting it
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --binary)
            [ "$#" -ge 2 ] || { echo "install-service.sh: --binary needs a path" >&2; exit 2; }
            BINARY_SRC="$2"
            shift 2
            ;;
        --binary=*)
            BINARY_SRC="${1#*=}"
            shift
            ;;
        --no-start)
            NO_START=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "install-service.sh: unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

if [ "$(id -u)" -ne 0 ]; then
    echo "install-service.sh: root rights are required" >&2
    exit 1
fi
if [ ! -f "$UNIT_SRC" ]; then
    echo "install-service.sh: unit file not found: $UNIT_SRC" >&2
    exit 2
fi
if [ -n "$BINARY_SRC" ]; then
    if [ ! -f "$BINARY_SRC" ]; then
        echo "install-service.sh: binary not found: $BINARY_SRC" >&2
        exit 2
    fi
    install -o root -g root -m 0755 "$BINARY_SRC" "$TARGET_BINARY"
elif [ ! -x "$TARGET_BINARY" ]; then
    echo "install-service.sh: $TARGET_BINARY not found; pass --binary PATH" >&2
    exit 2
fi

if ! id -u "$SERVICE_USER" >/dev/null 2>&1; then
    useradd --system --user-group --home-dir "$DATA_DIR" --shell /usr/sbin/nologin "$SERVICE_USER"
fi

# Data folder readable/writable only by the service account (root may read).
install -d -o root -g "$SERVICE_USER" -m 0750 /var/lib/cadiag
install -d -o "$SERVICE_USER" -g "$SERVICE_USER" -m 0700 "$DATA_DIR"
if [ -f "$DATA_DIR/agent.key" ]; then
    chown "$SERVICE_USER:$SERVICE_USER" "$DATA_DIR/agent.key"
    chmod 0600 "$DATA_DIR/agent.key"
fi
if [ -f "$DATA_DIR/agent.json" ]; then
    chown "$SERVICE_USER:$SERVICE_USER" "$DATA_DIR/agent.json"
    chmod 0600 "$DATA_DIR/agent.json"
fi

install -d -m 0755 "$(dirname "$UNIT_DEST")"
install -o root -g root -m 0644 "$UNIT_SRC" "$UNIT_DEST"
systemctl daemon-reload
if [ "$NO_START" -eq 0 ]; then
    systemctl enable --now cadiag-agent.service
    echo "cadiag-agent installed and started (user: $SERVICE_USER, data: $DATA_DIR)."
else
    systemctl enable cadiag-agent.service
    echo "cadiag-agent installed and not started (user: $SERVICE_USER, data: $DATA_DIR)."
fi
