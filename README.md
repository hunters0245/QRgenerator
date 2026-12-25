# QRForge — QR Code Generator

<p align="center">
  <b>A Simple QR Code Generator Built with Rust</b>
</p>

QRForge is a simple command-line application built with **Rust** that allows users to generate QR Code images from text or URLs and save them in PNG format.

This project is designed for beginners who want to learn Rust programming while building a useful application.

## ✨ Features

- Generate QR Codes from text.
- Generate QR Codes from website URLs.
- Export QR Codes as PNG images.
- Customize output file names.
- Generate multiple QR Codes.
- Simple and interactive CLI interface.

## 🛠️ Built With

- [Rust](https://www.rust-lang.org/) — Programming language.
- [Cargo](https://doc.rust-lang.org/cargo/) — Rust package manager.
- [qrcode](https://crates.io/crates/qrcode) — QR Code generation library.
- [image](https://crates.io/crates/image) — Image processing and PNG export.

## 📁 Project Structure

```text
qrforge/
│
├── src/
│   └── main.rs
│
├── Cargo.toml
├── Cargo.lock
├── README.md
└── .gitignore
```

## ⚙️ Installation

### 1. Install Rust

Download Rust from:

https://www.rust-lang.org/tools/install

### 2. Clone Repository

```bash
git clone https://github.com/USERNAME/qrforge.git
```

### 3. Enter Project Directory

```bash
cd qrforge
```

### 4. Build Project

```bash
cargo build
```

### 5. Run Application

```bash
cargo run
```

## 💻 Example Usage

```text
================================
       QRFORGE GENERATOR
================================

MENU UTAMA
1. Buat QR Code
2. Keluar

Pilih menu: 1

Masukkan teks atau URL:
https://github.com

Masukkan nama file:
github

QR Code berhasil dibuat!
Lokasi file: github.png
```

## 🖼️ Output

Generated QR Code images are saved in PNG format in the project directory.

Example:

```text
github.png
website.png
my_qrcode.png
```

## 📚 Learning Objectives

This project helps beginners understand:

- Rust variables and data types.
- Functions and modular programming.
- User input with `std::io`.
- Conditional statements and loops.
- Error handling with `Result` and `match`.
- Using external Rust crates.
- Generating and saving image files.

## 🚀 Future Improvements

- [ ] WiFi QR Code Generator.
- [ ] WhatsApp QR Code Generator.
- [ ] Email QR Code Generator.
- [ ] Custom QR Code colors.
- [ ] Add logo to QR Code.
- [ ] Batch QR Code generation.
- [ ] Modern GUI interface.

## 👨‍💻 Author

**Iki Kahfi**

GitHub: https://github.com/hunters0245

## 📄 License

This project is available for educational and personal learning purposes.
