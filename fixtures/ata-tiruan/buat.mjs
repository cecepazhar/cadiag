// Menyusun fixture tiruan ATA untuk uji parser ca-storage.
//
// Fixture ini BUKAN hasil tangkapan perangkat: PC pengembang hanya punya NVMe
// dan pembaca kartu USB, jadi tidak ada HDD/SSD SATA yang bisa dibaca. Nilai
// disusun sendiri dari tata letak ATA8-ACS (IDENTIFY DEVICE, SMART READ DATA,
// SMART READ THRESHOLDS) dan database atribut CADiag; tidak disalin dari
// drivedb.h smartmontools (GPL).
//
//   node fixtures/ata-tiruan/buat.mjs
import { createHash } from 'node:crypto';
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const DIR = dirname(fileURLToPath(import.meta.url));

function tulisTeks(w, kataMulai, teks, jumlahKata) {
  const panjang = jumlahKata * 2;
  const isi = teks.padEnd(panjang, ' ').slice(0, panjang);
  for (let i = 0; i < jumlahKata; i++) {
    const a = isi.charCodeAt(2 * i);
    const b = isi.charCodeAt(2 * i + 1);
    // ATA menyimpan tiap pasangan karakter terbalik: bita rendah = karakter kedua.
    w[kataMulai + i] = ((a & 0xff) << 8) | (b & 0xff);
  }
}

function identify({ serial, firmware, model, sectors, formFactor, rotation }) {
  const w = new Array(256).fill(0);
  w[0] = 0x0040;
  w[1] = 16383;
  w[3] = 16;
  w[6] = 63;
  tulisTeks(w, 10, serial, 10);
  tulisTeks(w, 23, firmware, 4);
  tulisTeks(w, 27, model, 20);
  // LBA 28 bit menjenuh di 0x0FFFFFFF; nilai sebenarnya ada di kata 100..103.
  w[60] = 0xffff;
  w[61] = 0x0fff;
  w[79] = 0x07f0; // ATA-6..ACS-3
  w[80] = 0x0000; // minor tidak dilaporkan
  w[82] = 0x4001; // sah + SMART didukung
  w[83] = 0x4400; // sah + LBA 48 bit
  w[85] = 0x4001; // sah + SMART aktif
  w[86] = 0x4400; // sah + LBA 48 bit aktif
  w[87] = 0x4001; // sah + SMART bawaan
  w[88] = 0x007f; // UDMA mode
  w[100] = sectors & 0xffff;
  w[101] = (sectors >>> 16) & 0xffff;
  w[102] = 0;
  w[103] = 0;
  w[106] = 0x4000; // bit 14 sah, bit 12 = 0 -> sektor logis 512 bita
  w[168] = formFactor & 0x000f;
  w[217] = rotation;
  w[222] = 0x1020; // transport serial (bit 15:12 = 1) + SATA 3.0
  const b = Buffer.alloc(512);
  for (let i = 0; i < 256; i++) b.writeUInt16LE(w[i] & 0xffff, i * 2);
  return b;
}

function checksum(b) {
  let jumlah = 0;
  for (let i = 0; i < 511; i++) jumlah = (jumlah + b[i]) & 0xff;
  b.writeUInt8((256 - jumlah) & 0xff, 511);
}

function smart({ entries, offlineStatus, kapabilitasOffline, kapabilitasSmart = 0x0003 }) {
  const b = Buffer.alloc(512);
  b.writeUInt16LE(0x0010, 0);
  entries.forEach((e, i) => {
    const o = 2 + i * 12;
    b.writeUInt8(e[0], o);
    b.writeUInt16LE(e[1], o + 1);
    b.writeUInt8(e[2], o + 3);
    b.writeUInt8(e[3], o + 4);
    let mentah = BigInt(e[4]);
    for (let k = 0; k < 6; k++) {
      b.writeUInt8(Number(mentah & 0xffn), o + 5 + k);
      mentah >>= 8n;
    }
  });
  b.writeUInt8(offlineStatus, 362);
  b.writeUInt8(0x00, 363); // self-test selesai tanpa galat
  b.writeUInt16LE(0, 364);
  b.writeUInt8(kapabilitasOffline, 367);
  b.writeUInt16LE(kapabilitasSmart, 368);
  b.writeUInt8(0x01, 370); // log galat didukung
  checksum(b);
  return b;
}

function ambang({ entries }) {
  const b = Buffer.alloc(512);
  b.writeUInt16LE(0x0010, 0);
  entries.forEach((e, i) => {
    const o = 2 + i * 12;
    b.writeUInt8(e[0], o);
    b.writeUInt8(e[1], o + 1);
  });
  checksum(b);
  return b;
}

const berkas = {
  'hdd-identify.bin': identify({
    serial: 'CADXHDD00001',
    firmware: 'CAHD1.0',
    model: 'CA-UJI HDD 500GB',
    sectors: 976773168,
    formFactor: 0x0002, // 3.5 inci
    rotation: 0x1c20, // 7200 rpm
  }),
  'hdd-smart.bin': smart({
    offlineStatus: 0x00, // koleksi offline belum pernah mulai
    kapabilitasOffline: 0x7b,
    entries: [
      [0x01, 0x000f, 117, 99, 0x0a1b],
      [0x03, 0x0003, 97, 97, 0],
      [0x04, 0x0032, 99, 99, 0x0a8c],
      [0x05, 0x0033, 100, 100, 0],
      [0x07, 0x000f, 72, 60, 0x1234],
      [0x09, 0x0032, 88, 88, 0x3039],
      [0x0a, 0x0013, 100, 100, 0],
      [0x0b, 0x0012, 100, 100, 0],
      [0x0c, 0x0032, 99, 99, 0x002a],
      [0xb8, 0x0032, 100, 100, 0],
      [0xbb, 0x0032, 100, 100, 0],
      [0xbc, 0x0032, 100, 100, 0],
      [0xbf, 0x0022, 100, 100, 0],
      [0xc0, 0x0032, 200, 200, 0x001b],
      [0xc1, 0x0032, 197, 197, 0x00c8],
      [0xc2, 0x0022, 34, 45, 0x22],
      [0xc4, 0x0033, 100, 100, 0],
      [0xc5, 0x0033, 100, 100, 0],
      [0xc6, 0x0032, 100, 100, 0],
      [0xc7, 0x003e, 200, 200, 0],
      [0xf2, 0x0000, 100, 100, 0x00000123456789abn],
    ],
  }),
  'hdd-ambang.bin': ambang({
    entries: [
      [0x01, 6],
      [0x03, 0],
      [0x04, 0],
      [0x05, 36],
      [0x07, 30],
      [0x09, 0],
      [0x0a, 51],
      [0x0b, 0],
      [0x0c, 0],
      [0xb8, 0],
      [0xbb, 0],
      [0xbc, 0],
      [0xbf, 0],
      [0xc0, 0],
      [0xc1, 0],
      [0xc2, 0],
      [0xc4, 0],
      [0xc5, 0],
      [0xc6, 0],
      [0xc7, 0],
      [0xf2, 0],
    ],
  }),
  'ssd-identify.bin': identify({
    serial: 'CADXSSD00001',
    firmware: 'CASS1.0',
    model: 'CA-UJI SSD 256GB',
    sectors: 500118192,
    formFactor: 0x0003, // 2.5 inci
    rotation: 0x0001, // media padat
  }),
  'ssd-smart.bin': smart({
    offlineStatus: 0x82, // koleksi offline selesai tanpa galat
    kapabilitasOffline: 0x7b,
    entries: [
      [0x05, 0x0033, 100, 100, 0],
      [0x09, 0x0032, 100, 100, 0x03e8],
      [0x0c, 0x0032, 99, 99, 0x000c],
      [0xab, 0x0032, 128, 128, 0x0010],
      [0xb8, 0x0032, 100, 100, 0],
      [0xbb, 0x0032, 100, 100, 0],
      [0xbc, 0x0032, 100, 100, 0],
      [0xc2, 0x0022, 36, 50, 0x24],
      [0xc5, 0x0033, 100, 100, 0],
      [0xc6, 0x0032, 100, 100, 0],
      [0xc7, 0x003e, 100, 100, 0],
      [0xe9, 0x0013, 100, 100, 0x64],
      [0xf1, 0x0032, 100, 100, 0x0000000012345678n],
    ],
  }),
  'ssd-ambang.bin': ambang({
    entries: [
      [0x05, 10],
      [0x09, 0],
      [0x0c, 0],
      [0xab, 0],
      [0xb8, 0],
      [0xbb, 0],
      [0xbc, 0],
      [0xc2, 0],
      [0xc5, 0],
      [0xc6, 0],
      [0xc7, 0],
      [0xe9, 0],
      [0xf1, 0],
    ],
  }),
};

for (const [nama, isi] of Object.entries(berkas)) {
  writeFileSync(join(DIR, nama), isi);
  const hash = createHash('sha256').update(isi).digest('hex');
  console.log(`${hash}  ${nama}  (${isi.length} bita)`);
}
