# Security Policy

Moonlight OS is open-source firmware that runs locally on an ESP32-S3
e-paper board. It has no cloud account system, and private inputs
(such as Wi-Fi configuration and personal sleep images) are injected
at build time through environment variables, never committed to this
repository.

## Reporting a vulnerability

If you find a security issue in Moonlight OS, please report it
through this repository:

- Preferred: open a private report via the repository's
  **Security → Report a vulnerability** page on GitHub, if available.
- Otherwise, open a [GitHub Issue](https://github.com/kinggoer2088/moonlight-os/issues)
  describing the problem. Please avoid including credentials, private
  network details, or personal data in a public issue.

Reports are handled on a best-effort basis. There is no bug bounty
program.

## Supported versions

Only the latest release is supported with fixes.
