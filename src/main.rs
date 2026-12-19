mod osint;\nmod ports;\nmod scope;\n\nuse std::{
    env,
    fs,
    io::{self, Write},
    net::ToSocketAddrs,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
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
    println!("       R3C0N-TOOL v2.0 // RUST");
    println!("{RESET}{DIM}       TERMUX • LINUX • macOS{RESET}");
    println!();
}

fn usage() {
    banner();
    println!("Usage:");
    println!("  r3c0n                         Interactive menu");
    println!("  r3c0n info                    System information");
    println!("  r3c0n dns <domain>            Resolve DNS records");
    println!("  r3c0n headers <https-url>     Inspect HTTP response headers");
    println!("  r3c0n web <https-url>         Check HTTP reachability and security headers");
    println!("  r3c0n report <domain>         Save a basic reconnaissance report");\n    println!("  r3c0n scope add <domain>      Add an authorized domain to scope");\n    println!("  r3c0n scope list              Show configured scope");\n    println!("  r3c0n scan <domain>           Rate-limited common TCP-port check (in-scope only)");\n    println!("  r3c0n osint <domain>          Passive certificate-transparency and WHOIS lookup");
    println!();
    println!("Only assess systems you own or are explicitly authorized to test.");
}

fn valid_domain(input: &str) -> bool {
    let host = input.trim().trim_end_matches('.');
    !host.is_empty()
        && host.len() <= 253
        && !host.starts_with('-')
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}

fn parse_url(input: &str) -> Result<String, String> {
    let value = input.trim();
    let rest = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
        .ok_or("URL must begin with http:// or https://")?;
    let authority = rest.split('/').next().unwrap_or("");
    let host = authority.split(':').next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') || !valid_domain(host) {
        return Err("Invalid URL host".into());
    }
    Ok(value.to_string())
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
    let url = parse_url(url)?;
    if Command::new("curl").arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_err() {
        return Err("curl is required. Install it with: pkg install curl".into());
    }
    let output = Command::new("curl")
        .args(["--silent", "--show-error", "--head", "--location",
               "--max-time", "20", "--connect-timeout", "8",
               "--max-redirs", "5", "--proto", "=http,https",
               "--proto-redir", "=http,https", &url])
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
    wanted.iter().map(|(needle, label)| {
        if lower.lines().any(|line| line.starts_with(needle)) {
            format!("[+] {label}: present")
        } else {
            format!("[-] {label}: not observed")
        }
    }).collect()
}

fn system_info() {
    println!("{GREEN}SYSTEM PROFILE{RESET}");
    println!("OS: {}", env::consts::OS);
    println!("Architecture: {}", env::consts::ARCH);
    println!("Family: {}", env::consts::FAMILY);
    println!("Current directory: {}", env::current_dir().unwrap_or_default().display());
    println!("HOME: {}", env::var("HOME").unwrap_or_else(|_| "not set".into()));
    println!("Rust tool: {}", env!("CARGO_PKG_VERSION"));
    println!("Unix time: {}", SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));
}

fn web_check(url: &str) -> Result<String, String> {
    let headers = curl_headers(url)?;
    println!("{GREEN}HTTP RESPONSE{RESET}\n{headers}");
    println!("{GREEN}SECURITY HEADER OBSERVATIONS{RESET}");
    for line in security_summary(&headers) {
        println!("{line}");
    }
    Ok(headers)
}

fn report_dir() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join("r3c0n-reports")
}

fn write_report(domain: &str) -> Result<PathBuf, String> {
    if !valid_domain(domain) {
        return Err("Invalid domain name".into());
    }
    let mut report = format!("R3C0N-TOOL v2.0 REPORT\nTarget: {domain}\nGenerated: {}\n\n",
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));
    match dns_lookup(domain) {
        Ok(ips) => {
            report.push_str("DNS RESULTS\n");
            for ip in ips { report.push_str(&format!("- {ip}\n")); }
        }
        Err(e) => report.push_str(&format!("DNS ERROR: {e}\n")),
    }
    let dir = report_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create report directory: {e}"))?;
    let safe_name: String = domain.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    let path = dir.join(format!("{safe_name}-{}.txt",
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)));
    fs::write(&path, report).map_err(|e| format!("Cannot write report: {e}"))?;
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
        println!("[03] HTTP security-header check");
        println!("[04] Generate DNS report");\n        println!("[05] Show authorized scope");
        println!("[00] Exit{RESET}");
        let choice = match prompt("\nr3c0n > ") {
            Ok(v) => v,
            Err(_) => break,
        };
        match choice.as_str() {
            "1" | "01" => system_info(),
            "2" | "02" => match prompt("Domain: ") {
                Ok(domain) => match dns_lookup(&domain) {
                    Ok(ips) => for ip in ips { println!("{GREEN}[+]{RESET} {ip}"); },
                    Err(e) => eprintln!("{RED}[!]{RESET} {e}"),
                },
                Err(e) => eprintln!("{e}"),
            },
            "3" | "03" => match prompt("HTTP(S) URL: ") {
                Ok(url) => if let Err(e) = web_check(&url) { eprintln!("{RED}[!]{RESET} {e}"); },
                Err(e) => eprintln!("{e}"),
            },
            "4" | "04" => match prompt("Domain: ") {
                Ok(domain) => match write_report(&domain) {
                    Ok(path) => println!("{GREEN}[+] Saved: {}{RESET}", path.display()),
                    Err(e) => eprintln!("{RED}[!]{RESET} {e}"),
                },
                Err(e) => eprintln!("{e}"),
            },
            "5" | "05" => match scope::list() { Ok(items) => for item in items { println!("{GREEN}{item}{RESET}"); }, Err(e) => eprintln!("{RED}{e}{RESET}") },\n            "0" | "00" | "q" | "quit" | "exit" => break,
            _ => println!("{RED}Unknown selection.{RESET}"),
        }
        let _ = prompt("\nPress ENTER to continue...");
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => { interactive(); Ok(()) }
        [command] if command == "help" || command == "--help" || command == "-h" => { usage(); Ok(()) }
        [command] if command == "info" => { system_info(); Ok(()) }
        [command, domain] if command == "dns" => {
            for ip in dns_lookup(domain)? { println!("{ip}"); }
            Ok(())
        }
        [command, url] if command == "headers" || command == "web" => {
            web_check(url).map(|_| ())
        }
        [command, action, domain] if command == "scope" && action == "add" => {\n            scope::add(domain)?;\n            println!("Added {domain} to authorized scope.");\n            Ok(())\n        }\n        [command, action] if command == "scope" && action == "list" => {\n            for domain in scope::list()? { println!("{domain}"); }\n            Ok(())\n        }\n        [command, domain] if command == "scan" => {\n            scope::require(domain)?;\n            println!("Authorized, rate-limited TCP connect check: {domain}");\n            for (port, open) in ports::scan(domain)? {\n                println!("{} {port}/tcp", if open { "[OPEN]" } else { "[closed|filtered]" });\n            }\n            Ok(())\n        }\n        [command, domain] if command == "osint" => {\n            scope::require(domain)?;\n            println!("Passive certificate-transparency names for {domain}:");\n            for name in osint::certificate_names(domain)? { println!("  {name}"); }\n            match osint::whois(domain) { Ok(text) => println!("\\nWHOIS\\n{text}"), Err(e) => eprintln!("WHOIS: {e}") }\n            Ok(())\n        }\n        [command, domain] if command == "report" => {
            let path = write_report(domain)?;
            println!("Report saved: {}", path.display());
            Ok(())
        }
        _ => { usage(); Err("Invalid arguments".into()) }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{RED}[ERROR]{RESET} {error}");
        std::process::exit(1);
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
        assert_eq!(parse_url("https://example.com").unwrap(), "https://example.com");
        assert_eq!(parse_url("http://example.com/path").unwrap(), "http://example.com/path");
    }

    #[test]
    fn rejects_unsafe_or_malformed_urls() {
        assert!(parse_url("file:///etc/passwd").is_err());
        assert!(parse_url("https://user@example.com").is_err());
        assert!(parse_url("example.com").is_err());
    }
}
