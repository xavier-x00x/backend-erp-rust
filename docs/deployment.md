# Deployment dan Rollback

## Menjalankan binary

1. Salin binary `target/release/api` (Windows: `api.exe`) ke server.
2. Set environment variable produksi, minimal `DATABASE_URL` dan `JWT_SECRET`.
3. Jalankan proses sebagai service OS.
4. Cek `GET /health` dan `GET /ready`.

## Rollback

1. Simpan binary versi sebelumnya dengan nama yang jelas, misalnya `api.prev`.
2. Hentikan proses yang sedang berjalan.
3. Ganti binary aktif dengan `api.prev`.
4. Jalankan lagi proses.
5. Cek `GET /health` dan `GET /ready`.

## Catatan

- Jangan commit file `.env` atau kredensial.
- Log produksi berformat JSON.
- Proses menangkap `Ctrl+C` dan `SIGTERM`, lalu berhenti rapi.
