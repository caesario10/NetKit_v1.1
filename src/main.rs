use colored::Colorize;
use std::io::{self, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn main() {
    loop {
        print_banner();
        println!("{}", "  [1] IP Subnet Calculator".bright_white().bold());
        println!("{}", "  [2] Local Port Scanner".bright_white().bold());
        println!("{}", "  [3] Ping / Latency Monitor".bright_white().bold());
        println!("{}", "  [4] Internet Speed Test (Ingress/Egress)".bright_white().bold());
        println!("{}", "  [0] Keluar".yellow());
        println!("{}", "────────────────────────────────────────".bright_blue());

        let pilihan = prompt("Pilih menu (0-4): ");

        match pilihan.as_str() {
            "1" => run_subnet_calculator(),
            "2" => run_port_scanner(),
            "3" => run_ping_monitor(),
            "4" => run_speed_test(),
            "0" => {
                println!(
                    "\n{} Sampai jumpa di sesi ngoding berikutnya!\n",
                    "[EXIT]".bright_blue().bold()
                );
                break;
            }
            _ => {
                println!(
                    "\n{} Pilihan tidak valid! Ketik angka 0 sampai 4.\n",
                    "[ERROR]".red().bold()
                );
                pause();
            }
        }
    }
}

fn print_banner() {
    print!("\x1B[2J\x1B[1;1H");
    println!("{}", "========================================".bright_blue().bold());
    println!(
        "{}",
        "      NETKIT v1.1 - TKJ CLI Toolkit     "
            .bright_yellow()
            .bold()
    );
    println!("{}", "========================================".bright_blue().bold());
}

fn prompt(label: &str) -> String {
    print!("{}", label.bright_white().bold());
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Gagal membaca input");
    input.trim().to_string()
}

fn pause() {
    prompt("Tekan Enter untuk kembali ke menu...");
}

// ==========================================
// FITUR 1: IP SUBNET CALCULATOR
// ==========================================
fn run_subnet_calculator() {
    println!("\n{}", "--- [1] IP SUBNET CALCULATOR ---".bright_yellow().bold());
    let input = prompt("Masukkan IP/CIDR (contoh 192.168.1.10/24): ");

    let parts: Vec<&str> = input.split('/').collect();
    if parts.len() != 2 {
        println!(
            "\n{} Format salah! Gunakan format IP/CIDR (contoh: 192.168.1.10/24)\n",
            "[ERROR]".red().bold()
        );
        pause();
        return;
    }

    let ip: Ipv4Addr = match parts[0].parse() {
        Ok(addr) => addr,
        Err(_) => {
            println!(
                "\n{} Alamat IP tidak valid: {}\n",
                "[ERROR]".red().bold(),
                parts[0]
            );
            pause();
            return;
        }
    };

    let prefix: u32 = match parts[1].parse() {
        Ok(p) if p <= 32 => p,
        _ => {
            println!(
                "\n{} Prefix CIDR harus angka antara 0 sampai 32.\n",
                "[ERROR]".red().bold()
            );
            pause();
            return;
        }
    };

    let ip_u32 = u32::from(ip);
    let mask_u32: u32 = if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    };

    let network_u32 = ip_u32 & mask_u32;
    let broadcast_u32 = network_u32 | !mask_u32;

    let mask = Ipv4Addr::from(mask_u32);
    let network = Ipv4Addr::from(network_u32);
    let broadcast = Ipv4Addr::from(broadcast_u32);

    let total_addresses = if prefix == 0 {
        1u64 << 32
    } else {
        1u64 << (32 - prefix)
    };

    let usable_hosts = if prefix >= 31 {
        0
    } else {
        total_addresses - 2
    };

    let first_host = if prefix >= 31 {
        network
    } else {
        Ipv4Addr::from(network_u32 + 1)
    };

    let last_host = if prefix >= 31 {
        broadcast
    } else {
        Ipv4Addr::from(broadcast_u32 - 1)
    };

    println!("\n{}", "┌──────────────────────────────────────┐".bright_blue());
    println!(
        "{}  {:<14}: {:<20}{}",
        "│".bright_blue(),
        "Input IP",
        format!("{}/{}", ip, prefix).bright_yellow().bold(),
        "│".bright_blue()
    );
    println!(
        "{}  {:<14}: {:<20}{}",
        "│".bright_blue(),
        "Subnet Mask",
        mask.to_string().bright_white(),
        "│".bright_blue()
    );
    println!(
        "{}  {:<14}: {:<20}{}",
        "│".bright_blue(),
        "Network ID",
        network.to_string().green().bold(),
        "│".bright_blue()
    );
    println!(
        "{}  {:<14}: {:<20}{}",
        "│".bright_blue(),
        "Broadcast IP",
        broadcast.to_string().bright_white(),
        "│".bright_blue()
    );
    println!(
        "{}  {:<14}: {} - {}",
        "│".bright_blue(),
        "Range Host",
        first_host.to_string().bright_white(),
        last_host.to_string().bright_white()
    );
    println!(
        "{}  {:<14}: {:<20}{}",
        "│".bright_blue(),
        "Total Alamat",
        total_addresses.to_string().bright_white(),
        "│".bright_blue()
    );
    println!(
        "{}  {:<14}: {:<20}{}",
        "│".bright_blue(),
        "Usable Host",
        usable_hosts.to_string().green().bold(),
        "│".bright_blue()
    );
    println!("{}\n", "└──────────────────────────────────────┘".bright_blue());

    pause();
}

// ==========================================
// FITUR 2: LOCAL PORT SCANNER
// ==========================================
fn run_port_scanner() {
    println!("\n{}", "--- [2] LOCAL PORT SCANNER ---".bright_yellow().bold());
    let target = prompt("Masukkan IP/Host (contoh 127.0.0.1): ");
    let start_str = prompt("Port awal (contoh 130): ");
    let end_str = prompt("Port akhir (contoh 140): ");

    let start_port: u16 = match start_str.parse() {
        Ok(p) if p >= 1 => p,
        _ => {
            println!("\n{} Port awal tidak valid!\n", "[ERROR]".red().bold());
            pause();
            return;
        }
    };

    let end_port: u16 = match end_str.parse() {
        Ok(p) if p >= start_port => p,
        _ => {
            println!(
                "\n{} Port akhir harus angka >= port awal (maks 65535)!\n",
                "[ERROR]".red().bold()
            );
            pause();
            return;
        }
    };

    println!(
        "\n{} Scanning {} port {} - {}...\n",
        "[SCAN]".bright_blue().bold(),
        target.bright_yellow(),
        start_port,
        end_port
    );

    let timeout = Duration::from_millis(200);
    let mut open_ports = Vec::new();

    for port in start_port..=end_port {
        let addr_str = format!("{}:{}", target, port);
        if let Ok(mut addrs) = addr_str.to_socket_addrs() {
            if let Some(addr) = addrs.next() {
                if scan_port(addr, timeout) {
                    println!("  Port {:<5} -> {}", port, "OPEN".green().bold());
                    open_ports.push(port);
                }
            }
        }
    }

    if open_ports.is_empty() {
        println!(
            "  {}",
            "Tidak ada port OPEN yang ditemukan di rentang tersebut."
                .bright_black()
        );
    } else {
        println!(
            "\n{} Ditemukan {} port terbuka: {:?}",
            "[DONE]".green().bold(),
            open_ports.len(),
            open_ports
        );
    }

    println!();
    pause();
}

fn scan_port(addr: SocketAddr, timeout: Duration) -> bool {
    TcpStream::connect_timeout(&addr, timeout).is_ok()
}

// ==========================================
// FITUR 3: PING / LATENCY MONITOR
// ==========================================
fn run_ping_monitor() {
    println!("\n{}", "--- [3] PING / LATENCY MONITOR ---".bright_yellow().bold());
    let target = prompt("Masukkan IP/Domain (contoh 8.8.8.8): ");
    let count_str = prompt("Jumlah ping (default 4): ");

    let count: u32 = if count_str.is_empty() {
        4
    } else {
        match count_str.parse() {
            Ok(c) if c > 0 => c,
            _ => {
                println!("\n{} Jumlah ping harus angka > 0!\n", "[ERROR]".red().bold());
                pause();
                return;
            }
        }
    };

    println!(
        "\n{} Melakukan ping ke {} sebanyak {}x...\n",
        "[PING]".bright_blue().bold(),
        target.bright_yellow(),
        count
    );

    let flag = if cfg!(target_os = "windows") {
        "-n"
    } else {
        "-c"
    };

    let output = Command::new("ping")
        .arg(flag)
        .arg(count.to_string())
        .arg(&target)
        .output();

    match output {
        Ok(res) => {
            let stdout = String::from_utf8_lossy(&res.stdout);
            println!("{}", stdout.bright_white());
            if res.status.success() {
                println!("{}", "[STATUS] Koneksi berhasil!".green().bold());
            } else {
                println!(
                    "{}",
                    "[STATUS] Host tidak terjangkau / request timed out."
                        .red()
                        .bold()
                );
            }
        }
        Err(e) => {
            println!(
                "{} Gagal menjalankan perintah ping: {}",
                "[ERROR]".red().bold(),
                e
            );
        }
    }

    println!();
    pause();
}

// ==========================================
// FITUR 4: INTERNET SPEED TEST (INGRESS & EGRESS)
// ==========================================
fn run_speed_test() {
    println!("\n{}", "--- [4] INTERNET SPEED TEST ---".bright_yellow().bold());
    println!(
        "{}",
        "[INFO] 1/2 Mengukur Ingress / Download (10 MB)...".bright_blue()
    );

    let null_device = if cfg!(target_os = "windows") {
        "NUL"
    } else {
        "/dev/null"
    };

    let start = Instant::now();

    // --- 1. TES INGRESS (DOWNLOAD) ---
    let down_url = "https://speed.cloudflare.com/__down?bytes=10000000";
    let down_output = Command::new("curl")
        .args([
            "-s",
            "-o",
            null_device,
            "-w",
            "%{speed_download}|%{time_connect}|%{http_code}",
            down_url,
        ])
        .output();

    let (down_mbps, ping_ms) = match down_output {
        Ok(res) if res.status.success() => {
            let stdout = String::from_utf8_lossy(&res.stdout);
            let parts: Vec<&str> = stdout.trim().split('|').collect();
            if parts.len() == 3 && parts[2] == "200" {
                let speed_bytes: f64 = parts[0].parse().unwrap_or(0.0);
                let connect_sec: f64 = parts[1].parse().unwrap_or(0.0);
                ((speed_bytes * 8.0) / 1_000_000.0, connect_sec * 1000.0)
            } else {
                println!(
                    "{} Gagal tes Ingress (Download). Cek koneksi internet.\n",
                    "[ERROR]".red().bold()
                );
                pause();
                return;
            }
        }
        _ => {
            println!(
                "{} Gagal menjalankan curl untuk tes Ingress.\n",
                "[ERROR]".red().bold()
            );
            pause();
            return;
        }
    };

    // --- 2. TES EGRESS (UPLOAD) ---
    println!(
        "{}",
        "[INFO] 2/2 Mengukur Egress / Upload (2 MB)...".bright_blue()
    );
    let up_url = "https://speed.cloudflare.com/__up";
    let payload = vec![0u8; 2_000_000]; // 2 MB data dummy di memori

    let mut child = match Command::new("curl")
        .args([
            "-s",
            "-o",
            null_device,
            "-X",
            "POST",
            "--data-binary",
            "@-",
            "-w",
            "%{speed_upload}|%{http_code}",
            up_url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => {
            println!(
                "{} Gagal menjalankan curl untuk tes Egress.\n",
                "[ERROR]".red().bold()
            );
            pause();
            return;
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(&payload);
    }

    let up_mbps = match child.wait_with_output() {
        Ok(res) if res.status.success() => {
            let stdout = String::from_utf8_lossy(&res.stdout);
            let parts: Vec<&str> = stdout.trim().split('|').collect();
            if parts.len() == 2 && parts[1] == "200" {
                let speed_bytes: f64 = parts[0].parse().unwrap_or(0.0);
                (speed_bytes * 8.0) / 1_000_000.0
            } else {
                0.0
            }
        }
        _ => 0.0,
    };

    let elapsed = start.elapsed();

    let color_speed = |mbps: f64| {
        if mbps >= 20.0 {
            format!("{:.2} Mbps", mbps).green().bold()
        } else if mbps >= 5.0 {
            format!("{:.2} Mbps", mbps).yellow().bold()
        } else {
            format!("{:.2} Mbps", mbps).red().bold()
        }
    };

    println!("\n{}", "┌──────────────────────────────────────┐".bright_blue());
    println!(
        "{}  {:<17}: {:<17}{}",
        "│".bright_blue(),
        "Server Tes",
        "Cloudflare".bright_white(),
        "│".bright_blue()
    );
    println!(
        "{}  {:<17}: {:<17}{}",
        "│".bright_blue(),
        "Latency/Connect",
        format!("{:.1} ms", ping_ms).bright_white(),
        "│".bright_blue()
    );
    println!(
        "{}  {:<17}: {}",
        "│".bright_blue(),
        "Ingress (Down)",
        color_speed(down_mbps)
    );
    println!(
        "{}  {:<17}: {}",
        "│".bright_blue(),
        "Egress (Up)",
        color_speed(up_mbps)
    );
    println!(
        "{}  {:<17}: {:<17}{}",
        "│".bright_blue(),
        "Total Waktu",
        format!("{:.2} detik", elapsed.as_secs_f64()).bright_white(),
        "│".bright_blue()
    );
    println!("{}\n", "└──────────────────────────────────────┘".bright_blue());

    pause();
}