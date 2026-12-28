# Security Policy

## Supported Versions

Only the latest release on `main` receives security fixes.

| Version | Supported |
| --- | --- |
| `1.6.x` (latest) | Yes |
| `< 1.6.0` | No |

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Instead, report vulnerabilities privately through [GitHub Security Advisories](https://github.com/koiwaumare/vane/security/advisories/new) with:

- A clear description of the issue and potential impact.
- Minimal reproduction steps or proof of concept.
- Affected Vane version and Windows build.

You can expect an initial acknowledgement within 72 hours.

## Local Security Architecture

- **Zero Telemetry:** Vane does not upload browsing history, bookmarks, notes, captures, or vault entries to external servers.
- **Vane Vault Encryption:** Saved credentials and TOTP secrets are encrypted locally using Windows **DPAPI** (`CryptProtectData` / `CryptUnprotectData`), bound to your OS user account.
- **Atomic Persistence:** Local state writes use `.tmp` + `.bak` replacement to reduce corruption risk on crash or power loss.
- **Anti-Popup & Clickjacking Defense:** Runtime guards enforce transient user-activation checks, abusive-experience blocking, invisible overlay neutralization, cross-origin iframe redirect guards, and default `rel="noopener noreferrer"`.
- **Vane Veil Isolation:** Private tabs use an isolated ephemeral browser context cleared when the last private tab closes.

## Release Integrity & Code Signing

- Every release publishes a `SHA256SUMS.txt` manifest so you can verify binaries with `Get-FileHash -Algorithm SHA256`.
- Authenticode signing secrets (`.pfx`, API keys, certificates) are never stored in this repository. The release workflow in `.github/workflows/release.yml` is pre-wired for optional secret-gated Windows Authenticode signing (Azure Trusted Signing or SignPath.io Foundation).
