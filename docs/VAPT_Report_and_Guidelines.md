# VAPT & OWASP Security Assessment Report — Label Studio

**Product:** Label Studio v0.2.0 (`VVS Innovations`)  
**Platform:** Windows (x64 & x86 native Rust binary)  
**Assessment Date:** December 26, 2026  
**Framework:** OWASP Top 10 (2021 / 2025 Desktop Profile), CWE Top 25, Local Data-Integrity & Zero-Network Verification

---

## 1. Executive Summary

A full static code security review, dependency tree audit, and data-integrity verification were performed on **Label Studio**.

- **Outbound Internet / Telemetry:** **NONE (100% offline, air-gapped desktop app).**
  - Verified zero HTTP clients (`reqwest`, `ureq`, `ehttp`, `hyper`, `curl`), zero TLS stacks (`rustls`, `native-tls`, `openssl`), and zero raw sockets (`TcpStream`, `UdpSocket`) in both source code and `Cargo.lock` dependency graph.
  - All Excel (`.xlsx`/`.xls`/`.ods`), CSV, JSON, image, barcode (1D/2D), PDF, PNG, SVG, and thermal printer streams (ZPL II, EPL2, TSPL2) are processed **exclusively in local RAM and local disk**.
- **Memory Safety:** **ZERO `unsafe` blocks** across all application source modules.
- **High/Medium Vulnerabilities Found:** 5 findings identified and **remediated immediately in code** prior to packaging.
- **Automated Test Suite:** 5 / 5 passing after remediation.

---

## 2. Findings & Applied Remediations

| ID | Severity | OWASP / CWE | Location | Issue Description | Remediation Applied | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **LS-01** | **HIGH** | A03:2021 / CWE-78 (OS Command Injection) | `src/renderer.rs` (`open_file_in_os`) | Previously invoked `cmd /C start "" <path>`; filenames containing `&`, `\|`, `^`, or `%` could be interpreted by `cmd.exe`. | Replaced `cmd.exe` shell invocation with direct `explorer.exe <path>`, `CREATE_NO_WINDOW` flag, file-existence check, and strict extension allowlist (`pdf`, `png`, `svg`, `zpl`, `epl`, `tspl`). | **FIXED** |
| **LS-02** | **HIGH** | A03:2021 / CWE-78 (Command / Script Injection) | `src/renderer.rs` (`dispatch_print_job`) | Previously interpolated `out_path` and `printer_name` directly inside a PowerShell `-Command "..."` string. | Replaced string interpolation with a **static PowerShell command** reading values from process environment variables (`$env:LS_JOB_PATH`, `$env:LS_PRINTER_NAME`), validated `printer_name` against `list_system_printers()`, and added `CREATE_NO_WINDOW`. | **FIXED** |
| **LS-03** | **MEDIUM** | A03:2021 / CWE-94 (Printer Command Injection) | `src/renderer.rs` (`build_zpl`, `build_epl2`, `build_tspl2`) | Unsanitized Excel/CSV cells containing `^`, `~`, `"`, or `\r\n` could inject arbitrary thermal printer commands (e.g., `^FS^XZ^XA...`). | Added `sanitize_zpl_field()` (strips `^`, `~`, control chars) and `sanitize_quoted_cmd()` (replaces `"` and strips newlines/control chars) on every dynamic field. | **FIXED** |
| **LS-04** | **MEDIUM** | A03:2021 / CWE-79 (SVG / XML Injection) | `src/renderer.rs` (`build_svg`) | Single/double quotes inside exported SVG `<text>` nodes were not escaped. | Added strict `xml_escape()` covering `&`, `<`, `>`, `"`, and `'`. | **FIXED** |
| **LS-05** | **MEDIUM** | A04:2021 / CWE-400 (Unbounded Resource / DoS) | `src/renderer.rs`, `src/database.rs`, `src/app.rs` | Opening crafted oversized images (decompression bombs), `.otd`, `.json`, or Excel files could exhaust system memory. | Added strict limits: **12 MB** max image size, **8192 × 8192 px** max decoded image dimension, **128 MB** max bitmap allocation (`image::Limits`), **16 MB** max `.otd`/`.json` document size, and **32 MB** max spreadsheet/CSV size. | **FIXED** |
| **LS-06** | **LOW** | A05:2021 (Config / Info Hygiene) | `src/renderer.rs`, `src/model.rs`, `src/templates.rs` | Old prototype temp dir (`opentender_jobs`) and sample URLs remained. | Updated temp dir to `label_studio_jobs` and replaced sample URLs with offline placeholder `https://example.com/item/...`. | **FIXED** |

---

## 3. OWASP Top 10 Checklist Summary

| Category | Status | Notes |
| :--- | :--- | :--- |
| **A01: Broken Access Control** | PASS | Per-user installation (`PrivilegesRequired=lowest`); no elevation required, no shared privileged services, no network listeners. |
| **A02: Cryptographic Failures** | PASS | No credentials stored, transmitted, or processed. No weak custom crypto used. |
| **A03: Injection** | PASS | All shell calls removed/parameterized via env vars; ZPL/EPL/TSPL and SVG/XML inputs sanitized. |
| **A04: Insecure Design** | PASS | Strict offline architecture; bounded file/image limits; undo/redo & non-destructive editing. |
| **A05: Security Misconfiguration** | PASS | No open ports, no debug console in release (`windows_subsystem = "windows"`), clean stripped release binary. |
| **A06: Vulnerable Components** | MONITOR | Pure Rust crates locked in `Cargo.lock`; run `cargo audit` periodically when updating dependencies. |
| **A07: Auth Failures** | N/A | Standalone local desktop tool with no accounts or login tokens. |
| **A08: Data Integrity Failures** | PASS | Schema-validated JSON (`.otd`), Excel/CSV typed parsing, barcode check-digit validation, PDF/ZPL output verification. |
| **A09: Logging & Monitoring** | PASS | No sensitive user data written to external logs; errors surface only in the local status bar. |
| **A10: SSRF** | PASS | Zero outbound HTTP/network capability in binary. |

---

## 4. Ongoing Security & VAPT Guidelines for VVS Innovations

1. **Before Every Release:**
   - Run `cargo test` and `cargo clippy --all-targets`.
   - Install and run `cargo audit` (`cargo install cargo-audit && cargo audit`) to check RustSec advisories.
   - Re-verify no network crates were added: `cargo tree | findstr /I "reqwest ureq hyper rustls openssl"`.
2. **Code Signing (Recommended for Public Distribution):**
   - Sign `LabelStudio.exe` and `LabelStudio_Setup_v0.2.0_x86_x64.exe` with an EV/OV Authenticode certificate (`signtool sign /fd SHA256 ...`) to prevent Windows SmartScreen warnings.
3. **SHA-256 Checksum Publication:**
   - Always publish `Get-FileHash -Algorithm SHA256 LabelStudio_Setup_v0.2.0_x86_x64.exe` alongside the installer so users can verify download integrity.
4. **Least-Privilege Installation:**
   - Keep `PrivilegesRequired=lowest` in `installer/LabelStudio.iss` so end users can install safely without local Administrator credentials.
5. **Untrusted Data Handling:**
   - Treat Excel/CSV/JSON files and `.otd` templates from external parties as untrusted; never re-introduce shell command string interpolation (`cmd /C`, `powershell -Command "...$var..."`) or unbounded `std::fs::read()`.
