// Membuat fixtures/rpm-tiruan/rpmdb.sqlite tiruan untuk uji pembaca RPM.
//
// Dua belas paket dengan kepala RPM buatan (nama, versi, rilis, vendor,
// deskripsi). Deskripsi dibuat ±5 KB agar sel tabel meluap ke halaman luapan
// SQLite dan pohon tabel punya halaman dalam. Nilai bukan data pabrik.
//
// Jalankan: node fixtures/rpm-tiruan/buat.mjs
import { DatabaseSync } from 'node:sqlite';
import { mkdirSync, rmSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const dir = dirname(fileURLToPath(import.meta.url));
const berkas = join(dir, 'rpmdb.sqlite');

const TANDA = Buffer.from([0x8e, 0xad, 0xe8, 0x01]);

function teks(s) {
  return Buffer.concat([Buffer.from(s, 'utf8'), Buffer.from([0])]);
}

function kepala(entri) {
  let store = Buffer.alloc(0);
  const indeks = [];
  for (const [tag, jenis, isi] of entri) {
    const offset = store.length;
    store = Buffer.concat([store, isi]);
    const b = Buffer.alloc(16);
    b.writeUInt32BE(tag, 0);
    b.writeUInt32BE(jenis, 4);
    b.writeUInt32BE(offset, 8);
    b.writeUInt32BE(1, 12);
    indeks.push(b);
  }
  const kepala = Buffer.alloc(16);
  TANDA.copy(kepala, 0);
  kepala.writeUInt32BE(entri.length, 8);
  kepala.writeUInt32BE(store.length, 12);
  return Buffer.concat([kepala, ...indeks, store]);
}

function paket(i) {
  const nama =
    i === 0 ? 'cadiag-uji' : i === 1 ? 'paket-tanpa-vendor' : `paket-uji-${String(i).padStart(2, '0')}`;
  const versi = i === 0 ? '1.2.3' : `0.${i}.0`;
  const rilis = i === 0 ? '4.fc41' : '1.fc41';
  const vendor = i === 0 ? 'Fathforce' : i === 1 || i % 3 === 0 ? null : 'Fathforce';
  const entri = [
    [1000, 6, teks(nama)],
    [1001, 6, teks(versi)],
    [1002, 6, teks(rilis)],
  ];
  if (vendor) entri.push([1011, 6, teks(vendor)]);
  // Deskripsi panjang: memaksa sel meluap ke halaman luapan (batas lokal 489 B).
  entri.push([1005, 6, teks('Paket uji CADiag. '.repeat(300))]);
  return kepala(entri);
}

mkdirSync(dir, { recursive: true });
rmSync(berkas, { force: true });
const db = new DatabaseSync(berkas);
db.exec('CREATE TABLE Packages (hnum INTEGER PRIMARY KEY AUTOINCREMENT, blob BLOB NOT NULL)');
const tambah = db.prepare('INSERT INTO Packages (blob) VALUES (?)');
for (let i = 0; i < 12; i++) {
  tambah.run(paket(i));
}
db.close();
console.log('ditulis', berkas);
