#!/usr/bin/env bash
# Memeriksa isi paket Linux CADiag (DEB, RPM, tar.gz), mencatat daftar berkas,
# dependensi, checksum SHA-256, dan ukuran. Dijalankan di CI Linux setelah paket
# dibangun. Skrip ini tidak memasang paket dan tidak menjalankan service.
set -euo pipefail

DIR="${1:-dist-paket}"
if [ ! -d "$DIR" ]; then
    echo "cek-paket-linux: direktori paket tidak ada: $DIR" >&2
    exit 2
fi

fail=0

cari_satu() {
    local pola="$1"
    local -a hasil=()
    mapfile -t hasil < <(find "$DIR" -maxdepth 1 -type f -name "$pola" | sort)
    if [ "${#hasil[@]}" -ne 1 ]; then
        echo "GAGAL: diharapkan tepat 1 berkas cocok '$pola', ditemukan ${#hasil[@]}" >&2
        return 1
    fi
    printf '%s\n' "${hasil[0]}"
}

perlu() {
    # perlu <berkas> <teks-persis> <keterangan>
    if grep -Fq -- "$2" "$1"; then
        echo "  ok: $3"
    else
        echo "  GAGAL: $3 (tidak ada teks: $2)" >&2
        fail=1
    fi
}

perlu_pola() {
    # perlu_pola <berkas> <pola-ereg> <keterangan>
    if grep -Eq -- "$2" "$1"; then
        echo "  ok: $3"
    else
        echo "  GAGAL: $3 (tidak cocok pola: $2)" >&2
        fail=1
    fi
}

CLI_DEB="$(cari_satu 'cadiag_*.deb')" || exit 1
DESKTOP_DEB="$(cari_satu 'cadiag-desktop_*.deb')" || exit 1
CLI_RPM="$(cari_satu 'cadiag-[0-9]*.rpm')" || exit 1
DESKTOP_RPM="$(cari_satu 'cadiag-desktop-*.rpm')" || exit 1
TARBALL="$(cari_satu 'cadiag-*-linux-x86_64.tar.gz')" || exit 1

echo "== DEB CLI dan agen: $CLI_DEB"
dpkg-deb -c "$CLI_DEB" > "$DIR/isi-deb-cli.txt"
dpkg-deb -f "$CLI_DEB" Package Version Architecture Depends > "$DIR/kontrol-deb-cli.txt"
perlu "$DIR/isi-deb-cli.txt" "./usr/bin/cadiag" "biner /usr/bin/cadiag"
perlu "$DIR/isi-deb-cli.txt" "./usr/lib/systemd/system/cadiag-agent.service" "unit systemd"
perlu "$DIR/isi-deb-cli.txt" "./usr/share/cadiag/packaging/cadiag-agent.service" "unit untuk install-service.sh"
perlu "$DIR/isi-deb-cli.txt" "./usr/share/cadiag/packaging/install-service.sh" "skrip pasang CD-039"
perlu "$DIR/isi-deb-cli.txt" "./usr/share/cadiag/packaging/uninstall-service.sh" "skrip copot CD-039"
perlu "$DIR/kontrol-deb-cli.txt" "Package: cadiag" "nama paket cadiag"
perlu_pola "$DIR/kontrol-deb-cli.txt" 'Depends: .*libasound2' "dependensi audio dinamis libasound2"

echo "== RPM CLI dan agen: $CLI_RPM"
rpm -qlp "$CLI_RPM" > "$DIR/isi-rpm-cli.txt"
rpm -qp --requires "$CLI_RPM" > "$DIR/requires-rpm-cli.txt"
rpm -qip "$CLI_RPM" > "$DIR/info-rpm-cli.txt"
perlu "$DIR/isi-rpm-cli.txt" "/usr/bin/cadiag" "biner /usr/bin/cadiag"
perlu "$DIR/isi-rpm-cli.txt" "/usr/lib/systemd/system/cadiag-agent.service" "unit systemd"
perlu "$DIR/isi-rpm-cli.txt" "/usr/share/cadiag/packaging/cadiag-agent.service" "unit untuk install-service.sh"
perlu "$DIR/isi-rpm-cli.txt" "/usr/share/cadiag/packaging/install-service.sh" "skrip pasang CD-039"
perlu "$DIR/isi-rpm-cli.txt" "/usr/share/cadiag/packaging/uninstall-service.sh" "skrip copot CD-039"
perlu_pola "$DIR/info-rpm-cli.txt" '^Name[[:space:]]*: cadiag$' "nama paket cadiag"
perlu_pola "$DIR/requires-rpm-cli.txt" 'alsa|libasound' "dependensi audio dinamis alsa-lib/libasound"

echo "== DEB desktop: $DESKTOP_DEB"
dpkg-deb -c "$DESKTOP_DEB" > "$DIR/isi-deb-desktop.txt"
dpkg-deb -f "$DESKTOP_DEB" Package Version Architecture Depends > "$DIR/kontrol-deb-desktop.txt"
perlu "$DIR/isi-deb-desktop.txt" "./usr/bin/cadiag-desktop" "biner /usr/bin/cadiag-desktop"
perlu_pola "$DIR/isi-deb-desktop.txt" 'usr/share/applications/.*cadiag.*\.desktop' "berkas .desktop"
perlu "$DIR/kontrol-deb-desktop.txt" "Package: cadiag-desktop" "nama paket cadiag-desktop"
perlu_pola "$DIR/kontrol-deb-desktop.txt" 'Depends: .*libwebkit2gtk-4\.1-0' "dependensi webkit2gtk dinamis"
perlu_pola "$DIR/kontrol-deb-desktop.txt" 'Depends: .*libasound2' "dependensi audio dinamis libasound2"

echo "== RPM desktop: $DESKTOP_RPM"
rpm -qlp "$DESKTOP_RPM" > "$DIR/isi-rpm-desktop.txt"
rpm -qp --requires "$DESKTOP_RPM" > "$DIR/requires-rpm-desktop.txt"
rpm -qip "$DESKTOP_RPM" > "$DIR/info-rpm-desktop.txt"
perlu "$DIR/isi-rpm-desktop.txt" "/usr/bin/cadiag-desktop" "biner /usr/bin/cadiag-desktop"
perlu_pola "$DIR/isi-rpm-desktop.txt" '/usr/share/applications/.*cadiag.*\.desktop' "berkas .desktop"
perlu_pola "$DIR/info-rpm-desktop.txt" '^Name[[:space:]]*: cadiag-desktop$' "nama paket cadiag-desktop"
perlu_pola "$DIR/requires-rpm-desktop.txt" 'webkit2gtk' "dependensi webkit2gtk dinamis"
perlu_pola "$DIR/requires-rpm-desktop.txt" 'alsa|libasound' "dependensi audio dinamis alsa-lib/libasound"

echo "== tar.gz CLI, agen, unit, dan skrip: $TARBALL"
tar -tzf "$TARBALL" > "$DIR/isi-tar-cli.txt"
perlu_pola "$DIR/isi-tar-cli.txt" '/cadiag$' "biner cadiag di arsip"
perlu_pola "$DIR/isi-tar-cli.txt" 'packaging/linux/cadiag-agent\.service$' "unit systemd di arsip"
perlu_pola "$DIR/isi-tar-cli.txt" 'packaging/linux/install-service\.sh$' "install-service.sh di arsip"
perlu_pola "$DIR/isi-tar-cli.txt" 'packaging/linux/uninstall-service\.sh$' "uninstall-service.sh di arsip"
UNIT_TAR="$(grep -E 'packaging/linux/cadiag-agent\.service$' "$DIR/isi-tar-cli.txt" | head -n 1 || true)"
if [ -n "$UNIT_TAR" ]; then
    tar -xzOf "$TARBALL" "$UNIT_TAR" > "$DIR/unit-dalam-tar.txt"
    perlu "$DIR/unit-dalam-tar.txt" "ExecStart=/usr/bin/cadiag agent run" "ExecStart unit"
    perlu "$DIR/unit-dalam-tar.txt" "User=cadiag-agent" "pengguna unit"
    perlu "$DIR/unit-dalam-tar.txt" "NoNewPrivileges=yes" "hardening unit"
else
    fail=1
fi

echo "== Checksum dan ukuran"
(
    cd "$DIR"
    find . -maxdepth 1 -type f \( -name '*.deb' -o -name '*.rpm' -o -name '*.tar.gz' \) -print |
        LC_ALL=C sort |
        while IFS= read -r f; do sha256sum "$f"; done > SHA256SUMS
    : > UKURAN.txt
    find . -maxdepth 1 -type f \( -name '*.deb' -o -name '*.rpm' -o -name '*.tar.gz' \) -print |
        LC_ALL=C sort |
        while IFS= read -r f; do
            printf '%12s  %s\n' "$(stat -c %s "$f")" "$f" >> UKURAN.txt
        done
)
cat "$DIR/SHA256SUMS"
cat "$DIR/UKURAN.txt"

if [ "$fail" -ne 0 ]; then
    echo "PEMERIKSAAN ISI PAKET GAGAL" >&2
    exit 1
fi
echo "SEMUA PEMERIKSAAN ISI PAKET LULUS"
