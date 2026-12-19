# r3c0n-tool v2.1

A native Rust reconnaissance and OSINT toolkit for Termux, Linux and macOS. Includes passive public-data collection and bounded, explicitly scoped network checks. The legacy Python interface remains in the repository.

## Capabilities

- Interactive neon-green terminal UI and CLI.
- DNS resolution and local system profile.
- Passive certificate-transparency hostname discovery through crt.sh.
- WHOIS lookup when the `whois` utility is installed.
- Rate-limited TCP connect checks against 12 common service ports.
- HTTP response headers and basic security-header presence audit.
- Timestamped local DNS reports.
- Explicit domain scope allowlist for active checks.
- No exploit delivery, credential attacks, stealth, persistence or destructive testing.

**Authorization:** Only test assets you own or have written permission to assess. Add the authorized root domain to scope before running OSINT or active network checks. Subdomains of an approved root are included.

## Termux installation

```bash
pkg update -y
pkg install -y git rust curl whois
git clone https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
cargo build --release
./target/release/r3c0n
```

## Commands

```text
r3c0n
r3c0n info
r3c0n dns example.com
r3c0n scope add example.com
r3c0n scope list
r3c0n osint example.com
r3c0n scan example.com
r3c0n web https://example.com
r3c0n report example.com
```

The `osint`, `scan`, `web`, and `headers` checks require the target to be inside the configured scope. Scope is stored in `~/.config/r3c0n/scope.txt`. The port check uses TCP connect attempts with a fixed small port list and delays; closed and filtered ports may not be distinguishable.

## Dependencies

Rust/Cargo and Git are required. `curl` is required for web-header and certificate-transparency lookups. `whois` is optional and used for registration data.

## Quality checks

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

## License

MIT. See [LISENSE](LISENSE).
