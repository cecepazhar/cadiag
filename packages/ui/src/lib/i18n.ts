// Teks antarmuka CADiag dalam Bahasa Indonesia dan Inggris.
// Semua teks pengguna wajib punya kedua bahasa (AGENTS.md 18, B6).

export type Locale = 'id' | 'en';

export interface TextPair {
  id: string;
  en: string;
}

export const STRINGS = {
  appTitle: { id: 'CADiag — Diagnostik Perangkat Keras', en: 'CADiag — Hardware Diagnostics' },
  subtitle: { id: 'Data nyata dari PC ini', en: 'Real data from this PC' },
  refresh: { id: 'Pindai ulang', en: 'Rescan' },
  scanning: { id: 'Memindai perangkat keras…', en: 'Scanning hardware…' },
  loadError: { id: 'Gagal membaca snapshot', en: 'Failed to read snapshot' },
  notDesktop: { id: 'Snapshot hanya tersedia di aplikasi desktop', en: 'Snapshot is only available in the desktop app' },
  retry: { id: 'Coba lagi', en: 'Try again' },
  minimize: { id: 'Perkecil', en: 'Minimize' },
  maximize: { id: 'Perbesar', en: 'Maximize' },
  close: { id: 'Tutup', en: 'Close' },
  themeToggle: { id: 'Ganti tema', en: 'Toggle theme' },
  themeLight: { id: 'Tema terang', en: 'Light theme' },
  themeDark: { id: 'Tema gelap', en: 'Dark theme' },
  language: { id: 'Bahasa', en: 'Language' },

  healthTitle: { id: 'Penilaian kesehatan', en: 'Health assessment' },
  gradeA: { id: 'A — Tidak ada temuan pada bagian yang terbaca', en: 'A — No findings in readable sections' },
  gradeB: { id: 'B — Ada yang perlu diperhatikan', en: 'B — Something needs attention' },
  gradeC: { id: 'C — Ada masalah yang perlu diperbaiki', en: 'C — A problem needs fixing' },
  gradeD: { id: 'D — Risiko kehilangan data atau kerusakan', en: 'D — Risk of data loss or damage' },
  gradeQ: { id: '? — Data utama tidak cukup untuk menilai', en: '? — Not enough primary data to assess' },
  findings: { id: 'Temuan', en: 'Findings' },
  noFindings: { id: 'Tidak ada temuan dari aturan yang tersedia', en: 'No findings from the available rules' },
  advice: { id: 'Saran', en: 'Advice' },
  sourceValue: { id: 'Nilai sumber', en: 'Source value' },
  gaps: { id: 'Data belum bisa dinilai', en: 'Data not yet assessable' },
  ruleVersion: { id: 'Versi aturan', en: 'Rule version' },

  snapshotMeta: { id: 'Snapshot', en: 'Snapshot' },
  machineId: { id: 'ID mesin', en: 'Machine ID' },
  takenAt: { id: 'Waktu', en: 'Taken at' },
  toolVersion: { id: 'Versi alat', en: 'Tool version' },
  elevatedYes: { id: 'Berjalan sebagai administrator', en: 'Running as administrator' },
  elevatedNo: { id: 'Berjalan tanpa hak administrator', en: 'Running without administrator rights' },
  sectionsTitle: { id: 'Bagian perangkat keras', en: 'Hardware sections' },

  unavailable: { id: 'tidak tersedia', en: 'unavailable' },
  noReader: { id: 'belum ada pembaca untuk bagian ini', en: 'no reader for this section yet' },
  statusOk: { id: 'terbaca', en: 'readable' },
  statusUnavailable: { id: 'tidak tersedia', en: 'unavailable' },
  statusMissing: { id: 'belum ada pembaca', en: 'no reader yet' },
  emptyList: { id: 'daftar kosong', en: 'empty list' },

  qualityMeasured: { id: 'terukur', en: 'measured' },
  qualityReported: { id: 'dilaporkan', en: 'reported' },
  qualityEstimated: { id: 'perkiraan', en: 'estimated' },
  yes: { id: 'ya', en: 'yes' },
  no: { id: 'tidak', en: 'no' },

  sectionCpu: { id: 'CPU', en: 'CPU' },
  sectionRam: { id: 'RAM', en: 'RAM' },
  sectionBoard: { id: 'Board & BIOS', en: 'Board & BIOS' },
  sectionGpu: { id: 'GPU & Monitor', en: 'GPU & Monitors' },
  sectionStorage: { id: 'Penyimpanan', en: 'Storage' },
  sectionBattery: { id: 'Baterai', en: 'Battery' },
  sectionPorts: { id: 'Port & Perangkat', en: 'Ports & Devices' },
  sectionSensors: { id: 'Sensor', en: 'Sensors' },
  sectionSoftware: { id: 'Software', en: 'Software' },
  sectionOs: { id: 'Sistem Operasi', en: 'Operating System' },
  sectionCrash: { id: 'Crash', en: 'Crash' },

  fieldModel: { id: 'Model', en: 'Model' },
  fieldVendor: { id: 'Pembuat', en: 'Vendor' },
  fieldPhysicalCores: { id: 'Inti fisik', en: 'Physical cores' },
  fieldLogicalCores: { id: 'Thread logis', en: 'Logical threads' },
  fieldBaseMhz: { id: 'Frekuensi dasar', en: 'Base frequency' },
  fieldBoostMhz: { id: 'Frekuensi boost', en: 'Boost frequency' },
  fieldCacheL1: { id: 'Cache L1', en: 'L1 cache' },
  fieldCacheL2: { id: 'Cache L2', en: 'L2 cache' },
  fieldCacheL3: { id: 'Cache L3', en: 'L3 cache' },
  fieldSocket: { id: 'Soket', en: 'Socket' },
  fieldInstructionSets: { id: 'Kumpulan instruksi', en: 'Instruction sets' },
  fieldVirtualization: { id: 'Virtualisasi', en: 'Virtualization' },
  fieldTotalBytes: { id: 'Total RAM', en: 'Total RAM' },
  fieldSlots: { id: 'Slot memori', en: 'Memory slots' },
  fieldInstalledSpeed: { id: 'Kecepatan terpasang', en: 'Installed speed' },
  fieldRatedSpeed: { id: 'Kecepatan terdaftar', en: 'Rated speed' },
  fieldChannels: { id: 'Dugaan channel', en: 'Estimated channels' },
  fieldLocator: { id: 'Lokasi', en: 'Locator' },
  fieldSizeBytes: { id: 'Kapasitas', en: 'Capacity' },
  fieldMemoryType: { id: 'Jenis', en: 'Type' },
  fieldManufacturer: { id: 'Pembuat', en: 'Manufacturer' },
  fieldPartNumber: { id: 'Nomor bagian', en: 'Part number' },
  fieldBoardVendor: { id: 'Pembuat board', en: 'Board vendor' },
  fieldBoardName: { id: 'Nama board', en: 'Board name' },
  fieldBoardVersion: { id: 'Versi board', en: 'Board version' },
  fieldBiosVendor: { id: 'Pembuat BIOS', en: 'BIOS vendor' },
  fieldBiosVersion: { id: 'Versi BIOS', en: 'BIOS version' },
  fieldBiosDate: { id: 'Tanggal BIOS', en: 'BIOS date' },
  fieldAdapters: { id: 'Adaptor grafis', en: 'Graphics adapters' },
  fieldMonitors: { id: 'Monitor', en: 'Monitors' },
  fieldName: { id: 'Nama', en: 'Name' },
  fieldVramBytes: { id: 'Memori video', en: 'Video memory' },
  fieldDriverVersion: { id: 'Versi driver', en: 'Driver version' },
  fieldResolution: { id: 'Resolusi', en: 'Resolution' },
  fieldDiagonal: { id: 'Diagonal', en: 'Diagonal' },
  fieldGamutClaim: { id: 'Klaim gamut', en: 'Gamut claim' },
  fieldDisks: { id: 'Disk', en: 'Disks' },
  fieldBus: { id: 'Bus', en: 'Bus' },
  fieldFirmware: { id: 'Firmware', en: 'Firmware' },
  fieldCriticalWarning: { id: 'Peringatan kritis', en: 'Critical warning' },
  fieldPercentageUsed: { id: 'Persentase terpakai', en: 'Percentage used' },
  fieldMediaErrors: { id: 'Kesalahan media', en: 'Media errors' },
  fieldTemperature: { id: 'Suhu', en: 'Temperature' },
  fieldPowerOnHours: { id: 'Jam menyala', en: 'Power-on hours' },
  fieldReallocatedSectors: { id: 'Sektor dialokasikan ulang', en: 'Reallocated sectors' },
  fieldPendingSectors: { id: 'Sektor menunggu', en: 'Pending sectors' },
  fieldUncorrectableSectors: { id: 'Sektor tak terkoreksi', en: 'Uncorrectable sectors' },
  fieldDesignMwh: { id: 'Kapasitas desain', en: 'Design capacity' },
  fieldFullMwh: { id: 'Kapasitas penuh', en: 'Full charge capacity' },
  fieldWearPercent: { id: 'Keausan', en: 'Wear' },
  fieldCycles: { id: 'Siklus', en: 'Cycles' },
  fieldPowerRateMw: { id: 'Laju daya', en: 'Power rate' },
  fieldNetworkAdapters: { id: 'Adaptor jaringan', en: 'Network adapters' },
  fieldUsbDevices: { id: 'Perangkat USB', en: 'USB devices' },
  fieldPciDevices: { id: 'Perangkat PCI', en: 'PCI devices' },
  fieldBluetooth: { id: 'Bluetooth', en: 'Bluetooth' },
  fieldMac: { id: 'MAC', en: 'MAC' },
  fieldLinkSpeed: { id: 'Kecepatan tautan', en: 'Link speed' },
  fieldMaxSpeed: { id: 'Kecepatan maksimum', en: 'Max speed' },
  fieldWireless: { id: 'Nirkabel', en: 'Wireless' },
  fieldSpeedMbps: { id: 'Kecepatan tautan', en: 'Link speed' },
  fieldVendorId: { id: 'ID vendor', en: 'Vendor ID' },
  fieldProductId: { id: 'ID produk', en: 'Product ID' },
  fieldDeviceId: { id: 'ID perangkat', en: 'Device ID' },
  fieldTemperatures: { id: 'Suhu', en: 'Temperatures' },
  fieldFans: { id: 'Kipas', en: 'Fans' },
  fieldVoltages: { id: 'Tegangan', en: 'Voltages' },
  fieldThrottling: { id: 'Throttling', en: 'Throttling' },
  fieldLabel: { id: 'Label', en: 'Label' },
  fieldCelsius: { id: 'Suhu', en: 'Temperature' },
  fieldRpm: { id: 'Putaran', en: 'RPM' },
  fieldVolts: { id: 'Tegangan', en: 'Voltage' },
  fieldInstalled: { id: 'Aplikasi terpasang', en: 'Installed applications' },
  fieldDrivers: { id: 'Driver', en: 'Drivers' },
  fieldPendingUpdates: { id: 'Update tertunda', en: 'Pending updates' },
  fieldPublisher: { id: 'Pembuat', en: 'Publisher' },
  fieldVersion: { id: 'Versi', en: 'Version' },
  fieldTitle: { id: 'Judul', en: 'Title' },
  fieldKind: { id: 'Jenis', en: 'Kind' },
  fieldOsName: { id: 'Nama', en: 'Name' },
  fieldOsVersion: { id: 'Versi', en: 'Version' },
  fieldBuild: { id: 'Build', en: 'Build' },
  fieldArchitecture: { id: 'Arsitektur', en: 'Architecture' },
  fieldInstalledAt: { id: 'Tanggal pemasangan', en: 'Installed at' },
  fieldEvents: { id: 'Kejadian', en: 'Events' },
  fieldOccurredAt: { id: 'Waktu kejadian', en: 'Occurred at' },
  fieldCode: { id: 'Kode', en: 'Code' },
  fieldSource: { id: 'Sumber', en: 'Source' },

  screenTestOpen: { id: 'Tes layar', en: 'Screen test' },
  screenTestTitle: { id: 'Tes layar penuh', en: 'Fullscreen screen test' },
  screenTestIntro: {
    id: 'Periksa warna solid, gradasi, kebocoran cahaya, dan gerak di monitor pilihan. Setiap pola memenuhi layar penuh pada ukuran fisik piksel, tanpa transformasi atau zoom CSS.',
    en: 'Check solid colours, gradients, backlight bleed, and motion on the selected monitor. Each pattern fills the full screen at physical pixel size, without CSS transforms or zoom.',
  },
  screenPhotoWarningTitle: { id: 'Peringatan pengguna fotosensitif', en: 'Photosensitivity warning' },
  screenPhotoWarningBody: {
    id: 'Tes ini menampilkan warna terang, cahaya berkedip, dan pola bergerak yang dapat memicu kejang atau ketidaknyamanan pada pengguna fotosensitif. Jangan lanjutkan bila Anda memiliki riwayat epilepsi fotosensitif atau sensitivitas cahaya. Berhenti segera bila merasa tidak nyaman. Tekan Esc kapan saja untuk keluar.',
    en: 'This test shows bright colours, flashing light, and moving patterns that can trigger seizures or discomfort in photosensitive users. Do not continue if you have a history of photosensitive epilepsy or light sensitivity. Stop immediately if you feel unwell. Press Esc at any time to exit.',
  },
  screenPhotoConfirm: {
    id: 'Saya sudah membaca peringatan dan ingin melanjutkan',
    en: 'I have read the warning and want to continue',
  },
  screenMonitorSection: { id: 'Monitor', en: 'Monitor' },
  screenMonitorSelectLabel: { id: 'Pilih monitor untuk tes', en: 'Choose the monitor for the test' },
  screenMonitorOne: { id: 'Satu monitor terdeteksi dan akan dipakai.', en: 'One monitor detected and will be used.' },
  screenMonitorMany: {
    id: 'Beberapa monitor terdeteksi. Pilih monitor yang akan diuji.',
    en: 'Multiple monitors detected. Choose the monitor to test.',
  },
  screenMonitorNone: { id: 'Tidak ada monitor yang terdeteksi.', en: 'No monitors detected.' },
  screenMonitorPrimary: { id: 'utama', en: 'primary' },
  screenMonitorEdidNone: { id: 'nama EDID tidak tersedia', en: 'EDID name unavailable' },
  screenMonitorSource: {
    id: 'Daftar diambil dari monitor OS; nama dari EDID snapshot bila resolusinya cocok.',
    en: 'The list comes from OS monitors; names come from the snapshot EDID when the resolution matches.',
  },
  screenNoScaling: {
    id: 'Layar penuh 1:1 ukuran fisik piksel: tidak ada transformasi atau zoom CSS yang mengubah warna.',
    en: 'Fullscreen 1:1 physical pixel size: no CSS transform or zoom alters colours.',
  },
  screenEscAlways: {
    id: 'Esc selalu keluar dari tes layar, kapan pun.',
    en: 'Esc always exits the screen test, at any time.',
  },
  screenStart: { id: 'Mulai tes layar', en: 'Start screen test' },
  screenExit: { id: 'Keluar (Esc)', en: 'Exit (Esc)' },
  screenNotDesktop: {
    id: 'Tes layar hanya tersedia di aplikasi desktop',
    en: 'The screen test is only available in the desktop app',
  },
  screenPreparing: { id: 'Menyiapkan tes layar…', en: 'Preparing the screen test…' },
  screenPrepareError: { id: 'Gagal menyiapkan tes layar', en: 'Failed to prepare the screen test' },
  screenFullscreenError: { id: 'Gagal masuk layar penuh', en: 'Failed to enter fullscreen' },
  screenPatternHint: { id: '←/→ ganti pola · Esc keluar', en: '←/→ change pattern · Esc exits' },
  screenNext: { id: 'Pola berikutnya', en: 'Next pattern' },
  screenDoneTitle: { id: 'Tes layar selesai', en: 'Screen test complete' },
  screenDoneBody: {
    id: 'Semua pola sudah ditampilkan di monitor pilihan. Periksa layar dari dekat untuk bercak, garis, atau kebocoran cahaya sebelum menutup.',
    en: 'All patterns have been shown on the selected monitor. Inspect the screen closely for spots, lines, or backlight bleed before closing.',
  },
  screenDoneAgain: { id: 'Ulangi tes', en: 'Run the test again' },
  screenDoneBack: { id: 'Kembali ke dasbor', en: 'Back to dashboard' },
} as const satisfies Record<string, TextPair>;

export type TextKey = keyof typeof STRINGS;

export function t(locale: Locale, key: TextKey): string {
  const pair: TextPair = STRINGS[key];
  return locale === 'id' ? pair.id : pair.en;
}

/** Pilih teks dua bahasa dari aturan (bentuk `{ id, en }`). */
export function pickText(locale: Locale, text: TextPair): string {
  return locale === 'id' ? text.id : text.en;
}

/** Bahasa baku B6: ikut bahasa OS, cadangan Inggris. */
export function detectLocale(language: string | undefined): Locale {
  if (typeof language === 'string' && language.toLowerCase().startsWith('id')) {
    return 'id';
  }
  return 'en';
}
