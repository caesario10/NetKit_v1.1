<div align="center">

# NetKit v1.1

**Toolkit jaringan berbasis CLI (terminal) ringan yang dibangun dengan Rust**

[![Rust](https://img.shields.io/badge/Rust-Edition_2021-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-blue?style=for-the-badge)](https://github.com/caesario10/NetKit_v1.1)
[![Version](https://img.shields.io/badge/Version-v1.1-brightgreen?style=for-the-badge)](https://github.com/caesario10/NetKit_v1.1)

Alat bantu praktis untuk belajar konsep dasar jaringan sekaligus troubleshooting environment lokal — dari hitung subnet, cek port server web lokal, pantau latency, hingga tes kecepatan internet (**Ingress & Egress**).

</div>

---

## Preview Tampilan

```text
========================================
      NETKIT v1.1 - TKJ CLI Toolkit     
========================================
  [1] IP Subnet Calculator
  [2] Local Port Scanner
  [3] Ping / Latency Monitor
  [4] Internet Speed Test (Ingress/Egress)
  [0] Keluar
────────────────────────────────────────
Pilih menu (0-4):



# NetKit v1.1

Toolkit jaringan berbasis CLI (terminal) ringan yang dibangun menggunakan **Rust** untuk mempelajari konsep dasar jaringan sekaligus membantu troubleshooting environment lokal (seperti server web lokal dan koneksi internet).

---

## Fitur

- **[1] IP Subnet Calculator**
  Menghitung Subnet Mask, Network ID, Broadcast IP, Range Host yang bisa dipakai, Total Alamat, dan jumlah Usable Host dari notasi CIDR (contoh: `192.168.1.10/24`).

- **[2] Local Port Scanner**
  Memindai rentang port TCP pada IP/host target (contoh: `127.0.0.1`) menggunakan *TCP handshake* sungguhan (`connect_timeout`) untuk mendeteksi layanan atau server lokal yang sedang aktif (`OPEN`).

- **[3] Ping / Latency Monitor**
  Menjalankan tes ping sistem ke IP/domain lokal maupun publik (contoh: `127.0.0.1`, `8.8.8.8`, `google.com`) dengan tampilan status berwarna.

- **[4] Internet Speed Test (Ingress / Egress)**
  Mengukur kecepatan download (Ingress, file tes 10 MB), kecepatan upload (Egress, data dummy 2 MB), serta latency koneksi awal melalui server Cloudflare menggunakan `curl`.

---

## Prasyarat

- [Rust & Cargo](https://www.rust-lang.org/tools/install)
- `curl` (sudah terpasang bawaan di Windows 10/11, macOS, dan sebagian besar distro Linux)

---

## Cara Install & Menjalankan

1. **Clone repository:**
   ```bash
   git clone [https://github.com/caesario10/NetKit_v1.1.git](https://github.com/caesario10/NetKit_v1.1.git)
   cd NetKit_v1.1
