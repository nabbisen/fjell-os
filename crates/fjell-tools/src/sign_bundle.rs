//! RFC-v0.11-003: bundle signing pipeline; RFC-0.57-010: the signature covers a SHA-256 of the file.
//!
//! Provides these xtask subcommands:
//!
//! `cargo xtask key gen   --out <file>`          — generate encrypted signing key
//! `cargo xtask key show  --in  <file>`          — print public key fingerprint
//! `cargo xtask sign-bundle --bundle <f> --key <k> --out <sig>`
//! `cargo xtask verify-bundle-sig --bundle <f> --sig <s> --pubkey <hex>`
//!
//! ## What is signed
//!
//! The file's **SHA-256** (RFC-0.57-010 D1), with the key id, the algorithm and the time, under the domain string
//! `FJELL-BUNDLE-SIG-V2`. The key id is the first 16 bytes of the SHA-256 of the public key (D3). Schema 1 signed a
//! 256-bit FNV checksum, which was made to find accidental differences and does not stop a second file built on purpose
//! to have the same checksum; a file of schema 1 is refused by name and nothing reads both (D2).
//!
//! ## What the verifier checks (RFC-0.57-010 A2)
//!
//! Everything it reads: the length, the magic, the schema number, the key id (against the id made from `--pubkey`), the
//! algorithm, the reserved byte (must be zero), the digest (against the file) and the signature (over id, algorithm,
//! digest and time). The schema number and the reserved byte are not under the signature, so only these checks keep them
//! from being changed freely.

use sha2::{Digest, Sha256};
use std::fmt;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

// Domain separator for the signed message (RFC-v0.11-003 §2). `V2`: the digest is SHA-256 (RFC-0.57-010 D2).
const SIG_DOMAIN: &[u8] = b"FJELL-BUNDLE-SIG-V2";

// Magic for the SignedManifest wire format.
const SIGMANIFEST_MAGIC: u32 = 0xFB_51_53_01; // "FBQS1"
/// The schema this tool writes and the only one it reads.
const SIGMANIFEST_SCHEMA: u16 = 2;
/// The schema whose digest was not a cryptographic one; refused by name, with the reason in the message.
const SIGMANIFEST_SCHEMA_ONE: u16 = 1;
const SIG_ALG_ED25519: u8 = 1;

/// 128-byte on-wire signed manifest.
/// Layout: magic(4) schema(2) key_id(16) alg(1) reserved(1)
///         digest(32) signed_at_ns(8) signature(64) = 128 bytes.
pub const SIGMANIFEST_LEN: usize = 128;

// ── Why a signature was refused ──────────────────────────────────────────────

/// The reason a signature file was refused. One variant per check, so a test names the check that fired.
#[derive(Debug, PartialEq, Eq)]
enum SigError {
    WrongLength(usize),
    BadMagic,
    /// Schema 1: signed over a checksum that was never meant to resist forgery (RFC-0.57-010 D2).
    SchemaOne,
    UnknownSchema(u16),
    /// The id in the file is not the id made from the public key that was given (A2).
    KeyIdMismatch {
        in_file: [u8; 16],
        of_pubkey: [u8; 16],
    },
    UnsupportedAlgorithm(u8),
    ReservedNotZero(u8),
    /// The file is not the one whose SHA-256 the signature records.
    DigestMismatch {
        recorded: [u8; 32],
        actual: [u8; 32],
    },
    /// The Ed25519 signature does not verify over the id, algorithm, digest and time.
    SignatureInvalid,
}

impl fmt::Display for SigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SigError::WrongLength(n) => {
                write!(
                    f,
                    "a signature file is {SIGMANIFEST_LEN} bytes, this one is {n}"
                )
            }
            SigError::BadMagic => write!(f, "this is not a bundle signature file (bad magic)"),
            SigError::SchemaOne => write!(
                f,
                "schema 1 is refused: it signed a 256-bit FNV checksum of the file, which does not stop a second file \
                 built on purpose to have the same checksum (RFC-0.57-010); sign the file again with this tool, which \
                 writes schema 2 over its SHA-256"
            ),
            SigError::UnknownSchema(n) => {
                write!(
                    f,
                    "unknown schema {n}: this tool reads schema {SIGMANIFEST_SCHEMA} only"
                )
            }
            SigError::KeyIdMismatch { in_file, of_pubkey } => write!(
                f,
                "the signature names key id {}, and the public key given has key id {}",
                hex(in_file),
                hex(of_pubkey)
            ),
            SigError::UnsupportedAlgorithm(a) => write!(f, "unsupported algorithm {a}"),
            SigError::ReservedNotZero(b) => {
                write!(f, "the reserved byte is {b:#04x}, and must be zero")
            }
            SigError::DigestMismatch { recorded, actual } => write!(
                f,
                "the file is not the one that was signed: its SHA-256 is {}, the signature records {}",
                hex(actual),
                hex(recorded)
            ),
            SigError::SignatureInvalid => write!(
                f,
                "the signature does not verify with this public key over the digest, key id and time it records"
            ),
        }
    }
}

/// What a signature that verified was about: printed, so a person can compare it with what was published (D4).
#[derive(Debug, PartialEq, Eq)]
struct Verified {
    sha256: [u8; 32],
    key_id: [u8; 16],
}

// ── Public API ────────────────────────────────────────────────────────────────

pub fn cmd_key(sub: Option<&str>, args: &[String]) -> ExitCode {
    match sub {
        Some("gen") => key_gen(args),
        Some("show") => key_show(args),
        _ => {
            eprintln!("Usage: cargo xtask key <gen|show> [options]");
            ExitCode::FAILURE
        }
    }
}

pub fn cmd_sign_bundle(args: &[String]) -> ExitCode {
    // RFC-0.57-010 A3: the id is made from the key. A flag that let a signature carry another key's id is gone, and
    // `flag()` would ignore it silently, so it is named and refused.
    if args.iter().any(|a| a == "--key-id") {
        eprintln!(
            "sign-bundle: --key-id was removed (RFC-0.57-010): the key id is made from the key, and a signature that \
             names another key's id is refused by the verifier"
        );
        return ExitCode::FAILURE;
    }
    let bundle_path = flag(args, "--bundle");
    let key_path = flag(args, "--key");
    let out_path = flag(args, "--out");

    let (bundle_path, key_path, out_path) = match (bundle_path, key_path, out_path) {
        (Some(b), Some(k), Some(o)) => (b, k, o),
        _ => {
            eprintln!("Usage: cargo xtask sign-bundle --bundle <f> --key <k> --out <sig>");
            return ExitCode::FAILURE;
        }
    };

    let bundle_bytes = match fs::read(&bundle_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("sign-bundle: cannot read bundle: {}", e);
            return ExitCode::FAILURE;
        }
    };

    let (secret_seed, pubkey, plaintext) = match load_key(&key_path, args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("sign-bundle: {}", e);
            return ExitCode::FAILURE;
        }
    };
    if plaintext {
        eprintln!("{}", plaintext_key_warning(&key_path));
    }
    let key_id = key_id_from_pubkey(&pubkey);

    let digest = sha256(&bundle_bytes);

    // Build canonical message: SIG_DOMAIN || key_id || alg || digest || signed_at_ns
    let signed_at_ns: u64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);

    let message = build_signed_message(&key_id, &digest, signed_at_ns);

    // Sign using Ed25519
    let signature = ed25519_sign(&secret_seed, &message);

    // Write SignedManifest
    let manifest = build_sigmanifest(&key_id, &digest, signed_at_ns, &signature);

    if let Some(parent) = Path::new(&out_path).parent() {
        fs::create_dir_all(parent).ok();
    }
    match fs::write(&out_path, &manifest) {
        Ok(_) => {
            println!(
                "sign-bundle: wrote {} bytes to {}",
                manifest.len(),
                out_path
            );
            println!("sign-bundle: sha256 = {}", hex(&digest));
            println!("sign-bundle: key_id = {}", hex(&key_id));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("sign-bundle: write error: {}", e);
            ExitCode::FAILURE
        }
    }
}

pub fn cmd_verify_bundle_sig(args: &[String]) -> ExitCode {
    let bundle_path = flag(args, "--bundle");
    let sig_path = flag(args, "--sig");
    let pubkey_hex = flag(args, "--pubkey");

    let (bundle_path, sig_path, pubkey_hex) = match (bundle_path, sig_path, pubkey_hex) {
        (Some(b), Some(s), Some(p)) => (b, s, p),
        _ => {
            eprintln!(
                "Usage: cargo xtask verify-bundle-sig --bundle <f> --sig <s> --pubkey <hex32>"
            );
            return ExitCode::FAILURE;
        }
    };

    let bundle_bytes = match fs::read(&bundle_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("verify-bundle-sig: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let sig_bytes = match fs::read(&sig_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("verify-bundle-sig: {}", e);
            return ExitCode::FAILURE;
        }
    };

    let pubkey: [u8; 32] = match unhex32(&pubkey_hex) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("verify-bundle-sig: --pubkey: {}", e);
            return ExitCode::FAILURE;
        }
    };

    match verify_sigmanifest(&bundle_bytes, &sig_bytes, &pubkey) {
        Ok(v) => {
            // RFC-0.57-010 D4: what was checked, so it can be compared with what was published.
            println!("verify-bundle-sig: PASS");
            println!("verify-bundle-sig: sha256 = {}", hex(&v.sha256));
            println!("verify-bundle-sig: key_id = {}", hex(&v.key_id));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("verify-bundle-sig: FAIL — {}", e);
            ExitCode::FAILURE
        }
    }
}

// ── Key generation and management ────────────────────────────────────────────

fn key_gen(args: &[String]) -> ExitCode {
    let out_path = match flag(args, "--out") {
        Some(p) => p,
        None => {
            eprintln!("key gen: --out <file> required");
            return ExitCode::FAILURE;
        }
    };

    // Generate 32 random bytes as seed via getrandom
    let mut seed = [0u8; 32];
    match getrandom::getrandom(&mut seed) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("key gen: getrandom failed: {}", e);
            return ExitCode::FAILURE;
        }
    };

    let pubkey = ed25519_pubkey(&seed);
    let key_id = key_id_from_pubkey(&pubkey);

    let insecure = args.iter().any(|a| a == "--insecure-plaintext");

    let key_file: Vec<u8> = if insecure {
        // Legacy plaintext FJKY format — only for CI fixtures.
        let mut f = Vec::with_capacity(68);
        f.extend_from_slice(b"FJKY");
        f.extend_from_slice(&seed);
        f.extend_from_slice(&pubkey);
        f
    } else {
        // Encrypted FJK2 format (RFC-v0.16-006). Requires a passphrase.
        let pass = match crate::key_crypto::resolve_passphrase(args) {
            Some(p) => p,
            None => {
                eprintln!(
                    "key gen: {}",
                    crate::key_crypto::KeyCryptoError::NoPassphrase
                );
                eprintln!("key gen: (or pass --insecure-plaintext for an unencrypted CI fixture)");
                return ExitCode::FAILURE;
            }
        };
        let mut salt = [0u8; 16];
        let mut nonce = [0u8; 12];
        if getrandom::getrandom(&mut salt).is_err() || getrandom::getrandom(&mut nonce).is_err() {
            eprintln!("key gen: getrandom failed for salt/nonce");
            return ExitCode::FAILURE;
        }
        match crate::key_crypto::encrypt_key(&seed, &pubkey, &pass, &salt, &nonce) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("key gen: {}", e);
                return ExitCode::FAILURE;
            }
        }
    };

    if let Some(parent) = Path::new(&out_path).parent() {
        fs::create_dir_all(parent).ok();
    }
    match write_new_private_file(&out_path, &key_file) {
        Ok(_) => {
            println!(
                "key gen: wrote key to {} (mode 0600: only its owner can read it)",
                out_path
            );
            println!("key gen: public key = {}", hex(&pubkey));
            println!("key gen: key_id     = {}", hex(&key_id));
            if insecure {
                println!("key gen: WARNING: plaintext key (FJKY) — CI fixture only, do not deploy");
            } else {
                println!("key gen: encrypted at rest (FJK2, Argon2id + AES-256-GCM)");
            }
            ExitCode::SUCCESS
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            eprintln!(
                "key gen: {out_path} already exists, and this command does not write over a key (a key that is gone cannot be made again, \
                 and what was signed with it could no longer be checked). Choose another --out, or remove the file yourself if you mean to"
            );
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("key gen: write error: {}", e);
            ExitCode::FAILURE
        }
    }
}

/// Write `bytes` to a file that **did not exist**, readable and writable by its owner alone. The refusal to overwrite and the mode are made by the
/// same `open` (`O_CREAT | O_EXCL`, mode `0600`), so no other program can slip a file or a link in between a look and a write, and the key is never on
/// disk under a wider mode, not even for an instant. A link at `path`, even a dangling one, counts as existing.
fn write_new_private_file(path: &str, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)
}

fn key_show(args: &[String]) -> ExitCode {
    let in_path = match flag(args, "--in") {
        Some(p) => p,
        None => {
            eprintln!("key show: --in <file> required");
            return ExitCode::FAILURE;
        }
    };
    // For `key show` we only need the public key, which is stored cleartext
    // in both formats — no passphrase required.
    let pubkey = match read_pubkey_only(&in_path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("key show: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let key_id = key_id_from_pubkey(&pubkey);
    println!("public key : {}", hex(&pubkey));
    println!("key_id     : {}", hex(&key_id));
    ExitCode::SUCCESS
}

// ── Signing internals ─────────────────────────────────────────────────────────

/// Read only the public key, which is stored cleartext in both the
/// encrypted `FJK2` format (offset 34) and the plaintext `FJKY` format
/// (offset 36). No passphrase required.
fn read_pubkey_only(path: &str) -> Result<[u8; 32], String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read key file: {}", e))?;
    if crate::key_crypto::is_encrypted(&bytes) {
        if bytes.len() < 66 {
            return Err("truncated FJK2 key file".into());
        }
        return Ok(bytes[34..66].try_into().unwrap());
    }
    if bytes.len() < 68 || &bytes[..4] != b"FJKY" {
        return Err("invalid key file format (neither FJK2 nor FJKY)".into());
    }
    Ok(bytes[36..68].try_into().unwrap())
}

/// Load a key file, decrypting if it is the encrypted `FJK2` format.
/// Passphrase is resolved from `args` (`--passphrase`) or the
/// `FJELL_KEY_PASSPHRASE` environment variable.
///
/// The public key is stored in clear beside the secret, and nothing in either format binds the two. A file whose public key was exchanged
/// would sign under another key's id, so the public key is made from the secret again and must be the one in the file.
///
/// Returns the secret, the public key, and whether the file holds the secret **unencrypted** (`FJKY`): the caller says so each time such a key signs.
fn load_key(path: &str, args: &[String]) -> Result<([u8; 32], [u8; 32], bool), String> {
    let (seed, stored, plaintext) = read_key_file(path, args)?;
    let made = ed25519_pubkey(&seed);
    if made != stored {
        return Err(format!(
            "the key file is damaged or was changed: it holds public key {}, and its secret key makes {}",
            hex(&stored),
            hex(&made)
        ));
    }
    Ok((seed, made, plaintext))
}

/// What `sign-bundle` says **every time** it signs with a key that is stored unencrypted (KEY-016). `key gen` makes one only when asked by name
/// (`--insecure-plaintext`, for a test); a signature that a release leans on should not come from one.
fn plaintext_key_warning(path: &str) -> String {
    format!(
        "sign-bundle: WARNING: {path} holds its secret key unencrypted (FJKY): anybody who can read the file can sign as this key. \
         Fine for a test; a key that signs a release is stored encrypted (`cargo xtask key gen` without --insecure-plaintext)"
    )
}

/// The secret and the public key exactly as the file holds them, not checked against each other; and whether the file holds the secret unencrypted.
fn read_key_file(path: &str, args: &[String]) -> Result<([u8; 32], [u8; 32], bool), String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read key file: {}", e))?;

    if crate::key_crypto::is_encrypted(&bytes) {
        let pass = crate::key_crypto::resolve_passphrase(args)
            .ok_or_else(|| crate::key_crypto::KeyCryptoError::NoPassphrase.to_string())?;
        return crate::key_crypto::decrypt_key(&bytes, &pass)
            .map(|(seed, public)| (seed, public, false))
            .map_err(|e| e.to_string());
    }

    // Legacy plaintext FJKY
    if bytes.len() < 68 || &bytes[..4] != b"FJKY" {
        return Err("invalid key file format (neither FJK2 nor FJKY)".into());
    }
    let seed: [u8; 32] = bytes[4..36].try_into().unwrap();
    let pubkey: [u8; 32] = bytes[36..68].try_into().unwrap();
    Ok((seed, pubkey, true))
}

/// SHA-256 of `data`: the digest the signature covers, and the id of a key (RFC-0.57-010 D1, D3).
fn sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

/// A key's id: the first 16 bytes of the SHA-256 of its public key (RFC-0.57-010 D3). A person compares it by eye.
fn key_id_from_pubkey(pubkey: &[u8; 32]) -> [u8; 16] {
    sha256(pubkey)[..16].try_into().unwrap()
}

fn build_signed_message(key_id: &[u8; 16], digest: &[u8; 32], signed_at_ns: u64) -> Vec<u8> {
    let mut m = Vec::new();
    m.extend_from_slice(SIG_DOMAIN);
    m.extend_from_slice(key_id);
    m.push(SIG_ALG_ED25519);
    m.extend_from_slice(digest);
    m.extend_from_slice(&signed_at_ns.to_be_bytes());
    m
}

fn build_sigmanifest(
    key_id: &[u8; 16],
    digest: &[u8; 32],
    signed_at_ns: u64,
    signature: &[u8; 64],
) -> Vec<u8> {
    let mut m = Vec::with_capacity(SIGMANIFEST_LEN);
    m.extend_from_slice(&SIGMANIFEST_MAGIC.to_le_bytes());
    m.extend_from_slice(&SIGMANIFEST_SCHEMA.to_le_bytes());
    m.extend_from_slice(key_id);
    m.push(SIG_ALG_ED25519);
    m.push(0u8); // reserved
    m.extend_from_slice(digest);
    m.extend_from_slice(&signed_at_ns.to_le_bytes());
    m.extend_from_slice(signature);
    m
}

/// Check a signature file against the file it signs and the public key it must have been made with (RFC-0.57-010 A2).
///
/// Every field read is checked, in the order of the file: length, magic, schema, key id, algorithm, reserved byte,
/// digest, then the signature. Each check has its own error, so a test can tell which one refused.
fn verify_sigmanifest(
    bundle_bytes: &[u8],
    sig_bytes: &[u8],
    pubkey: &[u8; 32],
) -> Result<Verified, SigError> {
    if sig_bytes.len() != SIGMANIFEST_LEN {
        return Err(SigError::WrongLength(sig_bytes.len()));
    }
    let magic = u32::from_le_bytes(sig_bytes[0..4].try_into().unwrap());
    if magic != SIGMANIFEST_MAGIC {
        return Err(SigError::BadMagic);
    }
    let schema = u16::from_le_bytes(sig_bytes[4..6].try_into().unwrap());
    if schema == SIGMANIFEST_SCHEMA_ONE {
        return Err(SigError::SchemaOne);
    }
    if schema != SIGMANIFEST_SCHEMA {
        return Err(SigError::UnknownSchema(schema));
    }
    let key_id: [u8; 16] = sig_bytes[6..22].try_into().unwrap();
    let of_pubkey = key_id_from_pubkey(pubkey);
    if key_id != of_pubkey {
        return Err(SigError::KeyIdMismatch {
            in_file: key_id,
            of_pubkey,
        });
    }
    let alg = sig_bytes[22];
    if alg != SIG_ALG_ED25519 {
        return Err(SigError::UnsupportedAlgorithm(alg));
    }
    let reserved = sig_bytes[23];
    if reserved != 0 {
        return Err(SigError::ReservedNotZero(reserved));
    }
    let recorded: [u8; 32] = sig_bytes[24..56].try_into().unwrap();
    let signed_at_ns = u64::from_le_bytes(sig_bytes[56..64].try_into().unwrap());
    let signature: [u8; 64] = sig_bytes[64..128].try_into().unwrap();

    let actual = sha256(bundle_bytes);
    if actual != recorded {
        return Err(SigError::DigestMismatch { recorded, actual });
    }

    let message = build_signed_message(&key_id, &recorded, signed_at_ns);
    ed25519_verify(pubkey, &message, &signature).map_err(|_| SigError::SignatureInvalid)?;
    Ok(Verified {
        sha256: actual,
        key_id,
    })
}

// ── Ed25519 thin wrappers ─────────────────────────────────────────────────────

fn ed25519_pubkey(seed: &[u8; 32]) -> [u8; 32] {
    use fjell_sig_ed25519::Ed25519SigningKey;
    Ed25519SigningKey::from_seed(seed).public_key_bytes()
}

fn ed25519_sign(seed: &[u8; 32], message: &[u8]) -> [u8; 64] {
    use fjell_sig_ed25519::Ed25519SigningKey;
    Ed25519SigningKey::from_seed(seed).sign_message(message)
}

fn ed25519_verify(pubkey: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> Result<(), ()> {
    use fjell_sig_ed25519::Ed25519Provider;
    // Wrap the verify call through the provider's raw interface.
    // fjell-tools doesn't carry a fjell-keyring dependency; use the
    // lower-level dalek path directly from fjell-sig-ed25519.
    Ed25519Provider::verify_raw(pubkey, message, signature)
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn flag<'a>(args: &'a [String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == name)
        .and_then(|w| w.get(1))
        .cloned()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn unhex32(s: &str) -> Result<[u8; 32], String> {
    let bytes = unhex_bytes(s)?;
    bytes
        .try_into()
        .map_err(|_| "expected 32-byte (64-char) hex".into())
}

fn unhex_bytes(s: &str) -> Result<Vec<u8>, String> {
    // Checked first: slicing below would panic inside a character that is not ASCII, and `from_str_radix` accepts a leading `+`.
    if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid hex char".into());
    }
    if s.len() % 2 != 0 {
        return Err("odd-length hex".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "invalid hex char".into()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Offsets in the 128-byte signature file.
    const SCHEMA: usize = 4;
    const KEY_ID: usize = 6;
    const RESERVED: usize = 23;
    const DIGEST: usize = 24;
    const SIGNED_AT: usize = 56;
    const SIGNATURE: usize = 64;

    const BUNDLE: &[u8] = b"fake bundle payload for test";

    fn seed() -> [u8; 32] {
        let mut seed = [0u8; 32];
        getrandom::getrandom(&mut seed).unwrap();
        seed
    }

    /// Sign `file` correctly with `seed`, but let the signature carry `key_id` (the real one or a false one) and
    /// `signed_at_ns`. The signature is over exactly what the file says, so it is a *good* signature.
    fn sign_with_id(seed: &[u8; 32], key_id: &[u8; 16], file: &[u8], signed_at_ns: u64) -> Vec<u8> {
        let digest = sha256(file);
        let message = build_signed_message(key_id, &digest, signed_at_ns);
        let signature = ed25519_sign(seed, &message);
        build_sigmanifest(key_id, &digest, signed_at_ns, &signature)
    }

    fn signed(seed: &[u8; 32], file: &[u8]) -> (Vec<u8>, [u8; 32]) {
        let pubkey = ed25519_pubkey(seed);
        let id = key_id_from_pubkey(&pubkey);
        (sign_with_id(seed, &id, file, 123_456_789), pubkey)
    }

    // ── Criterion 1: the digest is the SHA-256 that `sha256sum` prints ──────────────

    /// FIPS 180-2 vectors. `printf abc | sha256sum` prints the first, `printf '' | sha256sum` the second.
    #[test]
    fn the_digest_is_sha256() {
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn a_key_id_is_the_first_sixteen_bytes_of_the_sha256_of_the_public_key() {
        let pubkey = [7u8; 32];
        assert_eq!(key_id_from_pubkey(&pubkey)[..], sha256(&pubkey)[..16]);
    }

    #[test]
    fn sign_verify_round_trip() {
        let (manifest, pubkey) = signed(&seed(), BUNDLE);
        assert_eq!(manifest.len(), SIGMANIFEST_LEN);
        let v = verify_sigmanifest(BUNDLE, &manifest, &pubkey).expect("round-trip must verify");
        // D4: what a person is shown is the file's SHA-256 and the id of the key that checked it.
        assert_eq!(v.sha256, sha256(BUNDLE));
        assert_eq!(v.key_id, key_id_from_pubkey(&pubkey));
    }

    // ── Criterion 2: one changed field, one refusal, each for its own reason ────────

    #[test]
    fn a_changed_byte_in_the_file_is_refused_as_a_digest_mismatch() {
        let (manifest, pubkey) = signed(&seed(), BUNDLE);
        let mut file = BUNDLE.to_vec();
        file[3] ^= 1;
        match verify_sigmanifest(&file, &manifest, &pubkey) {
            Err(SigError::DigestMismatch { recorded, actual }) => {
                assert_eq!(recorded, sha256(BUNDLE));
                assert_eq!(actual, sha256(&file));
            }
            other => panic!("expected DigestMismatch, got {other:?}"),
        }
        assert!(
            verify_sigmanifest(&file, &manifest, &pubkey)
                .unwrap_err()
                .to_string()
                .contains("not the one that was signed")
        );
    }

    #[test]
    fn a_changed_digest_in_the_signature_file_is_refused_as_a_digest_mismatch() {
        let (mut manifest, pubkey) = signed(&seed(), BUNDLE);
        manifest[DIGEST] ^= 1;
        assert!(matches!(
            verify_sigmanifest(BUNDLE, &manifest, &pubkey),
            Err(SigError::DigestMismatch { .. })
        ));
    }

    /// The digest check passes here (the file and the recorded digest agree), so only the signature can refuse: it was
    /// made over the old digest. This is the test that the digest is *under* the signature and not merely compared.
    #[test]
    fn a_digest_changed_to_match_a_changed_file_is_refused_by_the_signature() {
        let (mut manifest, pubkey) = signed(&seed(), BUNDLE);
        let other = b"a different file the attacker wants accepted";
        manifest[DIGEST..DIGEST + 32].copy_from_slice(&sha256(other));
        assert_eq!(
            verify_sigmanifest(other, &manifest, &pubkey),
            Err(SigError::SignatureInvalid)
        );
    }

    #[test]
    fn a_changed_key_id_is_refused_as_a_key_id_mismatch() {
        let (mut manifest, pubkey) = signed(&seed(), BUNDLE);
        manifest[KEY_ID] ^= 1;
        assert!(matches!(
            verify_sigmanifest(BUNDLE, &manifest, &pubkey),
            Err(SigError::KeyIdMismatch { .. })
        ));
    }

    /// Criterion 6: the signature is *good*. It was made with the right key, over exactly the false id the file names,
    /// the right digest and the right time, so the only thing wrong is the id. A corrupted file would fail for another
    /// reason and prove nothing.
    #[test]
    fn a_good_signature_that_names_another_keys_id_is_refused() {
        let seed = seed();
        let pubkey = ed25519_pubkey(&seed);
        let false_id = key_id_from_pubkey(&ed25519_pubkey(&self::seed()));
        assert_ne!(false_id, key_id_from_pubkey(&pubkey));
        let manifest = sign_with_id(&seed, &false_id, BUNDLE, 5);

        // The control: that signature verifies as a signature.
        let message = build_signed_message(&false_id, &sha256(BUNDLE), 5);
        assert!(
            ed25519_verify(&pubkey, &message, manifest[SIGNATURE..].try_into().unwrap()).is_ok(),
            "the control signature must be a good one"
        );
        // And the verifier still refuses it, naming both ids.
        match verify_sigmanifest(BUNDLE, &manifest, &pubkey) {
            Err(SigError::KeyIdMismatch { in_file, of_pubkey }) => {
                assert_eq!(in_file, false_id);
                assert_eq!(of_pubkey, key_id_from_pubkey(&pubkey));
            }
            other => panic!("expected KeyIdMismatch, got {other:?}"),
        }
    }

    #[test]
    fn a_changed_time_is_refused_by_the_signature() {
        let (mut manifest, pubkey) = signed(&seed(), BUNDLE);
        manifest[SIGNED_AT] ^= 1;
        assert_eq!(
            verify_sigmanifest(BUNDLE, &manifest, &pubkey),
            Err(SigError::SignatureInvalid)
        );
    }

    #[test]
    fn a_changed_signature_is_refused_by_the_signature_check() {
        let (mut manifest, pubkey) = signed(&seed(), BUNDLE);
        manifest[SIGNATURE] ^= 0xFF;
        assert_eq!(
            verify_sigmanifest(BUNDLE, &manifest, &pubkey),
            Err(SigError::SignatureInvalid)
        );
    }

    #[test]
    fn a_signature_made_with_another_key_is_refused_as_a_key_id_mismatch() {
        let (manifest, _) = signed(&seed(), BUNDLE);
        let other_pubkey = ed25519_pubkey(&seed());
        assert!(matches!(
            verify_sigmanifest(BUNDLE, &manifest, &other_pubkey),
            Err(SigError::KeyIdMismatch { .. })
        ));
    }

    // ── Criterion 3 and 6: the fields the signature does not cover ──────────────────

    /// A file whose schema number says 1 is refused by name, before anything else is read. (The test changes the schema
    /// number of a valid file; it does not rebuild an old schema 1 signature, because the checksum that schema signed is no longer in the tree.)
    #[test]
    fn a_schema_1_file_is_refused_by_name() {
        let (mut manifest, pubkey) = signed(&seed(), BUNDLE);
        manifest[SCHEMA..SCHEMA + 2].copy_from_slice(&1u16.to_le_bytes());
        let err = verify_sigmanifest(BUNDLE, &manifest, &pubkey).unwrap_err();
        assert_eq!(err, SigError::SchemaOne);
        let text = err.to_string();
        assert!(text.contains("schema 1 is refused"), "{text}");
        assert!(
            text.contains("FNV"),
            "the message must name the reason: {text}"
        );
        assert!(text.contains("sign the file again"), "{text}");
    }

    #[test]
    fn an_unknown_schema_is_refused() {
        for n in [0u16, 3, 0xFFFF] {
            let (mut manifest, pubkey) = signed(&seed(), BUNDLE);
            manifest[SCHEMA..SCHEMA + 2].copy_from_slice(&n.to_le_bytes());
            assert_eq!(
                verify_sigmanifest(BUNDLE, &manifest, &pubkey),
                Err(SigError::UnknownSchema(n))
            );
        }
    }

    #[test]
    fn a_reserved_byte_that_is_not_zero_is_refused() {
        let (mut manifest, pubkey) = signed(&seed(), BUNDLE);
        manifest[RESERVED] = 1;
        assert_eq!(
            verify_sigmanifest(BUNDLE, &manifest, &pubkey),
            Err(SigError::ReservedNotZero(1))
        );
    }

    #[test]
    fn a_wrong_length_magic_or_algorithm_is_refused() {
        let (manifest, pubkey) = signed(&seed(), BUNDLE);
        assert_eq!(
            verify_sigmanifest(BUNDLE, &manifest[..127], &pubkey),
            Err(SigError::WrongLength(127))
        );
        let mut m = manifest.clone();
        m[0] ^= 1;
        assert_eq!(
            verify_sigmanifest(BUNDLE, &m, &pubkey),
            Err(SigError::BadMagic)
        );
        let mut m = manifest.clone();
        m[22] = 2;
        assert_eq!(
            verify_sigmanifest(BUNDLE, &m, &pubkey),
            Err(SigError::UnsupportedAlgorithm(2))
        );
    }

    /// The domain string is part of the signed message, so a V1 signature over the same digest does not verify as V2.
    #[test]
    fn the_domain_string_says_v2() {
        assert_eq!(SIG_DOMAIN, b"FJELL-BUNDLE-SIG-V2");
        assert_eq!(SIGMANIFEST_SCHEMA, 2);
    }

    // ── A3: --key-id is gone ───────────────────────────────────────────────────────

    /// A real bundle and a real (plaintext fixture) key, so that without the refusal this command would succeed: the
    /// refusal is then the only thing that can make it fail, and the control shows it does succeed without the flag.
    #[test]
    fn sign_bundle_refuses_the_removed_key_id_flag() {
        let dir = std::env::temp_dir().join(format!("fjell-sign-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (bundle, key, out) = (dir.join("f.bin"), dir.join("k.key"), dir.join("f.sig"));
        std::fs::write(&bundle, BUNDLE).unwrap();
        let s = |p: &std::path::Path| p.to_str().unwrap().to_string();
        let gen_args: Vec<String> = vec!["--out".into(), s(&key), "--insecure-plaintext".into()];
        assert_eq!(cmd_key(Some("gen"), &gen_args), ExitCode::SUCCESS);
        let base: Vec<String> = [
            "--bundle",
            &s(&bundle),
            "--key",
            &s(&key),
            "--out",
            &s(&out),
        ]
        .iter()
        .map(|x| x.to_string())
        .collect();

        // With the removed flag: refused, and no signature file is written.
        let mut with_flag = base.clone();
        with_flag.extend([
            "--key-id".to_string(),
            "00112233445566778899aabbccddeeff".to_string(),
        ]);
        assert_eq!(cmd_sign_bundle(&with_flag), ExitCode::FAILURE);
        assert!(!out.exists(), "a refused command must write nothing");

        // The control: the same arguments without the flag sign.
        assert_eq!(cmd_sign_bundle(&base), ExitCode::SUCCESS);
        assert_eq!(std::fs::read(&out).unwrap().len(), SIGMANIFEST_LEN);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A key file whose stored public key belongs to another key: signing would succeed under that key's id. Both formats store the public
    /// key in clear, so both are tried. The control is the same file unchanged.
    #[test]
    fn a_key_file_whose_public_key_is_not_its_own_is_refused() {
        let dir = std::env::temp_dir().join(format!("fjell-key-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("k.key");
        let args: Vec<String> = vec!["--passphrase".into(), "a test passphrase".into()];
        let seed = seed();
        let own = ed25519_pubkey(&seed);
        let others = ed25519_pubkey(&self::seed());
        let plain = |public: &[u8; 32]| [&b"FJKY"[..], &seed[..], &public[..]].concat();
        let sealed = |public: &[u8; 32]| {
            crate::key_crypto::encrypt_key(&seed, public, b"a test passphrase", &[1; 16], &[2; 12])
                .unwrap()
        };
        for (good, changed, plaintext) in [
            (plain(&own), plain(&others), true),
            (sealed(&own), sealed(&others), false),
        ] {
            std::fs::write(&path, &good).unwrap();
            assert_eq!(
                load_key(path.to_str().unwrap(), &args),
                Ok((seed, own, plaintext))
            );
            std::fs::write(&path, &changed).unwrap();
            let e = load_key(path.to_str().unwrap(), &args).unwrap_err();
            assert!(e.contains("damaged or was changed"), "{e}");
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn hex_that_is_not_hex_is_refused_and_does_not_panic() {
        assert!(unhex32(&"+a".repeat(32)).is_err());
        assert!(unhex32(&format!("a\u{e9}{}", "0".repeat(61))).is_err());
    }

    #[test]
    fn unhex_round_trip() {
        let bytes = [0xABu8; 32];
        let s = hex(&bytes);
        let back = unhex32(&s).unwrap();
        assert_eq!(bytes, back);
    }
}
