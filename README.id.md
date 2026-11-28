<div align="center">

# 【 Baru 】

[![English](https://img.shields.io/badge/ENG-English-555555?style=for-the-badge)](README.md)
[![Bahasa Indonesia](https://img.shields.io/badge/IDN-Bahasa_Indonesia-2379F4?style=for-the-badge)](README.id.md)

[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Slint](https://img.shields.io/badge/Slint-2379F4?style=flat-square&logo=slint&logoColor=white)](https://slint.dev/)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue?style=flat-square)](LICENSE)

**Tugas, catatan, rencana, dan semua hal yang katanya "ah inget inimah".**

</div>

> [!WARNING]
> Baru masih dalam pengembangan dan lagi pindah dari Qt/QML ke Rust + Slint. Masih ada yang bolong, makanya jan tanya "kok error sih?".
> 
> dan Not to be confused "Baru" sebagai app dan Baru sebagai kata dari indonesia aowkaokwokaoak

## Ini apaan?

Baru itu aplikasi produktivitas desktop open-source buatan gweh: satu tempat buat urusan sehari-hari, yang bisa diatur sesuka loe. Bukan buat gantiin semua aplikasi lu, cuma biar urusannya ga terlalu berceceran kek sampah.

Ini juga cara gwe belajar bikin aplikasi desktop native, arsitektur modular, dan integrasi desktop pakai Rust. Ngandelin ingatan itu ga worth it coy

Namanya aja dari kata "baru", artinya ya baru lah. Awal yang fresh dengan banyak ruang buat berkembang, sama kayak gweh sebagai developer pemula: selalu ada yang bisa dipelajari dan dibikin lebih bagus. (aseekkk😹😹)

## Rencananya

Ga nentu semuanya udah ada. Checkbox baru dichecklist kalau barangnya dah jadi (keknya </3).

- **Tugas:** bikin, edit, selesaiin, dan rapiin tugas, lengkap dengan prioritas dan status. Mungkin juga deadline dan kategori.
- **Catatan:** quick capture, catatan per tanggal, dan akses gampang ke catatan yang sering dipakai.
- **Rencana harian:** ringkasan buat bantu milih mau ngerjain apa dulu.
- **Timer dan reminder:** sesi kerja, pengingat terjadwal, notifikasi desktop.
- **Data lokal:** penyimpanan yang reliable, plus export, import, dan backup. Database-nya belum dipilih.
- **Floating clock:** jam sampai detik, dengan format waktu, font, warna, ukuran, opacity, dan posisi yang bisa diatur.
- **Sticky notes dan pinned tasks:** window kecil melayang buat nulis atau ngintip tugas sambil kerja.
- **Widget:** bisa digeser, diubah ukuran dan tampilannya, dan inget posisi terakhirnya.

**Fitur AI opsional (mungkin nanti):** provider bisa dipilih dengan API key sendiri, input dan balasan suara, terus bantuan buat PDF atau dokumen teks. Tetap opsional, dan soal biaya, privasi, dan data lu dikirim ke mana harus dijelasin dengan jelas. Keknya zaman sekarang to-do app udah ga boleh jadi to-do app doang.

## Tech stack

| Teknologi | Dipakai buat |
|:--|:--|
| Rust | Logic aplikasi |
| Slint | UI |
| Cargo | Dependency dan build |
| Nix | Dev environment yang reproducible |

Library lain bakal ditulis kalau udah beneran dipakai. Stack-nya juga masih bisa berubah.

## Arsitektur

Ini rencana struktur Cargo workspacenya. Bisa aje berubah seiring kodenya berkembang

```text
Baru/
├── apps/
│   └── desktop/                 # Entry point aplikasi
├── crates/
│   ├── baru-domain/             # Entity inti dan business rules
│   ├── baru-application/        # Service dan use case
│   ├── baru-infrastructure/     # Penyimpanan dan layanan eksternal
│   ├── baru-platform/           # Integrasi OS
│   └── baru-ui/                 # UI Slint
├── assets/                      # fonts, icons, images
├── docs/                        # architecture, development, decisions
├── Cargo.toml
├── Cargo.lock
├── shell.nix
└── README.md
```

Aturan mainnya:

- Tiap crate punya tugas yang jelas.
- Logic inti ga perlu tau Slint itu ada.
- Kode khusus OS ditaruh di balik interface yang jelas.
- Fitur baru harus gampang ditambahin.
- Yang praktis menang. Ga usah bikin abstraksi cuma biar keliatan pinter.

Penyimpanannya harus bisa nampung tugas, catatan, preferensi, reminder, dan pengaturan widget.

## Roadmap

Ini bukan deadline. Fasenya bisa aja tumpang tindih atau tuker urutan. Scope creep bukan fitur, walaupun daftar ini kadang ga setuju.

### 1. Fondasi
- [ ] Selesaiin migrasi ke Rust + Slint
- [ ] Setup Cargo workspace
- [ ] Munculin window Slint pertama
- [ ] Komponen reusable dan konvensi desain
- [ ] Tentuin batas domain dan application
- [ ] Dev environment Nix
- [ ] Dokumentasiin arsitektur dan keputusan

### 2. Desain dan UI utama
- [ ] Warna, tipografi, spacing, tema
- [ ] Komponen UI reusable
- [ ] Layout utama
- [ ] Sidebar dan routing halaman
- [ ] Dashboard
- [ ] Coba animasi dan kustomisasi UI

### 3. Kebutuhan sehari-hari
- [ ] Manajemen tugas
- [ ] Catatan dan quick capture
- [ ] Rencana harian dan pengelompokan tugas
- [ ] Timer dan reminder
- [ ] Penyimpanan lokal yang reliable

### 4. Integrasi desktop
- [ ] Fondasi floating window
- [ ] Floating clock yang bisa dikustom
- [ ] Pinned notes dan sticky notes
- [ ] Pinned tasks dan quick action
- [ ] System tray
- [ ] Notifikasi native
- [ ] Cek kompatibilitas KDE Plasma
- [ ] Simpan posisi dan preferensi widget

### 5. Workflow harian yang lebih enak
- [ ] Ringkasan harian dan tugas yang lebih bagus
- [ ] Kustomisasi lebih banyak
- [ ] Reminder saat startup dan session persistence
- [ ] Backup, import, export
- [ ] Dukungan desktop environment yang lebih baik

### 6. Bonus
- [ ] Provider AI yang bisa dikonfigurasi
- [ ] Interaksi suara
- [ ] Bantuan dokumen
- [ ] Cek privasi, keamanan, dan pemakaian resource
- [ ] Perbaikan berdasarkan feedback

## Jurnal development

Tempat nyatet apa yang berubah dan kenapa, biar gweh di masa depan ga perlu nebak-nebak.

### November 2026: gacor Slint

Awalnya Baru pakai Rust, Qt 6 Quick, QML, dan CXX-Qt. Setelah nyoba opsi lain, gwe pindah ke Slint. Alasannya pengen bikin aplikasi desktop native pakai Rust, UI deklaratif yang lebih fokus, dan kesempatan buat nyusun arsitektur modular.

- Slint gantiin UI Qt/QML, dan CXX-Qt dicoret
- Rust tetap jadi fondasi
- Cargo workspace modular, dengan UI, logic aplikasi, domain, dan kode platform yang dipisah
- Linux dan KDE Plasma jadi prioritas

**Sekarang:** nyusun struktur project baru, setup build Rust + Slint, bikin window pertama, dan nyiapin dasar UI baru.

Catatan lanjutnya berisi **tanggal, milestone, keputusan, kendala dan solusinya, dan langkah berikutnya**. Catatan teknis yang lebih panjang ada di [`docs/development/`](docs/development/) (guess what? kayanya ga bakal gw tulis karena gwe malaz </3).

## Dukungan desktop

> [!IMPORTANT]
> Fokusnya Linux, terutama KDE Plasma di Wayland. Desktop environment dan OS lain tergantung implementasi dan hasil testing.

^^ ^^ ^^ Baca text diatas bangke ^^ ^^ ^^

Floating Widget diusahain tetep jadi tujuan utama *kalau didukung*. Hasilnya tergantung OS, window manager, compositor, dan jenis windownya. Sayangnya di sini ga ada trik kaya `z-index: 999999`, dan perilakunya ga bakal sama persis di semua tempat.

## Cara jalanin

Lu butuh Rust toolchain (termasuk Cargo), Slint, dan Nix buat dev shell yang disediain (Sebenarnya ga perlu nix kalo lu pake Distro lain atau Windows, asal dependensinya pas aje).

```bash
git clone --branch development https://github.com/Aarchfel/Baru.git
cd Baru
nix-shell
cargo check --workspace
cargo run -p baru-desktop
```

> [!NOTE]
> Workspace barunya masih disiapin, jadi langkah-langkah ini bisa berubah.

## Feedback

Baru gwe maintain secara independen. Saran, laporan bug, dan diskusi boleh banget bilang ke gwe. Cek issue yang udah ada sebelum bikin baru. Arsitektur dan scope-nya masih gerak terus.

Ini project buat belajar, tapi gwe pengen hasilnya kepake sama orang selain gweh, bukan cuma jadi repo yang punya README gacor doang (dan yap kayanya repo ini yang bagus cuma READMEnya doang).

## Lisensi

[`Apache License 2.0`](LICENSE).

---

<div align="center">

**【 Do It, Learn It, Try It. 】**

*Desktop lu, workflow lu, list tugas lu yang panjangnya ga ngotak*

Dibuat dari rasa penasaran, frustasi, dan Rust by [**Aarchfel**](https://github.com/Aarchfel), asekkk😋<br>
<sub>Dimulai dari Oktober 2026</sub>

</div>
