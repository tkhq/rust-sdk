#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::unwrap_used)]
#![warn(missing_docs, clippy::pedantic)]
#![allow(clippy::missing_errors_doc, clippy::module_name_repetitions)]

use crate::errors::EnclaveEncryptError;

use std::ops::Deref;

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

/// See the [readme](README.md#hpke-configuration) for how to configure these value.
/// HPKE Key encapsulation mechanism
type Kem = hpke::kem::DhP256HkdfSha256;
/// HPKE Key encapsulation mechanism of `v2.0.0` bundles: `MLKEM768-P256`, KEM ID `0x0050`.
type PostQuantumKem = hpke::kem::MlKem768P256;
/// HPKE Authenticated Encryption Scheme
type Aead = hpke::aead::AesGcm256;
/// HPKE Key Derivation Function
type Kdf = hpke::kdf::HkdfSha256;
/// HPKE info
const TURNKEY_HPKE_INFO: &[u8] = b"turnkey_hpke";
/// Version of data sent in messages from server.
const DATA_VERSION: &str = "v1.0.0";
/// Version of data sent in messages from server, for bundles encrypted with [`PostQuantumKem`].
const POST_QUANTUM_DATA_VERSION: &str = "v2.0.0";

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
#[derive(PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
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
#[derive(PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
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
#[derive(PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerSendMsgV1 {
    /// Version of the data.
    version: String,
    /// Data sent by the enclave server. This is also the message used to produce `data_signature`.
    #[serde(with = "hex::serde")]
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
#[derive(PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerSendData {
    /// Encapsulation key used to generate the ciphertext.
    #[serde(with = "hex::serde")]
    encapped_public: Vec<u8>,
    /// Ciphertext from the server.
    /// This attribute serializes/deserializes between a hex-encoded string and bytes.
    #[serde(with = "hex::serde")]
    ciphertext: Vec<u8>,
    /// Organization making the request
    organization_id: String,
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
#[derive(PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerTargetMsgV1 {
    /// Version of the data.
    pub version: String,
    /// Data sent by the enclave server.
    #[serde(with = "hex::serde")]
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
#[derive(PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerTargetData {
    /// Target public key for client to encrypt to.
    pub target_public: P256Public,
    /// Organization making the request
    pub organization_id: String,
    /// User making the request
    pub user_id: String,
}

/// Signed `data` of an import bundle of any version. Same JSON as [`ServerTargetData`], whose
/// `P256Public` only fits `v1.0.0` target keys.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct TargetData {
    #[serde(with = "hex::serde")]
    target_public: Vec<u8>,
    organization_id: String,
    user_id: String,
}

/// Message from the client containing ciphertext and the associated
/// encapsulated key.
/// These attributes make the struct interoperable with JSON objects created
/// by the Go implementation of this library.
#[derive(PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientSendMsg {
    /// We assume this public key can be trusted because the request went through
    /// checks in the policy engine.
    #[serde(with = "hex::serde")]
    encapped_public: Vec<u8>,
    /// The encrypted message from the client.
    /// This attribute serializes/deserializes between a hex-encoded string and bytes.
    #[serde(with = "hex::serde")]
    ciphertext: Vec<u8>,
}

/// Target key pair that a client or the enclave decrypts one message with: a P-256 pair for
/// `v1.0.0` and earlier bundles, or an [`PostQuantumKem`] private key for `v2.0.0` bundles.
///
/// Signers persist it in org data as `EnclaveEncryptServerRecv`. The P-256 fields keep the layout
/// of `hpke` 0.10's `serde_impls`, and the post-quantum field is left out when empty, so P-256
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
    post_quantum_target_private: Option<<PostQuantumKem as KemTrait>::PrivateKey>,
}

impl TargetKeyPair {
    fn p256(
        target_private: <Kem as KemTrait>::PrivateKey,
        target_public: <Kem as KemTrait>::PublicKey,
    ) -> Self {
        Self {
            target_private: Some(target_private),
            target_public: Some(target_public),
            post_quantum_target_private: None,
        }
    }

    fn post_quantum(target_private: <PostQuantumKem as KemTrait>::PrivateKey) -> Self {
        Self {
            target_private: None,
            target_public: None,
            post_quantum_target_private: Some(target_private),
        }
    }

    /// Returns the version of the bundles this key pair decrypts, or `None` once it decrypted a
    /// message.
    fn data_version(&self) -> Option<&'static str> {
        if self.target_public.is_some() {
            Some(DATA_VERSION)
        } else if self.post_quantum_target_private.is_some() {
            Some(POST_QUANTUM_DATA_VERSION)
        } else {
            None
        }
    }

    /// Returns the target public key bytes, or `None` once the key pair decrypted a message.
    fn public_bytes(&self) -> Option<Vec<u8>> {
        if let Some(target_public) = &self.target_public {
            return Some(target_public.to_bytes().to_vec());
        }
        let target_private = self.post_quantum_target_private.as_ref()?;
        Some(PostQuantumKem::sk_to_pk(target_private).to_bytes().to_vec())
    }

    /// Decrypts `ciphertext` sent to this key pair with `purpose_binding`, then wipes the key
    /// pair. Returns `already_used` if it was wiped before.
    fn decrypt(
        &mut self,
        encapped_public: &[u8],
        ciphertext: &[u8],
        purpose_binding: &[u8],
        already_used: EnclaveEncryptError,
    ) -> Result<Vec<u8>, EnclaveEncryptError> {
        let plaintext = match (
            &self.target_private,
            &self.target_public,
            &self.post_quantum_target_private,
        ) {
            (Some(target_private), Some(target_public), None) => {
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
            (None, None, Some(target_private)) => {
                let encapped_public =
                    <PostQuantumKem as KemTrait>::EncappedKey::from_bytes(encapped_public)
                        .map_err(EnclaveEncryptError::InvalidEncappedKey)?;
                decrypt::<PostQuantumKem>(
                    &encapped_public,
                    target_private,
                    &PostQuantumKem::sk_to_pk(target_private),
                    ciphertext,
                    TURNKEY_HPKE_INFO,
                    purpose_binding,
                )
            }
            // A wiped key pair, or a mix of both schemes, which only a tampered record holds
            _ => return Err(already_used),
        };

        self.target_private = None;
        self.target_public = None;
        self.post_quantum_target_private = None;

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
