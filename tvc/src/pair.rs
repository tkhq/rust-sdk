use crate::util::read_file_to_string;
use anyhow::{Context, anyhow};
use qos_p256::{P256Error, P256Pair};
use std::fmt::{self, Debug, Formatter};
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::str::FromStr;
use std::sync::Arc;
use zeroize::Zeroizing;

/// Boxed future returned by signing operations.
pub type SignerFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A signer for the QOS p256 operator scheme.
///
/// Implementations differ in where the key material lives — a local key
/// pair, or a Turnkey-hosted operator signing through the API — and callers
/// cannot tell them apart.
pub trait Signer: Send + Sync {
    /// Sign the given message.
    fn sign(&self, message: &[u8]) -> SignerFuture<'_, anyhow::Result<Vec<u8>>>;

    /// The operator public key in the qos composite form
    /// (encryption point ‖ signing point).
    fn public_key(&self) -> Vec<u8>;
}

/// A signer whose key material can also decrypt locally — a seed in memory
/// or a hardware device. Hosted operators sign through the API and can never
/// implement this.
pub trait Pair: Signer {
    /// Decrypt a qos p256 envelope addressed to this operator's
    /// encryption key.
    fn decrypt(&self, ciphertext: &[u8]) -> SignerFuture<'_, anyhow::Result<Zeroizing<Vec<u8>>>>;
}

/// A `qos_p256` failure. The inner error implements neither `Display` nor
/// `Error`, so it is carried by value and rendered from `Debug`; callers
/// attach the operation context.
// TODO: derive Display + Error in qos_p256 and chain the inner error as a
// #[source] instead.
#[derive(Debug, thiserror::Error)]
#[error("{0:?}")]
pub(crate) struct QosP256Error(pub(crate) P256Error);

/// A 32-byte master seed parsed from hex. Accepts surrounding whitespace and
/// an optional `0x` prefix. Zeroized on drop.
#[derive(Clone)]
pub struct HexSeed(Zeroizing<[u8; 32]>);

impl FromStr for HexSeed {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex_seed = s.trim();
        let hex_seed = hex_seed.strip_prefix("0x").unwrap_or(hex_seed);
        let bytes_seed: [u8; 32] = hex::decode(hex_seed)?
            .try_into()
            .map_err(|v: Vec<u8>| anyhow!("seed must be exactly 32 bytes, got {}", v.len()))?;

        Ok(Self(Zeroizing::new(bytes_seed)))
    }
}

// The seed must never reach debug output, so the derive is off the table.
impl Debug for HexSeed {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("HexSeed(..)")
    }
}

/// A local QOS P256 key pair.
#[derive(Clone)]
pub struct LocalPair {
    /// The actual pair is a singleton
    pair: Arc<P256Pair>,
}

impl LocalPair {
    /// Create a local signer from a file containing a 32 byte, hex encoded seed.
    ///
    /// # Errors
    /// Returns an error if the file cannot be read, the seed is invalid, or key derivation fails.
    pub async fn from_master_seed(path: &Path) -> anyhow::Result<Self> {
        let hex_seed = read_file_to_string(path).await?;
        Self::from_hex_seed(&hex_seed)
    }

    /// Create a local signer from a hex-encoded 32 byte seed string.
    ///
    /// # Errors
    /// Returns an error if the seed is invalid or key derivation fails.
    pub fn from_hex_seed(hex_seed: &str) -> anyhow::Result<Self> {
        Self::from_seed(&hex_seed.parse()?)
    }

    /// Create a local signer from a parsed master seed.
    ///
    /// # Errors
    /// Returns an error if the signing key cannot be derived from the seed.
    pub fn from_seed(seed: &HexSeed) -> anyhow::Result<Self> {
        let pair = P256Pair::from_master_seed(&seed.0)
            .map_err(|_| anyhow!("could not create key from seed"))?;

        Ok(Self {
            pair: Arc::new(pair),
        })
    }
}

impl Signer for LocalPair {
    fn sign(&self, message: &[u8]) -> SignerFuture<'_, anyhow::Result<Vec<u8>>> {
        // should be fine to "block" the executor here as the cli is essentially single-threaded anyway
        let signature = self
            .pair
            .sign(message)
            .map_err(|_| anyhow!("failed to sign with local signer"));

        Box::pin(async move { signature })
    }

    fn public_key(&self) -> Vec<u8> {
        self.pair.public_key().to_bytes()
    }
}

impl Pair for LocalPair {
    fn decrypt(&self, ciphertext: &[u8]) -> SignerFuture<'_, anyhow::Result<Zeroizing<Vec<u8>>>> {
        // Local decryption is CPU-bound and quick; blocking the executor is
        // fine for the same reason it is in [`Signer::sign`] above.
        let plaintext = self
            .pair
            .decrypt(ciphertext)
            .map_err(QosP256Error)
            .context("failed to decrypt with local signer");

        Box::pin(async move { plaintext })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_hex() -> String {
        "ab".repeat(32)
    }

    #[test]
    fn hex_seed_parses_bare_hex() {
        let seed: HexSeed = valid_hex().parse().unwrap();
        assert_eq!(*seed.0, [0xab; 32]);
    }

    #[test]
    fn hex_seed_ignores_0x_prefix_and_whitespace() {
        let seed: HexSeed = format!(" 0x{}\n", valid_hex()).parse().unwrap();
        assert_eq!(*seed.0, [0xab; 32]);
    }

    #[test]
    fn hex_seed_rejects_non_hex() {
        assert!("zz".repeat(32).parse::<HexSeed>().is_err());
    }

    #[test]
    fn hex_seed_rejects_wrong_length() {
        let err = "ab".repeat(31).parse::<HexSeed>().unwrap_err();
        assert!(err.to_string().contains("exactly 32 bytes"));
    }

    #[test]
    fn hex_seed_debug_redacts_the_seed() {
        let seed: HexSeed = valid_hex().parse().unwrap();
        assert_eq!(format!("{seed:?}"), "HexSeed(..)");
    }
}
