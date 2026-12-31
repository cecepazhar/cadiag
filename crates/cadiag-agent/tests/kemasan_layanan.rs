//! Uji statis berkas paket service agen (Windows Service dan systemd).
//!
//! Berkas di `packaging/` adalah skrip untuk pemilik; uji ini tidak memasang
//! service apa pun. Validasi PowerShell AST dan `bash -n` dijalankan manual
//! pada bukti; uji ini memastikan struktur, hardening, dan tidak adanya jalur
//! atau data pemilik di berkas publik.

use std::fs;
use std::path::PathBuf;

fn baca(relatif: &str) -> String {
    let jalur = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("packaging")
        .join(relatif);
    match fs::read_to_string(&jalur) {
        Ok(t) => t,
        Err(e) => panic!("gagal membaca {}: {e}", jalur.display()),
    }
}

fn tanpa_komentar(teks: &str) -> String {
    let mut hasil = String::with_capacity(teks.len());
    let mut sisa = teks;
    while let Some(pos) = sisa.find("<!--") {
        if let Some(sebelum) = sisa.get(..pos) {
            hasil.push_str(sebelum);
        }
        match sisa.get(pos..).and_then(|s| s.find("-->")) {
            Some(akhir) => match sisa.get(pos + akhir + 3..) {
                Some(sesudah) => sisa = sesudah,
                None => return hasil,
            },
            None => return hasil,
        }
    }
    hasil.push_str(sisa);
    hasil
}

#[test]
fn skrip_windows_valid_dan_hak_minimum() {
    let install = baca("windows/install-service.ps1");
    let uninstall = baca("windows/uninstall-service.ps1");
    for (nama, teks) in [("install", &install), ("uninstall", &uninstall)] {
        assert!(
            !teks.contains("Read-Host"),
            "{nama}: tidak boleh interaktif"
        );
        assert!(
            teks.contains("IsInRole") && teks.contains("Administrator"),
            "{nama}: harus memeriksa hak administrator"
        );
        assert!(
            teks.contains("exit 0"),
            "{nama}: harus keluar 0 saat berhasil"
        );
    }
    for wajib in [
        "CADiagAgent",
        "New-Service",
        "NT AUTHORITY\\LocalService",
        "icacls.exe",
        "S-1-5-32-544",
        "S-1-5-19",
        "agent run",
        "sc.exe config",
        "sc.exe failure",
        "Start-Service",
    ] {
        assert!(install.contains(wajib), "install-service.ps1 tanpa {wajib}");
    }
    assert!(uninstall.contains("Stop-Service"));
    assert!(uninstall.contains("sc.exe delete"));
    assert!(uninstall.contains("RemoveData"));
    // Kurung kurawal seimbang (penjaga kasar sebelum parse PowerShell AST).
    for (nama, teks) in [("install", &install), ("uninstall", &uninstall)] {
        let buka = teks.chars().filter(|c| *c == '{').count();
        let tutup = teks.chars().filter(|c| *c == '}').count();
        assert_eq!(buka, tutup, "{nama}: kurung kurawal tidak seimbang");
    }
}

#[test]
fn unit_systemd_memuat_hardening_hak_minimum() {
    let unit = baca("linux/cadiag-agent.service");
    let mut peta: Vec<(String, String)> = Vec::new();
    let mut bagian = String::new();
    for baris in unit.lines() {
        let t = baris.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') {
            bagian = t.to_string();
            continue;
        }
        if let Some((kunci, nilai)) = t.split_once('=') {
            peta.push((format!("{bagian}:{kunci}"), nilai.trim().to_string()));
        }
    }
    let cari = |kunci: &str| -> Option<&str> {
        peta.iter()
            .find(|(k, _)| k == kunci)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(
        cari("[Unit]:Description"),
        Some("CADiag agent (read-only hardware diagnostics)")
    );
    assert_eq!(cari("[Service]:Type"), Some("simple"));
    assert_eq!(cari("[Service]:User"), Some("cadiag-agent"));
    assert_eq!(cari("[Service]:Group"), Some("cadiag-agent"));
    assert_eq!(
        cari("[Service]:ExecStart"),
        Some("/usr/bin/cadiag agent run")
    );
    assert_eq!(cari("[Service]:NoNewPrivileges"), Some("yes"));
    assert_eq!(cari("[Service]:CapabilityBoundingSet"), Some(""));
    assert_eq!(cari("[Service]:AmbientCapabilities"), Some(""));
    assert_eq!(cari("[Service]:ProtectSystem"), Some("strict"));
    assert_eq!(cari("[Service]:ProtectHome"), Some("yes"));
    assert_eq!(
        cari("[Service]:ReadWritePaths"),
        Some("/var/lib/cadiag/agent")
    );
    assert_eq!(cari("[Service]:PrivateTmp"), Some("yes"));
    assert_eq!(
        cari("[Service]:RestrictAddressFamilies"),
        Some("AF_INET AF_INET6 AF_UNIX")
    );
    assert_eq!(cari("[Service]:LockPersonality"), Some("yes"));
    assert_eq!(cari("[Service]:SystemCallArchitectures"), Some("native"));
    assert_eq!(cari("[Install]:WantedBy"), Some("multi-user.target"));
    assert!(cari("[Service]:Restart").is_some());
    assert!(unit.contains("UMask=0077"));
}

#[test]
fn skrip_linux_valid_dan_tanpa_prompt() {
    let install = baca("linux/install-service.sh");
    let uninstall = baca("linux/uninstall-service.sh");
    for (nama, teks) in [("install", &install), ("uninstall", &uninstall)] {
        assert!(
            teks.starts_with("#!/usr/bin/env bash"),
            "{nama}: shebang bash wajib"
        );
        assert!(
            teks.contains("set -euo pipefail"),
            "{nama}: mode ketat wajib"
        );
        assert!(!teks.contains("read -r"), "{nama}: tidak boleh interaktif");
        assert!(!teks.contains("curl"), "{nama}: tidak boleh mengunduh");
        assert!(
            teks.contains("id -u") && teks.contains("root"),
            "{nama}: harus memeriksa root"
        );
    }
    for wajib in [
        "useradd --system",
        "cadiag-agent.service",
        "install -d",
        "chmod 0600",
        "systemctl enable --now cadiag-agent.service",
        "/ver/lib/cadiag/agent",
    ] {
        if wajib == "/ver/lib/cadiag/agent" {
            assert!(install.contains("/var/lib/cadiag/agent"), "data dir salah");
        } else {
            assert!(install.contains(wajib), "install-service.sh tanpa {wajib}");
        }
    }
    assert!(uninstall.contains("systemctl disable --now cadiag-agent.service"));
    assert!(uninstall.contains("--purge"));
}

#[test]
fn definisi_msi_agen_senyap_dan_hak_minimum() {
    let wxs = baca("windows/cadiag-agent.wxs");
    let skrip = baca("windows/build-msi.ps1");
    for wajib in [
        "InstallScope=\"perMachine\"",
        "Platform=\"x64\"",
        "Name=\"CADiagAgent\"",
        "Arguments=\"agent run\"",
        "Type=\"ownProcess\"",
        "Start=\"auto\"",
        "Account=\"LocalService\"",
        "Start=\"install\"",
        "Stop=\"both\"",
        "Remove=\"uninstall\"",
        "Name=\"cadiag.exe\"",
        "Source=\"$(var.CadiagExe)\"",
        "Administrators",
        "LocalService",
        "GenericAll=\"yes\"",
        "CommonAppDataFolder",
        "AgentDataFolder",
        "<!--",
        "-->",
    ] {
        assert!(wxs.contains(wajib), "cadiag-agent.wxs tanpa {wajib}");
    }
    for terlarang in [
        "WinRing0",
        "driver",
        "Unsafe",
        "unsafe",
        "CustomAction",
        "msiexec",
    ] {
        assert!(
            !tanpa_komentar(&wxs).contains(terlarang),
            "cadiag-agent.wxs tidak boleh memuat {terlarang}"
        );
    }
    for wajib in [
        "candle.exe",
        "light.exe",
        "WixUtilExtension",
        "-arch x64",
        "cadiag-agent-0.1.0-x64.msi",
        "msiexec",
        "/qn",
    ] {
        assert!(skrip.contains(wajib), "build-msi.ps1 tanpa {wajib}");
    }
    assert!(
        !skrip.contains("Start-Process")
            && !skrip.contains("& msiexec")
            && !skrip.contains("Invoke-Expression"),
        "build-msi.ps1 tidak boleh menjalankan pemasangan"
    );
    assert!(
        !skrip.contains("Invoke-WebRequest") && !skrip.contains("curl"),
        "build-msi.ps1 tidak boleh mengunduh WiX"
    );
}

#[test]
fn berkas_paket_tanpa_jalur_atau_identitas_pemilik() {
    for nama in [
        "README.md",
        "windows/install-service.ps1",
        "windows/uninstall-service.ps1",
        "windows/cadiag-agent.wxs",
        "windows/build-msi.ps1",
        "linux/cadiag-agent.service",
        "linux/install-service.sh",
        "linux/uninstall-service.sh",
    ] {
        let teks = baca(nama);
        let terlarang = [
            ["C:", "Users"].concat(),
            ["C:", "Product"].concat(),
            ["C:", "Notes"].concat(),
            "/home/".to_string(),
        ];
        for path in &terlarang {
            assert!(
                !teks.contains(path),
                "{nama} memuat jalur pemilik atau kata terlarang: {path}"
            );
        }
    }
}
