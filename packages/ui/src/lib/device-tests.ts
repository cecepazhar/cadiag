// Logika murni tes perangkat desktop (CD-028): alur izin perangkat, keyboard,
// touchpad, umpan balik pengguna, dan klasifikasi galat kamera/audio.
// Modul ini tanpa DOM, tanpa penyimpanan, dan tanpa jaringan sehingga dapat
// diuji dengan Node dan dipakai ulang oleh komponen Svelte.

import type { Locale, TextKey } from './i18n.js';

/** Pasangan teks dua bahasa dari perintah Rust. */
export interface TeksDua {
  id: string;
  en: string;
}

/** Jenis perangkat yang izinnya dijelaskan lebih dulu. */
export type JenisPerangkat = 'audio' | 'kamera';

/** Keadaan alur izin perangkat. */
export type KeadaanIzin =
  | 'belum_dijelaskan'
  | 'dijelaskan'
  | 'diminta'
  | 'diberi'
  | 'ditolak'
  | 'tidak_tersedia';

/** Alur izin satu perangkat; selalu dimulai dari penjelasan. */
export interface AlurIzin {
  perangkat: JenisPerangkat;
  keadaan: KeadaanIzin;
}

/** Alur izin awal: belum ada penjelasan dan belum ada permintaan. */
export function izinAwal(perangkat: JenisPerangkat): AlurIzin {
  return { perangkat, keadaan: 'belum_dijelaskan' };
}

/** Tandai penjelasan sudah ditampilkan; hanya berlaku dari keadaan belum dijelaskan. */
export function izinJelaskan(alur: AlurIzin): AlurIzin {
  if (alur.keadaan !== 'belum_dijelaskan') {
    return alur;
  }
  return { ...alur, keadaan: 'dijelaskan' };
}

/** Boleh meminta izin hanya setelah penjelasan (atau saat izin sudah diberikan). */
export function bolehMeminta(alur: AlurIzin): boolean {
  return alur.keadaan === 'dijelaskan' || alur.keadaan === 'diberi';
}

/** Transisi ke keadaan diminta; ditolak bila izin belum dijelaskan. */
export function izinMinta(alur: AlurIzin): AlurIzin {
  if (!bolehMeminta(alur)) {
    return alur;
  }
  return { ...alur, keadaan: 'diminta' };
}

/** Hasil permintaan izin; hanya berlaku saat keadaan sedang diminta. */
export function izinHasil(
  alur: AlurIzin,
  hasil: 'diberi' | 'ditolak' | 'tidak_tersedia',
): AlurIzin {
  if (alur.keadaan !== 'diminta') {
    return alur;
  }
  return { ...alur, keadaan: hasil };
}

/** Izinkan permintaan ulang setelah ditolak/tidak tersedia atau dihentikan. */
export function izinUlangi(alur: AlurIzin): AlurIzin {
  if (alur.keadaan === 'diminta') {
    return alur;
  }
  return { ...alur, keadaan: 'dijelaskan' };
}

/** Kunci teks dua bahasa untuk keadaan alur izin. */
export function kunciKeadaanIzin(keadaan: KeadaanIzin): TextKey {
  switch (keadaan) {
    case 'belum_dijelaskan':
      return 'permissionStateBelum';
    case 'dijelaskan':
      return 'permissionStateDijelaskan';
    case 'diminta':
      return 'permissionStateDiminta';
    case 'diberi':
      return 'permissionStateDiberi';
    case 'ditolak':
      return 'permissionStateDitolak';
    case 'tidak_tersedia':
      return 'permissionStateTidakTersedia';
  }
}

/** Kode galat perangkat yang dikenal UI. */
export type KodeGalatPerangkat =
  | 'izin_ditolak'
  | 'tidak_ada_perangkat'
  | 'dipakai_aplikasi_lain'
  | 'tidak_aman'
  | 'tidak_didukung'
  | 'gagal';

/** Hasil klasifikasi galat perangkat. */
export interface KlasifikasiGalat {
  keadaan: 'ditolak' | 'tidak_tersedia';
  kode: KodeGalatPerangkat;
}

/** Nama galat dari DOMException, Error, atau teks bebas. */
export function namaGalat(error: unknown): string {
  if (typeof error === 'object' && error !== null) {
    const nama = (error as { name?: unknown }).name;
    if (typeof nama === 'string' && nama.length > 0) {
      return nama;
    }
    const pesan = (error as { message?: unknown }).message;
    if (typeof pesan === 'string' && pesan.length > 0) {
      return pesan;
    }
  }
  return typeof error === 'string' ? error : '';
}

/** Klasifikasi galat kamera/audio menjadi keadaan izin dan kode dua bahasa. */
export function klasifikasiGalat(error: unknown): KlasifikasiGalat {
  const nama = namaGalat(error);
  switch (nama) {
    case 'NotAllowedError':
    case 'PermissionDeniedError':
      return { keadaan: 'ditolak', kode: 'izin_ditolak' };
    case 'SecurityError':
      return { keadaan: 'ditolak', kode: 'tidak_aman' };
    case 'NotFoundError':
    case 'DevicesNotFoundError':
      return { keadaan: 'tidak_tersedia', kode: 'tidak_ada_perangkat' };
    case 'NotReadableError':
    case 'TrackStartError':
      return { keadaan: 'tidak_tersedia', kode: 'dipakai_aplikasi_lain' };
    case 'OverconstrainedError':
    case 'ConstraintNotSatisfiedError':
    case 'TypeError':
    case 'NotSupportedError':
      return { keadaan: 'tidak_tersedia', kode: 'tidak_didukung' };
    default:
      return { keadaan: 'tidak_tersedia', kode: 'gagal' };
  }
}

/** Kunci teks dua bahasa untuk kode galat perangkat. */
export function kunciPesanGalat(kode: KodeGalatPerangkat): TextKey {
  switch (kode) {
    case 'izin_ditolak':
      return 'permissionDenied';
    case 'tidak_ada_perangkat':
      return 'deviceNotFound';
    case 'dipakai_aplikasi_lain':
      return 'deviceBusy';
    case 'tidak_aman':
      return 'deviceInsecure';
    case 'tidak_didukung':
      return 'deviceUnsupported';
    case 'gagal':
      return 'deviceFailed';
  }
}

/** Teks galat dua bahasa yang dibawa adaptor perintah Rust, bila ada. */
export function teksGalat(error: unknown, locale: Locale): string | null {
  if (typeof error !== 'object' || error === null) {
    return null;
  }
  const teks = (error as { teks?: unknown }).teks;
  if (typeof teks !== 'object' || teks === null) {
    return null;
  }
  const pasangan = teks as Partial<TeksDua>;
  if (typeof pasangan.id !== 'string' || typeof pasangan.en !== 'string') {
    return null;
  }
  return locale === 'id' ? pasangan.id : pasangan.en;
}

/** Hasil percobaan meminta izin dan menjalankan aksi perangkat. */
export interface HasilMinta<T> {
  alur: AlurIzin;
  hasil?: T;
  galat?: {
    keadaan: 'ditolak' | 'tidak_tersedia';
    kode: KodeGalatPerangkat;
    nama: string;
    error: unknown;
  };
}

/**
 * Menjalankan aksi perangkat hanya bila izin sudah dijelaskan.
 *
 * Kontrak: `minta` tidak pernah dipanggil saat keadaan `belum_dijelaskan`.
 * Bila `minta` menolak, galat diklasifikasikan jujur menjadi `ditolak` atau
 * `tidak_tersedia`; bila berhasil, keadaan menjadi `diberi`.
 */
export async function mintaDenganAlur<T>(
  alur: AlurIzin,
  minta: () => Promise<T>,
): Promise<HasilMinta<T>> {
  if (!bolehMeminta(alur)) {
    return {
      alur,
      galat: {
        keadaan: 'tidak_tersedia',
        kode: 'gagal',
        nama: 'IzinBelumDijelaskan',
        error: null,
      },
    };
  }
  const diminta: AlurIzin = { ...alur, keadaan: 'diminta' };
  try {
    const hasil = await minta();
    return { alur: { ...diminta, keadaan: 'diberi' }, hasil };
  } catch (error) {
    const info = klasifikasiGalat(error);
    return {
      alur: { ...diminta, keadaan: info.keadaan },
      galat: { ...info, nama: namaGalat(error), error },
    };
  }
}

// ---------------------------------------------------------------------------
// Umpan balik pengguna (hanya di memori, tidak pernah disimpan).
// ---------------------------------------------------------------------------

/** Penilaian manual pengguna atas satu tes. */
export type PenilaianPengguna = 'belum' | 'ya' | 'tidak';

/** Tes yang dinilai pengguna secara manual. */
export type IdUji = 'audioKiri' | 'audioKanan' | 'audioSapuan' | 'audioMikrofon' | 'kamera';

/** Semua tes dengan penilaian manual. */
export const ID_UJI: readonly IdUji[] = [
  'audioKiri',
  'audioKanan',
  'audioSapuan',
  'audioMikrofon',
  'kamera',
];

/** Peta penilaian manual seluruh tes. */
export type PetaUmpanBalik = Record<IdUji, PenilaianPengguna>;

/** Peta penilaian awal: semua belum dinilai. */
export function umpanBalikAwal(): PetaUmpanBalik {
  return {
    audioKiri: 'belum',
    audioKanan: 'belum',
    audioSapuan: 'belum',
    audioMikrofon: 'belum',
    kamera: 'belum',
  };
}

/** Mengubah satu penilaian tanpa mengubah peta asal. */
export function nilaiUmpanBalik(
  peta: PetaUmpanBalik,
  id: IdUji,
  nilai: PenilaianPengguna,
): PetaUmpanBalik {
  if (!ID_UJI.includes(id)) {
    return peta;
  }
  return { ...peta, [id]: nilai };
}

/** Kunci teks pertanyaan penilaian untuk tiap tes. */
export function kunciPromptUmpanBalik(id: IdUji): TextKey {
  switch (id) {
    case 'audioKiri':
      return 'feedbackAudioLeft';
    case 'audioKanan':
      return 'feedbackAudioRight';
    case 'audioSapuan':
      return 'feedbackAudioSweep';
    case 'audioMikrofon':
      return 'feedbackAudioMic';
    case 'kamera':
      return 'feedbackCamera';
  }
}

// ---------------------------------------------------------------------------
// Keyboard.
// ---------------------------------------------------------------------------

/** Satu tombol pada papan ketik layar. */
export interface TombolKeyboard {
  /** Id stabil (kode tombol utama). */
  id: string;
  /** Label yang ditampilkan pada tombol. */
  label: string;
  /** Semua nilai `KeyboardEvent.code` yang dipetakan ke tombol ini. */
  kode: string[];
  /** Nomor baris papan ketik, mulai 0. */
  baris: number;
  /** Bobot lebar tombol relatif. */
  lebar: number;
}

function tombol(
  id: string,
  label: string,
  baris: number,
  lebar = 1,
  kode: string[] = [id],
): TombolKeyboard {
  return { id, label, kode, baris, lebar };
}

function barisF(): TombolKeyboard[] {
  const daftar = [tombol('Escape', 'Esc', 0, 1.2)];
  for (let n = 1; n <= 12; n += 1) {
    daftar.push(tombol(`F${n}`, `F${n}`, 0));
  }
  return daftar;
}

function barisAngka(): TombolKeyboard[] {
  const digit: Array<[string, string]> = [
    ['Digit1', '1'],
    ['Digit2', '2'],
    ['Digit3', '3'],
    ['Digit4', '4'],
    ['Digit5', '5'],
    ['Digit6', '6'],
    ['Digit7', '7'],
    ['Digit8', '8'],
    ['Digit9', '9'],
    ['Digit0', '0'],
  ];
  const daftar = [tombol('Backquote', '`', 1)];
  for (const [kode, label] of digit) {
    daftar.push(tombol(kode, label, 1));
  }
  daftar.push(tombol('Minus', '-', 1));
  daftar.push(tombol('Equal', '=', 1));
  daftar.push(tombol('Backspace', 'Backspace', 1, 2));
  return daftar;
}

function barisHurufAtas(): TombolKeyboard[] {
  const daftar = [tombol('Tab', 'Tab', 2, 1.6)];
  for (const huruf of 'QWERTYUIOP') {
    daftar.push(tombol(`Key${huruf}`, huruf, 2));
  }
  daftar.push(tombol('BracketLeft', '[', 2));
  daftar.push(tombol('BracketRight', ']', 2));
  daftar.push(tombol('Backslash', '\\', 2, 1.5));
  return daftar;
}

function barisHurufTengah(): TombolKeyboard[] {
  const daftar = [tombol('CapsLock', 'Caps', 3, 1.8)];
  for (const huruf of 'ASDFGHJKL') {
    daftar.push(tombol(`Key${huruf}`, huruf, 3));
  }
  daftar.push(tombol('Semicolon', ';', 3));
  daftar.push(tombol('Quote', "'", 3));
  daftar.push(tombol('Enter', 'Enter', 3, 2.1));
  return daftar;
}

function barisHurufBawah(): TombolKeyboard[] {
  const daftar = [tombol('ShiftLeft', 'Shift', 4, 2.3)];
  for (const huruf of 'ZXCVBNM') {
    daftar.push(tombol(`Key${huruf}`, huruf, 4));
  }
  daftar.push(tombol('Comma', ',', 4));
  daftar.push(tombol('Period', '.', 4));
  daftar.push(tombol('Slash', '/', 4));
  daftar.push(tombol('ShiftRight', 'Shift', 4, 2.3));
  return daftar;
}

function barisBawah(): TombolKeyboard[] {
  return [
    tombol('ControlLeft', 'Ctrl', 5, 1.3),
    tombol('MetaLeft', 'Win', 5, 1.2, ['MetaLeft', 'OSLeft']),
    tombol('AltLeft', 'Alt', 5, 1.2),
    tombol('Space', 'Space', 5, 6),
    tombol('AltRight', 'Alt', 5, 1.2),
    tombol('MetaRight', 'Win', 5, 1.2, ['MetaRight', 'OSRight']),
    tombol('ControlRight', 'Ctrl', 5, 1.3),
    tombol('ArrowLeft', '←', 5),
    tombol('ArrowUp', '↑', 5),
    tombol('ArrowDown', '↓', 5),
    tombol('ArrowRight', '→', 5),
  ];
}

/** Seluruh tombol papan ketik yang dilacak, berurutan per baris. */
export const TOMBOL_KEYBOARD: readonly TombolKeyboard[] = [
  ...barisF(),
  ...barisAngka(),
  ...barisHurufAtas(),
  ...barisHurufTengah(),
  ...barisHurufBawah(),
  ...barisBawah(),
];

const PETA_KODE = new Map<string, string>();
for (const item of TOMBOL_KEYBOARD) {
  for (const kode of item.kode) {
    PETA_KODE.set(kode, item.id);
  }
}

/** Id tombol untuk sebuah `KeyboardEvent.code`, atau `null` bila tak dikenal. */
export function tombolDariKode(code: string): string | null {
  return PETA_KODE.get(code) ?? null;
}

/** Jumlah tombol yang dilacak. */
export function totalTombolKeyboard(): number {
  return TOMBOL_KEYBOARD.length;
}

/** Keadaan tes keyboard. */
export interface StatusKeyboard {
  /** Id tombol yang sedang ditekan. */
  ditekan: string[];
  /** Id tombol yang sudah pernah ditekan. */
  teruji: string[];
  /** Label tombol/kode terakhir. */
  terakhir: string | null;
  /** Kode mentah tombol terakhir. */
  terakhirKode: string | null;
  /** Kode tak dikenal yang pernah ditekan. */
  lain: string[];
}

/** Keadaan awal tes keyboard. */
export function statusKeyboardAwal(): StatusKeyboard {
  return { ditekan: [], teruji: [], terakhir: null, terakhirKode: null, lain: [] };
}

/** Catat tombol ditekan tanpa mengubah keadaan asal. */
export function tekanTombolKeyboard(
  status: StatusKeyboard,
  code: string,
  tampilan?: string,
): StatusKeyboard {
  const id = tombolDariKode(code);
  if (id !== null) {
    return {
      ditekan: status.ditekan.includes(id) ? status.ditekan : [...status.ditekan, id],
      teruji: status.teruji.includes(id) ? status.teruji : [...status.teruji, id],
      terakhir: id,
      terakhirKode: code,
      lain: status.lain,
    };
  }
  const label = tampilan !== undefined && tampilan.trim().length > 0 ? tampilan : code;
  return {
    ...status,
    terakhir: label,
    terakhirKode: code,
    lain: status.lain.includes(label) ? status.lain : [...status.lain, label],
  };
}

/** Catat tombol dilepas; status teruji tetap tersimpan. */
export function lepasTombolKeyboard(status: StatusKeyboard, code: string): StatusKeyboard {
  const id = tombolDariKode(code);
  if (id === null) {
    return status;
  }
  if (!status.ditekan.includes(id)) {
    return status;
  }
  return { ...status, ditekan: status.ditekan.filter((x) => x !== id) };
}

/** Lepas semua tombol yang sedang ditekan (misalnya jendela kehilangan fokus). */
export function lepasSemuaKeyboard(status: StatusKeyboard): StatusKeyboard {
  if (status.ditekan.length === 0) {
    return status;
  }
  return { ...status, ditekan: [] };
}

/** Persentase tombol yang sudah teruji. */
export function persenKeyboardTeruji(status: StatusKeyboard): number {
  const total = TOMBOL_KEYBOARD.length;
  if (total === 0) {
    return 0;
  }
  return Math.round((status.teruji.length / total) * 100);
}

// ---------------------------------------------------------------------------
// Touchpad.
// ---------------------------------------------------------------------------

/** Aksi input yang dilacak pada tes touchpad. */
export type AksiTouchpad =
  | 'gerak'
  | 'klik_kiri'
  | 'klik_kanan'
  | 'gulir_atas'
  | 'gulir_bawah'
  | 'multi_sentuh'
  | 'cubit';

/** Penghitung aksi input pada area tes. */
export interface StatusTouchpad {
  gerak: number;
  jarak: number;
  klikKiri: number;
  klikKanan: number;
  gulirAtas: number;
  gulirBawah: number;
  multiSentuh: number;
  cubit: number;
}

/** Keadaan awal tes touchpad. */
export function statusTouchpadAwal(): StatusTouchpad {
  return {
    gerak: 0,
    jarak: 0,
    klikKiri: 0,
    klikKanan: 0,
    gulirAtas: 0,
    gulirBawah: 0,
    multiSentuh: 0,
    cubit: 0,
  };
}

/** Catat satu aksi touchpad; `jumlah` untuk gerak adalah jarak piksel. */
export function catatTouchpad(
  status: StatusTouchpad,
  aksi: AksiTouchpad,
  jumlah = 1,
): StatusTouchpad {
  const nilai = Number.isFinite(jumlah) ? Math.abs(jumlah) : 0;
  switch (aksi) {
    case 'gerak':
      return {
        ...status,
        gerak: status.gerak + 1,
        jarak: status.jarak + nilai,
      };
    case 'klik_kiri':
      return { ...status, klikKiri: status.klikKiri + 1 };
    case 'klik_kanan':
      return { ...status, klikKanan: status.klikKanan + 1 };
    case 'gulir_atas':
      return { ...status, gulirAtas: status.gulirAtas + 1 };
    case 'gulir_bawah':
      return { ...status, gulirBawah: status.gulirBawah + 1 };
    case 'multi_sentuh':
      return { ...status, multiSentuh: status.multiSentuh + 1 };
    case 'cubit':
      return { ...status, cubit: status.cubit + 1 };
  }
}

/** Ringkasan status tiap kemampuan touchpad. */
export interface RingkasanTouchpad {
  gerak: boolean;
  klikKiri: boolean;
  klikKanan: boolean;
  gulir: boolean;
  multiSentuh: boolean;
}

/** Ringkasan boolean kemampuan touchpad yang sudah terdeteksi. */
export function ringkasanTouchpad(status: StatusTouchpad): RingkasanTouchpad {
  return {
    gerak: status.gerak > 0,
    klikKiri: status.klikKiri > 0,
    klikKanan: status.klikKanan > 0,
    gulir: status.gulirAtas + status.gulirBawah > 0,
    multiSentuh: status.multiSentuh + status.cubit > 0,
  };
}

// ---------------------------------------------------------------------------
// Tipe adaptor audio (jawaban perintah Rust desktop).
// ---------------------------------------------------------------------------

/** Ketersediaan perangkat audio dari perintah `audio_ketersediaan`. */
export interface KetersediaanAudio {
  keluaran: boolean;
  masukan: boolean;
}

/** Permintaan tes audio ke perintah `audio_jalankan`. */
export type PermintaanAudio =
  | {
      jenis: 'kanal';
      kanal: 'kiri' | 'kanan' | 'keduanya';
      frekuensi_hz: number;
      durasi_ms: number;
    }
  | { jenis: 'sapuan'; awal_hz: number; akhir_hz: number; durasi_ms: number }
  | { jenis: 'mikrofon'; durasi_ms: number };

/** Hasil tes audio dari perintah `audio_jalankan`. */
export type HasilAudioJs =
  | {
      jenis: 'selesai_nada';
      kanal: string;
      frekuensi_hz: number;
      volume_persen: number;
      bingkai: number;
      pesan: TeksDua[];
    }
  | {
      jenis: 'selesai_sapuan';
      awal_hz: number;
      akhir_hz: number;
      volume_persen: number;
      bingkai: number;
      pesan: TeksDua[];
    }
  | {
      jenis: 'level_mikrofon';
      rms: number;
      puncak: number;
      rms_dbfs: number | null;
      puncak_dbfs: number | null;
      pesan: TeksDua[];
    }
  | { jenis: 'tidak_tersedia'; alasan: TeksDua; pesan: TeksDua[] };

/** Adaptor perintah audio yang disuntikkan dari aplikasi desktop. */
export interface AdaptorAudio {
  ketersediaan: () => Promise<KetersediaanAudio>;
  jalankan: (permintaan: PermintaanAudio) => Promise<HasilAudioJs>;
}

/** Ambil teks dua bahasa dari jawaban mesin audio. */
export function pilihTeksDua(teks: TeksDua, locale: Locale): string {
  return locale === 'id' ? teks.id : teks.en;
}

/** Label kanal audio dua bahasa. */
export function kunciKanalAudio(kanal: string): TextKey {
  switch (kanal) {
    case 'kiri':
      return 'channelLeft';
    case 'kanan':
      return 'channelRight';
    default:
      return 'channelBoth';
  }
}
