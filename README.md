# r3c0n-tool v2.0

A lightweight, dark terminal reconnaissance toolkit with a native Rust CLI for Termux, Linux and macOS. The existing Python interface is retained as a legacy component; the Rust engine is the recommended entry point.

## Features

- Interactive neon-green terminal menu.
- System and runtime information.
- DNS resolution using the platform resolver.
- HTTP response-header inspection via `curl`.
- Security-header presence checks (HSTS, CSP, frame, MIME, referrer and permissions policies).
- Timestamped local text reports in `~/r3c0n-reports`.
- No Rust third-party crates; small dependency footprint.
- Shell-free process invocation and input validation.

Only use against systems you own or have explicit authorization to assess. This tool performs basic reconnaissance; it does not exploit vulnerabilities, brute-force credentials, or scan arbitrary port ranges.

## Termux installation

```bash
pkg update -y
pkg install -y git rust curl
git clone https://github.com/j4s3ph4/r3c0n-tool.git
cd r3c0n-tool
cargo build --release
./target/release/r3c0n
```

## Linux / macOS

Install Rust, Git and curl, then clone this repository and run `cargo build --release` followed by `./target/release/r3c0n`.

## Commands

```text
r3c0n
r3c0n info
r3c0n dns example.com
r3c0n headers https://example.com
r3c0n web https://example.com
r3c0n report example.com
r3c0n --help
```

The `headers` and `web` commands require `curl`. Reports are written under `$HOME/r3c0n-reports`.

## Build checks

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## License

MIT. See [LISENSE](LISENSE).
