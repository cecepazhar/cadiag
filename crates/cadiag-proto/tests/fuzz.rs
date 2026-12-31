//! Fuzz singkat deterministik: input acak dan mutasi bingkai sah tidak boleh
//! membuat pengurai panik. Tidak memakai dependensi baru.

use std::error::Error;

use cadiag_proto::{IdPesan, IsiPesan, Perintah, Pesan};

type Hasil = Result<(), Box<dyn Error>>;

struct Acak(u64);

impl Acak {
    fn baru(benih: u64) -> Self {
        Self(benih)
    }

    fn berikut(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn sampai(&mut self, batas: usize) -> usize {
        if batas == 0 {
            return 0;
        }
        usize::try_from(self.berikut() % u64::try_from(batas).unwrap_or(1)).unwrap_or(0)
    }

    fn bita(&mut self) -> u8 {
        u8::try_from(self.berikut() & 0xFF).unwrap_or(0)
    }
}

#[test]
fn fuzz_singkat_tanpa_panic() -> Hasil {
    let mut acak = Acak::baru(0x0CAD_1A6D_0350_0035);

    // 4.000 masukan bita acak untuk pembaca bingkai dan pembaca JSON.
    for _ in 0..4_000 {
        let panjang = acak.sampai(600);
        let mut data = Vec::with_capacity(panjang);
        for _ in 0..panjang {
            data.push(acak.bita());
        }
        let _ = Pesan::dari_bingkai(&data);
        let teks = String::from_utf8_lossy(&data);
        let _ = Pesan::dari_json(&teks);
    }

    // Mutasi bingkai yang sah: balik bita, potong, ubah kepala, sambung data.
    let sah = Pesan::new(
        IdPesan::new("fuzz-001")?,
        IsiPesan::Perintah(Perintah::SetInterval { detik: 60 }),
    )
    .ke_bingkai()?;
    let json_sah = r#"{"protocol":1,"id":"fuzz-001","message":{"type":"command","command":"SetInterval","seconds":60}}"#.to_string();
    for kasus in 0..3_000 {
        let mut data = sah.clone();
        match kasus % 5 {
            0 => {
                let posisi = acak.sampai(data.len());
                if let Some(bit) = data.get_mut(posisi) {
                    *bit ^= acak.bita();
                }
            }
            1 => {
                let potong = acak.sampai(data.len());
                let baru = match data.get(..potong) {
                    Some(potongan) => potongan.to_vec(),
                    None => Vec::new(),
                };
                data = baru;
            }
            2 => {
                for _ in 0..acak.sampai(8) {
                    data.push(acak.bita());
                }
            }
            3 => {
                let posisi = acak.sampai(data.len());
                if let Some(bit) = data.get_mut(posisi) {
                    *bit = acak.bita();
                }
                let potong = acak.sampai(16);
                match data.len().checked_sub(potong) {
                    Some(panjang) => {
                        let baru = match data.get(..panjang) {
                            Some(potongan) => potongan.to_vec(),
                            None => Vec::new(),
                        };
                        data = baru;
                    }
                    None => data.clear(),
                }
            }
            _ => {
                for posisi in [0_usize, 1, 4, 5, 6, 9] {
                    if let Some(bit) = data.get_mut(posisi) {
                        *bit = acak.bita();
                    }
                }
            }
        }
        let _ = Pesan::dari_bingkai(&data);
    }

    // Mutasi teks JSON yang sah dengan potongan acak.
    for _ in 0..2_000 {
        let mut teks = json_sah.clone();
        let posisi = acak.sampai(teks.len());
        match teks.get(..posisi) {
            Some(awal) => teks = awal.to_string(),
            None => teks.clear(),
        }
        for _ in 0..acak.sampai(24) {
            let karakter = match acak.sampai(8) {
                0 => '{',
                1 => '}',
                2 => '"',
                3 => '\\',
                4 => ',',
                5 => ':',
                6 => '1',
                _ => 'a',
            };
            teks.push(karakter);
        }
        let _ = Pesan::dari_json(&teks);
    }

    println!("fuzz singkat: 4000 bita acak, 3000 mutasi bingkai, 2000 mutasi JSON");
    Ok(())
}
