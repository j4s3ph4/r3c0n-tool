use std::{env, fs, path::PathBuf};

fn config_path() -> PathBuf {
    #[cfg(windows)]
    let base = env::var_os("APPDATA")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    #[cfg(not(windows))]
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));

    base.join("r3c0n").join("scope.txt")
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

pub fn list() -> Result<Vec<String>, String> {
    let path = config_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let body = fs::read_to_string(path).map_err(|e| format!("Cannot read scope: {e}"))?;
    Ok(body
        .lines()
        .map(str::trim)
        .filter(|entry| !entry.is_empty() && !entry.starts_with('#'))
        .filter(|entry| valid_domain(entry))
        .map(|entry| entry.trim_end_matches('.').to_ascii_lowercase())
        .collect())
}

pub fn add(domain: &str) -> Result<(), String> {
    if !valid_domain(domain) {
        return Err("Enter a valid domain".into());
    }
    let mut entries = list()?;
    let normalized = domain.to_ascii_lowercase();
    if entries.iter().any(|v| v.eq_ignore_ascii_case(&normalized)) {
        return Ok(());
    }
    entries.push(normalized);
    let path = config_path();
    let parent = path.parent().ok_or("Invalid scope configuration path")?;
    crate::secure_fs::create_private_dir(parent)
        .map_err(|e| format!("Cannot create private config directory: {e}"))?;

    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("System clock error: {e}"))?
        .as_nanos();
    let temporary = parent.join(format!(
        "scope-{}-{nonce}.tmp",
        std::process::id()
    ));
    crate::secure_fs::write_private_file(
        &temporary,
        format!("{}\n", entries.join("\n")).as_bytes(),
    )
    .map_err(|e| format!("Cannot write private scope file: {e}"))?;

    #[cfg(windows)]
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|e| format!("Cannot replace existing scope file: {e}"))?;
    }

    fs::rename(&temporary, &path)
        .map_err(|e| format!("Cannot atomically update scope file: {e}"))
}

fn matches_scope(domain: &str, entries: &[String]) -> bool {
    let target = domain.trim_end_matches('.').to_ascii_lowercase();
    entries.iter().any(|entry| {
        let base = entry.trim_end_matches('.').to_ascii_lowercase();
        target == base || target.ends_with(&format!(".{base}"))
    })
}

pub fn require(domain: &str) -> Result<(), String> {
    if !valid_domain(domain) {
        return Err("Invalid domain".into());
    }
    let entries = list()?;
    if matches_scope(domain, &entries) {
        Ok(())
    } else {
        Err(format!("Target is outside configured scope. Add an authorized domain with: r3c0n scope add {domain}"))
    }
}

#[cfg(test)]
mod tests {
    use super::matches_scope;

    #[test]
    fn scope_matches_root_and_subdomains() {
        let entries = vec!["example.com".to_string()];
        assert!(matches_scope("example.com", &entries));
        assert!(matches_scope("api.example.com", &entries));
    }

    #[test]
    fn scope_rejects_suffix_lookalikes() {
        let entries = vec!["example.com".to_string()];
        assert!(!matches_scope("notexample.com", &entries));
        assert!(!matches_scope("example.com.attacker.test", &entries));
    }
}
