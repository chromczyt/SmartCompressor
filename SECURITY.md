# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| 1.x | ✅ Yes |

## Privacy & Local Execution

SmartCompressor runs **100% locally** on your machine. It does not collect analytics, telemetry, or upload user files. Network requests are only made in two explicit cases:
1. Checking `https://api.github.com/repos/chromczyt/SmartCompressor/releases/latest` on startup for update notifications.
2. Downloading FFmpeg Essentials from `https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip` **only when you explicitly click** *Auto-Install FFmpeg*.

## Reporting a Vulnerability

If you discover a security vulnerability (for example, archive extraction path handling or command execution issues), please **do not** open a public issue. Instead, report it privately via [GitHub Security Advisories](https://github.com/chromczyt/SmartCompressor/security/advisories/new) with reproduction details so it can be patched before disclosure.
