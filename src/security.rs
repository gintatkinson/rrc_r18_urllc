//! RRC Security Management Interface
//!
//! Provides traits and abstractions for AS Security (Integrity Protection
//! and Ciphering) required by TS 33.501.

use core::fmt;

/// Length of the cryptographic key (e.g., 256 bits for AES-256)
pub const KEY_LEN: usize = 32;

/// A buffer to hold a cryptographic key, ensuring zeroization on drop.
pub struct CryptoKey {
    bytes: [u8; KEY_LEN],
}

impl CryptoKey {
    /// Create a new CryptoKey from an array of bytes
    pub fn new(bytes: [u8; KEY_LEN]) -> Self {
        Self { bytes }
    }
}

impl Drop for CryptoKey {
    fn drop(&mut self) {
        // Zeroize memory for safety-critical requirement.
        // In a real implementation we would use a crate like `zeroize`.
        for byte in self.bytes.iter_mut() {
            *byte = 0;
        }
    }
}

/// Security algorithms supported by the UE/gNB
/// Integrity Protection Algorithms (TS 33.501)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrityAlgorithm {
    /// Null Integrity (NIA0)
    Nia0,
    /// SNOW 3G Integrity (NIA1)
    Nia1,
    /// AES-CMAC Integrity (NIA2)
    Nia2,
    /// ZUC Integrity (NIA3)
    Nia3,
}

/// Ciphering Algorithms (TS 33.501)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CipheringAlgorithm {
    /// Null Ciphering (NEA0)
    Nea0,
    /// SNOW 3G Ciphering (NEA1)
    Nea1,
    /// AES-CTR Ciphering (NEA2)
    Nea2,
    /// ZUC Ciphering (NEA3)
    Nea3,
}

/// Errors arising from AS security operations.
#[derive(Debug)]
pub enum SecurityError {
    /// The required cryptographic key was not configured.
    KeyNotConfigured,
    /// The requested security algorithm is not supported by the provider.
    AlgorithmNotSupported(u8),
    /// Integrity check over the received MAC-I failed.
    AuthenticationFailed,
}

impl fmt::Display for SecurityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SecurityError::KeyNotConfigured => write!(f, "AS Security Key not configured"),
            SecurityError::AlgorithmNotSupported(algo) => {
                write!(f, "Algorithm ID {} not supported", algo)
            }
            SecurityError::AuthenticationFailed => write!(f, "MAC-I Verification Failed"),
        }
    }
}

/// A hardware-agnostic trait for AS Security
pub trait AsSecurityProvider {
    /// Configure the integrity (k_rrc_int) and ciphering (k_rrc_enc) keys for the AS layer.
    fn configure_keys(
        &mut self,
        k_rrc_int: CryptoKey,
        k_rrc_enc: CryptoKey,
    ) -> Result<(), SecurityError>;

    /// Protect the integrity of an outgoing RRC message and generate the MAC-I.
    fn protect_integrity(
        &self,
        payload: &[u8],
        count: u32,
        bearer: u8,
        direction: u8,
    ) -> Result<u32, SecurityError>;

    /// Verify the integrity of an incoming RRC message by matching the provided MAC-I.
    fn verify_integrity(
        &self,
        payload: &[u8],
        mac_i: u32,
        count: u32,
        bearer: u8,
        direction: u8,
    ) -> Result<bool, SecurityError>;

    /// Cipher or decipher the message payload in-place.
    fn cipher(
        &self,
        payload: &mut [u8],
        count: u32,
        bearer: u8,
        direction: u8,
    ) -> Result<(), SecurityError>;
}
