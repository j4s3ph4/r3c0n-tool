R3C0N-TOOL
� � �
A privacy-conscious, cross-platform reconnaissance CLI for authorized security work.
R3C0N-TOOL combines local system information, DNS resolution, passive certificate-transparency lookups, optional WHOIS, and bounded TCP/HTTP checks in one Rust command-line application.
Authorized use only. Test systems and domains you own or have explicit written permission to assess. The local scope allowlist is a safety guardrail; it does not grant permission.
Overview
Platform   Supported target
Android    Termux, ARM64 Linux      x86_64 and ARM64 macOS      Intel and Apple Silicon Windows    x86_64 Language   Rust License    GPL-3.0-only
Features
Interactive terminal menu and direct CLI commands.
Local operating-system and architecture information.
DNS resolution through the system resolver.
Passive certificate-transparency lookup through crt.sh.
Optional WHOIS lookup when a compatible client is installed.
Fixed-list, paced TCP connection checks with timeouts.
HTTP(S) response-header inspection and basic security-header observations.
Local DNS reports and privacy-conscious diagnostic logs.
Explicit local domain allowlist for active OSINT, TCP, and HTTP checks.
Unix shell and Windows PowerShell installation scripts.
R3C0N-TOOL is a reconnaissance and basic assessment utility---not a full vulnerability scanner or autonomous penetration-testing framework. It intentionally excludes exploit execution, credential attacks, stealth scanning, arbitrary-range scanning, persistence, and destructive testing.
Installation
Install Rust/Cargo, Git, curl, and the platform's required build tools. Review the source and installer before executing it. The installer scripts compile the checked-out source locally; they do not pipe a remote script directly into a shell.
Android --- Termux (ARM64)
Install Termux from a trusted source, then run:
pkg update -y
pkg install -y git rust curl
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
bash install.sh
The executable is installed to $PREFIX/bin/r3c0n. WHOIS support is optional.
Linux --- x86_64 / ARM64
Install Git, curl, a C build toolchain, and Rust/Cargo using your distribution packages or rustup.
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
bash install.sh
The executable is installed to ~/.local/bin/r3c0n. Add ~/.local/bin to your PATH if necessary.
Common build prerequisites:
# Debian / Ubuntu
sudo apt update && sudo apt install -y git curl build-essential

# Fedora
sudo dnf install -y git curl gcc

# Arch Linux
sudo pacman -S --needed git curl base-devel
Install Rust/Cargo separately if your distribution does not provide a suitable toolchain.
macOS --- Intel / Apple Silicon
Install Xcode Command Line Tools, Git, curl, and Rust/Cargo:
xcode-select --install
brew install git curl
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
bash install.sh
The executable is installed to ~/.local/bin/r3c0n.
Windows --- x86_64
Install Rust using rustup with the MSVC toolchain, Git for Windows, and ensure curl.exe is available.
Run in PowerShell:
git clone --depth 1 --branch feat/rust-termux-engine https://github.com/j4s3ph4/r3c0n-tool.git
Set-Location .\r3c0n-tool
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Ref feat/rust-termux-engine
The executable is installed under %LOCALAPPDATA%\Programs\r3c0n\r3c0n.exe. Add that directory to your user PATH to run r3c0n from any terminal.
Installer notes
Builds the checked-out source with cargo build --release --locked.
Refuses to update an existing checkout with uncommitted changes.
Supports selecting a branch or tag.
Does not require root or Administrator privileges.
Does not install services, scheduled tasks, background agents, telemetry, or automatic update checks.
Does not change machine-wide execution policy or system security settings.
For Unix-like systems, set R3C0N_REF before running install.sh to select a branch or tag. On Windows, pass -Ref <branch-or-tag> to install.ps1. Prefer a published release tag for stable deployments.
Configure authorized scope
Only add domains explicitly included in your written authorization:
r3c0n scope add example.com
r3c0n scope list
example.com is a placeholder. Replace it with an authorized domain; the example itself is not permission to test that domain.
Scope matching accepts the configured root and its true subdomains while rejecting suffix lookalikes. Scope is stored locally:
Linux, macOS, and Termux: $XDG_CONFIG_HOME/r3c0n/scope.txt, or ~/.config/r3c0n/scope.txt.
Windows: %APPDATA%\r3c0n\scope.txt.
Adding a domain to the scope file does not prove ownership or create authorization. Keep the allowlist restricted to the engagement's written scope.
Command reference
Command                      Purpose                       Requires configured scope
r3c0n                      Open the interactive menu                            No
r3c0n help                 Display help                                         No
r3c0n info                 Show local platform                                  No information
r3c0n dns <domain>         Resolve DNS using the                                No system resolver
r3c0n scope add <domain>   Add an authorized root                               No domain
r3c0n scope list           Display configured scope                             No
r3c0n osint <domain>       Certificate-transparency                            Yes and optional WHOIS lookup
r3c0n scan <domain>        Bounded TCP connection                              Yes checks
r3c0n web <http(s)-url>    Inspect HTTP and security                           Yes headers
r3c0n report <domain>      Save a local DNS report                              No
r3c0n logs path            Show the active log path                             No
r3c0n logs show            Display the active log                               No
r3c0n logs collect         Create a diagnostic bundle                           No
r3c0n logs clear           Clear the active log                                 No
Example workflow
r3c0n info
r3c0n dns example.com
r3c0n scope add example.com
r3c0n scope list
r3c0n osint example.com
r3c0n scan example.com
r3c0n web https://example.com
r3c0n report example.com
Use this workflow only after replacing the placeholder with an asset covered by your authorization. Active checks are restricted to configured scope.
Privacy and OPSEC
R3C0N-TOOL reduces unnecessary local data collection, but it does not make network activity anonymous, invisible, or untraceable.
Local protections
No telemetry, analytics, beaconing, automatic update checks, or background service.
Application logs omit target names, URLs, command arguments, response bodies, credentials, and environment-variable values.
Logs retain timestamps, limited command categories, and sanitized failure categories.
Unix-like private directories use owner-only permissions; private files use owner read/write permissions where supported.
Scope updates use a private temporary file and replacement operation.
Report and diagnostic files use create-new semantics to avoid accidental overwrites.
Diagnostic bundles contain platform/version metadata and logs. Review them before sharing.
Network visibility
DNS queries go to the device's configured resolver, which may log queried names.
Certificate-transparency lookups send the requested domain to the public crt.sh service.
WHOIS lookups send the requested domain to the relevant WHOIS service.
TCP and HTTP checks connect to the target and may be logged by the target, hosting provider, firewalls, and network operators.
HTTP requests use the host's normal proxy environment settings. Disabling curl configuration files does not hide your IP address.
The application does not provide VPN, Tor, proxy rotation, traffic obfuscation, or identity-hiding features.
Do not send confidential internal hostnames, customer data, or sensitive engagement details to public OSINT services. Use an approved internal process for private assets.
Local data locations
Configuration and scope: platform configuration directory under r3c0n/.
Logs and diagnostic bundles: platform state directory under r3c0n/logs/.
Reports: platform data directory under r3c0n/reports/.
On Unix-like systems, defaults are ~/.config/r3c0n, ~/.local/state/r3c0n, and ~/.local/share/r3c0n, unless the matching XDG environment variables are set. On Windows, application data is stored below the current user's %APPDATA% or %LOCALAPPDATA% directories.
Security design
Rust forbids unsafe code and denies ignored must_use results.
Active checks require configured scope and true root/subdomain matching.
HTTP URL parsing rejects user-info and invalid ports.
HTTP redirects are not followed; curl user configuration is disabled for application requests.
Network requests apply timeouts and response-size limits where applicable.
TCP checks use a fixed 12-port list, connection timeouts, and pacing.
Scope data is validated, privately stored, and safely replaced.
Local logs and reports use restrictive permissions and collision-resistant file creation.
Release builds enable LTO, stripped symbols, one codegen unit, abort-on-panic, and integer overflow checks.
These controls reduce risk; they do not replace written authorization, careful review, or testing in a safe environment. See SECURITY.md for vulnerability reporting.
Build and validate from source
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
GitHub Actions runs formatting, tests, Clippy, and release builds on Linux, macOS, and Windows. Installer scripts are provided for those platforms, but end-to-end installation on every host and architecture should be independently validated before production deployment.
Responsible use
Obtain written authorization before testing.
Keep all active checks within the agreed engagement scope.
Respect rate limits, service availability, and disclosure requirements.
Do not access, disrupt, or modify systems without permission.
Use isolated labs for learning and security experiments.
Never publish access tokens, credentials, private target data, or unredacted diagnostic bundles.
License
R3C0N-TOOL is licensed under GNU General Public License v3.0 only. See LICENSE and the official license text.
Copyright (C) 2026 j4s3ph4 and contributors.