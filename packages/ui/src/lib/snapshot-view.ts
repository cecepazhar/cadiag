// Penyusun tampilan snapshot: mengubah data model Rust menjadi daftar bagian,
// medan, dan kelompok yang siap digambar komponen. Modul murni tanpa DOM.
// Nilai yang tidak tersedia selalu membawa alasannya; tidak ada nilai karangan.

import type {
  Battery,
  Board,
  Cpu,
  Crash,
  CrashEvent,
  Disk,
  Gpu,
  GpuAdapter,
  MemorySlot,
  Monitor,
  NetworkAdapter,
  Os,
  PciDevice,
  Ports,
  Ram,
  Section,
  Sensors,
  Snapshot,
  Software,
  SoftwareEntry,
  Storage,
  UsbDevice,
  Value,
} from './bindings/cadiag-model.js';
import type { Penilaian } from './bindings/cadiag-rules.js';
import {
  absentDisplay,
  emptyDisplay,
  formatBool,
  formatBytes,
  formatCelsius,
  formatMbps,
  formatMhz,
  formatMts,
  formatMw,
  formatMwh,
  formatNumber,
  formatPercent,
  formatRpm,
  formatVolts,
  toDisplay,
  type DisplayValue,
} from './format.js';
import { pickText, t, type Locale, type TextKey } from './i18n.js';

export interface Field {
  label: string;
  value: DisplayValue;
}

export interface Group {
  title: string;
  fields: Field[];
}

export type SectionStatus = 'ok' | 'unavailable' | 'missing';

export interface SectionView {
  key: SectionKey;
  title: string;
  status: SectionStatus;
  reason: string | null;
  fields: Field[];
  groups: Group[];
}

export type SectionKey =
  | 'cpu'
  | 'ram'
  | 'board'
  | 'gpu'
  | 'storage'
  | 'battery'
  | 'ports'
  | 'sensors'
  | 'software'
  | 'os'
  | 'crash';

const SECTION_KEYS: readonly SectionKey[] = [
  'cpu',
  'ram',
  'board',
  'gpu',
  'storage',
  'battery',
  'ports',
  'sensors',
  'software',
  'os',
  'crash',
];

/** Daftar bagian yang ditampilkan layar, urut. */
export const SECTION_ORDER: readonly SectionKey[] = SECTION_KEYS;

function field<T>(
  locale: Locale,
  labelKey: TextKey,
  value: Value<T>,
  format: (raw: T) => string,
): Field {
  return { label: t(locale, labelKey), value: toDisplay(value, format) };
}

function text<T>(value: Value<T>, format: (raw: T) => string, fallback: string): string {
  if ('reason' in value) {
    return fallback;
  }
  return format(value.value);
}

function pushList<T>(
  locale: Locale,
  labelKey: TextKey,
  value: Value<T[]>,
  fields: Field[],
  groups: Group[],
  makeGroup: (item: T, index: number) => Group,
): void {
  if ('reason' in value) {
    fields.push({
      label: t(locale, labelKey),
      value: { kind: 'absent', reason: value.reason },
    });
    return;
  }
  fields.push(field(locale, labelKey, value, (items) => formatNumber(items.length, locale)));
  if (value.value.length === 0) {
    groups.push({
      title: `${t(locale, labelKey)} (${t(locale, 'emptyList')})`,
      fields: [],
    });
    return;
  }
  value.value.forEach((item, index) => groups.push(makeGroup(item, index)));
}

function makeView<T>(
  locale: Locale,
  key: SectionKey,
  titleKey: TextKey,
  section: Section<T> | null | undefined,
  fill: (data: T, fields: Field[], groups: Group[]) => void,
): SectionView {
  const title = t(locale, titleKey);
  if (section === undefined || section === null) {
    return {
      key,
      title,
      status: 'missing',
      reason: t(locale, 'noReader'),
      fields: [],
      groups: [],
    };
  }
  if ('reason' in section) {
    return {
      key,
      title,
      status: 'unavailable',
      reason: section.reason,
      fields: [],
      groups: [],
    };
  }
  const fields: Field[] = [];
  const groups: Group[] = [];
  fill(section.data, fields, groups);
  return { key, title, status: 'ok', reason: null, fields, groups };
}

function describeCpu(locale: Locale, cpu: Cpu, fields: Field[]): void {
  fields.push(field(locale, 'fieldModel', cpu.model, (v) => v));
  fields.push(field(locale, 'fieldVendor', cpu.vendor, (v) => v));
  fields.push(field(locale, 'fieldPhysicalCores', cpu.physical_cores, (v) => formatNumber(v, locale)));
  fields.push(field(locale, 'fieldLogicalCores', cpu.logical_cores, (v) => formatNumber(v, locale)));
  fields.push(field(locale, 'fieldBaseMhz', cpu.base_mhz, (v) => formatMhz(v, locale)));
  fields.push(field(locale, 'fieldBoostMhz', cpu.boost_mhz, (v) => formatMhz(v, locale)));
  fields.push(field(locale, 'fieldCacheL1', cpu.cache_l1_bytes, formatBytes));
  fields.push(field(locale, 'fieldCacheL2', cpu.cache_l2_bytes, formatBytes));
  fields.push(field(locale, 'fieldCacheL3', cpu.cache_l3_bytes, formatBytes));
  fields.push(field(locale, 'fieldSocket', cpu.socket, (v) => v));
  fields.push(field(locale, 'fieldInstructionSets', cpu.instruction_sets, (v) => v.join(', ')));
  fields.push(field(locale, 'fieldVirtualization', cpu.virtualization, (v) => formatBool(v, locale)));
}

function describeSlot(locale: Locale, slot: MemorySlot, index: number): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldLocator', slot.locator, (v) => v));
  fields.push(field(locale, 'fieldSizeBytes', slot.size_bytes, formatBytes));
  fields.push(field(locale, 'fieldInstalledSpeed', slot.installed_speed_mts, (v) => formatMts(v, locale)));
  fields.push(field(locale, 'fieldRatedSpeed', slot.rated_speed_mts, (v) => formatMts(v, locale)));
  fields.push(field(locale, 'fieldMemoryType', slot.memory_type, (v) => v));
  fields.push(field(locale, 'fieldManufacturer', slot.manufacturer, (v) => v));
  fields.push(field(locale, 'fieldPartNumber', slot.part_number, (v) => v));
  return {
    title: `${t(locale, 'fieldSlots')} ${index + 1}`,
    fields,
  };
}

function describeRam(locale: Locale, ram: Ram, fields: Field[], groups: Group[]): void {
  fields.push(field(locale, 'fieldTotalBytes', ram.total_bytes, formatBytes));
  fields.push(field(locale, 'fieldInstalledSpeed', ram.installed_speed_mts, (v) => formatMts(v, locale)));
  fields.push(field(locale, 'fieldRatedSpeed', ram.rated_speed_mts, (v) => formatMts(v, locale)));
  fields.push(field(locale, 'fieldChannels', ram.channels_estimated, (v) => formatNumber(v, locale)));
  pushList(locale, 'fieldSlots', ram.slots, fields, groups, (slot, index) =>
    describeSlot(locale, slot, index),
  );
}

function describeBoard(locale: Locale, board: Board, fields: Field[]): void {
  fields.push(field(locale, 'fieldBoardVendor', board.board_vendor, (v) => v));
  fields.push(field(locale, 'fieldBoardName', board.board_name, (v) => v));
  fields.push(field(locale, 'fieldBoardVersion', board.board_version, (v) => v));
  fields.push(field(locale, 'fieldBiosVendor', board.bios_vendor, (v) => v));
  fields.push(field(locale, 'fieldBiosVersion', board.bios_version, (v) => v));
  fields.push(field(locale, 'fieldBiosDate', board.bios_date, (v) => v));
}

function describeAdapter(locale: Locale, adapter: GpuAdapter, index: number): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldName', adapter.name, (v) => v));
  fields.push(field(locale, 'fieldVendor', adapter.vendor, (v) => v));
  fields.push(field(locale, 'fieldVramBytes', adapter.vram_bytes, formatBytes));
  fields.push(field(locale, 'fieldDriverVersion', adapter.driver_version, (v) => v));
  return { title: `${t(locale, 'fieldAdapters')} ${index + 1}`, fields };
}

function resolutionText(locale: Locale, monitor: Monitor): Value<string> {
  if ('reason' in monitor.resolution_x) {
    return { value: null, reason: monitor.resolution_x.reason };
  }
  if ('reason' in monitor.resolution_y) {
    return { value: null, reason: monitor.resolution_y.reason };
  }
  return {
    value: `${formatNumber(monitor.resolution_x.value, locale)} × ${formatNumber(monitor.resolution_y.value, locale)}`,
    quality: monitor.resolution_x.quality,
    source: monitor.resolution_x.source,
  };
}

function describeMonitor(locale: Locale, monitor: Monitor, index: number): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldName', monitor.name, (v) => v));
  fields.push({ label: t(locale, 'fieldResolution'), value: toDisplay(resolutionText(locale, monitor), (v) => v) });
  fields.push(field(locale, 'fieldDiagonal', monitor.diagonal_mm, (v) => `${formatNumber(v, locale)} mm`));
  fields.push(field(locale, 'fieldGamutClaim', monitor.gamut_claim, (v) => v));
  return { title: `${t(locale, 'fieldMonitors')} ${index + 1}`, fields };
}

function describeGpu(locale: Locale, gpu: Gpu, fields: Field[], groups: Group[]): void {
  pushList(locale, 'fieldAdapters', gpu.adapters, fields, groups, (adapter, index) =>
    describeAdapter(locale, adapter, index),
  );
  pushList(locale, 'fieldMonitors', gpu.monitors, fields, groups, (monitor, index) =>
    describeMonitor(locale, monitor, index),
  );
}

function describeDisk(locale: Locale, disk: Disk, index: number): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldModel', disk.model, (v) => v));
  fields.push(field(locale, 'fieldBus', disk.bus, (v) => v));
  fields.push(field(locale, 'fieldSizeBytes', disk.capacity_bytes, formatBytes));
  fields.push(field(locale, 'fieldFirmware', disk.firmware, (v) => v));
  fields.push(field(locale, 'fieldCriticalWarning', disk.critical_warning, (v) => formatNumber(v, locale)));
  fields.push(field(locale, 'fieldPercentageUsed', disk.percentage_used, (v) => formatPercent(v, locale)));
  fields.push(field(locale, 'fieldMediaErrors', disk.media_errors, (v) => formatNumber(v, locale)));
  fields.push(field(locale, 'fieldTemperature', disk.temperature_c, (v) => formatCelsius(v, locale)));
  fields.push(field(locale, 'fieldPowerOnHours', disk.power_on_hours, (v) => formatNumber(v, locale)));
  fields.push(field(locale, 'fieldReallocatedSectors', disk.reallocated_sectors, (v) => formatNumber(v, locale)));
  fields.push(field(locale, 'fieldPendingSectors', disk.pending_sectors, (v) => formatNumber(v, locale)));
  fields.push(
    field(locale, 'fieldUncorrectableSectors', disk.uncorrectable_sectors, (v) => formatNumber(v, locale)),
  );
  return { title: `${t(locale, 'fieldDisks')} ${index + 1}`, fields };
}

function describeStorage(locale: Locale, storage: Storage, fields: Field[], groups: Group[]): void {
  pushList(locale, 'fieldDisks', storage.disks, fields, groups, (disk, index) =>
    describeDisk(locale, disk, index),
  );
}

function describeBattery(locale: Locale, battery: Battery, fields: Field[]): void {
  fields.push(field(locale, 'fieldName', battery.name, (v) => v));
  fields.push(field(locale, 'fieldDesignMwh', battery.design_mwh, (v) => formatMwh(v, locale)));
  fields.push(field(locale, 'fieldFullMwh', battery.full_mwh, (v) => formatMwh(v, locale)));
  fields.push(field(locale, 'fieldWearPercent', battery.wear_percent, (v) => formatPercent(v, locale)));
  fields.push(field(locale, 'fieldCycles', battery.cycles, (v) => formatNumber(v, locale)));
  fields.push(field(locale, 'fieldPowerRateMw', battery.power_rate_mw, (v) => formatMw(v, locale)));
}

function describeNetwork(locale: Locale, adapter: NetworkAdapter, index: number): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldName', adapter.name, (v) => v));
  fields.push(field(locale, 'fieldMac', adapter.mac, (v) => v));
  fields.push(field(locale, 'fieldLinkSpeed', adapter.link_speed_mbps, (v) => formatMbps(v, locale)));
  fields.push(field(locale, 'fieldMaxSpeed', adapter.max_speed_mbps, (v) => formatMbps(v, locale)));
  fields.push(field(locale, 'fieldWireless', adapter.wireless, (v) => formatBool(v, locale)));
  return { title: `${t(locale, 'fieldNetworkAdapters')} ${index + 1}`, fields };
}

function describeUsb(locale: Locale, device: UsbDevice, index: number): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldName', device.name, (v) => v));
  fields.push(field(locale, 'fieldVendorId', device.vendor_id, (v) => v));
  fields.push(field(locale, 'fieldProductId', device.product_id, (v) => v));
  fields.push(field(locale, 'fieldSpeedMbps', device.speed_mbps, (v) => formatMbps(v, locale)));
  return { title: `${t(locale, 'fieldUsbDevices')} ${index + 1}`, fields };
}

function describePci(locale: Locale, device: PciDevice, index: number): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldName', device.name, (v) => v));
  fields.push(field(locale, 'fieldVendorId', device.vendor_id, (v) => v));
  fields.push(field(locale, 'fieldDeviceId', device.device_id, (v) => v));
  fields.push(field(locale, 'fieldLinkSpeed', device.link_speed, (v) => v));
  return { title: `${t(locale, 'fieldPciDevices')} ${index + 1}`, fields };
}

function describePorts(locale: Locale, ports: Ports, fields: Field[], groups: Group[]): void {
  pushList(locale, 'fieldNetworkAdapters', ports.network_adapters, fields, groups, (adapter, index) =>
    describeNetwork(locale, adapter, index),
  );
  pushList(locale, 'fieldUsbDevices', ports.usb_devices, fields, groups, (device, index) =>
    describeUsb(locale, device, index),
  );
  pushList(locale, 'fieldPciDevices', ports.pci_devices, fields, groups, (device, index) =>
    describePci(locale, device, index),
  );
  fields.push(field(locale, 'fieldBluetooth', ports.bluetooth, (items) => items.join(', ')));
}

function describeSensors(locale: Locale, sensors: Sensors, fields: Field[], groups: Group[]): void {
  pushList(locale, 'fieldTemperatures', sensors.temperatures, fields, groups, (reading, index) => ({
    title: `${t(locale, 'fieldTemperatures')} ${index + 1}`,
    fields: [
      field(locale, 'fieldLabel', reading.label, (v) => v),
      field(locale, 'fieldCelsius', reading.celsius, (v) => formatCelsius(v, locale)),
    ],
  }));
  pushList(locale, 'fieldFans', sensors.fans, fields, groups, (reading, index) => ({
    title: `${t(locale, 'fieldFans')} ${index + 1}`,
    fields: [
      field(locale, 'fieldLabel', reading.label, (v) => v),
      field(locale, 'fieldRpm', reading.rpm, (v) => formatRpm(v, locale)),
    ],
  }));
  pushList(locale, 'fieldVoltages', sensors.voltages, fields, groups, (reading, index) => ({
    title: `${t(locale, 'fieldVoltages')} ${index + 1}`,
    fields: [
      field(locale, 'fieldLabel', reading.label, (v) => v),
      field(locale, 'fieldVolts', reading.volts, (v) => formatVolts(v, locale)),
    ],
  }));
  fields.push(field(locale, 'fieldThrottling', sensors.throttling, (v) => formatBool(v, locale)));
}

function describeSoftwareEntry(locale: Locale, entry: SoftwareEntry, index: number, titleKey: TextKey): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldName', entry.name, (v) => v));
  fields.push(field(locale, 'fieldVersion', entry.version, (v) => v));
  fields.push(field(locale, 'fieldPublisher', entry.publisher, (v) => v));
  return { title: `${t(locale, titleKey)} ${index + 1}`, fields };
}

function describeSoftware(locale: Locale, software: Software, fields: Field[], groups: Group[]): void {
  pushList(locale, 'fieldInstalled', software.installed, fields, groups, (entry, index) =>
    describeSoftwareEntry(locale, entry, index, 'fieldInstalled'),
  );
  pushList(locale, 'fieldDrivers', software.drivers, fields, groups, (entry, index) =>
    describeSoftwareEntry(locale, entry, index, 'fieldDrivers'),
  );
  pushList(locale, 'fieldPendingUpdates', software.pending_updates, fields, groups, (update, index) => ({
    title: `${t(locale, 'fieldPendingUpdates')} ${index + 1}`,
    fields: [
      field(locale, 'fieldTitle', update.title, (v) => v),
      field(locale, 'fieldKind', update.kind, (v) => v),
    ],
  }));
}

function describeOs(locale: Locale, os: Os, fields: Field[]): void {
  fields.push(field(locale, 'fieldOsName', os.name, (v) => v));
  fields.push(field(locale, 'fieldOsVersion', os.version, (v) => v));
  fields.push(field(locale, 'fieldBuild', os.build, (v) => v));
  fields.push(field(locale, 'fieldArchitecture', os.architecture, (v) => v));
  fields.push(field(locale, 'fieldInstalledAt', os.installed_at, (v) => v));
}

function describeCrashEvent(locale: Locale, event: CrashEvent, index: number): Group {
  const fields: Field[] = [];
  fields.push(field(locale, 'fieldOccurredAt', event.occurred_at, (v) => v));
  fields.push(field(locale, 'fieldCode', event.code, (v) => v));
  fields.push(field(locale, 'fieldSource', event.source, (v) => v));
  return { title: `${t(locale, 'fieldEvents')} ${index + 1}`, fields };
}

function describeCrash(locale: Locale, crash: Crash, fields: Field[], groups: Group[]): void {
  pushList(locale, 'fieldEvents', crash.events, fields, groups, (event, index) =>
    describeCrashEvent(locale, event, index),
  );
}

/** Susun seluruh bagian snapshot untuk layar. */
export function describeSnapshot(locale: Locale, snapshot: Snapshot): SectionView[] {
  const s = snapshot.sections;
  return [
    makeView(locale, 'cpu', 'sectionCpu', s.cpu, (cpu, fields) => describeCpu(locale, cpu, fields)),
    makeView(locale, 'ram', 'sectionRam', s.ram, (ram, fields, groups) =>
      describeRam(locale, ram, fields, groups),
    ),
    makeView(locale, 'board', 'sectionBoard', s.board, (board, fields) =>
      describeBoard(locale, board, fields),
    ),
    makeView(locale, 'gpu', 'sectionGpu', s.gpu, (gpu, fields, groups) =>
      describeGpu(locale, gpu, fields, groups),
    ),
    makeView(locale, 'storage', 'sectionStorage', s.storage, (storage, fields, groups) =>
      describeStorage(locale, storage, fields, groups),
    ),
    makeView(locale, 'battery', 'sectionBattery', s.battery, (battery, fields) =>
      describeBattery(locale, battery, fields),
    ),
    makeView(locale, 'ports', 'sectionPorts', s.ports, (ports, fields, groups) =>
      describePorts(locale, ports, fields, groups),
    ),
    makeView(locale, 'sensors', 'sectionSensors', s.sensors, (sensors, fields, groups) =>
      describeSensors(locale, sensors, fields, groups),
    ),
    makeView(locale, 'software', 'sectionSoftware', s.software, (software, fields, groups) =>
      describeSoftware(locale, software, fields, groups),
    ),
    makeView(locale, 'os', 'sectionOs', s.os, (os, fields) => describeOs(locale, os, fields)),
    makeView(locale, 'crash', 'sectionCrash', s.crash, (crash, fields, groups) =>
      describeCrash(locale, crash, fields, groups),
    ),
  ];
}

/** Ringkasan sistem untuk layar FR-01; setiap nilai membawa mutu/sumber/alasan. */
export interface SummaryView {
  fields: Field[];
}

/** Nilai dari satu bagian snapshot; bagian kosong menjadi alasan yang jujur. */
function sectionValue<T, V>(
  locale: Locale,
  section: Section<T> | null | undefined,
  extract: (data: T) => Value<V>,
): Value<V> {
  if (section === undefined || section === null) {
    return { value: null, reason: t(locale, 'noReader') };
  }
  if ('reason' in section) {
    return { value: null, reason: section.reason };
  }
  return extract(section.data);
}

/** Gabungkan daftar nilai menjadi satu teks tanpa kehilangan mutu/sumber/alasan. */
function joinValue<T>(locale: Locale, value: Value<T[]>, format: (item: T) => string): Value<string> {
  if ('reason' in value) {
    return { value: null, reason: value.reason };
  }
  if (value.value.length === 0) {
    return {
      value: t(locale, 'emptyList'),
      quality: value.quality,
      source: value.source,
    };
  }
  return {
    value: value.value.map(format).join(', '),
    quality: value.quality,
    source: value.source,
  };
}

function summaryField<T>(
  locale: Locale,
  labelKey: TextKey,
  value: Value<T>,
  format: (raw: T) => string,
): Field {
  return { label: t(locale, labelKey), value: toDisplay(value, format) };
}

/**
 * Ringkasan sistem (FR-01): CPU, RAM, board, BIOS, GPU, disk, jaringan, dan OS.
 * Semua nilai diambil dari bagian snapshot yang sama; tidak ada nilai karangan.
 */
export function describeSummary(locale: Locale, snapshot: Snapshot): SummaryView {
  const s = snapshot.sections;
  const fields: Field[] = [
    summaryField(
      locale,
      'summaryCpu',
      sectionValue(locale, s.cpu, (cpu) => cpu.model),
      (v) => v,
    ),
    summaryField(
      locale,
      'summaryRam',
      sectionValue(locale, s.ram, (ram) => ram.total_bytes),
      formatBytes,
    ),
    summaryField(
      locale,
      'summaryBoard',
      sectionValue(locale, s.board, (board) => board.board_name),
      (v) => v,
    ),
    summaryField(
      locale,
      'summaryBios',
      sectionValue(locale, s.board, (board) => board.bios_version),
      (v) => v,
    ),
    summaryField(
      locale,
      'summaryGpu',
      sectionValue(locale, s.gpu, (gpu) =>
        joinValue(locale, gpu.adapters, (adapter) =>
          'reason' in adapter.name
            ? `${t(locale, 'unavailable')}: ${adapter.name.reason}`
            : adapter.name.value,
        ),
      ),
      (v) => v,
    ),
    summaryField(
      locale,
      'summaryStorage',
      sectionValue(locale, s.storage, (storage) =>
        joinValue(locale, storage.disks, (disk) =>
          'reason' in disk.model
            ? `${t(locale, 'unavailable')}: ${disk.model.reason}`
            : disk.model.value,
        ),
      ),
      (v) => v,
    ),
    summaryField(
      locale,
      'summaryNetwork',
      sectionValue(locale, s.ports, (ports) =>
        joinValue(locale, ports.network_adapters, (adapter) =>
          'reason' in adapter.name
            ? `${t(locale, 'unavailable')}: ${adapter.name.reason}`
            : adapter.name.value,
        ),
      ),
      (v) => v,
    ),
    summaryField(
      locale,
      'summaryOs',
      sectionValue(locale, s.os, (os) => os.name),
      (v) => v,
    ),
  ];
  return { fields };
}

/** Bagian sensor untuk panel sensor langsung; memakai penyusun yang sama. */
export function describeSensorSection(
  locale: Locale,
  section: Section<Sensors> | null | undefined,
): SectionView {
  return makeView(locale, 'sensors', 'sectionSensors', section, (sensors, fields, groups) =>
    describeSensors(locale, sensors, fields, groups),
  );
}

/** Selang pembaruan sensor langsung bawaan, dalam milidetik. */
export const SENSOR_LANGSUNG_INTERVAL_MS = 5000;

/** Satu baris temuan untuk layar penilaian. */
export interface FindingView {
  rule: string;
  grade: string;
  title: string;
  advice: string;
  subject: string | null;
  sourceValue: string;
  quality: string;
  source: string;
  path: string;
}

export interface GapView {
  path: string;
  reason: string;
  primary: boolean;
}

export interface HealthView {
  grade: string;
  gradeText: TextKey;
  findings: FindingView[];
  gaps: GapView[];
  ruleVersion: number;
}

/** Ubah penilaian aturan menjadi teks dua bahasa. */
export function describeHealth(locale: Locale, penilaian: Penilaian): HealthView {
  const gradeText: TextKey =
    penilaian.nilai === 'A'
      ? 'gradeA'
      : penilaian.nilai === 'B'
        ? 'gradeB'
        : penilaian.nilai === 'C'
          ? 'gradeC'
          : penilaian.nilai === 'D'
            ? 'gradeD'
            : 'gradeQ';
  return {
    grade: penilaian.nilai,
    gradeText,
    ruleVersion: penilaian.versi_aturan,
    findings: penilaian.temuan.map((temuan) => ({
      rule: temuan.aturan,
      grade: temuan.nilai,
      title: pickText(locale, temuan.judul),
      advice: pickText(locale, temuan.saran),
      subject: temuan.subjek,
      sourceValue: temuan.nilai_sumber.tampil,
      quality: temuan.nilai_sumber.mutu,
      source: temuan.nilai_sumber.sumber,
      path: temuan.nilai_sumber.jalur,
    })),
    gaps: penilaian.kekosongan.map((gap) => ({
      path: gap.jalur,
      reason: gap.alasan,
      primary: gap.utama,
    })),
  };
}

/** Tampilan pengguna untuk daftar kosong yang sah. */
export const EMPTY_DISPLAY = (locale: Locale): DisplayValue => emptyDisplay(locale);
/** Tampilan pengguna untuk nilai yang tidak tersedia. */
export const ABSENT_DISPLAY = (reason: string): DisplayValue => absentDisplay(reason);
