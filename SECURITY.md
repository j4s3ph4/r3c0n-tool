# Security Policy

## Supported versions

Security fixes are developed against the latest code on the default branch. Feature branches are previews and may not have release-level guarantees.

## Reporting a vulnerability

Do not publish exploit details, credentials, private target information, or sensitive logs in a public issue. Use GitHub's private vulnerability reporting for this repository when enabled. If private reporting is unavailable, contact the repository maintainer through a private channel before public disclosure.

Include:
- A concise impact description.
- Affected commit or version.
- Reproduction steps using a local or explicitly authorized test environment.
- Minimal sanitized logs, if useful.

Allow reasonable time for investigation and a fix before public disclosure.

## Security design

- Active HTTP and TCP checks require an explicit local authorized-domain scope.
- TCP checks use a fixed port list, connection timeout, and pacing.
- HTTP requests are limited to HTTP(S); curl user configuration is disabled for requests initiated by the application.
- External requests use the host's normal network and DNS configuration. This tool does not provide anonymity, traffic obfuscation, or VPN functionality.
- Logs intentionally omit targets, URLs, command arguments, response bodies, credentials, and environment-variable values.
- On Unix-like systems, application state, scope, logs, and reports are stored with owner-only directory/file permissions where supported. Windows uses the current user's application-data directory and inherited Windows ACLs.
- No telemetry, background service, persistence, or automatic update mechanism is installed.

## Safe testing

Test only on systems you own or are explicitly authorized to assess. Use isolated local labs for security testing. Do not use this project for unauthorized access, disruption, credential attacks, stealth, persistence, or destructive activity.
