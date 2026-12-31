//! Deteksi hak administrator di Windows lewat token proses.
//!
//! Satu-satunya `unsafe` di crate ini: `OpenProcessToken`,
//! `GetTokenInformation`, dan `CloseHandle`. Semua baca saja; tidak ada tulis
//! ke apa pun.

use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

type Handle = *mut c_void;

/// `TOKEN_QUERY` dari `winnt.h`.
const TOKEN_QUERY: u32 = 0x0008;
/// `TokenElevation` dari `winnt.h`: `TOKEN_ELEVATION { TokenIsElevated: u32 }`.
const TOKEN_ELEVATION: u32 = 20;

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi advapi32 (securitybaseapi.h);
// panggilannya ada di pembungkus kecil berkomentar SAFETY dan diuji.
#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(proses: Handle, akses: u32, token: *mut Handle) -> i32;
    fn GetTokenInformation(
        token: Handle,
        kelas: u32,
        info: *mut c_void,
        panjang: u32,
        kembali: *mut u32,
    ) -> i32;
}

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi kernel32 (processthreadsapi.h);
// hanya membaca pseudo-handle proses sendiri dan menutup handle.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn CloseHandle(h: Handle) -> i32;
}

/// Benar bila token proses ini `TokenIsElevated` bernilai bukan nol.
///
/// Gagal membuka atau membaca token dianggap bukan administrator.
pub fn adalah_admin() -> bool {
    let mut token: Handle = ptr::null_mut();
    // SAFETY: GetCurrentProcess mengembalikan pseudo-handle proses sendiri yang
    // tidak perlu ditutup. `token` menunjuk variabel milik kita; OpenProcessToken
    // menulis satu HANDLE ke sana atau gagal. TOKEN_QUERY hanya meminta baca.
    let dibuka = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if dibuka == 0 || token.is_null() {
        return false;
    }

    let mut naik: u32 = 0;
    let mut kembali: u32 = 0;
    // SAFETY: `token` baru dibuka dengan TOKEN_QUERY dan belum ditutup. `naik`
    // adalah DWORD milik kita yang ukurannya diberikan dengan benar;
    // GetTokenInformation hanya menulis paling banyak 4 bita ke sana dan jumlah
    // bita yang ditulis ke `kembali`.
    let dibaca = unsafe {
        GetTokenInformation(
            token,
            TOKEN_ELEVATION,
            (&raw mut naik).cast::<c_void>(),
            size_of::<u32>() as u32,
            &mut kembali,
        )
    };

    // SAFETY: `token` masih handle sah dari OpenProcessToken dan hanya ditutup
    // sekali di sini, pada semua jalur setelah dibuka.
    unsafe {
        CloseHandle(token);
    }

    dibaca != 0 && naik != 0
}

#[cfg(test)]
mod tests {
    #[test]
    fn pemanggilan_admin_stabil_tanpa_panic() {
        let pertama = super::adalah_admin();
        let kedua = super::adalah_admin();
        assert_eq!(pertama, kedua, "dua panggilan harus memberi jawaban sama");
    }
}
