use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use dashmap::DashMap;
use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{DerSignature, SigningKey, VerifyingKey};
use p256::pkcs8::der::zeroize::Zeroizing;
use p256::pkcs8::{DecodePrivateKey, EncodePrivateKey, EncodePublicKey, LineEnding};
use rand::rngs::OsRng;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};

use crate::error::AppError;

/// Elliptic Curve Cryptography (NIST P-256 / ECDSA-SHA256) keypair used for:
/// 1. Asymmetric `ES256` JWT issuance & verification (eliminating symmetric secret sharing)
/// 2. Cryptographic tamper-evident signing of exported PDF market study reports
#[derive(Clone)]
pub struct EccKeyPair {
    signing_key: Arc<SigningKey>,
    verifying_key: VerifyingKey,
    private_pem: SecretString,
    public_pem: String,
    fingerprint: String,
}

impl std::fmt::Debug for EccKeyPair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EccKeyPair")
            .field("algorithm", &"ES256 / ECDSA-P256-SHA256")
            .field("fingerprint", &self.fingerprint)
            .field("private_pem", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

impl EccKeyPair {
    /// Generates a fresh cryptographically secure P-256 keypair via `OsRng`.
    pub fn generate() -> Result<Self, AppError> {
        let signing_key = SigningKey::random(&mut OsRng);
        Self::from_signing_key(signing_key)
    }

    /// Loads a P-256 private key from a PKCS#8 PEM `SecretString`.
    pub fn from_pkcs8_pem(pem: &SecretString) -> Result<Self, AppError> {
        let signing_key = SigningKey::from_pkcs8_pem(pem.expose_secret())
            .map_err(|err| AppError::internal(format!("invalid ECC P-256 PKCS#8 PEM: {err}")))?;
        Self::from_signing_key(signing_key)
    }

    fn from_signing_key(signing_key: SigningKey) -> Result<Self, AppError> {
        let verifying_key = *signing_key.verifying_key();
        let priv_pem: Zeroizing<String> =
            signing_key.to_pkcs8_pem(LineEnding::LF).map_err(|err| {
                AppError::internal(format!("failed to encode ECC private PEM: {err}"))
            })?;
        let public_pem = verifying_key
            .to_public_key_pem(LineEnding::LF)
            .map_err(|err| AppError::internal(format!("failed to encode ECC public PEM: {err}")))?;

        let mut hasher = Sha256::new();
        hasher.update(public_pem.as_bytes());
        let digest = hasher.finalize();
        let fingerprint = hex::encode(digest)[..16].to_owned();

        Ok(Self {
            signing_key: Arc::new(signing_key),
            verifying_key,
            private_pem: SecretString::from(priv_pem.to_string()),
            public_pem,
            fingerprint,
        })
    }

    pub fn private_pem(&self) -> &SecretString {
        &self.private_pem
    }

    pub fn public_pem(&self) -> &str {
        &self.public_pem
    }

    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    /// Computes SHA-256 hex digest and an ECDSA P-256 DER signature (Base64) over raw bytes.
    pub fn sign_bytes(&self, payload: &[u8]) -> (String, String) {
        let mut hasher = Sha256::new();
        hasher.update(payload);
        let sha256_hex = hex::encode(hasher.finalize());

        let sig: DerSignature = self.signing_key.sign(payload);
        let sig_b64 = BASE64_STANDARD.encode(sig.as_bytes());
        (sha256_hex, sig_b64)
    }

    /// Verifies an ECDSA P-256 Base64-encoded DER signature over raw bytes.
    pub fn verify_bytes(&self, payload: &[u8], signature_b64: &str) -> bool {
        let Ok(der_bytes) = BASE64_STANDARD.decode(signature_b64.trim()) else {
            return false;
        };
        let Ok(sig) = DerSignature::from_bytes(&der_bytes) else {
            return false;
        };
        self.verifying_key.verify(payload, &sig).is_ok()
    }
}

/// Detects Trojan Source (CVE-2021-42574) bidirectional control characters,
/// zero-width spoofing characters, and embedded NUL bytes.
pub fn contains_trojan_unicode(input: &str) -> bool {
    input.chars().any(is_dangerous_trojan_char)
}

pub fn is_dangerous_trojan_char(c: char) -> bool {
    matches!(
        c,
        '\u{0000}'             // NUL byte
        | '\u{061C}'           // Arabic Letter Mark
        | '\u{200B}'..='\u{200F}' // Zero-width space/joiners & LRM/RLM
        | '\u{202A}'..='\u{202E}' // Bidi LRE, RLE, PDF, LRO, RLO (Trojan Source)
        | '\u{2066}'..='\u{2069}' // Bidi LRI, RLI, FSI, PDI (Trojan Source)
        | '\u{FEFF}'           // Zero-width no-break space / BOM
    )
}

/// Validates that a string field contains no Trojan Source or NUL-byte payloads.
pub fn reject_trojan_text(field_name: &str, value: &str) -> Result<(), AppError> {
    if contains_trojan_unicode(value) {
        tracing::warn!(
            field = field_name,
            "blocked Trojan Source / bidirectional control character payload"
        );
        return Err(AppError::Validation(format!(
            "Forbidden Unicode control or bidirectional characters detected in '{field_name}'."
        )));
    }
    Ok(())
}

/// Distributed brute-force / credential-stuffing lockout tracker per account identifier.
#[derive(Clone)]
pub struct AccountLockout {
    entries: Arc<DashMap<String, LockoutState>>,
    max_failures: u32,
    lockout_duration: Duration,
}

#[derive(Debug, Clone)]
struct LockoutState {
    failures: u32,
    locked_until: Option<Instant>,
}

impl AccountLockout {
    pub fn new(max_failures: u32, lockout_duration: Duration) -> Self {
        Self {
            entries: Arc::new(DashMap::new()),
            max_failures,
            lockout_duration,
        }
    }

    /// Checks whether the account is currently locked out.
    pub fn check_locked(&self, normalized_email: &str) -> Result<(), u64> {
        let Some(entry) = self.entries.get(normalized_email) else {
            return Ok(());
        };
        if let Some(until) = entry.locked_until {
            let now = Instant::now();
            if until > now {
                let remaining = until.duration_since(now).as_secs().max(1);
                return Err(remaining);
            }
        }
        Ok(())
    }

    /// Records a failed login attempt and engages lockout if threshold is reached.
    pub fn record_failure(&self, normalized_email: &str) {
        let now = Instant::now();
        let mut entry = self
            .entries
            .entry(normalized_email.to_owned())
            .or_insert(LockoutState {
                failures: 0,
                locked_until: None,
            });

        if let Some(until) = entry.locked_until {
            if now >= until {
                entry.failures = 0;
                entry.locked_until = None;
            }
        }

        entry.failures = entry.failures.saturating_add(1);
        if entry.failures >= self.max_failures {
            entry.locked_until = Some(now + self.lockout_duration);
            tracing::warn!(
                failures = entry.failures,
                "account temporarily locked due to repeated failed login attempts"
            );
        }
    }

    /// Resets failure counters after a successful authentication.
    pub fn record_success(&self, normalized_email: &str) {
        self.entries.remove(normalized_email);
    }
}
