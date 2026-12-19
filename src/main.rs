mod logging;
mod osint;
mod ports;
mod scope;
mod secure_fs;

use std::{
    env,
    io::{self, Write},
    net::ToSocketAddrs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const GREEN: &str = "\x1b[92m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[91m";
const RESET: &str = "\x1b[0m";

fn banner() {
    println!("{GREEN}");
    println!("  ____  _____ ____ ___  _   _ ");
    println!(" |  _ \\|___ /| ___/ _ \\| \\ | |");
    println!(" | |_) | |_ \\| | | | | |  \\| |");
    println!(" |  _ < ___) | |_| |_| | |\\  |");
    println!(" |_| \\_\\____/ \\____\\___/|_| \\_|");
    println!("       R3C0N-TOOL v{} // RUST", env!("CARGO_PKG_VERSION"));
    println!("{RESET}{DIM}       TERMUX • LINUX • macOS • WINDOWS{RESET}");
    println!();
}

fn usage() {
    banner();
    println!("Usage:");
    println!("  r3c0n                         Interactive menu");
    println!("  r3c0n info                    System information");
    println!("  r3c0n dns <domain>            Resolve DNS");
    println!("  r3c0n scope add <domain>      Add an authorized domain");
    println!("  r3c0n scope list              Show configured scope");
    println!("  r3c0n osint <domain>          Passive CT-log and WHOIS lookup");
    println!("  r3c0n scan <domain>           Rate-limited common TCP-port check");
    println!("  r3c0n web <https-url>         HTTP headers and security-header audit");
    println!(
        "  r3c0n report <domain>         Save a DNS report
  r3c0n logs [show|path|collect|clear]  Manage diagnostic logs"
    );
    println!();
    println!("Active checks require an explicit authorized scope entry.");
}

fn valid_domain(input: &str) -> bool {
    let host = input.trim().trim_end_matches('.');
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}

fn parse_url(input: &str) -> Result<(String, String), String> {
    let value = input.trim();
    let rest = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
        .ok_or("URL must begin with http:// or https://")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err("Invalid URL authority".into());
    }
    let host = if let Some((candidate, port)) = authority.rsplit_once(':') {
        if candidate.contains(':') || port.parse::<u16>().map_or(true, |number| number == 0) {
            return Err("Invalid URL port".into());
        }
        candidate
    } else {
        authority
    };
    if !valid_domain(host) {
        return Err("A valid DNS hostname is required".into());
    }
    Ok((value.to_string(), host.to_ascii_lowercase()))
}

fn dns_lookup(domain: &str) -> Result<Vec<String>, String> {
    if !valid_domain(domain) {
        return Err("Invalid domain name".into());
    }
    let resolved = (domain, 0)
        .to_socket_addrs()
        .map_err(|e| format!("DNS lookup failed: {e}"))?;
    let mut addresses: Vec<String> = resolved.map(|a| a.ip().to_string()).collect();
    addresses.sort();
    addresses.dedup();
    if addresses.is_empty() {
        return Err("No addresses returned".into());
    }
    Ok(addresses)
}

fn curl_headers(url: &str) -> Result<String, String> {
    let (url, host) = parse_url(url)?;
    scope::require(&host)?;
    let output = Command::new("curl")
        .args([
            "--disable",
            "--silent",
            "--show-error",
            "--head",
            "--max-time",
            "20",
            "--connect-timeout",
            "8",
            "--max-filesize",
            "1048576",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            &url,
        ])
        .output()
        .map_err(|e| format!("Could not start curl: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn security_summary(headers: &str) -> Vec<String> {
    let wanted = [
        ("strict-transport-security", "HSTS"),
        ("content-security-policy", "CSP"),
        ("x-content-type-options", "X-Content-Type-Options"),
        ("x-frame-options", "X-Frame-Options"),
        ("referrer-policy", "Referrer-Policy"),
        ("permissions-policy", "Permissions-Policy"),
    ];
    let lower = headers.to_ascii_lowercase();
    wanted
        .iter()
        .map(|(needle, label)| {
            if lower.lines().any(|line| line.starts_with(needle)) {
                format!("[+] {label}: present")
            } else {
                format!("[-] {label}: not observed")
            }
        })
        .collect()
}

fn system_info() {
    println!("{GREEN}SYSTEM PROFILE{RESET}");
    println!("OS: {}", env::consts::OS);
    println!("Architecture: {}", env::consts::ARCH);
    println!("Family: {}", env::consts::FAMILY);
    println!(
        "Working directory available: {}",
        env::current_dir().is_ok()
    );
    println!(
        "User home configured: {}",
        env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .is_some()
    );
    println!("Version: {}", env!("CARGO_PKG_VERSION"));
    println!(
        "Unix time: {}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );
}

fn web_check(url: &str) -> Result<(), String> {
    let headers = curl_headers(url)?;
    println!("{GREEN}HTTP RESPONSE{RESET}\n{headers}");
    println!("{GREEN}SECURITY HEADER OBSERVATIONS{RESET}");
    for line in security_summary(&headers) {
        println!("{line}");
    }
    Ok(())
}

fn report_dir() -> PathBuf {
    #[cfg(windows)]
    let base = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    #[cfg(not(windows))]
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"))
        })
        .unwrap_or_else(|| PathBuf::from("."));

    base.join("r3c0n").join("reports")
}

fn write_report(domain: &str) -> Result<PathBuf, String> {
    if !valid_domain(domain) {
        return Err("Invalid domain name".into());
    }
    let mut report = format!(
        "R3C0N-TOOL v{} REPORT\nTarget: {domain}\nGenerated: {}\n\n",
        env!("CARGO_PKG_VERSION"),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );
    match dns_lookup(domain) {
        Ok(ips) => {
            report.push_str("DNS RESULTS\n");
            for ip in ips {
                report.push_str(&format!("- {ip}\n"));
            }
        }
        Err(e) => report.push_str(&format!("DNS ERROR: {e}\n")),
    }
    let dir = report_dir();
    secure_fs::create_private_dir(&dir)
        .map_err(|e| format!("Cannot create private report directory: {e}"))?;
    let safe_name: String = domain
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = dir.join(format!("{safe_name}-{nonce}-{}.txt", std::process::id()));
    secure_fs::write_private_file(&path, report.as_bytes())
        .map_err(|e| format!("Cannot write private report: {e}"))?;
    Ok(path)
}

fn prompt(label: &str) -> io::Result<String> {
    print!("{GREEN}{label}{RESET}");
    io::stdout().flush()?;
    let mut value = String::new();
    io::stdin().read_line(&mut value)?;
    Ok(value.trim().to_string())
}

fn interactive() {
    loop {
        banner();
        println!("{GREEN}[01] System profile");
        println!("[02] DNS lookup");
        println!("[03] HTTP security-header audit (in-scope)");
        println!("[04] Generate DNS report");
        println!("[05] Show authorized scope");
        println!("[06] Passive OSINT (in-scope)");
        println!("[07] TCP connect check (in-scope)");
        println!("[08] Collect diagnostic logs");
        println!("[00] Exit{RESET}");
        let choice = match prompt("\nr3c0n > ") {
            Ok(v) => v,
            Err(_) => break,
        };
        match choice.as_str() {
            "1" | "01" => system_info(),
            "2" | "02" => match prompt("Domain: ") {
                Ok(domain) => match dns_lookup(&domain) {
                    Ok(ips) => {
                        for ip in ips {
                            println!("{GREEN}[+]{RESET} {ip}");
                        }
                    }
                    Err(e) => eprintln!("{RED}[!]{RESET} {e}"),
                },
                Err(e) => eprintln!("{e}"),
            },
            "3" | "03" => match prompt("HTTP(S) URL: ") {
                Ok(url) => {
                    if let Err(e) = web_check(&url) {
                        eprintln!("{RED}[!]{RESET} {e}");
                    }
                }
                Err(e) => eprintln!("{e}"),
            },
            "4" | "04" => match prompt("Domain: ") {
                Ok(domain) => match write_report(&domain) {
                    Ok(path) => println!("{GREEN}[+] Saved: {}{RESET}", path.display()),
                    Err(e) => eprintln!("{RED}[!]{RESET} {e}"),
                },
                Err(e) => eprintln!("{e}"),
            },
            "5" | "05" => match scope::list() {
                Ok(items) => {
                    for item in items {
                        println!("{GREEN}{item}{RESET}");
                    }
                }
                Err(e) => eprintln!("{RED}{e}{RESET}"),
            },
            "6" | "06" => match prompt("In-scope domain: ") {
                Ok(domain) => {
                    if let Err(e) = run_osint(&domain) {
                        eprintln!("{RED}{e}{RESET}");
                    }
                }
                Err(e) => eprintln!("{e}"),
            },
            "7" | "07" => match prompt("In-scope domain: ") {
                Ok(domain) => {
                    if let Err(e) = run_scan(&domain) {
                        eprintln!("{RED}{e}{RESET}");
                    }
                }
                Err(e) => eprintln!("{e}"),
            },
            "8" | "08" => match logging::collect() {
                Ok(path) => println!("{GREEN}[+] Diagnostic bundle: {}{RESET}", path.display()),
                Err(e) => eprintln!("{RED}[!]{RESET} {e}"),
            },
            "0" | "00" | "q" | "quit" | "exit" => break,
            _ => println!("{RED}Unknown selection.{RESET}"),
        }
        let _ = prompt("\nPress ENTER to continue...");
    }
}

fn run_osint(domain: &str) -> Result<(), String> {
    scope::require(domain)?;
    println!("{GREEN}Certificate-transparency names for {domain}:{RESET}");
    for name in osint::certificate_names(domain)? {
        println!("  {name}");
    }
    match osint::whois(domain) {
        Ok(text) => println!("\nWHOIS\n{text}"),
        Err(e) => eprintln!("WHOIS: {e}"),
    }
    Ok(())
}

fn run_scan(domain: &str) -> Result<(), String> {
    scope::require(domain)?;
    println!("{GREEN}Rate-limited TCP connect check: {domain}{RESET}");
    for (port, open) in ports::scan(domain)? {
        println!(
            "{} {port}/tcp",
            if open { "[OPEN]" } else { "[closed|filtered]" }
        );
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => {
            interactive();
            Ok(())
        }
        [command] if command == "help" || command == "--help" || command == "-h" => {
            usage();
            Ok(())
        }
        [command] if command == "info" => {
            system_info();
            Ok(())
        }
        [command, domain] if command == "dns" => {
            for ip in dns_lookup(domain)? {
                println!("{ip}");
            }
            Ok(())
        }
        [command, action, domain] if command == "scope" && action == "add" => {
            scope::add(domain)?;
            println!("Added {domain} to authorized scope.");
            Ok(())
        }
        [command, action] if command == "scope" && action == "list" => {
            for domain in scope::list()? {
                println!("{domain}");
            }
            Ok(())
        }
        [command, domain] if command == "scan" => run_scan(domain),
        [command, domain] if command == "osint" => run_osint(domain),
        [command, url] if command == "web" || command == "headers" => web_check(url),
        [command, domain] if command == "report" => {
            let path = write_report(domain)?;
            println!("Report saved: {}", path.display());
            Ok(())
        }
        [command] if command == "logs" => {
            print!("{}", logging::show()?);
            Ok(())
        }
        [command, action] if command == "logs" && action == "show" => {
            print!("{}", logging::show()?);
            Ok(())
        }
        [command, action] if command == "logs" && action == "path" => {
            println!("{}", logging::log_path().display());
            Ok(())
        }
        [command, action] if command == "logs" && action == "collect" => {
            let path = logging::collect()?;
            println!("Diagnostic bundle saved: {}", path.display());
            Ok(())
        }
        [command, action] if command == "logs" && action == "clear" => {
            logging::clear()?;
            println!("Application log cleared.");
            Ok(())
        }
        _ => {
            usage();
            Err("Invalid arguments".into())
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let clearing_logs =
        matches!(args.as_slice(), [command, action] if command == "logs" && action == "clear");
    if !clearing_logs {
        let _ = logging::record("INFO", "application started");
        let label = match args.first().map(String::as_str) {
            Some("help" | "--help" | "-h") => "help",
            Some("info") => "info",
            Some("dns") => "dns",
            Some("scope") => "scope",
            Some("osint") => "osint",
            Some("scan") => "scan",
            Some("web" | "headers") => "web",
            Some("report") => "report",
            Some("logs") => "logs",
            _ => "interactive",
        };
        let _ = logging::record("INFO", &format!("command invoked: {label}"));
    }
    match run() {
        Ok(()) => {
            if !clearing_logs {
                let _ = logging::record("INFO", "command completed");
            }
        }
        Err(error) => {
            let _ = logging::record_failure(&error);
            eprintln!("{RED}[ERROR]{RESET} {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_url, valid_domain};

    #[test]
    fn accepts_normal_domains() {
        assert!(valid_domain("example.com"));
        assert!(valid_domain("sub.example.co.uk"));
    }

    #[test]
    fn rejects_malformed_domains() {
        assert!(!valid_domain(""));
        assert!(!valid_domain("-example.com"));
        assert!(!valid_domain("example..com"));
        assert!(!valid_domain("example.com/path"));
    }

    #[test]
    fn accepts_http_and_https_urls() {
        assert_eq!(
            parse_url("https://example.com").unwrap().0,
            "https://example.com"
        );
        assert_eq!(
            parse_url("http://example.com/path").unwrap().0,
            "http://example.com/path"
        );
    }

    #[test]
    fn rejects_unsafe_or_malformed_urls() {
        assert!(parse_url("file:///etc/passwd").is_err());
        assert!(parse_url("https://user@example.com").is_err());
        assert!(parse_url("https://example.com:bad").is_err());
        assert!(parse_url("https://example.com:0").is_err());
        assert_eq!(
            parse_url("https://example.com?mode=1").unwrap().1,
            "example.com"
        );
        assert!(parse_url("example.com").is_err());
    }
}
