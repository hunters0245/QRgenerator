
use qrcode::QrCode;
use image::Luma;
use std::io;

fn input(pesan: &str) -> String {
    let mut data = String::new();

    println!("{}", pesan);

    io::stdin()
        .read_line(&mut data)
        .expect("Gagal membaca input");

    data.trim().to_string()
}

fn buat_qr(teks: &str, nama_file: &str) {
    match QrCode::new(teks.as_bytes()) {
        Ok(qr) => {
            let gambar = qr
                .render::<Luma<u8>>()
                .min_dimensions(300, 300)
                .build();

            match gambar.save(nama_file) {
                Ok(_) => {
                    println!("\nQR Code berhasil dibuat!");
                    println!("Lokasi file: {}", nama_file);
                }
                Err(error) => {
                    println!("Gagal menyimpan gambar: {}", error);
                }
            }
        }

        Err(error) => {
            println!("Gagal membuat QR Code: {}", error);
        }
    }
}

fn main() {
    println!("================================");
    println!("       QRFORGE GENERATOR");
    println!("================================");

    loop {
        println!("\nMENU UTAMA");
        println!("1. Buat QR Code");
        println!("2. Keluar");

        let pilihan = input("\nPilih menu:");

        match pilihan.as_str() {
            "1" => {
                let teks = input("\nMasukkan teks atau URL:");

                if teks.is_empty() {
                    println!("Teks tidak boleh kosong!");
                    continue;
                }

                let nama = input("Masukkan nama file (tanpa .png):");

                if nama.is_empty() {
                    println!("Nama file tidak boleh kosong!");
                    continue;
                }

                let nama_file = format!("{}.png", nama);

                buat_qr(&teks, &nama_file);
            }

            "2" => {
                println!("\nTerima kasih telah menggunakan QRForge!");
                break;
            }

            _ => {
                println!("Pilihan tidak valid!");
            }
        }
    }
}
