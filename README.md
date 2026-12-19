# R3C0N-TOOL

[![Rust CI](https://github.com/j4s3ph4/r3c0n-tool/actions/workflows/rust.yml/badge.svg)](https://github.com/j4s3ph4/r3c0n-tool/actions/workflows/rust.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)

**R3C0N-TOOL** is a cross-platform Rust command-line utility for authorized reconnaissance, passive OSINT, and bounded network-security checks.

**Supported targets:** Android Termux (ARM64), Linux (x86_64/ARM64), macOS (Intel/Apple Silicon), and Windows (x86_64).

> **Authorization boundary:** Use only against systems and domains you own or are explicitly authorized to assess. Local scope configuration is a guardrail, not proof of permission.

## Capabilities

- Interactive terminal menu and command-line interface.
- Local platform/architecture information and DNS resolution.
- Passive certificate-transparency hostname lookup through crt.sh.
- Optional WHOIS lookup when a compatible client is installed.
- Fixed-list, paced TCP connection checks.
- HTTP(S) response-header inspection and basic security-header observations.
- Local DNS reports and privacy-conscious diagnostic logs.
- Explicit local domain allowlist for OSINT, TCP checks, and HTTP header checks.

This is a reconnaissance and basic assessment utility, **not** a full vulnerability scanner or penetration-testing framework. It intentionally does not provide exploit execution, password attacks, stealth, persistence, arbitrary-range scanning, or destructive testing.

## Cross-platform installation

Install from source. The installers do not use `curl | sh`, do not require administrator/root privileges, and do not install a background service.

The current development branch is `feat/rust-termux-engine`. Once a stable release is published, use its release tag or the default branch instead.

### Android / Termux (ARM64)

Install Termux from a trusted source, then:

```bash
pkg update -y
pkg install -y git rust curl
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
chmod 700 install.sh
./install.sh
```

The installer places the executable in `$PREFIX/bin/r3c0n`. WHOIS is optional; install a compatible `whois` package if available.

### Linux (x86_64 / ARM64)

Install Git, curl, and stable Rust/Cargo using your distribution packages or [rustup](https://rustup.rs/). Then:

```bash
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
chmod 700 install.sh
./install.sh
```

The executable is installed to `~/.local/bin/r3c0n`. Add `~/.local/bin` to your PATH if it is not already present.

Common prerequisites:

```bash
# Debian / Ubuntu
sudo apt update
sudo apt install -y git curl build-essential

# Fedora
sudo dnf install -y git curl gcc

# Arch Linux
sudo pacman -S --needed git curl base-devel
```

Install Rust/Cargo separately with your distribution's supported package or rustup.

### macOS (Intel / Apple Silicon)

Install Xcode Command Line Tools, Git, curl, and Rust/Cargo:

```bash
xcode-select --install
brew install git curl
```

Then clone and run the same `install.sh` steps shown in the Linux section. The executable is installed to `~/.local/bin/r3c0n`.

### Windows (x86_64)

Install:
1. [Rust via rustup](https://rustup.rs/) (choose the MSVC toolchain).
2. [Git for Windows](https://git-scm.com/download/win).
3. Ensure the system `curl.exe` is on PATH.

Open PowerShell:

```powershell
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
Set-Location .\r3c0n-tool
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Ref feat/rust-termux-engine
```

The executable is installed under `%LOCALAPPDATA%\Programs\r3c0n\r3c0n.exe`. Add that directory to your user PATH to invoke `r3c0n` from any terminal. The installer does not change machine-wide policy or require an elevated shell.

### Build manually on any platform

```bash
git clone --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Binary locations:
- Linux, macOS, Termux: `target/release/r3c0n`
- Windows: `target\release\r3c0n.exe`

### Installer controls

Both installers:
- Build the checked-out source locally with Cargo and the committed lockfile.
- Refuse to update an existing checkout with uncommitted changes.
- Use a selected branch/tag ref; the default preview ref is `feat/rust-termux-engine`.
- Do not run as root/Administrator, modify system security policy, or add persistence.
- Do not configure automatic updates, telemetry, scheduled tasks, or background services.

To choose a different branch or tag on Unix-like systems, set `R3C0N_REF` before running `install.sh`. On Windows, pass `-Ref <branch-or-tag>` to `install.ps1`. Review the installer and source before executing them. Source builds still execute the build process defined by the checked-out project.

## First run and authorized scope

Add only a root domain included in your written authorization:

```bash
r3c0n scope add example.com
r3c0n scope list
```

The allowlist includes true subdomains and rejects suffix lookalikes. Scope is stored locally:
- Linux, macOS, Termux: `$XDG_CONFIG_HOME/r3c0n/scope.txt`, or `~/.config/r3c0n/scope.txt`.
- Windows: `%APPDATA%\r3c0n\scope.txt`.

The scope file is written with owner-only permissions on Unix-like systems and placed under the current user's application-data directory on Windows. Keep it accurate; adding a domain does not establish ownership or grant permission.

## Commands

| Command | Purpose | Scope required |
|---|---|---:|
| `r3c0n` | Interactive menu | No |
| `r3c0n help` | Help | No |
| `r3c0n info` | Local platform profile | No |
| `r3c0n dns <domain>` | Resolve DNS using the system resolver | No |
| `r3c0n scope add <domain>` | Add an authorized root domain | No |
| `r3c0n scope list` | List configured scope | No |
| `r3c0n osint <domain>` | Certificate-transparency and optional WHOIS lookup | Yes |
| `r3c0n scan <domain>` | Fixed-list TCP connection check | Yes |
| `r3c0n web <http(s)-url>` | HTTP headers and security-header observations | Yes |
| `r3c0n report <domain>` | Save a local DNS report | No |
| `r3c0n logs path` | Show active log path | No |
| `r3c0n logs show` | Display active log | No |
| `r3c0n logs collect` | Create a diagnostic text bundle | No |
| `r3c0n logs clear` | Delete active log | No |

Examples use `example.com` as a placeholder. Do not assess it unless you have permission.

## OPSEC and privacy

R3C0N-TOOL is designed to minimize local data exposure, but **it does not make network activity anonymous or untraceable**.

### What the application does

- No telemetry, analytics, beaconing, automatic update checks, or background service.
- No target, URL, command argument, response body, credential, or environment-variable value is written to application logs.
- Logs contain timestamps, a small allowlisted command category, and sanitized failure categories.
- Unix-like scope, log, and report directories are created with owner-only permissions where supported; files use owner read/write permissions. Windows files inherit the current user's application-data ACLs.
- Report filenames and local system profile output avoid exposing the full home-directory path.
- HTTP and certificate-transparency requests disable user curl configuration files, restrict protocols, and apply timeouts; certificate-transparency response size is capped.
- Scope updates use a private temporary file and a rename-based replacement.

### Network visibility you should understand

- DNS lookups use the device's configured resolver. The resolver may log queried names.
- Certificate-transparency searches send the requested domain to the public crt.sh service.
- WHOIS queries send the requested domain to the relevant WHOIS service.
- TCP and HTTP checks connect to the target and can be logged by the target, its provider, firewalls, and network operators.
- curl honors the host's normal proxy environment settings. Disabling curl configuration files does not hide your IP address or override network policy.
- The tool does not include VPN, Tor, proxy rotation, traffic obfuscation, stealth scanning, or identity-hiding features.

Do not submit private hostnames, internal-only domains, customer data, or sensitive engagement details to public OSINT services. Use an approved internal process for confidential assets.

### Local data locations

- Configuration/scope: platform configuration directory under `r3c0n/`.
- Logs and diagnostic bundles: platform state directory under `r3c0n/logs/`.
- Reports: platform data directory under `r3c0n/reports/`.

On Unix-like systems, the defaults are `~/.config/r3c0n`, `~/.local/state/r3c0n`, and `~/.local/share/r3c0n` unless the matching XDG environment variables are set. On Windows, application data is kept below `%APPDATA%\r3c0n` or `%LOCALAPPDATA%\r3c0n`.

Review diagnostic bundles before sharing them. They contain timestamps and platform metadata even though target names and command arguments are excluded.

## Security hardening

- Rust forbids unsafe code and denies ignored `must_use` results.
- Release builds enable LTO, strip symbols, use a single codegen unit, abort on panic, and enable integer overflow checks.
- Active checks require exact allowlist membership or a true subdomain match.
- HTTP(S) URL parsing rejects user-info and invalid ports.
- HTTP requests do not follow redirects; curl configuration files are disabled.
- TCP checks use a fixed 12-port list, connection timeouts, and pacing.
- Scope configuration is validated, privately stored, and atomically replaced.
- Local logs and reports use restrictive Unix permissions and collision-resistant file creation.
- Build/test/Clippy/release checks run on Linux, macOS, and Windows in GitHub Actions.

No security control replaces written authorization, careful review, or a safe test environment.

## Diagnostics

```bash
r3c0n logs path
r3c0n logs show
r3c0n logs collect
r3c0n logs clear
```

A diagnostic bundle includes application version, OS, architecture, and active/rotated logs. Review it before sharing.

## Development

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

GitHub Actions tests Linux, macOS, and Windows.

## Responsible use

- Obtain written authorization before testing.
- Keep every active check inside the agreed engagement scope.
- Respect rate limits, service availability, and disclosure rules.
- Do not access, disrupt, or modify systems without permission.
- Use isolated local labs for security testing.
- Never post access tokens, credentials, private target data, or unredacted diagnostic bundles in public issues.

See [SECURITY.md](SECURITY.md) for vulnerability reporting.

## License

R3C0N-TOOL is licensed under **GNU GPL-3.0-only**. See [LICENSE](LICENSE) and the [official license text](https://www.gnu.org/licenses/gpl-3.0.html).

Copyright (C) 2026 j4s3ph4 and contributors.
