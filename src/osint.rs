use std::process::{Command, Stdio};

pub fn certificate_names(domain: &str) -> Result<Vec<String>, String> {
    let query = format!("https://crt.sh/?q=%25.{domain}&output=json");
    let output = Command::new("curl")
        .args([
            "--disable",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "25",
            "--connect-timeout",
            "8",
            "--max-filesize",
            "2097152",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            &query,
        ])
        .output()
        .map_err(|e| format!("Cannot start curl: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }

    let body = String::from_utf8_lossy(&output.stdout);
    let mut names = Vec::new();
    for entry in body.split("\"name_value\":\"").skip(1) {
        if let Some((value, _)) = entry.split_once('"') {
            for name in value.replace("\\n", "\n").lines() {
                let name = name.trim().trim_start_matches("*.").to_ascii_lowercase();
                if !name.is_empty()
                    && (name == domain || name.ends_with(&format!(".{domain}")))
                    && !names.contains(&name)
                {
                    names.push(name);
                }
            }
        }
    }
    names.sort();
    Ok(names)
}

pub fn whois(domain: &str) -> Result<String, String> {
    let output = Command::new("whois")
        .arg(domain)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("WHOIS unavailable; install whois: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    if text.trim().is_empty() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(text)
}
