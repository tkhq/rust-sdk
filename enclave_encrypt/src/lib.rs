#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::unwrap_used)]
#![warn(missing_docs, clippy::pedantic)]
#![allow(clippy::missing_errors_doc, clippy::module_name_repetitions)]

use crate::errors::EnclaveEncryptError;

use std::ops::Deref;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use hpke::kem::MlKem1024P384;
use hpke::{Deserializable, Kem as KemTrait, OpModeR, OpModeS, Serializable};
use hybrid_array::Array;
use p256::PublicKey;
use p256::ecdsa::{
    DerSignature, Signature, SigningKey, VerifyingKey,
    signature::{Signer, Verifier},
};
use p256::elliptic_curve::sec1::ToSec1Point;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use zeroize::Zeroizing;

pub mod client;
pub mod errors;
pub mod purpose_binding;
mod quorum_public_key;
pub mod server;

pub use client::AuthenticationClient;
pub use client::ExportClient;
pub use client::ImportClient;
pub use quorum_public_key::QuorumPublicKey;

/// Re-export of the `hpke` crate, so callers can name the HPKE types that appear in
/// this crate's public API (for example
/// [`EnclaveEncryptClient::from_enclave_auth_key_and_target_key`](client::EnclaveEncryptClient::from_enclave_auth_key_and_target_key))
/// without having to depend on a matching `hpke` version themselves.
pub use hpke;

/// See the [readme](README.md#hpke-configuration) for how to configure these value.
/// HPKE Key encapsulation mechanism
///
/// This is the `Kem` used by every HPKE operation in this crate. It is public because it
/// appears in the signatures of [`EnclaveEncryptClient::from_enclave_auth_key_and_target_key`](client::EnclaveEncryptClient::from_enclave_auth_key_and_target_key)
/// and [`EnclaveEncryptServer::from_enclave_auth_key_and_target_key`](server::EnclaveEncryptServer::from_enclave_auth_key_and_target_key);
/// the trait providing `gen_keypair` and `derive_keypair` is re-exported as [`hpke::Kem`].
///
/// ```
/// use p256::ecdsa::SigningKey;
/// use turnkey_enclave_encrypt::client::EnclaveEncryptClient;
/// use turnkey_enclave_encrypt::{Kem, hpke::Kem as _};
///
/// let quorum_public_key = *SigningKey::from_slice(&[42u8; 32])
///     .unwrap()
///     .verifying_key();
///
/// // The HPKE target keypair, derived from a seed so the example is deterministic.
/// let (target_private, target_public) = Kem::derive_keypair(&[7u8; 32]);
///
/// let client = EnclaveEncryptClient::from_enclave_auth_key_and_target_key(
///     quorum_public_key,
///     target_public,
///     target_private,
/// );
/// let published = client.target().unwrap();
/// ```
pub type Kem = hpke::kem::DhP256HkdfSha256;
/// HPKE Authenticated Encryption Scheme
type Aead = hpke::aead::AesGcm256;
/// HPKE Key Derivation Function
type Kdf = hpke::kdf::HkdfSha256;
/// HPKE info
const TURNKEY_HPKE_INFO: &[u8] = b"turnkey_hpke";
/// Version of data sent in messages from server (v1.0.0)
const V1_DATA_VERSION: &str = "v1.0.0";
/// Version of data sent in messages from server (v2.0.0)
/// Contains a `scheme` field populated with one of [`V2EncryptionScheme`].
const V2_DATA_VERSION: &str = "v2.0.0";

/// Encryption scheme that `v2.0.0` bundles name in their signed data. Each scheme fixes the whole
/// HPKE suite: KEM, KDF, AEAD and info string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum V2EncryptionScheme {
    /// HPKE with the `MLKEM1024-P384` KEM, KEM ID `0x0051`
    /// (<https://www.iana.org/assignments/hpke/hpke.xhtml#hpke-kem-ids>)
    #[serde(rename = "MLKEM1024-P384")]
    MlKem1024P384,
}

/// Returns the version of a message that names `scheme`: messages naming a scheme are `v2.0.0`,
/// earlier ones name none.
fn version_from_scheme(scheme: Option<V2EncryptionScheme>) -> &'static str {
    match scheme {
        None => V1_DATA_VERSION,
        Some(_) => V2_DATA_VERSION,
    }
}

/// Encodes `bytes` for a message of `version`: unpadded base64url (RFC 4648 section 5) in
/// `v2.0.0` messages, hex in earlier ones.
fn encode_bytes(version: &str, bytes: &[u8]) -> String {
    if version == V2_DATA_VERSION {
        URL_SAFE_NO_PAD.encode(bytes)
    } else {
        hex::encode(bytes)
    }
}

/// Decodes bytes that [`encode_bytes`] encoded for a message of `version`.
fn decode_bytes(version: &str, encoded: &str) -> Result<Vec<u8>, EnclaveEncryptError> {
    match version {
        V1_DATA_VERSION => {
            hex::decode(encoded).map_err(|e| EnclaveEncryptError::HexDecode(e.to_string()))
        }
        V2_DATA_VERSION => URL_SAFE_NO_PAD
            .decode(encoded)
            .map_err(|e| EnclaveEncryptError::Base64UrlDecode(e.to_string())),
        _ => Err(EnclaveEncryptError::InvalidDataVersion),
    }
}

fn compress_p256_public(uncompressed_public: &[u8]) -> Result<Box<[u8]>, EnclaveEncryptError> {
    Ok(p256::PublicKey::from_sec1_bytes(uncompressed_public)
        .map_err(|e| EnclaveEncryptError::InvalidP256PublicKeySec1Encoding(e.to_string()))?
        .to_sec1_point(true)
        .to_bytes())
}

fn decompress_p256_public(compressed_public: &[u8]) -> Result<Box<[u8]>, EnclaveEncryptError> {
    Ok(p256::PublicKey::from_sec1_bytes(compressed_public)
        .map_err(|e| EnclaveEncryptError::InvalidP256PublicKeySec1Encoding(e.to_string()))?
        .to_sec1_point(false)
        .to_bytes())
}

/// Typed wrapper for p256 uncompressed public key bytes.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library by serializing/deserializing
/// between a hex-encoded string and public key bytes.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct P256Public(#[serde(with = "hex::serde")] pub [u8; 65]);
impl TryFrom<Vec<u8>> for P256Public {
    type Error = EnclaveEncryptError;
    fn try_from(vec: Vec<u8>) -> Result<Self, EnclaveEncryptError> {
        let inner = vec
            .try_into()
            .map_err(|_| EnclaveEncryptError::InvalidP256PublicKeyLength)?;
        Ok(Self(inner))
    }
}
impl Deref for P256Public {
    type Target = [u8; 65];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Typed wrapper for p256 signature bytes.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library by serializing/deserializing
/// between a hex-encoded string and signature bytes.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct P256Signature(#[serde(with = "hex::serde")] pub Vec<u8>);
impl From<Vec<u8>> for P256Signature {
    fn from(vec: Vec<u8>) -> Self {
        Self(vec)
    }
}
impl Deref for P256Signature {
    type Target = Vec<u8>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Message from the server.
#[derive(PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerSendMsg {
    /// Version of the data.
    version: Option<String>,
}

/// Message from the server with encapsulated key, quorum key signature over
/// encapsulated key and ciphertext.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library.
#[derive(PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerSendMsgV0 {
    /// Encapsulation key used to generate the ciphertext.
    encapped_public: P256Public,
    /// Quorum key signature over the encapsulation key.
    encapped_public_signature: P256Signature,
    /// Ciphertext from the server.
    /// This attribute serializes/deserializes between a hex-encoded string and bytes.
    #[serde(with = "hex::serde")]
    ciphertext: Vec<u8>,
}

/// Message from the server with data, the data's version, enclave quorum key, and the enclave
/// quorum key signature over the data.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "EncodedEnvelope", into = "EncodedEnvelope")]
pub struct ServerSendMsgV1 {
    /// Version of the data.
    version: String,
    /// Data sent by the enclave server. This is also the message used to produce `data_signature`.
    data: Vec<u8>,
    /// Enclave quorum key signature over the data.
    data_signature: P256Signature,
    /// Enclave quorum key public key.
    enclave_quorum_public: P256Public,
}

/// Data object from the server with the encapsulated public key, ciphertext,
/// and an organization ID.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "EncodedServerSendData", into = "EncodedServerSendData")]
pub struct ServerSendData {
    /// Encapsulation key used to generate the ciphertext.
    encapped_public: Vec<u8>,
    /// Ciphertext from the server.
    ciphertext: Vec<u8>,
    /// Organization making the request
    organization_id: String,
    /// Encryption scheme of `v2.0.0` bundles
    scheme: Option<V2EncryptionScheme>,
}

/// Message from the server.
#[derive(PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerTargetMsg {
    /// Version of the data.
    version: Option<String>,
}

/// Message from the server with a encryption target key  and a quorum key
/// signature over it.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library.
#[derive(PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerTargetMsgV0 {
    /// Target public key for client to encrypt to.
    pub target_public: P256Public,
    /// Signature over the servers public target key.
    pub target_public_signature: P256Signature,
}

/// Message from the server with data, the data's version, enclave quorum key, and the enclave
/// quorum key signature over the data.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "EncodedEnvelope", into = "EncodedEnvelope")]
pub struct ServerTargetMsgV1 {
    /// Version of the data.
    pub version: String,
    /// Data sent by the enclave server.
    pub data: Vec<u8>,
    /// Enclave quorum key signature over the data.
    pub data_signature: P256Signature,
    /// Enclave quorum key public key.
    pub enclave_quorum_public: P256Public,
}

/// Data object from the server with the target public key, organization ID,
/// and a user ID field.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "EncodedServerTargetData", into = "EncodedServerTargetData")]
pub struct ServerTargetData {
    /// Target public key for client to encrypt to: P-256 in `v1.0.0` bundles, `MLKEM1024-P384` in
    /// `v2.0.0` bundles.
    pub target_public: Vec<u8>,
    /// Organization making the request
    pub organization_id: String,
    /// User making the request
    pub user_id: String,
    /// Encryption scheme of `v2.0.0` bundles
    pub scheme: Option<V2EncryptionScheme>,
}

/// Message from the client containing ciphertext and the associated
/// encapsulated key.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "EncodedClientSendMsg", into = "EncodedClientSendMsg")]
pub struct ClientSendMsg {
    /// Encryption scheme of `v2.0.0` messages, from the import bundle the client encrypted to
    scheme: Option<V2EncryptionScheme>,
    /// We assume this public key can be trusted because the request went through
    /// checks in the policy engine.
    encapped_public: Vec<u8>,
    /// The encrypted message from the client.
    ciphertext: Vec<u8>,
}

/// JSON form of [`ServerSendMsgV1`] and [`ServerTargetMsgV1`], with `data` encoded correctly depending on version
/// (base64url for v2 bundles, hex for v1 bundles)
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct EncodedEnvelope {
    version: String,
    data: String,
    data_signature: P256Signature,
    enclave_quorum_public: P256Public,
}

impl TryFrom<EncodedEnvelope> for ServerSendMsgV1 {
    type Error = EnclaveEncryptError;
    fn try_from(encoded: EncodedEnvelope) -> Result<Self, EnclaveEncryptError> {
        Ok(Self {
            data: decode_bytes(&encoded.version, &encoded.data)?,
            version: encoded.version,
            data_signature: encoded.data_signature,
            enclave_quorum_public: encoded.enclave_quorum_public,
        })
    }
}

impl From<ServerSendMsgV1> for EncodedEnvelope {
    fn from(msg: ServerSendMsgV1) -> Self {
        Self {
            data: encode_bytes(&msg.version, &msg.data),
            version: msg.version,
            data_signature: msg.data_signature,
            enclave_quorum_public: msg.enclave_quorum_public,
        }
    }
}

impl TryFrom<EncodedEnvelope> for ServerTargetMsgV1 {
    type Error = EnclaveEncryptError;
    fn try_from(encoded: EncodedEnvelope) -> Result<Self, EnclaveEncryptError> {
        Ok(Self {
            data: decode_bytes(&encoded.version, &encoded.data)?,
            version: encoded.version,
            data_signature: encoded.data_signature,
            enclave_quorum_public: encoded.enclave_quorum_public,
        })
    }
}

impl From<ServerTargetMsgV1> for EncodedEnvelope {
    fn from(msg: ServerTargetMsgV1) -> Self {
        Self {
            data: encode_bytes(&msg.version, &msg.data),
            version: msg.version,
            data_signature: msg.data_signature,
            enclave_quorum_public: msg.enclave_quorum_public,
        }
    }
}

/// JSON form of [`ServerSendData`], with `encapped_public` and `ciphertext` encoded correctly depending on version
/// (base64url for v2 bundles, hex for v1 bundles)
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct EncodedServerSendData {
    encapped_public: String,
    ciphertext: String,
    organization_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scheme: Option<V2EncryptionScheme>,
}

impl TryFrom<EncodedServerSendData> for ServerSendData {
    type Error = EnclaveEncryptError;
    fn try_from(encoded: EncodedServerSendData) -> Result<Self, EnclaveEncryptError> {
        let version = version_from_scheme(encoded.scheme);
        Ok(Self {
            encapped_public: decode_bytes(version, &encoded.encapped_public)?,
            ciphertext: decode_bytes(version, &encoded.ciphertext)?,
            organization_id: encoded.organization_id,
            scheme: encoded.scheme,
        })
    }
}

impl From<ServerSendData> for EncodedServerSendData {
    fn from(data: ServerSendData) -> Self {
        let version = version_from_scheme(data.scheme);
        Self {
            encapped_public: encode_bytes(version, &data.encapped_public),
            ciphertext: encode_bytes(version, &data.ciphertext),
            organization_id: data.organization_id,
            scheme: data.scheme,
        }
    }
}

/// JSON form of [`ServerTargetData`], with bytes encoded for the version `scheme` implies.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct EncodedServerTargetData {
    target_public: String,
    organization_id: String,
    user_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scheme: Option<V2EncryptionScheme>,
}

impl TryFrom<EncodedServerTargetData> for ServerTargetData {
    type Error = EnclaveEncryptError;
    fn try_from(encoded: EncodedServerTargetData) -> Result<Self, EnclaveEncryptError> {
        Ok(Self {
            target_public: decode_bytes(
                version_from_scheme(encoded.scheme),
                &encoded.target_public,
            )?,
            organization_id: encoded.organization_id,
            user_id: encoded.user_id,
            scheme: encoded.scheme,
        })
    }
}

impl From<ServerTargetData> for EncodedServerTargetData {
    fn from(data: ServerTargetData) -> Self {
        Self {
            target_public: encode_bytes(version_from_scheme(data.scheme), &data.target_public),
            organization_id: data.organization_id,
            user_id: data.user_id,
            scheme: data.scheme,
        }
    }
}

/// JSON form of [`ClientSendMsg`]. `v2.0.0` messages carry `version` and `scheme`, and earlier
/// messages carry neither.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct EncodedClientSendMsg {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scheme: Option<V2EncryptionScheme>,
    encapped_public: String,
    ciphertext: String,
}

impl TryFrom<EncodedClientSendMsg> for ClientSendMsg {
    type Error = EnclaveEncryptError;
    fn try_from(encoded: EncodedClientSendMsg) -> Result<Self, EnclaveEncryptError> {
        let version = match encoded.version.as_deref() {
            // pre-v2 client messages don't have an explicit version field
            // So we set v1 if there is no scheme specified
            None => match encoded.scheme {
                None => V1_DATA_VERSION,
                Some(_) => return Err(EnclaveEncryptError::InvalidDataVersion),
            },
            // A `v2.0.0` message contains both `version` and `scheme`
            Some(V2_DATA_VERSION) => match encoded.scheme {
                Some(_) => V2_DATA_VERSION,
                None => return Err(EnclaveEncryptError::InvalidDataVersion),
            },
            // Any version that isn't "v2.0.0" is invalid
            Some(_) => return Err(EnclaveEncryptError::InvalidDataVersion),
        };

        Ok(Self {
            scheme: encoded.scheme,
            encapped_public: decode_bytes(version, &encoded.encapped_public)?,
            ciphertext: decode_bytes(version, &encoded.ciphertext)?,
        })
    }
}

impl From<ClientSendMsg> for EncodedClientSendMsg {
    fn from(msg: ClientSendMsg) -> Self {
        let version = version_from_scheme(msg.scheme);

        // A `v2.0.0` message has a scheme. Earlier messages don't.
        let version_field = if msg.scheme.is_some() {
            Some(V2_DATA_VERSION.to_string())
        } else {
            None
        };

        Self {
            version: version_field,
            scheme: msg.scheme,
            encapped_public: encode_bytes(version, &msg.encapped_public),
            ciphertext: encode_bytes(version, &msg.ciphertext),
        }
    }
}

/// Target key pair that a client or the enclave decrypts one message with: a P-256 pair for
/// `v1.0.0` and earlier bundles, or an `MLKEM1024-P384` private key for `v2.0.0` bundles.
///
/// Signers persist it in org data as `EnclaveEncryptServerRecv`. The P-256 fields keep the layout
/// of `hpke` 0.10's `serde_impls`, and the `MLKEM1024-P384` field is left out when empty, so P-256
/// key pairs serialize as they did in earlier releases.
#[derive(serde::Serialize, serde::Deserialize)]
struct TargetKeyPair {
    // The underlying types are zero on drop
    #[serde(serialize_with = "serialize_key", deserialize_with = "deserialize_key")]
    target_private: Option<<Kem as KemTrait>::PrivateKey>,
    #[serde(serialize_with = "serialize_key", deserialize_with = "deserialize_key")]
    target_public: Option<<Kem as KemTrait>::PublicKey>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_key",
        deserialize_with = "deserialize_key"
    )]
    ml_kem_1024_p384_target_private: Option<<MlKem1024P384 as KemTrait>::PrivateKey>,
}

impl TargetKeyPair {
    fn p256(
        target_private: <Kem as KemTrait>::PrivateKey,
        target_public: <Kem as KemTrait>::PublicKey,
    ) -> Self {
        Self {
            target_private: Some(target_private),
            target_public: Some(target_public),
            ml_kem_1024_p384_target_private: None,
        }
    }

    fn ml_kem_1024_p384(target_private: <MlKem1024P384 as KemTrait>::PrivateKey) -> Self {
        Self {
            target_private: None,
            target_public: None,
            ml_kem_1024_p384_target_private: Some(target_private),
        }
    }

    /// Returns the scheme of the `v2.0.0` bundles this key pair decrypts, or `None` for a P-256 key
    /// pair and once it decrypted a message.
    fn scheme(&self) -> Option<V2EncryptionScheme> {
        self.ml_kem_1024_p384_target_private
            .as_ref()
            .map(|_| V2EncryptionScheme::MlKem1024P384)
    }

    /// Returns the target public key bytes, or `None` once the key pair decrypted a message.
    fn public_bytes(&self) -> Option<Vec<u8>> {
        if let Some(target_public) = &self.target_public {
            return Some(target_public.to_bytes().to_vec());
        }
        let target_private = self.ml_kem_1024_p384_target_private.as_ref()?;
        Some(MlKem1024P384::sk_to_pk(target_private).to_bytes().to_vec())
    }

    /// Decrypts `ciphertext`, encrypted with `scheme` and `purpose_binding`, then wipes the key
    /// pair. Returns `already_used` if it was wiped before, and `SchemeMismatch` if `scheme`
    /// isn't this key pair's.
    fn decrypt(
        &mut self,
        scheme: Option<V2EncryptionScheme>,
        encapped_public: &[u8],
        ciphertext: &[u8],
        purpose_binding: &[u8],
        already_used: EnclaveEncryptError,
    ) -> Result<Vec<u8>, EnclaveEncryptError> {
        let plaintext = match (
            scheme,
            &self.target_private,
            &self.target_public,
            &self.ml_kem_1024_p384_target_private,
        ) {
            (None, Some(target_private), Some(target_public), None) => {
                let encapped_public = <Kem as KemTrait>::EncappedKey::from_bytes(encapped_public)
                    .map_err(EnclaveEncryptError::InvalidEncappedKey)?;
                decrypt::<Kem>(
                    &encapped_public,
                    target_private,
                    target_public,
                    ciphertext,
                    TURNKEY_HPKE_INFO,
                    purpose_binding,
                )
            }
            (Some(V2EncryptionScheme::MlKem1024P384), None, None, Some(target_private)) => {
                let encapped_public =
                    <MlKem1024P384 as KemTrait>::EncappedKey::from_bytes(encapped_public)
                        .map_err(EnclaveEncryptError::InvalidEncappedKey)?;
                decrypt::<MlKem1024P384>(
                    &encapped_public,
                    target_private,
                    &MlKem1024P384::sk_to_pk(target_private),
                    ciphertext,
                    TURNKEY_HPKE_INFO,
                    purpose_binding,
                )
            }
            (_, None, None, None) => return Err(already_used),
            // A message of another scheme, or a key pair mixing both schemes, which only a
            // tampered record holds
            _ => return Err(EnclaveEncryptError::SchemeMismatch),
        };

        self.target_private = None;
        self.target_public = None;
        self.ml_kem_1024_p384_target_private = None;

        plaintext
    }
}

/// Serializes an HPKE key in the layout of `hpke` 0.10's `serde_impls`: a tuple of the
/// key's bytes, which `Array` produces. See [Migrating away from the serde_impls feature].
///
/// [Migrating away from the serde_impls feature]: https://github.com/rozbb/rust-hpke/wiki/Migrating-away-from-the-serde_impls-feature/b8adfe94d526458924e48f4d88811d59ed03fb51
#[expect(
    clippy::ref_option,
    reason = "serde passes the field by reference, so the signature must take `&Option<K>`"
)]
fn serialize_key<K: Serializable, S: Serializer>(
    key: &Option<K>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let bytes = key.as_ref().map(|key| Zeroizing::new(key.to_bytes()));
    bytes.as_deref().serialize(serializer)
}

/// Deserializes a HPKE key written by [`serialize_key`]
fn deserialize_key<'de, K: Deserializable, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<K>, D::Error> {
    let Some(bytes) = Option::<Array<u8, K::OutputSize>>::deserialize(deserializer)? else {
        return Ok(None);
    };
    let bytes = Zeroizing::new(bytes);
    let key = K::from_bytes(&bytes).map_err(de::Error::custom)?;
    Ok(Some(key))
}

/// Signs bundle `data` with `enclave_auth_key`. Returns the DER signature and the uncompressed
/// quorum public key for the bundle envelope.
fn sign_envelope(
    enclave_auth_key: &SigningKey,
    data: &[u8],
) -> Result<(P256Signature, P256Public), EnclaveEncryptError> {
    let data_signature: Signature = enclave_auth_key.sign(data);
    let enclave_quorum_public = enclave_auth_key
        .verifying_key()
        .to_sec1_point(false)
        .to_bytes()
        .to_vec()
        .try_into()?;
    Ok((
        data_signature.to_der().to_bytes().to_vec().into(),
        enclave_quorum_public,
    ))
}

/// Checks that bundle `data` is signed by `enclave_auth_key`, which the envelope must also name
/// as `enclave_quorum_public`. A signature that isn't DER returns `invalid_signature`, and one
/// that doesn't verify returns `verification_failed`.
fn verify_envelope(
    enclave_auth_key: &VerifyingKey,
    data: &[u8],
    data_signature: &P256Signature,
    enclave_quorum_public: &P256Public,
    invalid_signature: EnclaveEncryptError,
    verification_failed: EnclaveEncryptError,
) -> Result<(), EnclaveEncryptError> {
    let signature = DerSignature::try_from(&data_signature[..]).map_err(|_| invalid_signature)?;
    let enclave_quorum_public = PublicKey::from_sec1_bytes(&**enclave_quorum_public)
        .map_err(|_| EnclaveEncryptError::InvalidEnclaveQuorumPublicKey)?;
    if VerifyingKey::from(enclave_quorum_public) != *enclave_auth_key {
        return Err(EnclaveEncryptError::InvalidEnclaveQuorumPublicKey);
    }
    enclave_auth_key
        .verify(data, &signature)
        .map_err(|_| verification_failed)
}

fn encrypt<K: KemTrait>(
    receiver_public: &K::PublicKey,
    plaintext: &[u8],
    info_string: &[u8],
    purpose_binding: &[u8],
) -> Result<(Vec<u8>, K::EncappedKey), EnclaveEncryptError> {
    let (encapped_public, mut sender_ctx) =
        hpke::setup_sender::<Aead, Kdf, K>(&OpModeS::Base, receiver_public, info_string)
            .map_err(|_| EnclaveEncryptError::FailedToSetupSendCtx)?;

    let aad = additional_associated_data::<K>(receiver_public, &encapped_public, purpose_binding);
    let ciphertext = sender_ctx
        .seal(plaintext, &aad)
        .map_err(|_| EnclaveEncryptError::FailedToEncrypt)?;

    Ok((ciphertext, encapped_public))
}

fn decrypt<K: KemTrait>(
    encapped_public: &K::EncappedKey,
    receiver_private: &K::PrivateKey,
    receiver_public: &K::PublicKey,
    ciphertext: &[u8],
    info_string: &[u8],
    purpose_binding: &[u8],
) -> Result<Vec<u8>, EnclaveEncryptError> {
    let mut receiver_ctx = hpke::setup_receiver::<Aead, Kdf, K>(
        &OpModeR::Base,
        receiver_private,
        encapped_public,
        info_string,
    )
    .map_err(|_| EnclaveEncryptError::ReceiveCtxSetupFail)?;

    let aad = additional_associated_data::<K>(receiver_public, encapped_public, purpose_binding);
    receiver_ctx
        .open(ciphertext, &aad)
        .map_err(|_| EnclaveEncryptError::FailedToDecrypt)
}

fn additional_associated_data<K: KemTrait>(
    receiver_public: &K::PublicKey,
    sender_public: &K::EncappedKey,
    purpose_binding: &[u8],
) -> Vec<u8> {
    sender_public
        .to_bytes()
        .iter()
        .chain(receiver_public.to_bytes().iter())
        .chain(purpose_binding)
        .copied()
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::{
        client::EnclaveEncryptClient, client::ReusableEnclaveEncryptClientSend,
        server::EnclaveEncryptServer, server::ReusableEnclaveEncryptServerRecv,
    };
    use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
    use qos_p256::P256Pair;

    use super::*;
    const FAKE_SEED: &[u8] = &[42; 32];

    fn quorum_pub() -> VerifyingKey {
        *SigningKey::from_slice(FAKE_SEED).unwrap().verifying_key()
    }

    fn quorum_priv() -> SigningKey {
        SigningKey::from_slice(FAKE_SEED).unwrap()
    }
    fn random_signature() -> P256Signature {
        let key = quorum_priv();
        let signature: Signature = key.sign(b"random");
        signature.to_der().to_bytes().to_vec().into()
    }

    // Returns a realistic secret byte vec: an API private key (P256)
    fn example_credential() -> Vec<u8> {
        hex::decode("67ee05fc3bdf4161bc70701c221d8d77180294cefcfcea64ba83c4d4c732fcb9").unwrap()
    }

    #[test]
    fn client_to_server_e2e() {
        let organization_id = "b676ee7c-7eb4-47f1-8e1c-ff0e68e376cd";
        let user_id = "ef7e305c-f085-4a32-accf-939d8373f2ac";
        let server = EnclaveEncryptServer::from_enclave_auth_key(
            quorum_priv(),
            organization_id.to_string(),
            Some(user_id.to_string()),
        );
        // Message with the servers encryption target
        let server_target = server.publish_target().unwrap();
        let server_target_bytes = serde_json::to_vec(&server_target).unwrap();
        // Persist server receiving side
        let mut server_recv = server.into_recv();

        let client = EnclaveEncryptClient::from_enclave_auth_key(quorum_pub());
        let client_ciphertext = client
            .encrypt(
                &example_credential(),
                &server_target_bytes,
                organization_id,
                user_id,
            )
            .unwrap();

        assert_eq!(
            server_recv.decrypt(&client_ciphertext).unwrap(),
            example_credential()
        );
        assert_eq!(
            server_recv.decrypt(&client_ciphertext),
            Err(EnclaveEncryptError::ServerAlreadyUsedToDecrypt)
        );
    }

    #[test]
    fn client_to_server_e2e_existing_target_key() {
        let organization_id = "b676ee7c-7eb4-47f1-8e1c-ff0e68e376cd";
        let user_id = "ef7e305c-f085-4a32-accf-939d8373f2ac";
        let server = EnclaveEncryptServer::from_enclave_auth_key(
            quorum_priv(),
            organization_id.to_string(),
            Some(user_id.to_string()),
        );
        // Message with the servers encryption target
        let server_target = server.publish_target().unwrap();
        let server_target_bytes = serde_json::to_vec(&server_target).unwrap();
        // Persist server receiving side
        let mut server_recv = server.into_recv();

        let (target_private, target_public) = Kem::gen_keypair();
        let client = EnclaveEncryptClient::from_enclave_auth_key_and_target_key(
            quorum_pub(),
            target_public,
            target_private,
        );
        let client_ciphertext = client
            .encrypt(
                &example_credential(),
                &server_target_bytes,
                organization_id,
                user_id,
            )
            .unwrap();

        assert_eq!(
            server_recv.decrypt(&client_ciphertext).unwrap(),
            example_credential()
        );
        assert_eq!(
            server_recv.decrypt(&client_ciphertext),
            Err(EnclaveEncryptError::ServerAlreadyUsedToDecrypt)
        );
    }

    #[test]
    fn client_to_server_reject_bad_server_target_signature() {
        let organization_id = "b676ee7c-7eb4-47f1-8e1c-ff0e68e376cd";
        let user_id = "ef7e305c-f085-4a32-accf-939d8373f2ac";
        let server = EnclaveEncryptServer::from_enclave_auth_key(
            quorum_priv(),
            organization_id.to_string(),
            Some(user_id.to_string()),
        );

        let mut server_target = server.publish_target().unwrap();
        server_target.data_signature = random_signature();
        let server_target_bytes = serde_json::to_vec(&server_target).unwrap();

        let client = EnclaveEncryptClient::from_enclave_auth_key(quorum_pub());
        assert_eq!(
            client.encrypt(
                &example_credential(),
                &server_target_bytes,
                organization_id,
                user_id
            ),
            Err(EnclaveEncryptError::ServerTargetSignatureVerificationFail),
        );
    }

    #[test]
    fn server_to_client_e2e() {
        let mut client = EnclaveEncryptClient::from_enclave_auth_key(quorum_pub());
        let client_target = client.target().unwrap();

        let organization_id = "b676ee7c-7eb4-47f1-8e1c-ff0e68e376cd";
        let (target_private, target_public) = Kem::gen_keypair();
        let server = EnclaveEncryptServer::from_enclave_auth_key_and_target_key(
            quorum_priv(),
            target_public,
            target_private,
            organization_id.to_string(),
            None,
        );
        let server_ciphertext = server
            .encrypt(&client_target, &example_credential())
            .unwrap();
        let server_ciphertext_bytes = serde_json::to_vec(&server_ciphertext).unwrap();
        assert_eq!(
            client
                .decrypt(&server_ciphertext_bytes, organization_id)
                .unwrap(),
            example_credential()
        );

        assert_eq!(
            client.decrypt(&server_ciphertext_bytes, organization_id),
            Err(EnclaveEncryptError::ClientAlreadyUsedToDecrypt)
        );
    }

    #[test]
    fn server_to_client_e2e_existing_target_key() {
        let quorum_pair = P256Pair::generate().unwrap();
        let mut client =
            EnclaveEncryptClient::from_enclave_auth_key(*quorum_pair.public_key().signing_key());
        let client_target = client.target().unwrap();

        let organization_id = "b676ee7c-7eb4-47f1-8e1c-ff0e68e376cd";
        let server = EnclaveEncryptServer::from_enclave_auth_key(
            quorum_pair.signing_key().clone(),
            organization_id.to_string(),
            None,
        );
        let server_ciphertext = server
            .encrypt(&client_target, &example_credential())
            .unwrap();
        let server_ciphertext_bytes = serde_json::to_vec(&server_ciphertext).unwrap();

        assert_eq!(
            client
                .decrypt(&server_ciphertext_bytes, organization_id)
                .unwrap(),
            example_credential()
        );

        assert_eq!(
            client.decrypt(&server_ciphertext_bytes, organization_id),
            Err(EnclaveEncryptError::ClientAlreadyUsedToDecrypt)
        );
    }

    #[test]
    fn server_to_client_reject_bad_encapped_public_signature() {
        let mut client = EnclaveEncryptClient::from_enclave_auth_key(quorum_pub());
        let client_target = client.target().unwrap();

        let organization_id = "b676ee7c-7eb4-47f1-8e1c-ff0e68e376cd";
        let server = EnclaveEncryptServer::from_enclave_auth_key(
            quorum_priv(),
            organization_id.to_string(),
            None,
        );
        let mut server_ciphertext = server
            .encrypt(&client_target, &example_credential())
            .unwrap();
        server_ciphertext.data_signature = random_signature();
        let server_ciphertext_bytes = serde_json::to_vec(&server_ciphertext).unwrap();

        assert_eq!(
            client.decrypt(&server_ciphertext_bytes, organization_id),
            Err(EnclaveEncryptError::ServerEncappedKeySignatureVerificationFail)
        );
    }

    // This test helps with debugging iframe code as well as isolating encrypt functionality.
    // If you need a recovery or auth bundle, place your public key in here and print the payload.
    #[test]
    fn produce_valid_base58check_auth_bundles() {
        let target_public_key = P256Public(hex::decode("04e866df39454a9942a110834b42d7ef50c2442bd625aa3b99af8fb665039d91e885a731d75f2f8cf1c9cc0e0e6720cf632e1a85182d39ac48f6efa551d5250733").unwrap().try_into().unwrap());
        let payload =
            EnclaveEncryptServer::auth_encrypt(&target_public_key, &example_credential()).unwrap();
        assert!(bs58::decode(payload).with_check(None).into_vec().is_ok());
    }

    #[test]
    fn auth_encrypt_e2e() {
        let mut client = EnclaveEncryptClient::from_enclave_auth_key(quorum_pub());
        let client_target = client.target().unwrap();

        let payload =
            EnclaveEncryptServer::auth_encrypt(&client_target, &example_credential()).unwrap();
        println!("{payload}");
        assert_eq!(client.auth_decrypt(&payload).unwrap(), example_credential());
    }

    // This might seem too specific but is necessary to test the base58 encoder we use.
    // If something changes when the crate is updated, affecting the payload, we should know about it.
    // It ensures the crate returns sane results for known test vectors.
    #[test]
    fn base58_payload_encoding() {
        assert_eq!(
            bs58::encode(hex::decode("04305e2b2473f058").unwrap()).into_string(),
            // Test vector obtained from https://www.better-converter.com/Encoders-Decoders/Base58Check-to-Hexadecimal-Decoder
            "he11owor1d".to_string(),
        );
        assert_eq!(
            bs58::encode(
                hex::decode("0062E907B15CBF27D5425399EBF6F0FB50EBB88F18C29B7D93").unwrap()
            )
            .into_string(),
            // Satoshi's wallet
            // Test vector obtained from http://lenschulwitz.com/base58
            "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".to_string(),
        );
    }

    #[test]
    fn client_to_reusable_server() {
        let plaintext = b"thirst mutilator";
        let quorum_key_pair = P256Pair::generate().unwrap();
        let quorum_public_key: QuorumPublicKey = quorum_key_pair.public_key().try_into().unwrap();
        let quorum_public_key_clone = quorum_public_key.clone();

        // Create a persistent server receiver from the quorum encryption secret
        let server: ReusableEnclaveEncryptServerRecv = (&quorum_key_pair).try_into().unwrap();

        // Client encrypts to server's stable target public key
        let client: ReusableEnclaveEncryptClientSend = quorum_public_key.into();
        let client_msg = client.encrypt(plaintext).unwrap();

        // Persistent server can decrypt without wiping
        assert_eq!(server.decrypt(&client_msg).unwrap(), plaintext);

        assert_eq!(client.quorum_public_key(), &quorum_public_key_clone);
    }
}
