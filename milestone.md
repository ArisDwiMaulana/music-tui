# Milestone

### M0: Verifikasi lingkungan
- [x] Jalankan perintah verifikasi di bagian 3.
- [x] Deteksi OS dan tentukan jenis IPC (Unix socket atau named pipe).
- [x] Tes Jamendo (tanpa mencetak id).
- [x] Tes `yt-dlp "ytsearch1:lofi" --flat-playlist --dump-json`.
- [x] Tes `mpv --no-video` pada satu URL.

### M1: Kerangka proyek dan TUI kosong
- [x] `cargo new tui-music`, tambahkan dependensi dengan versi terpin, buat `.gitignore`.
- [x] Setup terminal, panic hook, dan restore terminal.
- [x] Layout tiga area: sidebar playlist, daftar utama, bar now playing.
- [x] Event loop (keyboard + tick).

**Selesai jika:** aplikasi tampil dan keluar dengan `Ctrl+C` tanpa merusak terminal; fmt, clippy, build bersih.

### M2: Pencarian (Jamendo lalu YouTube)
- [ ] `jamendo.rs`: request dan parsing ke `Vec<Track>`.
- [ ] `youtube.rs`: panggil yt-dlp, parsing JSON, bangun URL watch.
- [ ] `search/mod.rs`: fallback chain, timeout, penanganan error.
- [ ] Kolom search di UI dan daftar hasil berlabel sumber.
- [ ] Indikator "mencari..." tanpa membekukan UI.
- [ ] Unit test untuk parsing dan fallback (dengan fixture).

**Selesai jika:** query yang ada di Jamendo menampilkan hasil Jamendo; query yang tidak ada jatuh ke YouTube dan tetap menampilkan hasil; test lolos.

### M3: Pemutaran dasar lewat mpv
- [ ] `player.rs`: jalankan mpv, sambungkan IPC (modul per platform).
- [ ] Perintah play, pause, stop.
- [ ] Enter pada hasil memutar lagu (Jamendo maupun YouTube).
- [ ] mpv berhenti bersih saat keluar dan saat panic.

**Selesai jika:** suara terputar dari kedua sumber, `Space` menjeda dan melanjutkan, tidak ada proses mpv yatim setelah aplikasi keluar.

### M4: Kontrol dan Now Playing
- [ ] Volume, mute, seek.
- [ ] Observasi `time-pos`, `duration`, `pause`.
- [ ] Bar bawah: judul, artis, waktu, progress bar.
- [ ] Tangani event `end-file`.

**Selesai jika:** progress bar bergerak, volume dan seek bekerja, status berubah saat lagu selesai.

### M5: Queue dan auto-next
- [ ] Struktur queue di state, tampilan queue.
- [ ] Tambah dan hapus item queue.
- [ ] Auto-next saat `end-file` dengan alasan selesai normal (bukan error atau dihentikan manual).
- [ ] `n` dan `p` berfungsi.

**Selesai jika:** beberapa lagu diputar berurutan tanpa interaksi.

### M6: Playlist dan Favorit
- [ ] `storage.rs`: muat dan simpan `playlists.json` secara atomik.
- [ ] Buat, ganti nama, hapus playlist.
- [ ] Tambah dan hapus lagu dari playlist.
- [ ] Playlist "Favorit" bawaan dengan tombol `f`.
- [ ] Sidebar menampilkan playlist; Enter memutar playlist.
- [ ] Test storage (round-trip serialisasi, file rusak ditangani tanpa crash).

**Selesai jika:** data bertahan setelah aplikasi ditutup dan dibuka lagi.

### M7: Penyempurnaan
- [ ] Shuffle dan repeat.
- [ ] Riwayat putar.
- [ ] Layar bantuan (`?`).
- [ ] Pesan error ramah: tanpa internet, mpv/yt-dlp tidak ditemukan, `JAMENDO_CLIENT_ID` kosong (di kasus ini langsung pakai YouTube dan beri tahu pengguna).
- [ ] Config opsional (volume awal, jumlah hasil, path socket).
- [ ] Cache hasil pencarian singkat di memori.

**Selesai jika:** tidak ada panic pada skenario error umum.

### M8: Build rilis
- [ ] Profil release di `Cargo.toml`: `lto = true`, `codegen-units = 1`, `strip = true`, `opt-level = "z"` atau `3` (pilih dan catat alasan).
- [ ] `cargo build --release`.
- [ ] Tulis `README.md` singkat: instalasi, env `JAMENDO_CLIENT_ID`, shortcut, cara menjalankan.
- [ ] Ukur ukuran binary dan memori idle, catat di laporan.

**Selesai jika:** binary release berjalan dan terdokumentasi.

### M9 (opsional, hanya jika diminta)
- [ ] Lirik via LRCLIB.
- [ ] Download offline via `yt-dlp -x`.
- [ ] Cover album (protokol gambar kitty/wezterm).
- [ ] Sumber tambahan: Audius, Internet Archive.
