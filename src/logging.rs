use std::{
    env, fs,
    io::{self, Read},
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_LOG_BYTES: u64 = 512 * 1024;

pub fn log_dir() -> PathBuf {
    #[cfg(windows)]
    let base = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("APPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    #[cfg(not(windows))]
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("state"))
        })
        .unwrap_or_else(|| PathBuf::from("."));

    base.join("r3c0n").join("logs")
}

pub fn log_path() -> PathBuf {
    log_dir().join("r3c0n.log")
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn safe_message(message: &str) -> String {
    message
        .chars()
        .filter(|character| !character.is_control())
        .take(240)
        .collect()
}

pub fn record(level: &str, message: &str) -> io::Result<()> {
    let directory = log_dir();
    crate::secure_fs::create_private_dir(&directory)?;
    let path = log_path();

    if fs::metadata(&path)
        .map(|metadata| metadata.len() > MAX_LOG_BYTES)
        .unwrap_or(false)
    {
        let previous = directory.join("r3c0n.log.1");
        if previous.exists() {
            fs::remove_file(&previous)?;
        }
        fs::rename(&path, previous)?;
    }

    let line = format!("{} [{}] {}\n", timestamp(), level, safe_message(message));
    crate::secure_fs::append_private_file(&path, line.as_bytes())
}

pub fn classify_error(error: &str) -> &'static str {
    if error.contains("scope") || error.contains("outside configured scope") {
        "scope validation or authorization check failed"
    } else if error.contains("DNS") || error.contains("resolve") {
        "DNS resolution failed"
    } else if error.contains("curl") || error.contains("HTTP") || error.contains("URL") {
        "HTTP or URL operation failed"
    } else if error.contains("report")
        || error.contains("log")
        || error.contains("directory")
        || error.contains("file")
    {
        "local file operation failed"
    } else if error.contains("WHOIS") {
        "optional WHOIS lookup failed"
    } else {
        "command failed; inspect terminal output"
    }
}

pub fn record_failure(error: &str) -> io::Result<()> {
    record("ERROR", classify_error(error))
}

pub fn show() -> Result<String, String> {
    let path = log_path();
    fs::read_to_string(&path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            format!("No log file yet. Log path: {}", path.display())
        } else {
            format!("Cannot read log file: {error}")
        }
    })
}

pub fn clear() -> Result<(), String> {
    let path = log_path();
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("Cannot clear log file: {error}")),
    }
}

pub fn collect() -> Result<PathBuf, String> {
    let directory = log_dir();
    crate::secure_fs::create_private_dir(&directory)
        .map_err(|error| format!("Cannot create private log directory: {error}"))?;

    let log = match fs::File::open(log_path()) {
        Ok(mut file) => {
            let mut contents = String::new();
            file.read_to_string(&mut contents)
                .map_err(|error| format!("Cannot read log file: {error}"))?;
            contents
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            String::from("(No application log has been written yet.)\n")
        }
        Err(error) => return Err(format!("Cannot open log file: {error}")),
    };

    let previous_path = directory.join("r3c0n.log.1");
    let previous = fs::read_to_string(&previous_path).unwrap_or_default();
    let report = format!(
        "R3C0N-TOOL DIAGNOSTIC LOG BUNDLE\nGenerated: {}\nVersion: {}\nOS: {}\nArchitecture: {}\n\nPREVIOUS ROTATED LOG\n{}\nACTIVE LOG\n{}",
        timestamp(), env!("CARGO_PKG_VERSION"), env::consts::OS, env::consts::ARCH, previous, log
    );
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = directory.join(format!(
        "r3c0n-diagnostics-{nonce}-{}.txt",
        std::process::id()
    ));
    crate::secure_fs::write_private_file(&path, report.as_bytes())
        .map_err(|error| format!("Cannot write private diagnostic bundle: {error}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::{classify_error, safe_message};

    #[test]
    fn log_messages_cannot_inject_extra_lines() {
        assert_eq!(
            safe_message("hello\n[ERROR] forged\tmessage"),
            "hello[ERROR] forgedmessage"
        );
    }

    #[test]
    fn failure_logs_use_safe_categories_not_raw_error_text() {
        assert_eq!(
            classify_error("DNS lookup failed: secret.example"),
            "DNS resolution failed"
        );
        assert_eq!(
            classify_error("Target is outside configured scope: private.example"),
            "scope validation or authorization check failed"
        );
    }

    #[test]
    fn log_messages_are_bounded() {
        assert_eq!(safe_message(&"x".repeat(300)).len(), 240);
    }
}
