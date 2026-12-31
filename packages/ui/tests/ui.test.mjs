import test from 'node:test';
import assert from 'node:assert/strict';

import { detectLocale, STRINGS, t } from '../dist/i18n.js';
import { formatBool, formatBytes, formatMhz, qualityLabel, toDisplay } from '../dist/format.js';
import { describeHealth, describeSnapshot } from '../dist/snapshot-view.js';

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
