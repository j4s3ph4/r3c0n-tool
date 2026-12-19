# R3C0N-TOOL

[![Rust CI](https://github.com/j4s3ph4/r3c0n-tool/actions/workflows/rust.yml/badge.svg)](https://github.com/j4s3ph4/r3c0n-tool/actions/workflows/rust.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)

**A privacy-conscious, cross-platform reconnaissance CLI for authorized security work.**

R3C0N-TOOL combines local network information, DNS resolution, passive certificate-transparency lookups, optional WHOIS, and carefully bounded TCP/HTTP checks in one Rust command-line application.

> **Authorized use only.** Assess systems and domains you own or have explicit written permission to test. The local scope allowlist is a safety guardrail; it does not grant permission.

## At a glance

| Area | Support |
|---|---|
| Android | Termux on ARM64 |
| Linux | x86_64 and ARM64 |
| macOS | Intel and Apple Silicon |
| Windows | x86_64 |
| Implementation | Rust; build from source |
| License | GPL-3.0-only |

## Features

- Interactive terminal menu and direct CLI commands.
- Local OS and architecture information.
- DNS resolution using the system resolver.
- Passive certificate-transparency lookup through [crt.sh](https://crt.sh/).
- Optional WHOIS lookup when a compatible client is installed.
- Fixed-list, paced TCP connection checks with timeouts.
- HTTP(S) response-header inspection and basic security-header observations.
- Local DNS reports and privacy-conscious diagnostic logs.
- Explicit local domain allowlist for active OSINT, TCP, and HTTP checks.
- Cross-platform install scripts for Unix-like systems and Windows PowerShell.

**Project boundary:** R3C0N-TOOL is a reconnaissance and basic assessment utility, not a full vulnerability scanner or autonomous penetration-testing framework. It intentionally excludes exploit execution, password/credential attacks, stealth scanning, arbitrary-range scanning, persistence, and destructive testing.

## Quick install

Install Rust/Cargo, Git, and the platform prerequisites first. Review the installer and source before running them. The scripts compile the checked-out source locally; they do not download and execute a shell pipeline.

### Android — Termux (ARM64)

Install Termux from a trusted source, then paste:

```bash
pkg update -y
pkg install -y git rust curl
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
bash install.sh
```

The binary is installed to `$PREFIX/bin/r3c0n`. WHOIS support is optional.

### Linux — x86_64 / ARM64

Install Git, curl, a C build toolchain, and Rust/Cargo using your distribution packages or [rustup](https://rustup.rs/).

```bash
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
bash install.sh
```

The binary is installed to `~/.local/bin/r3c0n`. Add `~/.local/bin` to your PATH if needed.

Common build prerequisites:

```bash
# Debian / Ubuntu
sudo apt update && sudo apt install -y git curl build-essential

# Fedora
sudo dnf install -y git curl gcc

# Arch Linux
sudo pacman -S --needed git curl base-devel
```

Install Rust/Cargo separately if your distribution packages do not provide a suitable toolchain.

### macOS — Intel / Apple Silicon

Install Xcode Command Line Tools, Git, curl, and Rust/Cargo:

```bash
xcode-select --install
brew install git curl
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
bash install.sh
```

The binary is installed to `~/.local/bin/r3c0n`.

### Windows — x86_64

Install [Rust using rustup](https://rustup.rs/) with the MSVC toolchain, [Git for Windows](https://git-scm.com/download/win), and ensure `curl.exe` is available.

In PowerShell:

```powershell
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
Set-Location .\r3c0n-tool
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Ref feat/rust-termux-engine
```

The executable is installed under `%LOCALAPPDATA%\Programs\r3c0n\r3c0n.exe`. Add that directory to your user PATH to run `r3c0n` from any terminal.

### Installer behavior

- Builds from the checked-out source with `cargo build --release --locked`.
- Refuses to update an existing checkout that has uncommitted changes.
- Uses a selected branch or tag; the commands above use the current development branch.
- Does not require root/Administrator privileges.
- Does not install services, scheduled tasks, background agents, telemetry, or automatic update checks.
- Does not change machine-wide execution policy or system security settings.

For Unix-like systems, set `R3C0N_REF` before running `install.sh` to select another branch or tag. On Windows, pass `-Ref <branch-or-tag>` to `install.ps1`. Once a stable release is published, prefer its release tag over the development branch.

## Launch the program

After installation, open a new terminal (or restart the current shell if the PATH was just updated) and run:

```bash
r3c0n
```

This starts the interactive terminal menu. From the menu, choose an available action and follow the prompts. To run a command directly without opening the menu, use `r3c0n help` to see the command list; for example:

```bash
r3c0n info
r3c0n dns example.com
r3c0n scope list
```

If the shell reports `r3c0n: command not found`, check that the install directory is on your PATH:

- **Termux:** the installer places the binary in `$PREFIX/bin`; reopen Termux and check with `command -v r3c0n`.
- **Linux / macOS:** add `$HOME/.local/bin` to PATH, then reopen the terminal. For Bash or Zsh, you can add `export PATH="$HOME/.local/bin:$PATH"` to the appropriate shell startup file.
- **Windows:** add `%LOCALAPPDATA%\Programs\r3c0n` to your user PATH, then open a new PowerShell window. Launch with `r3c0n.exe` or `r3c0n`.

To launch a locally built copy without installing it, run `cargo run --release --` from the repository directory (add a command such as `info` after `--` to run it directly).

## First run: configure authorized scope

Only add a domain that is explicitly included in your authorization:

```bash
r3c0n scope add example.com
r3c0n scope list
```

Replace `example.com` with an authorized domain. The example is a placeholder, not permission to test that domain.

Scope matching accepts the configured root and its true subdomains while rejecting suffix lookalikes. Scope is stored locally:

- Linux, macOS, and Termux: `$XDG_CONFIG_HOME/r3c0n/scope.txt`, or `~/.config/r3c0n/scope.txt`.
- Windows: `%APPDATA%\r3c0n\scope.txt`.

Adding a domain to the file does not prove ownership or create authorization. Keep the allowlist limited to the engagement's written scope.

## Command reference

| Command | Description | Scope |
|---|---|---:|
| `r3c0n` | Open the interactive menu | No |
| `r3c0n help` | Show help | No |
| `r3c0n info` | Show local platform information | No |
| `r3c0n dns <domain>` | Resolve DNS with the system resolver | No |
| `r3c0n scope add <domain>` | Add an authorized root domain | No |
| `r3c0n scope list` | Display configured scope | No |
| `r3c0n osint <domain>` | Certificate-transparency and optional WHOIS lookup | Yes |
| `r3c0n scan <domain>` | Bounded TCP connection checks | Yes |
| `r3c0n web <http(s)-url>` | Inspect HTTP headers and security headers | Yes |
| `r3c0n report <domain>` | Save a local DNS report | No |
| `r3c0n logs path` | Show the active log path | No |
| `r3c0n logs show` | Display the active log | No |
| `r3c0n logs collect` | Create a diagnostic bundle | No |
| `r3c0n logs clear` | Clear the active log | No |

### Example workflow

```bash
r3c0n info
r3c0n dns example.com
r3c0n scope add example.com
r3c0n scope list
r3c0n osint example.com
r3c0n scan example.com
r3c0n web https://example.com
r3c0n report example.com
```

Use the example workflow only after replacing the placeholder with an asset covered by your authorization. Active checks are intentionally limited to the configured scope.

## Privacy and OPSEC

R3C0N-TOOL reduces unnecessary local data collection, but **it does not make network activity anonymous, invisible, or untraceable**.

### Local protections

- No telemetry, analytics, beaconing, automatic update checks, or background service.
- Application logs omit target names, URLs, command arguments, response bodies, credentials, and environment-variable values.
- Logs retain timestamps, limited command categories, and sanitized failure categories.
- Unix-like private directories use owner-only permissions; private files use owner read/write permissions where supported.
- Scope updates use a private temporary file and replacement operation.
- Report and diagnostic files use create-new semantics to avoid accidental overwrites.
- Diagnostic bundles contain platform/version metadata and logs; review them before sharing.

### Network visibility

- DNS queries go to the device's configured resolver, which may log queried names.
- Certificate-transparency lookups send the requested domain to the public crt.sh service.
- WHOIS lookups send the requested domain to the relevant WHOIS service.
- TCP and HTTP checks connect to the target and may be logged by the target, hosting provider, firewalls, and network operators.
- HTTP requests use the host's normal proxy environment settings. Disabling curl configuration files does not hide your IP address.
- The application does not provide VPN, Tor, proxy rotation, traffic obfuscation, or identity-hiding features.

Do not send confidential internal hostnames, customer data, or sensitive engagement details to public OSINT services. Use an approved internal process for private assets.

### Local data locations

- Configuration and scope: platform configuration directory under `r3c0n/`.
- Logs and diagnostic bundles: platform state directory under `r3c0n/logs/`.
- Reports: platform data directory under `r3c0n/reports/`.

On Unix-like systems, defaults are `~/.config/r3c0n`, `~/.local/state/r3c0n`, and `~/.local/share/r3c0n`, unless the matching XDG environment variables are set. On Windows, application data is kept below the current user's `%APPDATA%` or `%LOCALAPPDATA%` directories.

## Security design

- Rust forbids unsafe code and denies ignored `must_use` results.
- Active checks require configured scope and true root/subdomain matching.
- HTTP URL parsing rejects user-info and invalid ports.
- HTTP redirects are not followed; curl user configuration is disabled for application requests.
- Network requests apply timeouts and response-size limits where applicable.
- TCP checks use a fixed 12-port list, connection timeouts, and pacing.
- Scope data is validated, privately stored, and safely replaced.
- Local logs and reports use restrictive permissions and collision-resistant file creation.
- Release builds enable LTO, stripped symbols, one codegen unit, abort-on-panic, and integer overflow checks.

These controls reduce risk; they do not replace written authorization, careful review, or testing in a safe environment. See [SECURITY.md](SECURITY.md) for vulnerability reporting.

## Build and validate from source

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

GitHub Actions runs formatting, tests, Clippy, and release builds on Linux, macOS, and Windows. Installer scripts are provided for those platforms, but end-to-end installation on every host/architecture should be independently validated before production deployment.

## Responsible use

1. Obtain written authorization before testing.
2. Keep all active checks within the agreed engagement scope.
3. Respect rate limits, service availability, and disclosure requirements.
4. Do not access, disrupt, or modify systems without permission.
5. Use isolated labs for learning and security experiments.
6. Never publish access tokens, credentials, private target data, or unredacted diagnostic bundles.

## License

R3C0N-TOOL is licensed under **GNU General Public License v3.0 only**. See [LICENSE](LICENSE) and the [official license text](https://www.gnu.org/licenses/gpl-3.0.html).

Copyright (C) 2026 j4s3ph4 and contributors.
