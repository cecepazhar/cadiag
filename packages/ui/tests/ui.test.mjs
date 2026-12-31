import test from 'node:test';
import assert from 'node:assert/strict';

import { detectLocale, STRINGS, t } from '../dist/i18n.js';
import { formatBool, formatBytes, formatMhz, qualityLabel, toDisplay } from '../dist/format.js';
import {
  SENSOR_LANGSUNG_INTERVAL_MS,
  describeHealth,
  describeSensorSection,
  describeSnapshot,
  describeSummary,
} from '../dist/snapshot-view.js';
import {
  GERAK_BLOK_FRASI,
  GERAK_PERIODE_MS,
  JEDA_PETUNJUK_MS,
  URUTAN_POLA,
  WARNA_HITAM,
  WARNA_PUTIH,
  aksiTombol,
  cssGradasi,
  gabungMonitor,
  hexKeRgb,
  indeksBerikut,
  indeksSebelum,
  polaPada,
  posisiBlokGerak,
  warnaGradasi,
} from '../dist/screen-test.js';

test('setiap teks punya Bahasa Indonesia dan Inggris yang tidak kosong', () => {
  for (const [key, pair] of Object.entries(STRINGS)) {
    assert.ok(pair.id.trim().length > 0, `${key}.id kosong`);
    assert.ok(pair.en.trim().length > 0, `${key}.en kosong`);
  }
  assert.equal(t('id', 'unavailable'), 'tidak tersedia');
  assert.equal(t('en', 'unavailable'), 'unavailable');
});

test('bahasa baku mengikuti bahasa OS, cadangan Inggris', () => {
  assert.equal(detectLocale('id-ID'), 'id');
  assert.equal(detectLocale('ID'), 'id');
  assert.equal(detectLocale('en-US'), 'en');
  assert.equal(detectLocale('fr-FR'), 'en');
  assert.equal(detectLocale(undefined), 'en');
});

test('pemformat angka dan satuan', () => {
  assert.equal(formatBytes(1024), '1.0 KB');
  assert.equal(formatBytes(0), '0 B');
  assert.equal(formatBytes(-1), 'unavailable');
  assert.equal(formatMhz(2400, 'en'), '2,400 MHz');
  assert.equal(formatBool(true, 'id'), 'ya');
  assert.equal(formatBool(false, 'en'), 'no');
  assert.equal(qualityLabel('terukur', 'id'), 'terukur');
  assert.equal(qualityLabel('terukur', 'en'), 'measured');
});

test('nilai kosong tidak pernah kehilangan alasan', () => {
  const absent = toDisplay({ value: null, reason: 'tidak dilaporkan firmware' }, String);
  assert.deepEqual(absent, { kind: 'absent', reason: 'tidak dilaporkan firmware' });

  const present = toDisplay(
    { value: 8, quality: 'terukur', source: 'CPUID.04H' },
    (v) => `${v} inti`,
  );
  assert.deepEqual(present, {
    kind: 'present',
    text: '8 inti',
    quality: 'terukur',
    source: 'CPUID.04H',
  });
});

function snapshotMinimal(sections) {
  return {
    schema: 'cadiag.snapshot/1',
    machine_id: '0'.repeat(64),
    taken_at: '2026-12-31T00:00:00Z',
    tool_version: '0.1.0',
    elevated: false,
    sections,
  };
}

test('bagian tanpa pembaca ditandai jujur, bukan kosong', () => {
  const views = describeSnapshot('id', snapshotMinimal({}));
  assert.equal(views.length, 11);
  const storage = views.find((v) => v.key === 'storage');
  assert.ok(storage);
  assert.equal(storage.status, 'missing');
  assert.equal(storage.reason, 'belum ada pembaca untuk bagian ini');

  const english = describeSnapshot('en', snapshotMinimal({}));
  const crash = english.find((v) => v.key === 'crash');
  assert.ok(crash);
  assert.equal(crash.reason, 'no reader for this section yet');
});

test('ringkasan membawa sumber, mutu, dan alasan kosong pada tiap medan', () => {
  const snapshot = snapshotMinimal({
    cpu: {
      status: 'ok',
      data: {
        model: { value: 'CPU Uji 8650', quality: 'dilaporkan', source: 'CPUID.01H' },
      },
    },
    ram: {
      status: 'ok',
      data: {
        total_bytes: { value: 17179869184, quality: 'dilaporkan', source: 'SMBIOS tipe 17' },
      },
    },
    board: { status: 'unavailable', reason: 'tabel SMBIOS tidak terbaca' },
    gpu: {
      status: 'ok',
      data: {
        adapters: {
          value: [
            { name: { value: 'GPU Uji', quality: 'dilaporkan', source: 'DXGI' } },
            { name: { value: null, reason: 'nama adaptor kedua tidak dilaporkan' } },
          ],
          quality: 'dilaporkan',
          source: 'DXGI',
        },
      },
    },
    storage: {
      status: 'ok',
      data: {
        disks: { value: [], quality: 'terukur', source: 'IOCTL_STORAGE_QUERY_PROPERTY' },
      },
    },
    ports: {
      status: 'ok',
      data: {
        network_adapters: { value: null, reason: 'tidak ada adaptor jaringan' },
      },
    },
    os: {
      status: 'ok',
      data: {
        name: { value: 'Windows 11', quality: 'dilaporkan', source: 'registry' },
      },
    },
  });

  const id = describeSummary('id', snapshot);
  assert.equal(id.fields.length, 8);
  const byLabel = Object.fromEntries(id.fields.map((f) => [f.label, f.value]));

  assert.equal(byLabel.CPU.kind, 'present');
  assert.equal(byLabel.CPU.text, 'CPU Uji 8650');
  assert.equal(byLabel.CPU.quality, 'dilaporkan');
  assert.equal(byLabel.CPU.source, 'CPUID.01H');

  assert.equal(byLabel.RAM.text, '16.0 GB');
  assert.equal(byLabel.RAM.source, 'SMBIOS tipe 17');

  assert.equal(byLabel.Board.kind, 'absent');
  assert.equal(byLabel.Board.reason, 'tabel SMBIOS tidak terbaca');
  assert.equal(byLabel.BIOS.kind, 'absent');
  assert.equal(byLabel.BIOS.reason, 'tabel SMBIOS tidak terbaca');

  assert.equal(byLabel.GPU.text, 'GPU Uji, tidak tersedia: nama adaptor kedua tidak dilaporkan');
  assert.equal(byLabel.GPU.quality, 'dilaporkan');
  assert.equal(byLabel['Penyimpanan'].text, 'daftar kosong');
  assert.equal(byLabel['Penyimpanan'].quality, 'terukur');

  assert.equal(byLabel['Jaringan'].kind, 'absent');
  assert.equal(byLabel['Jaringan'].reason, 'tidak ada adaptor jaringan');

  assert.equal(byLabel['Sistem operasi'].text, 'Windows 11');

  const tanpaBagian = describeSummary('en', snapshotMinimal({}));
  const enByLabel = Object.fromEntries(tanpaBagian.fields.map((f) => [f.label, f.value]));
  assert.equal(enByLabel.CPU.kind, 'absent');
  assert.equal(enByLabel.CPU.reason, 'no reader for this section yet');
  assert.equal(enByLabel.GPU.reason, 'no reader for this section yet');
  assert.equal(enByLabel.Network.reason, 'no reader for this section yet');
  assert.equal(enByLabel['Operating system'].kind, 'absent');
});

test('sensor langsung memakai penyusun bagian yang sama dan membawa alasan', () => {
  const siap = describeSensorSection('id', {
    status: 'ok',
    data: {
      temperatures: {
        value: [
          {
            label: { value: 'ACPI zona 0', quality: 'dilaporkan', source: 'PDH' },
            celsius: { value: 44.5, quality: 'dilaporkan', source: 'PDH' },
          },
        ],
        quality: 'dilaporkan',
        source: 'PDH',
      },
      fans: { value: null, reason: 'kipas butuh PawnIO opsional' },
      voltages: { value: null, reason: 'tegangan tidak tersedia tanpa driver' },
      throttling: { value: null, reason: 'throttling butuh PawnIO opsional' },
    },
  });
  assert.equal(siap.status, 'ok');
  assert.equal(siap.title, 'Sensor');
  const fans = siap.fields.find((f) => f.label === 'Kipas');
  assert.equal(fans.value.kind, 'absent');
  assert.equal(fans.value.reason, 'kipas butuh PawnIO opsional');
  assert.equal(siap.groups.length, 1);
  const suhu = siap.groups[0].fields.find((f) => f.label === 'Suhu');
  assert.equal(suhu.value.text, '44,5 °C');
  assert.equal(suhu.value.quality, 'dilaporkan');
  assert.equal(suhu.value.source, 'PDH');

  const gagal = describeSensorSection('en', {
    status: 'unavailable',
    reason: 'sensor tidak ada di platform ini',
  });
  assert.equal(gagal.status, 'unavailable');
  assert.equal(gagal.reason, 'sensor tidak ada di platform ini');

  const kosong = describeSensorSection('en', undefined);
  assert.equal(kosong.status, 'missing');
  assert.equal(kosong.reason, 'no reader for this section yet');
  assert.ok(SENSOR_LANGSUNG_INTERVAL_MS >= 1000);
});

test('bagian terbaca menampilkan nilai bermutu dan alasan nilai kosong', () => {
  const view = describeSnapshot(
    'en',
    snapshotMinimal({
      cpu: {
        status: 'ok',
        data: {
          model: { value: 'Contoh CPU', quality: 'dilaporkan', source: 'CPUID.01H' },
          vendor: { value: null, reason: 'tidak dilaporkan' },
          physical_cores: { value: 8, quality: 'terukur', source: 'CPUID.04H' },
          logical_cores: { value: 16, quality: 'terukur', source: 'GetLogicalProcessorInformationEx' },
          base_mhz: { value: 2400, quality: 'dilaporkan', source: 'CPUID.16H' },
          boost_mhz: { value: null, reason: 'tidak dilaporkan CPUID' },
          cache_l1_bytes: { value: 65536, quality: 'terukur', source: 'CPUID.04H' },
          cache_l2_bytes: { value: 2097152, quality: 'terukur', source: 'CPUID.04H' },
          cache_l3_bytes: { value: 16777216, quality: 'terukur', source: 'CPUID.80000006H' },
          socket: { value: 'Socket Uji', quality: 'dilaporkan', source: 'SMBIOS tipe 4' },
          instruction_sets: { value: ['avx2'], quality: 'dilaporkan', source: 'CPUID.07H' },
          virtualization: { value: true, quality: 'dilaporkan', source: 'CPUID.01H' },
        },
      },
      battery: {
        status: 'unavailable',
        reason: 'tidak ada baterai pada PC ini',
      },
    }),
  );

  const cpu = view.find((v) => v.key === 'cpu');
  assert.ok(cpu);
  assert.equal(cpu.status, 'ok');
  const model = cpu.fields.find((f) => f.label === 'Model');
  assert.equal(model.value.kind, 'present');
  assert.equal(model.value.text, 'Contoh CPU');
  assert.equal(qualityLabel(model.value.quality, 'en'), 'reported');
  const vendor = cpu.fields.find((f) => f.label === 'Vendor');
  assert.equal(vendor.value.kind, 'absent');
  assert.equal(vendor.value.reason, 'tidak dilaporkan');

  const battery = view.find((v) => v.key === 'battery');
  assert.equal(battery.status, 'unavailable');
  assert.equal(battery.reason, 'tidak ada baterai pada PC ini');
});

test('penilaian kesehatan memilih teks dua bahasa dan membawa temuan', () => {
  const penilaian = {
    versi_aturan: 1,
    nilai: 'B',
    temuan: [
      {
        aturan: 'BAT-WEAR-20',
        nilai: 'B',
        judul: { id: 'Keausan baterai ≥ 20%', en: 'Battery wear ≥ 20%' },
        saran: { id: 'Ganti baterai', en: 'Replace the battery' },
        subjek: 'disk 0',
        nilai_sumber: {
          jalur: 'battery.wear_percent',
          nilai: 40.5,
          tampil: '40.5%',
          mutu: 'dilaporkan',
          sumber: 'IOCTL_BATTERY_QUERY_INFORMATION',
        },
      },
    ],
    kekosongan: [{ jalur: 'storage.disks', alasan: 'tidak ada disk', utama: true }],
  };
  const id = describeHealth('id', penilaian);
  assert.equal(id.grade, 'B');
  assert.equal(id.findings[0].title, 'Keausan baterai ≥ 20%');
  assert.equal(id.findings[0].advice, 'Ganti baterai');
  assert.equal(id.gaps[0].primary, true);
  const en = describeHealth('en', penilaian);
  assert.equal(en.findings[0].title, 'Battery wear ≥ 20%');
  assert.equal(en.findings[0].advice, 'Replace the battery');
});

test('urutan tes layar: warna solid, gradasi, kebocoran, lalu gerak', () => {
  const jenis = URUTAN_POLA.map((p) => p.jenis);
  const kelompok = jenis.filter((j, i) => i === 0 || jenis[i - 1] !== j);
  assert.deepEqual(kelompok, ['solid', 'gradasi', 'kebocoran', 'gerak']);
  assert.equal(jenis.filter((j) => j === 'solid').length, 8);
  assert.equal(jenis.filter((j) => j === 'gradasi').length, 4);
  assert.equal(jenis.filter((j) => j === 'kebocoran').length, 3);
  assert.equal(jenis.filter((j) => j === 'gerak').length, 1);

  const ids = URUTAN_POLA.map((p) => p.id);
  assert.equal(new Set(ids).size, ids.length, 'id pola harus unik');
  for (const p of URUTAN_POLA) {
    assert.ok(p.nama.id.trim().length > 0, `${p.id}: nama Indonesia kosong`);
    assert.ok(p.nama.en.trim().length > 0, `${p.id}: nama Inggris kosong`);
  }
});

test('warna solid dan kebocoran membawa hex yang diminta', () => {
  const menurutId = Object.fromEntries(URUTAN_POLA.map((p) => [p.id, p]));
  const diharapkan = {
    'solid-merah': '#FF0000',
    'solid-hijau': '#00FF00',
    'solid-biru': '#0000FF',
    'solid-putih': '#FFFFFF',
    'solid-hitam': '#000000',
    'solid-cyan': '#00FFFF',
    'solid-magenta': '#FF00FF',
    'solid-kuning': '#FFFF00',
    'kebocoran-hitam': '#000000',
    'kebocoran-putih': '#FFFFFF',
    'kebocoran-abu': '#808080',
  };
  for (const [id, hex] of Object.entries(diharapkan)) {
    const pola = menurutId[id];
    assert.ok(pola, `pola ${id} ada`);
    assert.equal(pola.hex, hex);
    assert.deepEqual(hexKeRgb(pola.hex), hexKeRgb(hex));
  }
});

test('konversi hex ke RGB menolak bentuk tidak sah tanpa NaN', () => {
  assert.deepEqual(hexKeRgb('#FF8000'), { r: 255, g: 128, b: 0 });
  assert.deepEqual(hexKeRgb('#000000'), { r: 0, g: 0, b: 0 });
  assert.deepEqual(hexKeRgb('#abcdef'), { r: 171, g: 205, b: 239 });
  for (const buruk of ['#FFF', 'FF0000', '#GG0000', '#FF00000', '', 'rgb(1,2,3)']) {
    assert.equal(hexKeRgb(buruk), null, `harus null: ${buruk}`);
  }
});

test('nilai gradasi linear 0..255 dengan tepi benar dan titik tengah wajar', () => {
  assert.deepEqual(warnaGradasi('abu', 0, 256), { r: 0, g: 0, b: 0 });
  assert.deepEqual(warnaGradasi('abu', 255, 256), { r: 255, g: 255, b: 255 });
  assert.deepEqual(warnaGradasi('merah', 255, 256), { r: 255, g: 0, b: 0 });
  assert.deepEqual(warnaGradasi('hijau', 128, 256), { r: 0, g: 128, b: 0 });
  assert.deepEqual(warnaGradasi('biru', 128, 256), { r: 0, g: 0, b: 128 });
  assert.deepEqual(warnaGradasi('abu', -5, 256), { r: 0, g: 0, b: 0 });
  assert.deepEqual(warnaGradasi('abu', 999, 256), { r: 255, g: 255, b: 255 });
  assert.deepEqual(warnaGradasi('abu', 0, 1), { r: 0, g: 0, b: 0 });
  for (let x = 1; x < 256; x += 1) {
    const kiri = warnaGradasi('abu', x - 1, 256).r;
    const kanan = warnaGradasi('abu', x, 256).r;
    assert.ok(kanan >= kiri, `gradasi tidak boleh turun di x=${x}`);
    assert.ok(kanan - kiri <= 1, `langkah gradasi harus maksimal 1 di x=${x}`);
  }
  assert.match(cssGradasi('abu'), /^linear-gradient\(to right, rgb\(0, 0, 0\), rgb\(255, 255, 255\)\)$/);
  assert.match(cssGradasi('hijau'), /rgb\(0, 255, 0\)/);
});

test('posisi blok gerak berulang, terpusat, dan bergerak ke kanan', () => {
  const w = 1920;
  const h = 1080;
  const ukuran = Math.max(8, Math.round(h * GERAK_BLOK_FRASI));
  const awal = posisiBlokGerak(0, w, h);
  assert.equal(awal.ukuran, ukuran);
  assert.equal(awal.y, Math.round((h - ukuran) / 2));
  assert.equal(awal.x, -ukuran);
  const tengah = posisiBlokGerak(GERAK_PERIODE_MS / 2, w, h);
  assert.ok(tengah.x > awal.x);
  assert.equal(posisiBlokGerak(GERAK_PERIODE_MS, w, h).x, awal.x);
  let sebelum = posisiBlokGerak(100, w, h).x;
  for (const t of [300, 600, 900, 1200]) {
    const kini = posisiBlokGerak(t, w, h).x;
    assert.ok(kini > sebelum, `blok harus maju di t=${t}`);
    sebelum = kini;
  }
  assert.equal(WARNA_HITAM, '#000000');
  assert.equal(WARNA_PUTIH, '#FFFFFF');
  assert.ok(JEDA_PETUNJUK_MS > 0);
});

test('pemilihan monitor menggabungkan nama EDID hanya bila resolusi cocok tunggal', () => {
  const os = [
    { index: 1, name: '\\\\.\\DISPLAY2', width: 2560, height: 1440, x: 1920, y: 0, scale_factor: 1, primary: false },
    { index: 0, name: '\\\\.\\DISPLAY1', width: 1920, height: 1080, x: 0, y: 0, scale_factor: 1.25, primary: true },
  ];
  const edid = [
    { name: 'Panel Internal', width: 1920, height: 1080 },
    { name: 'Monitor Luar', width: 2560, height: 1440 },
  ];
  const gabung = gabungMonitor(os, edid);
  assert.equal(gabung.length, 2);
  assert.equal(gabung[0].index, 0);
  assert.equal(gabung[0].edidName, 'Panel Internal');
  assert.equal(gabung[0].primary, true);
  assert.equal(gabung[0].scaleFactor, 1.25);
  assert.equal(gabung[1].index, 1);
  assert.equal(gabung[1].edidName, 'Monitor Luar');

  const ambigu = gabungMonitor(os, [
    { name: 'Satu', width: 1920, height: 1080 },
    { name: 'Dua', width: 1920, height: 1080 },
  ]);
  assert.equal(ambigu[0].edidName, null, 'dua EDID dengan resolusi sama tidak boleh ditebak');
  assert.equal(ambigu[1].edidName, null, 'resolusi tak cocok tidak boleh diberi nama');

  const tanpaNama = gabungMonitor(os.slice(0, 1), [{ name: '   ', width: 1920, height: 1080 }]);
  assert.equal(tanpaNama[0].edidName, null);
  assert.deepEqual(gabungMonitor([], edid), []);

  const osSama = [
    { index: 0, name: 'A', width: 1920, height: 1080, x: 0, y: 0, scale_factor: 1, primary: true },
    { index: 1, name: 'B', width: 1920, height: 1080, x: 1920, y: 0, scale_factor: 1, primary: false },
  ];
  const sama = gabungMonitor(osSama, [{ name: 'Panel Satu', width: 1920, height: 1080 }]);
  assert.equal(sama[0].edidName, null, 'dua monitor OS beresolusi sama tidak boleh diberi nama EDID yang sama');
  assert.equal(sama[1].edidName, null);
});

test('Esc selalu keluar pada semua status dan panah hanya berpindah saat pola', () => {
  for (const status of ['siap', 'pola', 'selesai']) {
    assert.equal(aksiTombol('Escape', status), 'keluar', `Escape harus keluar saat ${status}`);
  }
  assert.equal(aksiTombol('ArrowRight', 'pola'), 'berikutnya');
  assert.equal(aksiTombol(' ', 'pola'), 'berikutnya');
  assert.equal(aksiTombol('ArrowLeft', 'pola'), 'sebelumnya');
  assert.equal(aksiTombol('ArrowRight', 'siap'), 'tidak');
  assert.equal(aksiTombol('Enter', 'selesai'), 'tidak');
  assert.equal(aksiTombol('a', 'pola'), 'tidak');
});

test('navigasi pola dijepit aman di batas awal dan akhir', () => {
  const jumlah = URUTAN_POLA.length;
  assert.equal(indeksBerikut(0, jumlah), 1);
  assert.equal(indeksBerikut(jumlah - 1, jumlah), -1);
  assert.equal(indeksBerikut(0, 0), -1);
  assert.equal(indeksSebelum(0, jumlah), 0);
  assert.equal(indeksSebelum(3, jumlah), 2);
  assert.equal(indeksSebelum(2, 0), 0);

  assert.equal(polaPada(URUTAN_POLA, 0)?.jenis, 'solid');
  assert.equal(polaPada(URUTAN_POLA, jumlah - 1)?.jenis, 'gerak');
  assert.equal(polaPada(URUTAN_POLA, -1), null);
  assert.equal(polaPada(URUTAN_POLA, jumlah), null);
  assert.equal(polaPada(URUTAN_POLA, 1.5), null);
});
