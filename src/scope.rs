use std::{env, fs, path::PathBuf};

pub fn config_path() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
        .join(".config").join("r3c0n").join("scope.txt")
}

pub fn valid_domain(input: &str) -> bool {
    let host = input.trim().trim_end_matches('.');
    !host.is_empty() && host.len() <= 253
        && host.split('.').all(|label| !label.is_empty() && label.len() <= 63
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            && !label.starts_with('-') && !label.ends_with('-'))
}

pub fn list() -> Result<Vec<String>, String> {
    let path = config_path();
    if !path.exists() { return Ok(Vec::new()); }
    let body = fs::read_to_string(path).map_err(|e| format!("Cannot read scope: {e}"))?;
    Ok(body.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#'))
        .map(str::to_string).collect())
}

pub fn add(domain: &str) -> Result<(), String> {
    if !valid_domain(domain) { return Err("Enter a valid domain".into()); }
    let mut entries = list()?;
    let normalized = domain.to_ascii_lowercase();
    if entries.iter().any(|v| v.eq_ignore_ascii_case(&normalized)) {
        return Ok(());
    }
    entries.push(normalized);
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Cannot create config directory: {e}"))?;
    }
    fs::write(&path, format!("{}\n", entries.join("\n")))
        .map_err(|e| format!("Cannot save scope: {e}"))
}

pub fn require(domain: &str) -> Result<(), String> {
    if !valid_domain(domain) { return Err("Invalid domain".into()); }
    let target = domain.trim_end_matches('.').to_ascii_lowercase();
    let entries = list()?;
    if entries.iter().any(|base| {
        let base = base.trim_end_matches('.').to_ascii_lowercase();
        target == base || target.ends_with(&format!(".{base}"))
    }) {
        Ok(())
    } else {
        Err(format!("Target is outside configured scope. Add an authorized domain with: r3c0n scope add {domain}"))
    }
}
