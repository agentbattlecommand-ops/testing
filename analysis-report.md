# StealthForge Analysis Report

## Mode: Auto

## Codebase Analysis

🌱 Greenfield project — no legacy code to analyze.

## Refined Mission

REFINED MISSION (auto-analyzed)

Original: Implement a secure CLI file encryptor/decryptor using ChaCha20-Poly1305 + Argon2 key derivation

Codebase Insights:
🌱 Greenfield project — no legacy code to analyze.

Refined Scope:
**Refined Mission Specification**

**1. Output Type**  
CLI tool (single binary, `stealthforge-crypt`)

**2. Target Language & Crates (exact versions)**  
- Rust 2021 edition, `rust-version = "1.70"`
- `chacha20poly1305 = "0.10"`
- `argon2 = { version = "0.5", features = ["std"] }`
- `clap = { version = "4.5", features = ["derive", "env"] }`
- `rand = "0.8"`
- `anyhow = "1.0"`
- `zeroize = "1.7"`
- `rpassword = "7.3"`

**3. Scope Boundaries**

**In scope:**
- Password-based encryption/decryption of single files
- Key derivation: Argon2id (19 MiB, 2 iterations, 1 thread)
- AEAD: ChaCha20-Poly1305 with 96-bit nonce
- File format: `[salt:16][nonce:12][ciphertext][tag:16]`
- Secure password entry via `rpassword` (interactive) or `--password` (for scripting)
- Overwrite protection (`--force` required to overwrite output)
- Proper zeroization of sensitive memory

**Out of scope:**
- Keyfiles, public-key cryptography, or hardware tokens
- Directory recursion or batch processing
- Compression
- Streaming / very large files (>2GB tested limit)
- TUI, GUI, REST API, or library interface
- Custom Argon2 parameters at runtime

**4. Concrete Acceptance Criteria**
- Round-trip encrypt → decrypt on a 10MB binary file returns byte-for-byte identical content
- Decryption with wrong password fails cleanly with "Authentication failed" (no partial output)
- Salt and nonce are randomly generated per encryption and never reused
- Sensitive data (password, key, buffer) is zeroized after use
- Clear, actionable error messages for all failure modes (file permissions, invalid format, etc.)

**5. Explicit Assumptions**
- Users will supply sufficiently strong passwords (>12 characters, high entropy)
- Default Argon2 parameters are acceptable for CLI interactive use
- No requirement for interoperability with other encryption tools
- Target platforms are modern Linux/macOS/Windows with Rust stable

Please review the specification above and explicitly confirm or request changes. Once you reply with confirmation, the mission will be locked and implementation can begin.