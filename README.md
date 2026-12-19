# R3C0N-TOOL

[![Rust CI](https://github.com/j4s3ph4/r3c0n-tool/actions/workflows/rust.yml/badge.svg)](https://github.com/j4s3ph4/r3c0n-tool/actions/workflows/rust.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)

**R3C0N-TOOL** is a cross-platform Rust CLI for authorized reconnaissance, passive OSINT, and bounded network-security reviews. It targets Termux on Android, Linux, macOS, and Windows.

> **Authorization required:** Use this tool only on systems and domains you own or are explicitly authorized to assess. You are responsible for complying with applicable laws, policies, and engagement scope.

## Features

- Interactive terminal menu and CLI.
- Local OS and architecture profile; DNS resolution.
- Passive certificate-transparency hostname discovery via crt.sh.
- Optional WHOIS lookup when a WHOIS client is installed.
- Rate-limited TCP connect checks against a fixed list of common ports.
- HTTP response-header inspection and a basic security-header presence checklist.
- Local text reports.
- Explicit authorized-domain allowlist for OSINT and active checks.
- No exploit execution, password attacks, stealth, persistence, or destructive testing.

This is a reconnaissance and basic assessment utility, not a full vulnerability scanner or penetration-testing framework.

## Platform support

| Platform | Build | Notes |
|---|---:|---|
| Android / Termux (ARM64) | Native | Install Rust and dependencies with `pkg`. |
| Linux (x86_64 / ARM64) | Native | Install Rust with rustup or your distribution. |
| macOS (Intel / Apple Silicon) | Native | Install Xcode Command Line Tools and Rust. |
| Windows (x86_64) | Native | Install Rust via rustup; use PowerShell or Windows Terminal. |

The Rust CLI is portable. External integrations use the `curl` executable; WHOIS is optional. The included `install.sh` helper supports Unix-like shells (Termux, Linux, macOS). On Windows, build with Cargo directly.

## Requirements

- Rust stable and Cargo (edition 2021).
- Git, for cloning.
- `curl`, for certificate-transparency and HTTP-header requests.
- `whois` (optional), for registration lookup.

### Install dependencies

**Termux**
```bash
pkg update -y
pkg install -y git rust curl whois
```

**Debian / Ubuntu**
```bash
sudo apt update
sudo apt install -y git curl whois build-essential
```

**Fedora**
```bash
sudo dnf install -y git curl whois gcc
```

**macOS (Homebrew)**
```bash
brew install git curl whois
```

**Windows**
1. Install Rust using [rustup](https://rustup.rs/).
2. Install Git for Windows.
3. Ensure `curl.exe` is available on `PATH` (included with supported modern Windows versions).
4. WHOIS is optional; omit it if no compatible WHOIS client is installed.

## Build

```bash
git clone https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
cargo build --release --locked
```

Run the binary:
- Termux / Linux / macOS: `./target/release/r3c0n`
- Windows: `target\release\r3c0n.exe`

On Termux, Linux, or macOS, the helper installer is also available:
```bash
chmod +x install.sh
./install.sh
```
It installs to `~/.local/bin/r3c0n`; add `~/.local/bin` to `PATH` if needed.

## Quick start

Add a domain you are authorized to assess:
```bash
r3c0n scope add example.com
r3c0n scope list
```

Run checks:
```bash
r3c0n info
r3c0n dns example.com
r3c0n osint example.com
r3c0n scan example.com
r3c0n web https://example.com
r3c0n report example.com
```
Replace `example.com` with an authorized asset. The example is illustrative; do not scan it without permission.

## Command reference

| Command | Purpose | Scope required |
|---|---|---:|
| `r3c0n` | Interactive menu | No |
| `r3c0n help` | Help | No |
| `r3c0n info` | Local system profile | No |
| `r3c0n dns <domain>` | Resolve DNS | No |
| `r3c0n scope add <domain>` | Add authorized root domain | No |
| `r3c0n scope list` | List configured scope | No |
| `r3c0n osint <domain>` | Certificate-transparency and optional WHOIS lookup | Yes |
| `r3c0n scan <domain>` | Fixed-list TCP connect check | Yes |
| `r3c0n web <http(s)-url>` | HTTP headers and security-header observations | Yes |
| `r3c0n report <domain>` | Save local DNS report | No |
| `r3c0n logs [show|path|collect|clear]` | View, locate, collect, or clear diagnostic logs | No |

### Scope behavior

The allowlist is stored in the platform configuration directory under `r3c0n/scope.txt` (normally `~/.config/r3c0n/scope.txt` on Unix-like systems and `%APPDATA%\r3c0n\scope.txt` on Windows).

An approved root domain includes its true subdomains; suffix lookalikes are rejected. Scope entries are local configuration, not proof of ownership or authorization. Add only assets covered by your permission.

### Network-check limits

The TCP check uses a fixed small list of common ports, connection timeouts, and pacing. Failed connections are reported as closed/filtered because those states cannot reliably be distinguished. The tool does not perform arbitrary-range port scanning or service exploitation.

The HTTP audit reports whether selected headers were observed; it does not validate policy quality or prove a site is secure. Requests are limited to HTTP(S), and the header check does not follow redirects.

## Application logs and diagnostics

R3C0N-TOOL records timestamps, allowlisted command categories, and sanitized failure categories. It does **not** record command arguments, target domains, URLs, response bodies, credentials, or environment-variable values.

Commands:
```bash
r3c0n logs path     # print the active log path
r3c0n logs show     # display the current log
r3c0n logs collect  # create a shareable diagnostic text bundle
r3c0n logs clear    # delete the active log
```

Logs are stored in the per-user application state directory: `$XDG_STATE_HOME/r3c0n/logs/` when configured, otherwise `~/.local/state/r3c0n/logs/` on Unix-like systems; Windows uses `%LOCALAPPDATA%\r3c0n\logs\`. The active log rotates at approximately 512 KiB, retaining one previous log. Diagnostic bundles include app version, OS, architecture, and collected application log text. Review a bundle before sharing it because it may reveal local usage timing.

## Reports

Reports are written under `~/r3c0n-reports/` when a home directory is available. They contain basic DNS results and a generation timestamp. Treat reports as potentially sensitive operational data.

## Development checks

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

GitHub Actions runs formatting, tests, Clippy, and release builds on Linux, macOS, and Windows.

## Responsible use

- Obtain written authorization before testing.
- Keep targets within the agreed scope.
- Use conservative settings and respect service availability.
- Do not access, disrupt, or modify systems without permission.
- Report vulnerabilities through the asset owner's approved disclosure channel.

Do not post secrets, access tokens, private target data, or sensitive scan output in public issues.

## License

R3C0N-TOOL is licensed under **GNU GPL-3.0-only**. See [LICENSE](LICENSE) and the [official license text](https://www.gnu.org/licenses/gpl-3.0.html).

Copyright (C) 2026 j4s3ph4 and contributors.
