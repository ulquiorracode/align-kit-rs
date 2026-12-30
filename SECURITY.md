# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `0.1.x` | Yes |

## Reporting a Vulnerability

Because `align-kit` encapsulates low-level `unsafe` memory allocation and alignment invariants, any soundness issue, undefined behavior (UB), or layout overflow bug is treated as a high-priority security issue.

Please **do not** open a public issue for soundness or security vulnerabilities. Instead, report them privately via GitHub Security Advisories on this repository.

Include:
- A minimal reproduction (ideally runnable under `cargo miri test`).
- Target architecture (`x86_64`, `aarch64`, etc.) and Rust toolchain version.
- Observed vs. expected behavior.
