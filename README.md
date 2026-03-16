# Quraan CLI

CLI reader untuk Al-Quran menggunakan API [alquran.cloud](https://alquran.cloud/api).

## Cara Install

```bash
cargo install --path .
```

## UI dan Cara Kerja

Quraan CLI memiliki dua mode interface:

### 1. CLI Mode (Command Line Interface)

Interface berbasis terminal untuk melihat surah dan ayat Al-Quran.

### 2. TUI Mode (Terminal User Interface)

Interface interaktif berbasis terminal dengan UI yang lebih menarik menggunakan library [ratatui](https://ratatui.rs/).

## Cara Penggunaan

### Mode TUI (Rekomendasi)
```bash
quraan tui
```

**Kontrol:**
- `↑` / `↓` : Navigasi antara input Surah dan Ayah
- `+` : Tambah nomor
- `-` : Kurangi nomor
- `ENTER` : Tampilkan ayat
- `ESC` : Kembali ke menu input
- `q` : Keluar dari aplikasi

### Mode CLI

### Lihat Semua Ayat dalam Surah
```bash
quraan surah <nomor_surah>
# contoh
quraan surah 1
```

### Lihat Ayat Spesifik
```bash
quraan ayah <nomor_surah> <nomor_ayat>
# contoh
quraan ayah 1 1
```

## Penjelasan Kode

### Struktur Project

```
src/
├── main.rs              # Entry point CLI
├── models/
│   └── surah_models.rs  # Struct untuk response API
├── quraan/
│   └── surah.rs         # Implementasi service API
└── tui/
    └── mod.rs           # TUI (Terminal UI) implementation
```

---

### 1. main.rs - Entry Point

```rust
mod models;
mod quraan;
```

**Penjelasan:** Declares module yang digunakan. Rust perlu Tau bahwa kita punya submodule `models` dan `quraan`.

```rust
use clap::{Parser, Subcommand};
use quraan::surah::QuranService;
```

**Penjelasan:** 
- `clap` adalah library untuk parsing argument CLI
- `Parser` dan `Subcommand` adalah trait/struct dari clap untuk membuat CLI
- `QuranService` adalah struct yang kita buat untuk mengambil data dari API

```rust
#[derive(Parser)]
#[command(name = "quraan")]
#[command(about = "Quran CLI reader")]
struct CliCommand {
    #[command(subcommand)]
    command: Commands,
}
```

**Penjelasan:**
- `#[derive(Parser)]` - Auto-generate kode untuk parsing argument dari CLI
- `#[command(subcommand)]` - Indicates ini adalah subcommand (seperti `git status`)

```rust
#[derive(Subcommand)]
enum Commands {
    Surah { number: u32 },
    Ayah { surah: u32, ayah: u32 },
    Search { keyword: String }
}
```

**Penjelasan:**
- Defines perintah CLI yang tersedia
- Setiap variant adalah subcommand dengan argumennya

```rust
#[tokio::main]
async fn main() {
    let cli: CliCommand = CliCommand::parse();
    let service = QuranService::new();

    match cli.command {
        Commands::Surah { number } => {
            match service.get_surah(number).await { ... }
        }
        ...
    }
}
```

**Penjelasan:**
- `#[tokio::main]` - Macro untuk async main function (membutuhkan `tokio` crate)
- `.await` - Menunggu response dari API tanpa blocking thread

---

### 2. models/surah_models.rs - Data Structures

```rust
use serde::Deserialize;
```

**Penjelasan:** `serde` adalah library untuk serialization/deserialization. `Deserialize` trait memungkinkan kita parse JSON ke Rust struct.

```rust
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurahData {
    pub number: u32,
    pub name: String,
    pub english_name: String,
    #[serde(rename = "numberOfAyahs")]
    pub number_of_ayahs: u32,
    pub ayahs: Vec<AyahInSurah>,
}
```

**Penjelasan:**
- `#[derive(Debug, Deserialize)]` - Auto derive trait untuk debugging dan parsing JSON
- `#[serde(rename_all = "camelCase")]` - Converts camelCase JSON ke snake_case di Rust
- `#[serde(rename = "numberOfAyahs")]` - Mapping field name yang berbeda di JSON

```rust
pub struct QuranService {
    pub base_url: String,
}
```

**Penjelasan:** Simple struct untuk menyimpan konfigurasi API URL.

---

### 3. quraan/surah.rs - API Service

```rust
pub use crate::models::surah_models::QuranService;
```

**Penjelasan:** Re-export QuranService agar bisa di-import dari `quraan` module.

```rust
impl QuranService {
    pub fn new() -> Self {
        Self {
            base_url: "https://api.alquran.cloud/v1".to_string(),
        }
    }

    pub async fn get_surah(&self, surah: u32) -> Result<SurahResponse, reqwest::Error> {
        let url = format!("{}/surah/{}", self.base_url, surah);
        let response = reqwest::get(&url).await?.json::<SurahResponse>().await?;
        Ok(response)
    }
}
```

**Penjelasan:**
- `impl QuranService` - Implementasi method untuk struct QuranService
- `&self` - Method borrow self, tidak mengambil ownership
- `async fn` - Async function yang return Future
- `Result<T, E>` - Rust's way untuk error handling (Ok or Err)
- `reqwest::get(&url)` - HTTP GET request
- `.await?` - Wait untuk response, ? operator untuk propagate error

---

## Dependencies (Cargo.toml)

```toml
clap = { version = "4", features = ["derive"] }  # CLI parsing
serde = { version = "1", features = ["derive"] }  # JSON parsing
serde_json = "1"                                  # JSON handling
reqwest = { version = "0.11", features = ["json"] }  # HTTP client
tokio = { version = "1", features = ["full"] }   # Async runtime
anyhow = "1"                                     # Error handling
ratatui = "0.30"                                 # Terminal UI
crossterm = "0.29"                               # Terminal handling
```

---

## Konsep Rust yang Dipakai

1. **Module System** - `mod` dan `use` untuk organize code
2. **Struct & Impl** - Object-oriented pattern di Rust
3. **Async/Await** - Untuk I/O operations tanpa blocking
4. **Error Handling** - `Result<T, E>` dan `?` operator
5. **Derive Macros** - Auto-generate trait implementations
6. **Serde** - JSON serialization/deserialization dengan `#[derive(Deserialize)]`
