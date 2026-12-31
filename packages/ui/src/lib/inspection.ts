// Logika murni inspeksi terpandu (CD-029, FR-17).
//
// Modul ini tanpa DOM, tanpa jaringan, dan tanpa I/O. Urutan langkah cepat
// (target di bawah 5 menit); setiap langkah boleh dilewati dengan alasan dan
// keadaan dapat disimpan lalu dilanjutkan setelah aplikasi ditutup dan dibuka
// lagi. Bagian yang dilewati TIDAK pernah dihitung sehat: hanya semua langkah
// berstatus `lulus` yang membuat putusan akhir `lulus`/sehat.

import type { Nilai } from './bindings/cadiag-rules.js';
import type { TextKey } from './i18n.js';

/** Kode langkah inspeksi dalam urutan cepat. */
export type IdLangkah =
  | 'ringkasan'
  | 'layar'
  | 'audio'
  | 'keyboard'
  | 'touchpad'
  | 'kamera'
  | 'stres';

/** Cara langkah dijalankan. */
export type JenisLangkah = 'otomatis' | 'tautan' | 'manual';

/** Status satu langkah. */
export type StatusLangkah = 'belum' | 'berjalan' | 'lulus' | 'gagal' | 'dilewati';

/** Alasan baku saat langkah dilewati (ditampilkan dua bahasa). */
export type AlasanLewati =
  | 'tidak_ada_perangkat'
  | 'perangkat_tidak_didukung'
  | 'tidak_sempat'
  | 'dilewati_pengguna';

/** Kode catatan hasil langkah otomatis yang ditampilkan dua bahasa. */
export type KodeCatatan =
  | 'snapshot_ok'
  | 'snapshot_gagal'
  | 'stres_lulus'
  | 'stres_throttling'
  | 'stres_suhu_batas'
  | 'stres_sensor_hilang'
  | 'stres_dibatalkan'
  | 'stres_tidak_dikenal';

/** Putusan akhir inspeksi. */
export type StatusAkhir = 'belum_selesai' | 'lulus' | 'gagal' | 'tidak_lengkap';

/** Definisi satu langkah: urutan, jenis, dan kunci teks dua bahasa. */
export interface DefLangkah {
  id: IdLangkah;
  jenis: JenisLangkah;
  judul: TextKey;
  deskripsi: TextKey;
}

/** Urutan cepat langkah inspeksi terpandu. */
export const DAFTAR_LANGKAH: readonly DefLangkah[] = [
  {
    id: 'ringkasan',
    jenis: 'otomatis',
    judul: 'inspectionStepRingkasan',
    deskripsi: 'inspectionDescRingkasan',
  },
  {
    id: 'layar',
    jenis: 'tautan',
    judul: 'inspectionStepLayar',
    deskripsi: 'inspectionDescLayar',
  },
  {
    id: 'audio',
    jenis: 'manual',
    judul: 'inspectionStepAudio',
    deskripsi: 'inspectionDescAudio',
  },
  {
    id: 'keyboard',
    jenis: 'manual',
    judul: 'inspectionStepKeyboard',
    deskripsi: 'inspectionDescKeyboard',
  },
  {
    id: 'touchpad',
    jenis: 'manual',
    judul: 'inspectionStepTouchpad',
    deskripsi: 'inspectionDescTouchpad',
  },
  {
    id: 'kamera',
    jenis: 'manual',
    judul: 'inspectionStepKamera',
    deskripsi: 'inspectionDescKamera',
  },
  {
    id: 'stres',
    jenis: 'otomatis',
    judul: 'inspectionStepStres',
    deskripsi: 'inspectionDescStres',
  },
];

/** Semua alasan lewati yang sah, untuk pilihan di UI dan validasi simpanan. */
export const DAFTAR_ALASAN_LEWATI: readonly AlasanLewati[] = [
  'dilewati_pengguna',
  'tidak_ada_perangkat',
  'perangkat_tidak_didukung',
  'tidak_sempat',
];

/** Kunci teks dua bahasa per alasan lewati. */
export const KUNCI_ALASAN_LEWATI: Record<AlasanLewati, TextKey> = {
  tidak_ada_perangkat: 'inspectionReasonNoDevice',
  perangkat_tidak_didukung: 'inspectionReasonUnsupported',
  tidak_sempat: 'inspectionReasonNoTime',
  dilewati_pengguna: 'inspectionReasonUser',
};

/** Kunci teks dua bahasa per status langkah. */
export const KUNCI_STATUS: Record<StatusLangkah, TextKey> = {
  belum: 'inspectionStatusPending',
  berjalan: 'inspectionStatusRunning',
  lulus: 'inspectionStatusPass',
  gagal: 'inspectionStatusFail',
  dilewati: 'inspectionStatusSkipped',
};

/** Kunci teks dua bahasa per kode catatan hasil langkah otomatis. */
export const KUNCI_KODE_CATATAN: Record<KodeCatatan, TextKey> = {
  snapshot_ok: 'inspectionNoteSnapshotOk',
  snapshot_gagal: 'inspectionNoteSnapshotFail',
  stres_lulus: 'inspectionNoteStressPass',
  stres_throttling: 'inspectionNoteStressThrottling',
  stres_suhu_batas: 'inspectionNoteStressTemp',
  stres_sensor_hilang: 'inspectionNoteStressSensor',
  stres_dibatalkan: 'inspectionNoteStressCancelled',
  stres_tidak_dikenal: 'inspectionNoteStressUnknown',
};

/** Keadaan satu langkah yang disimpan. */
export interface KeadaanLangkah {
  status: StatusLangkah;
  alasanLewati?: AlasanLewati;
  kode?: KodeCatatan;
}

/** Ringkasan penilaian snapshot yang disimpan untuk ringkasan akhir. */
export interface RingkasanSnapshot {
  nilai: Nilai;
  temuan: number;
  kekosongan: number;
}

/** Keadaan seluruh inspeksi; `indeks` sama dengan jumlah langkah berarti
 *  ringkasan akhir. */
export interface KeadaanInspeksi {
  versi: 1;
  indeks: number;
  langkah: Record<IdLangkah, KeadaanLangkah>;
  ringkasanSnapshot?: RingkasanSnapshot;
}

/** Satu baris ringkasan akhir per langkah. */
export interface BarisRingkasan {
  id: IdLangkah;
  judul: TextKey;
  status: StatusLangkah;
  alasanLewati?: AlasanLewati;
  kode?: KodeCatatan;
}

/** Ringkasan akhir inspeksi: hitungan, putusan, dan baris per langkah. */
export interface RingkasanInspeksi {
  total: number;
  lulus: number;
  gagal: number;
  dilewati: number;
  belum: number;
  berjalan: number;
  lengkap: boolean;
  sehat: boolean;
  putusan: StatusAkhir;
  baris: BarisRingkasan[];
}

/** Jawaban perintah `stres_cpu` (bentuk sama dengan `Value` model). */
export type NilaiStres<T> =
  | { value: T; quality: string; source: string }
  | { value: null; reason: string };

/** Hasil stres CPU singkat dari backend desktop. */
export interface HasilStresJs {
  sebab_berhenti: string;
  durasi_ms: number;
  suhu_henti_c: number;
  suhu_tertinggi_c: NilaiStres<number>;
  frekuensi_tertinggi_mhz: NilaiStres<number>;
  frekuensi_rata_mhz: NilaiStres<number>;
  throttling: NilaiStres<boolean>;
  jumlah_thread: number;
  sampel: number;
}

/** Klasifikasi hasil stres menjadi status langkah. */
export interface KlasifikasiStres {
  status: 'lulus' | 'gagal';
  kode: KodeCatatan;
}

const NILAI_SAH: readonly string[] = ['A', 'B', 'C', 'D', '?'];
const STATUS_SAH: readonly string[] = ['belum', 'berjalan', 'lulus', 'gagal', 'dilewati'];
const KODE_SAH: readonly string[] = [
  'snapshot_ok',
  'snapshot_gagal',
  'stres_lulus',
  'stres_throttling',
  'stres_suhu_batas',
  'stres_sensor_hilang',
  'stres_dibatalkan',
  'stres_tidak_dikenal',
];

function langkahBaru(): Record<IdLangkah, KeadaanLangkah> {
  return {
    ringkasan: { status: 'belum' },
    layar: { status: 'belum' },
    audio: { status: 'belum' },
    keyboard: { status: 'belum' },
    touchpad: { status: 'belum' },
    kamera: { status: 'belum' },
    stres: { status: 'belum' },
  };
}

/** Keadaan awal: semua langkah belum, mulai dari langkah pertama. */
export function buatKeadaanAwal(): KeadaanInspeksi {
  return { versi: 1, indeks: 0, langkah: langkahBaru() };
}

/** Pulihkan keadaan sesi yang terputus: langkah `berjalan` dikembalikan ke
 *  `belum` agar langkah otomatis dijalankan ulang saat aplikasi dibuka lagi. */
export function pulihkanKeadaan(keadaan: KeadaanInspeksi): KeadaanInspeksi {
  const langkah = { ...keadaan.langkah };
  let berubah = false;
  for (const def of DAFTAR_LANGKAH) {
    if (langkah[def.id].status === 'berjalan') {
      langkah[def.id] = { status: 'belum' };
      berubah = true;
    }
  }
  return berubah ? { ...keadaan, langkah } : keadaan;
}

/** Langkah aktif pada indeks sekarang; `null` berarti ringkasan akhir. */
export function langkahAktif(keadaan: KeadaanInspeksi): DefLangkah | null {
  if (!Number.isInteger(keadaan.indeks) || keadaan.indeks < 0) {
    return null;
  }
  if (keadaan.indeks >= DAFTAR_LANGKAH.length) {
    return null;
  }
  return DAFTAR_LANGKAH[keadaan.indeks] ?? null;
}

function indeksSah(nilai: unknown): number | null {
  if (typeof nilai !== 'number' || !Number.isInteger(nilai)) {
    return null;
  }
  if (nilai < 0 || nilai > DAFTAR_LANGKAH.length) {
    return null;
  }
  return nilai;
}

/** Pindah ke indeks langkah tertentu (dijepit ke 0..jumlah langkah). */
export function pindahKe(keadaan: KeadaanInspeksi, indeks: number): KeadaanInspeksi {
  if (!Number.isInteger(indeks)) {
    return keadaan;
  }
  const dijepit = Math.max(0, Math.min(DAFTAR_LANGKAH.length, indeks));
  return { ...keadaan, indeks: dijepit };
}

/** Maju satu langkah (dari langkah terakhir menuju ringkasan akhir). */
export function majukan(keadaan: KeadaanInspeksi): KeadaanInspeksi {
  return pindahKe(keadaan, keadaan.indeks + 1);
}

/** Mundur satu langkah tanpa keluar dari batas awal. */
export function mundurkan(keadaan: KeadaanInspeksi): KeadaanInspeksi {
  return pindahKe(keadaan, keadaan.indeks - 1);
}

function ubahLangkah(
  keadaan: KeadaanInspeksi,
  id: IdLangkah,
  baru: KeadaanLangkah,
): KeadaanInspeksi {
  return {
    ...keadaan,
    langkah: { ...keadaan.langkah, [id]: baru },
  };
}

/** Tandai langkah sedang berjalan (hanya dari `belum` atau `gagal`). */
export function mulaiLangkah(keadaan: KeadaanInspeksi, id: IdLangkah): KeadaanInspeksi {
  const kini = keadaan.langkah[id];
  if (kini.status !== 'belum' && kini.status !== 'gagal') {
    return keadaan;
  }
  return ubahLangkah(keadaan, id, { status: 'berjalan' });
}

/** Catat langkah lulus. */
export function catatLulus(
  keadaan: KeadaanInspeksi,
  id: IdLangkah,
  kode?: KodeCatatan,
): KeadaanInspeksi {
  return ubahLangkah(keadaan, id, kode ? { status: 'lulus', kode } : { status: 'lulus' });
}

/** Catat langkah gagal. */
export function catatGagal(
  keadaan: KeadaanInspeksi,
  id: IdLangkah,
  kode?: KodeCatatan,
): KeadaanInspeksi {
  return ubahLangkah(keadaan, id, kode ? { status: 'gagal', kode } : { status: 'gagal' });
}

/** Catat langkah dilewati beserta alasannya (selalu membawa alasan). */
export function lewatiLangkah(
  keadaan: KeadaanInspeksi,
  id: IdLangkah,
  alasan: AlasanLewati,
): KeadaanInspeksi {
  const dipakai = DAFTAR_ALASAN_LEWATI.includes(alasan) ? alasan : 'dilewati_pengguna';
  return ubahLangkah(keadaan, id, { status: 'dilewati', alasanLewati: dipakai });
}

/** Simpan ringkasan penilaian snapshot untuk ringkasan akhir. */
export function simpanRingkasan(
  keadaan: KeadaanInspeksi,
  ringkasan: RingkasanSnapshot,
): KeadaanInspeksi {
  return { ...keadaan, ringkasanSnapshot: ringkasan };
}

/** Hitung ringkasan akhir inspeksi dari keadaan sekarang. */
export function ringkasInspeksi(keadaan: KeadaanInspeksi): RingkasanInspeksi {
  const baris: BarisRingkasan[] = DAFTAR_LANGKAH.map((langkah) => {
    const isi = keadaan.langkah[langkah.id];
    const item: BarisRingkasan = {
      id: langkah.id,
      judul: langkah.judul,
      status: isi.status,
    };
    if (isi.alasanLewati !== undefined) {
      item.alasanLewati = isi.alasanLewati;
    }
    if (isi.kode !== undefined) {
      item.kode = isi.kode;
    }
    return item;
  });

  let lulus = 0;
  let gagal = 0;
  let dilewati = 0;
  let belum = 0;
  let berjalan = 0;
  for (const item of baris) {
    switch (item.status) {
      case 'lulus':
        lulus += 1;
        break;
      case 'gagal':
        gagal += 1;
        break;
      case 'dilewati':
        dilewati += 1;
        break;
      case 'berjalan':
        berjalan += 1;
        break;
      default:
        belum += 1;
    }
  }

  const total = DAFTAR_LANGKAH.length;
  const lengkap = belum === 0 && berjalan === 0;
  const sehat = lengkap && lulus === total && gagal === 0 && dilewati === 0;
  let putusan: StatusAkhir = 'belum_selesai';
  if (lengkap) {
    if (gagal > 0) {
      putusan = 'gagal';
    } else if (dilewati > 0) {
      putusan = 'tidak_lengkap';
    } else if (sehat) {
      putusan = 'lulus';
    }
  }

  return {
    total,
    lulus,
    gagal,
    dilewati,
    belum,
    berjalan,
    lengkap,
    sehat,
    putusan,
    baris,
  };
}

/** Klasifikasi hasil stres CPU singkat menjadi status langkah jujur. */
export function klasifikasiStres(
  hasil: Pick<HasilStresJs, 'sebab_berhenti' | 'throttling'>,
): KlasifikasiStres {
  if (hasil.throttling.value === true) {
    return { status: 'gagal', kode: 'stres_throttling' };
  }
  switch (hasil.sebab_berhenti) {
    case 'waktu_habis':
      return { status: 'lulus', kode: 'stres_lulus' };
    case 'suhu_batas':
      return { status: 'gagal', kode: 'stres_suhu_batas' };
    case 'sensor_suhu_hilang':
      return { status: 'gagal', kode: 'stres_sensor_hilang' };
    case 'dibatalkan':
      return { status: 'gagal', kode: 'stres_dibatalkan' };
    default:
      return { status: 'gagal', kode: 'stres_tidak_dikenal' };
  }
}

/** Serialisasi keadaan ke JSON biasa untuk disimpan antar sesi. */
export function serialisasiKeadaan(keadaan: KeadaanInspeksi): string {
  return JSON.stringify(keadaan);
}

function bacaLangkah(mentah: unknown): KeadaanLangkah | null {
  if (typeof mentah !== 'object' || mentah === null) {
    return null;
  }
  const obj = mentah as Record<string, unknown>;
  if (typeof obj.status !== 'string' || !STATUS_SAH.includes(obj.status)) {
    return null;
  }
  const status = obj.status as StatusLangkah;
  const hasil: KeadaanLangkah = { status };
  if (obj.alasanLewati !== undefined) {
    if (
      typeof obj.alasanLewati !== 'string' ||
      !DAFTAR_ALASAN_LEWATI.includes(obj.alasanLewati as AlasanLewati)
    ) {
      return null;
    }
    if (status !== 'dilewati') {
      return null;
    }
    hasil.alasanLewati = obj.alasanLewati as AlasanLewati;
  }
  if (status === 'dilewati' && hasil.alasanLewati === undefined) {
    return null;
  }
  if (obj.kode !== undefined) {
    if (typeof obj.kode !== 'string' || !KODE_SAH.includes(obj.kode)) {
      return null;
    }
    hasil.kode = obj.kode as KodeCatatan;
  }
  return hasil;
}

function bacaRingkasanSnapshot(mentah: unknown): RingkasanSnapshot | null | 'salah' {
  if (mentah === undefined) {
    return null;
  }
  if (typeof mentah !== 'object' || mentah === null) {
    return 'salah';
  }
  const obj = mentah as Record<string, unknown>;
  if (typeof obj.nilai !== 'string' || !NILAI_SAH.includes(obj.nilai)) {
    return 'salah';
  }
  if (
    typeof obj.temuan !== 'number' ||
    !Number.isInteger(obj.temuan) ||
    obj.temuan < 0 ||
    typeof obj.kekosongan !== 'number' ||
    !Number.isInteger(obj.kekosongan) ||
    obj.kekosongan < 0
  ) {
    return 'salah';
  }
  return { nilai: obj.nilai as Nilai, temuan: obj.temuan, kekosongan: obj.kekosongan };
}

/** Baca keadaan tersimpan; `null` bila rusak/tidak dikenal (mulai baru). */
export function bacaKeadaan(teks: string | null | undefined): KeadaanInspeksi | null {
  if (typeof teks !== 'string' || teks.trim().length === 0) {
    return null;
  }
  let mentah: unknown;
  try {
    mentah = JSON.parse(teks);
  } catch {
    return null;
  }
  if (typeof mentah !== 'object' || mentah === null) {
    return null;
  }
  const obj = mentah as Record<string, unknown>;
  if (obj.versi !== 1) {
    return null;
  }
  const indeks = indeksSah(obj.indeks);
  if (indeks === null) {
    return null;
  }
  if (typeof obj.langkah !== 'object' || obj.langkah === null) {
    return null;
  }
  const mentahLangkah = obj.langkah as Record<string, unknown>;
  const langkah = langkahBaru();
  for (const def of DAFTAR_LANGKAH) {
    const isi = mentahLangkah[def.id];
    if (isi === undefined) {
      continue;
    }
    const terbaca = bacaLangkah(isi);
    if (terbaca === null) {
      return null;
    }
    langkah[def.id] = terbaca;
  }
  const ringkasan = bacaRingkasanSnapshot(obj.ringkasanSnapshot);
  if (ringkasan === 'salah') {
    return null;
  }
  const keadaan: KeadaanInspeksi = { versi: 1, indeks, langkah };
  if (ringkasan !== null) {
    keadaan.ringkasanSnapshot = ringkasan;
  }
  return keadaan;
}
