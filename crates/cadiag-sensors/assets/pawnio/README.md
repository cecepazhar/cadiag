# Modul resmi PawnIO (data pihak ketiga)

Folder ini memuat modul resmi PawnIO yang dipakai `cadiag-sensors` untuk sensor
**opsional** (CD-017). Driver PawnIO **tidak** dibundel dan **tidak** dipasang
oleh CADiag; pengguna memasangnya sendiri dari <https://pawnio.eu/>.

| Berkas | Asal | Versi | Lisensi | SHA-256 |
|---|---|---|---|---|
| `IntelMSR.bin` | `release_0_2_12.zip` dari <https://github.com/namazso/PawnIO.Modules/releases/tag/0.2.12> | 0.2.12 | LGPL-2.1-or-later | `30a5a302283de1e080dfee99e686eca91d7e53e911095cb91a320fb961f1ce12` |
| `COPYING` | salinan lisensi yang sama dari arsip rilis yang sama | 0.2.12 | LGPL 2.1 (teks penuh) | `1e7e6bae5a5bde32f1ae5a7c37a082d1ab03cf89354f7f936ac40be9e39a6531` |

Kedua berkas tidak diubah. Kode sumber modul:
<https://github.com/namazso/PawnIO.Modules/tree/0.2.12> (berkas `IntelMSR.p`,
`SPDX-License-Identifier: LGPL-2.1-or-later`). Modul rilis adalah build resmi
bertanda tangan yang hanya memuat operasi baca MSR yang diizinkan modul
(`ioctl_read_msr`); CADiag hanya memanggil `ioctl_read_msr` untuk MSR di daftar
baca sendiri (`0x1A2` dan `0x1B1`) dan tidak pernah memanggil
`ioctl_write_msr`.

Lisensi PawnIO (driver) dan modul dijelaskan lengkap di bukti tugas CD-017
(`LISENSI-PAWNIO.md`).
