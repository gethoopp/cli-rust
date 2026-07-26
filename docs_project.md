# Dokumentasi Proyek: Quraan CLI

Quraan CLI adalah aplikasi komprehensif berbasis **Rust** untuk membaca Al-Quran dengan mengambil data dari [alquran.cloud API](https://alquran.cloud/). Aplikasi ini dirancang sangat fleksibel dan dapat dijalankan dalam beberapa mode penggunaan: *Command Line Interface (CLI)*, *Terminal User Interface (TUI)*, *Web Server*, dan sebagai *Library Native* yang terhubung menggunakan *Foreign Function Interface (FFI)*.

---

## 🚀 Fitur Utama

1. **CLI Mode**: Memungkinkan pengguna untuk melihat langsung surah dan ayat secara langsung melalui parameter argumen terminal.
2. **TUI Mode**: Antarmuka interaktif yang berjalan di dalam terminal (seperti aplikasi GUI mini di terminal) menggunakan framework `ratatui`.
3. **Web Server Mode**: Sisi server web yang dibangung menggunakan framework **Axum** dan integrasi Server-Side Rendering / Client Rendering menggunakan **Leptos**.
4. **Native Library / FFI Modul**: Inti logic program (Quran Service) dapat dikonversi ke dinamic library (`.so`, `.dylib`, `.dll`) yang kemudian dapat diintegrasikan dengan mulus ke dalam aplikasi Dart/Flutter di berbagai OS mobile dan desktop.

---

## 🏗️ Struktur Proyek

Kode sumber aplikasi diletakkan di dalam `src/` dengan pembagian modul sebagai berikut:

```text
src/
├── api/             # (Optional/Web) Handling endpoint/routing 
├── command/         # Implementasi pendukung logic dari command terminal
├── compound/        # Spesifik diletakkan di luar FFI/CLI, berfungsi untuk komponen Leptos UI
├── models/          # Struktur tipe data model untuk Serialisasi data dari JSON API alquran.cloud
├── quraan/          # Logic utama pengambilan data (QuranService) ke API eksternal
├── tui/             # Implementasi UI interaktif untuk mode Terminal (Ratatui, Crossterm)
├── ffi.rs           # Interface export (C-binding) untuk fitur memori FFI (contohnya Flutter)
├── lib.rs           # Main entry untuk library crate
├── main.rs          # Main entry (Binary `quraan-cli`) untuk menangani CLI dan TUI
└── server.rs        # Main entry (Binary `quraan-server`) untuk menangani target Web Framework Server
```

---

## 📦 Cargo Features

Proyek ini telah dikonfigurasi pada `Cargo.toml` menggunakan custom features untuk mempercepat dan memisahkan kompilasi dependensi sesuai kebutuhan mode.

- **`cli`**: Fitur ini mengaktifkan library seperti `clap`, `ratatui`, `crossterm`, `strum`. Cocok untuk versi eksekusi CLI/TUI.
- **`web`**: Fitur ini mengaktifkan dependensi spesifik Web seperti `leptos`, `axum`, `tower-http`. Digunakan saat menjalankan target `server.rs`.

---

## 💻 Cara Install & Menggunakan

### 1. Menjalankan Aplikasi CLI & TUI
Untuk meng-install ke sistem secara global melalui lokal direktori:

```bash
cargo install --path . --features cli
```

**Menjalankan Mode TUI (Rekomendasi)**
Memberikan tampilan window dengan sistem navigasi.
```bash
quraan tui
```
*Kontrol/Navigasi*: 
* `↑ / ↓`: Berpindah opsi.
* `+ / -`: Mengurangi dan Menambah Angka Surah/Ayah.
* `ENTER`: Menampilkan teks.
* `ESC` atau `q`: Mengulang state / Keluar Aplikasi.

**Menjalankan Mode CLI**
```bash
# Menampilkan full 1 Surah
quraan surah <nomor_surah>
# Contoh: quraan surah 1

# Menampilkan 1 Ayat Spesifik
quraan ayah <nomor_surah> <nomor_ayat>
# Contoh: quraan ayah 1 1
```

### 2. Menjalankan Web Server
Gunakan perintah arg binary dan penanda feature `web`:

```bash
cargo run --bin quraan-server --features web
```
Server akan mengikat alamat lokal dan berjalan pada `http://127.0.0.1:3000`.

### 3. Integrasi Flutter / FFI Native System
Digunakan ketika ingin memakai API di bahasa lain (contoh: Dart/Flutter). Crate harus dikompilasi murni dengan release flag standart:

```bash
cargo build --release
```
**Library Output**:
- **macOS / iOS:** `target/release/libquraan_cli.dylib`
- **Linux / Android:** `target/release/libquraan_cli.so`
- **Windows:** `target/release/quraan_cli.dll`

**Fungsi FFI yang Tersedia (`ffi.rs`)**:
- `quran_init() -> Pointer` : Menginisialisasi Quran Service.
- `get_surah(ptr, surah_num) -> Pointer<Utf8>` : Mengambil Surah.
- `get_ayah(ptr, surah_num, ayah_num) -> Pointer<Utf8>` : Mengambil Ayat.
- `c_string_free(ptr)` : Membersihkan memory string C.
- `quran_free(ptr)` : Membersihkan pointer / class service dari RAM (Mencegah Memory Leak).
