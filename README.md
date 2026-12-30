<div align="center">

<img src="app-icon.svg" alt="Logo ArhzDroid" width="140" />

# ArhzDroid

**Jalankan HP Android virtual di PC tanpa membuka Android Studio.**

[**⬇️ Download untuk Windows (64-bit)**](https://github.com/RayhanArhinza/ArhzDroid/raw/main/installer/ArhzDroid_0.1.0_x64-setup.exe)

Versi 0.1.0 · sekitar 2 MB

</div>

## Tentang aplikasi

ArhzDroid adalah aplikasi desktop ringan untuk membuat dan mengelola perangkat Android virtual.
Emulatornya memakai Android Emulator resmi dari Android SDK, sedangkan ArhzDroid menyediakan
tampilan yang sederhana untuk mengaturnya.

## Fitur

- **Kelola perangkat**: buat, edit, clone, dan hapus perangkat virtual.
- **58 preset layar**: Pixel, Galaxy, Xiaomi, OPPO, tablet, dan lainnya. Preset hanya meniru ukuran
  layar; semuanya menjalankan Android standar.
- **Atur spesifikasi**: vCPU, RAM, penyimpanan, resolusi, DPI, dan mode GPU, dengan pengecekan
  terhadap kemampuan PC.
- **Bingkai HP** untuk sebagian model Pixel, jika skin-nya ada di Android SDK.
- **Install APK** ke perangkat yang sedang berjalan.
- **Logcat**: lihat 500 baris log terakhir, lengkap dengan filter dan pencarian.
- **Dashboard**: pantau CPU dan RAM PC, serta cek kelengkapan SDK dan akselerasi hardware.

Perangkat yang sedang berjalan juga terdeteksi oleh `flutter devices`.

## Yang dibutuhkan

- Windows 64-bit (sudah dicoba di Windows 11)
- Akselerasi hardware: aktifkan **Windows Hypervisor Platform** di *Windows Features* dan
  virtualisasi di BIOS
- RAM 16 GB disarankan
- Ruang kosong sekitar 1,2× ukuran penyimpanan perangkat (perangkat 16 GB butuh sekitar 20 GB)
- Android SDK berisi `emulator`, `platform-tools`, dan minimal satu system image

ArhzDroid **belum bisa mengunduh Android SDK atau system image sendiri**. Jika Android Studio sudah
terpasang, SDK biasanya sudah ada dan terdeteksi otomatis. Jika belum, pasang
[Command-line Tools](https://developer.android.com/studio#command-line-tools-only), lalu jalankan:

```sh
sdkmanager "platform-tools" "emulator" "platforms;android-35" "system-images;android-35;google_apis;x86_64"
```

## Cara memakai

1. [Download installer](https://github.com/RayhanArhinza/ArhzDroid/raw/main/installer/ArhzDroid_0.1.0_x64-setup.exe) dan jalankan.
2. Buka **Dashboard** dan pastikan Android SDK, Emulator, ADB, dan akselerasi sudah hijau. Jika SDK
   tidak ditemukan, isi lokasinya di **Settings**.
3. Buka **Virtual Devices**, klik **Create device**, pilih model, lalu **Save**.
4. Klik **Start**. Boot pertama bisa memakan waktu lebih dari satu menit dengan layar hitam.

> **Windows menampilkan peringatan SmartScreen?** Installer ini belum ditandatangani secara digital.
> Jika Anda mengunduhnya dari repository ini, klik **More info**, lalu **Run anyway**.

## Batasan saat ini

- Belum ada: unduh system image, pengelolaan snapshot, logcat langsung (streaming), dan backend QEMU.
- Belum diuji menyeluruh: install APK, menjalankan beberapa perangkat sekaligus, dan Linux.

Data perangkat disimpan di `%LOCALAPPDATA%\ArhzDroidData` dan lokasinya bisa diubah di **Settings**.
AVD milik Android Studio tidak disentuh.

## Untuk developer

Dibuat dengan Tauri 2, Rust, dan Vue 3. Butuh Rust (stable) dan Node.js 20.19+ atau 22.12+.

```sh
npm install
npm run tauri dev      # jalankan aplikasi
npm run tauri build    # buat installer
```

Tes, dijalankan dari folder `src-tauri`:

```sh
cargo test                                        # unit test
cargo test --test boot -- --ignored --nocapture   # menyalakan emulator sungguhan tanpa jendela
```

System image dari SDK dibuat untuk hardware virtual Android Emulator, jadi tidak bisa langsung
dijalankan dengan QEMU biasa. Backend QEMU nantinya butuh image sendiri dan dipasang lewat
`VirtualizationBackend`.

---

ArhzDroid adalah proyek independen dan tidak berafiliasi dengan Google. Android adalah merek dagang Google LLC.
