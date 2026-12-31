#!/usr/bin/env bash
# Menyusun arsip tar.gz CLI dan agen CADiag untuk Linux x86_64.
# Dijalankan dari akar ruang kerja setelah `cargo build --release -p cadiag-cli`.
# Tidak memasang atau menjalankan apa pun; hanya mengemas berkas.
set -euo pipefail

KELUARAN="${1:-dist-paket}"
VERSI="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1 | tr -d '\r')"
if [ -z "$VERSI" ]; then
    echo "buat-tar-linux: versi ruang kerja tidak ditemukan di Cargo.toml" >&2
    exit 2
fi
BINER="target/release/cadiag"
if [ ! -x "$BINER" ]; then
    echo "buat-tar-linux: biner tidak ada: $BINER (bangun dulu: cargo build --release -p cadiag-cli)" >&2
    exit 2
fi
NAMA="cadiag-${VERSI}-linux-x86_64"
SEMENTARA="$(mktemp -d)"
trap 'rm -rf "$SEMENTARA"' EXIT
AKAR="$SEMENTARA/$NAMA"
mkdir -p "$AKAR/packaging/linux" "$KELUARAN"
install -m 0755 "$BINER" "$AKAR/cadiag"
install -m 0644 crates/cadiag-agent/packaging/linux/cadiag-agent.service "$AKAR/packaging/linux/"
install -m 0755 crates/cadiag-agent/packaging/linux/install-service.sh "$AKAR/packaging/linux/"
install -m 0755 crates/cadiag-agent/packaging/linux/uninstall-service.sh "$AKAR/packaging/linux/"
install -m 0644 crates/cadiag-agent/packaging/README.md "$AKAR/packaging/README.md"
install -m 0644 LICENSE "$AKAR/LICENSE"
tar -C "$SEMENTARA" --owner=0 --group=0 --numeric-owner -czf "$KELUARAN/$NAMA.tar.gz" "$NAMA"
echo "tar.gz: $KELUARAN/$NAMA.tar.gz"
