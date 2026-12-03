//! Post-quantum export and import bundles (`v2.0.0`), encrypted with HPKE using the
//! `MLKEM768-P256` hybrid KEM.
//!
//! Bundles keep the JSON shape of `v1.0.0` bundles. Only `version` and the sizes of the
//! hex-encoded keys change. See the [readme](crate#post-quantum-bundles-v200) for the protocol.
//!
//! [`crate::ImportClient`] encrypts to `v2.0.0` import bundles with this scheme on its own. For
//! export, create an [`ExportClient`] from this module instead of [`crate::ExportClient`].
use std::mem;

use hpke::{Deserializable, Kem as KemTrait, OpModeR, OpModeS, Serializable};
use p256::ecdsa::{
    DerSignature, Signature, SigningKey, VerifyingKey,
    signature::{Signer, Verifier},
};
use zeroize::Zeroizing;

use crate::{
    P256Public, P256Signature, QuorumPublicKey, ServerSendMsgV1, ServerTargetMsgV1,
    TURNKEY_HPKE_INFO, client::EXPECTED_PRIVATE_KEY_BYTE_LENGTH, errors::EnclaveEncryptError,
};

/// HPKE key encapsulation mechanism: `MLKEM768-P256`, KEM ID `0x0050`.
type Kem = hpke::kem::MlKem768P256;
/// HPKE authenticated encryption scheme
type Aead = hpke::aead::AesGcm256;
/// HPKE key derivation function
type Kdf = hpke::kdf::HkdfSha256;
/// Version of bundles encrypted with this scheme.
pub(crate) const DATA_VERSION: &str = "v2.0.0";
/// Minimum input key material for `ExportClient::dangerous_from_bytes`: the 32-byte seed size of
/// an `MLKEM768-P256` private key.
const MIN_IKM_BYTE_LENGTH: usize = 32;

/// Signed `data` of a `v2.0.0` export bundle.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerSendData {
    #[serde(with = "hex::serde")]
    encapped_public: Vec<u8>,
    #[serde(with = "hex::serde")]
    ciphertext: Vec<u8>,
    organization_id: String,
}

/// Signed `data` of a `v2.0.0` import bundle.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerTargetData {
    #[serde(with = "hex::serde")]
    target_public: Vec<u8>,
    organization_id: String,
    user_id: String,
}

/// Ciphertext encrypted by a client to a `v2.0.0` import bundle.
#[derive(PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientSendMsg {
    /// Encapsulated key used to generate the ciphertext.
    #[serde(with = "hex::serde")]
    encapped_public: Vec<u8>,
    /// The encrypted message from the client.
    #[serde(with = "hex::serde")]
    ciphertext: Vec<u8>,
}

/// Client side of a `v2.0.0` export. Decrypts one bundle, encrypted by the enclave to this
/// client's target key.
pub struct ExportClient {
    enclave_auth_key: VerifyingKey,
    // Zeroized on drop
    target_private: <Kem as KemTrait>::PrivateKey,
}

impl ExportClient {
    /// Creates a client with a fresh target key pair. Takes the quorum public key that signs
    /// bundles (use `QuorumPublicKey::production_signer()`).
    pub fn new(quorum_public_key: &QuorumPublicKey) -> Result<Self, EnclaveEncryptError> {
        let (target_private, _) = Kem::gen_keypair();
        Ok(Self {
            enclave_auth_key: quorum_public_key.verifying_key()?,
            target_private,
        })
    }

    /// Creates a client whose target key pair is derived from `ikm` (input key material), so a
    /// client can be rebuilt to decrypt a bundle after the process that requested it has exited.
    /// `ikm` must be at least 32 bytes.
    ///
    /// WARNING: decrypt at most one bundle per `ikm`. Enclave-to-end-user secure channels assume
    /// one-shot encryption, and reusing `ikm` reuses the target key.
    pub fn dangerous_from_bytes(
        ikm: &[u8],
        quorum_public_key: &QuorumPublicKey,
    ) -> Result<Self, EnclaveEncryptError> {
        if ikm.len() < MIN_IKM_BYTE_LENGTH {
            return Err(EnclaveEncryptError::InputKeyMaterialTooShort(ikm.len()));
        }
        let (target_private, _) = Kem::derive_keypair(ikm);
        Ok(Self {
            enclave_auth_key: quorum_public_key.verifying_key()?,
            target_private,
        })
    }

    /// Returns the hex-encoded `MLKEM768-P256` target public key, ready to use in
    /// `EXPORT_WALLET` or `EXPORT_PRIVATE_KEY` activity params.
    #[must_use]
    pub fn target_public_key(&self) -> String {
        hex::encode(Kem::sk_to_pk(&self.target_private).to_bytes())
    }

    /// Decrypts a private key export bundle and returns the raw private key bytes.
    pub fn decrypt_private_key(
        self,
        export_bundle: &str,
        organization_id: &str,
    ) -> Result<Zeroizing<Vec<u8>>, EnclaveEncryptError> {
        let private_key = self.decrypt(export_bundle, organization_id)?;
        if private_key.len() != EXPECTED_PRIVATE_KEY_BYTE_LENGTH {
            return Err(EnclaveEncryptError::InvalidPrivateKeyByteLength);
        }
        Ok(private_key)
    }

    /// Decrypts a wallet export bundle and returns the mnemonic phrase.
    pub fn decrypt_wallet_mnemonic_phrase(
        self,
        export_bundle: &str,
        organization_id: &str,
    ) -> Result<Zeroizing<String>, EnclaveEncryptError> {
        into_utf8(self.decrypt(export_bundle, organization_id)?)
    }

    /// Decrypts a secret export bundle and returns the secret.
    pub fn decrypt_secret(
        self,
        export_bundle: &str,
        organization_id: &str,
    ) -> Result<Zeroizing<String>, EnclaveEncryptError> {
        into_utf8(self.decrypt(export_bundle, organization_id)?)
    }

    fn decrypt(
        self,
        export_bundle: &str,
        organization_id: &str,
    ) -> Result<Zeroizing<Vec<u8>>, EnclaveEncryptError> {
        let msg: ServerSendMsgV1 = serde_json::from_str(export_bundle)
            .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;
        verify_envelope(
            &self.enclave_auth_key,
            &msg.version,
            &msg.data,
            &msg.data_signature,
            &msg.enclave_quorum_public,
            EnclaveEncryptError::ServerEncappedKeySignatureVerificationFail,
        )?;
        let data: ServerSendData = serde_json::from_slice(&msg.data)
            .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;
        if data.organization_id != organization_id {
            return Err(EnclaveEncryptError::InvalidOrganization);
        }

        let encapped_public = <Kem as KemTrait>::EncappedKey::from_bytes(&data.encapped_public)
            .map_err(EnclaveEncryptError::InvalidPostQuantumEncappedKey)?;
        decrypt(
            &encapped_public,
            &self.target_private,
            &data.ciphertext,
            &[],
        )
    }
}

/// Encrypts `plaintext` to the target key of a `v2.0.0` import bundle, once the bundle is
/// verified as signed by `enclave_auth_key` for `organization_id` and `user_id`.
pub(crate) fn encrypt_to_import_bundle(
    enclave_auth_key: &VerifyingKey,
    plaintext: &[u8],
    import_bundle: &str,
    organization_id: &str,
    user_id: &str,
    purpose_binding: &[u8],
) -> Result<ClientSendMsg, EnclaveEncryptError> {
    let msg: ServerTargetMsgV1 = serde_json::from_str(import_bundle)
        .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;
    verify_envelope(
        enclave_auth_key,
        &msg.version,
        &msg.data,
        &msg.data_signature,
        &msg.enclave_quorum_public,
        EnclaveEncryptError::ServerTargetSignatureVerificationFail,
    )?;
    let data: ServerTargetData = serde_json::from_slice(&msg.data)
        .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;
    if data.organization_id != organization_id {
        return Err(EnclaveEncryptError::InvalidOrganization);
    }
    if data.user_id != user_id {
        return Err(EnclaveEncryptError::InvalidUser);
    }

    let target_public = <Kem as KemTrait>::PublicKey::from_bytes(&data.target_public)
        .map_err(EnclaveEncryptError::InvalidPostQuantumTarget)?;
    let (ciphertext, encapped_public) = encrypt(&target_public, plaintext, purpose_binding)?;
    Ok(ClientSendMsg {
        encapped_public: encapped_public.to_bytes().to_vec(),
        ciphertext,
    })
}

/// Enclave side of the scheme. Use it for a single send or a single receive.
pub struct EnclaveEncryptServer {
    // Zeroized on drop
    enclave_auth_key: SigningKey,
    // Zeroized on drop
    target_private: <Kem as KemTrait>::PrivateKey,
    organization_id: String,
    user_id: Option<String>,
}

impl EnclaveEncryptServer {
    /// Creates a server with a fresh target key pair. `enclave_auth_key` is the quorum signing
    /// secret derived from the quorum master seed.
    #[must_use]
    pub fn from_enclave_auth_key(
        enclave_auth_key: SigningKey,
        organization_id: String,
        user_id: Option<String>,
    ) -> Self {
        let (target_private, _) = Kem::gen_keypair();
        Self {
            enclave_auth_key,
            target_private,
            organization_id,
            user_id,
        }
    }

    /// Encrypts `plaintext` to `client_target`, an `MLKEM768-P256` public key, and returns a
    /// signed export bundle.
    pub fn encrypt(
        &self,
        client_target: &[u8],
        plaintext: &[u8],
    ) -> Result<ServerSendMsgV1, EnclaveEncryptError> {
        let client_target = <Kem as KemTrait>::PublicKey::from_bytes(client_target)
            .map_err(EnclaveEncryptError::InvalidPostQuantumTarget)?;
        let (ciphertext, encapped_public) = encrypt(&client_target, plaintext, &[])?;
        let data = serde_json::to_vec(&ServerSendData {
            encapped_public: encapped_public.to_bytes().to_vec(),
            ciphertext,
            organization_id: self.organization_id.clone(),
        })
        .map_err(|_| EnclaveEncryptError::FailedToSerializeData)?;

        let (data_signature, enclave_quorum_public) = sign(&self.enclave_auth_key, &data)?;
        Ok(ServerSendMsgV1 {
            version: DATA_VERSION.to_string(),
            data,
            data_signature,
            enclave_quorum_public,
        })
    }

    /// Returns a signed import bundle holding this server's target public key.
    pub fn publish_target(&self) -> Result<ServerTargetMsgV1, EnclaveEncryptError> {
        let user_id = self
            .user_id
            .clone()
            .ok_or(EnclaveEncryptError::InvalidUser)?;
        let data = serde_json::to_vec(&ServerTargetData {
            target_public: Kem::sk_to_pk(&self.target_private).to_bytes().to_vec(),
            organization_id: self.organization_id.clone(),
            user_id,
        })
        .map_err(|_| EnclaveEncryptError::FailedToSerializeData)?;

        let (data_signature, enclave_quorum_public) = sign(&self.enclave_auth_key, &data)?;
        Ok(ServerTargetMsgV1 {
            version: DATA_VERSION.to_string(),
            data,
            data_signature,
            enclave_quorum_public,
        })
    }

    /// Converts into the receiving side, to persist while waiting for the client's message.
    #[must_use]
    pub fn into_recv(self) -> EnclaveEncryptServerRecv {
        EnclaveEncryptServerRecv {
            target_private: self.target_private,
        }
    }
}

/// Receiving side of the enclave, after it published its target key. Decrypts one message.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct EnclaveEncryptServerRecv {
    #[serde(with = "private_key_seed")]
    target_private: <Kem as KemTrait>::PrivateKey,
}

impl EnclaveEncryptServerRecv {
    /// Decrypts a message from a client that was encrypted with `purpose_binding` appended to the
    /// AAD. Consumes the target key, so it decrypts at most one message.
    pub fn decrypt(
        self,
        msg: &ClientSendMsg,
        purpose_binding: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, EnclaveEncryptError> {
        let encapped_public = <Kem as KemTrait>::EncappedKey::from_bytes(&msg.encapped_public)
            .map_err(EnclaveEncryptError::InvalidPostQuantumEncappedKey)?;
        decrypt(
            &encapped_public,
            &self.target_private,
            &msg.ciphertext,
            purpose_binding,
        )
    }
}

/// Serializes an `MLKEM768-P256` private key as its 32-byte seed, so `EnclaveEncryptServerRecv`
/// can be persisted between publishing the target key and decrypting.
mod private_key_seed {
    use hpke::{Deserializable, Kem as KemTrait, Serializable};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use zeroize::Zeroizing;

    use super::Kem;

    pub fn serialize<S: Serializer>(
        key: &<Kem as KemTrait>::PrivateKey,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let mut seed = Zeroizing::new([0; 32]);
        key.write_exact(&mut *seed);
        seed.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<<Kem as KemTrait>::PrivateKey, D::Error> {
        let seed = Zeroizing::new(<[u8; 32]>::deserialize(deserializer)?);
        <Kem as KemTrait>::PrivateKey::from_bytes(&*seed).map_err(serde::de::Error::custom)
    }
}

/// Signs `data` with `enclave_auth_key`, returning the signature and the uncompressed public key
/// for a bundle envelope.
fn sign(
    enclave_auth_key: &SigningKey,
    data: &[u8],
) -> Result<(P256Signature, P256Public), EnclaveEncryptError> {
    let signature: Signature = enclave_auth_key.sign(data);
    let enclave_quorum_public = enclave_auth_key
        .verifying_key()
        .to_encoded_point(false)
        .as_bytes()
        .to_vec()
        .try_into()?;
    Ok((
        signature.to_der().as_bytes().to_vec().into(),
        enclave_quorum_public,
    ))
}

/// Checks that a bundle envelope is a `v2.0.0` envelope whose `data` is signed by
/// `enclave_auth_key`. A missing or bad signature returns `signature_error`.
fn verify_envelope(
    enclave_auth_key: &VerifyingKey,
    version: &str,
    data: &[u8],
    data_signature: &P256Signature,
    enclave_quorum_public: &P256Public,
    signature_error: EnclaveEncryptError,
) -> Result<(), EnclaveEncryptError> {
    if version != DATA_VERSION {
        return Err(EnclaveEncryptError::InvalidDataVersion);
    }
    if enclave_quorum_public[..] != *enclave_auth_key.to_encoded_point(false).as_bytes() {
        return Err(EnclaveEncryptError::InvalidEnclaveQuorumPublicKey);
    }
    let signature =
        DerSignature::try_from(&data_signature[..]).map_err(|_| signature_error.clone())?;
    enclave_auth_key
        .verify(data, &signature)
        .map_err(|_| signature_error)
}

fn encrypt(
    receiver_public: &<Kem as KemTrait>::PublicKey,
    plaintext: &[u8],
    purpose_binding: &[u8],
) -> Result<(Vec<u8>, <Kem as KemTrait>::EncappedKey), EnclaveEncryptError> {
    let (encapped_public, mut sender_ctx) =
        hpke::setup_sender::<Aead, Kdf, Kem>(&OpModeS::Base, receiver_public, TURNKEY_HPKE_INFO)
            .map_err(|_| EnclaveEncryptError::FailedToSetupSendCtx)?;

    let aad = additional_associated_data(&encapped_public, receiver_public, purpose_binding);
    let ciphertext = sender_ctx
        .seal(plaintext, &aad)
        .map_err(|_| EnclaveEncryptError::FailedToEncrypt)?;
    Ok((ciphertext, encapped_public))
}

fn decrypt(
    encapped_public: &<Kem as KemTrait>::EncappedKey,
    receiver_private: &<Kem as KemTrait>::PrivateKey,
    ciphertext: &[u8],
    purpose_binding: &[u8],
) -> Result<Zeroizing<Vec<u8>>, EnclaveEncryptError> {
    let mut receiver_ctx = hpke::setup_receiver::<Aead, Kdf, Kem>(
        &OpModeR::Base,
        receiver_private,
        encapped_public,
        TURNKEY_HPKE_INFO,
    )
    .map_err(|_| EnclaveEncryptError::ReceiveCtxSetupFail)?;

    let receiver_public = Kem::sk_to_pk(receiver_private);
    let aad = additional_associated_data(encapped_public, &receiver_public, purpose_binding);
    receiver_ctx
        .open(ciphertext, &aad)
        .map(Zeroizing::new)
        .map_err(|_| EnclaveEncryptError::FailedToDecrypt)
}

/// Same construction as `v1.0.0`: `encapped_public || receiver_public || purpose_binding`.
fn additional_associated_data(
    encapped_public: &<Kem as KemTrait>::EncappedKey,
    receiver_public: &<Kem as KemTrait>::PublicKey,
    purpose_binding: &[u8],
) -> Vec<u8> {
    [
        &encapped_public.to_bytes()[..],
        &receiver_public.to_bytes()[..],
        purpose_binding,
    ]
    .concat()
}

/// Moves decrypted bytes into a `String` without copying them.
fn into_utf8(mut plaintext: Zeroizing<Vec<u8>>) -> Result<Zeroizing<String>, EnclaveEncryptError> {
    match String::from_utf8(mem::take(&mut *plaintext)) {
        Ok(text) => Ok(Zeroizing::new(text)),
        Err(e) => {
            let error = EnclaveEncryptError::InvalidUtf8Bytes(e.utf8_error().to_string());
            // Zeroizes the rejected plaintext, which `FromUtf8Error` hands back.
            drop(Zeroizing::new(e.into_bytes()));
            Err(error)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::{ImportClient, purpose_binding};

    const MNEMONIC: &str = "remember wallet wallet remember";
    const PROPERTIES: &[(&str, &str)] = &[("kind", "credit-card")];
    /// Export bundle encrypted to the target key derived from the input key material `[7; 32]`,
    /// holding the private key `[0x67; 32]` for `org-id`, signed by `quorum_signing_key()`.
    const STATIC_EXPORT_BUNDLE: &str = include_str!("../testdata/pq_export_bundle.json");
    /// Import message holding `MNEMONIC`, encrypted to the target key with seed `[9; 32]`
    /// without a purpose binding.
    const STATIC_IMPORT_MSG: &str = include_str!("../testdata/pq_import_msg.json");

    fn quorum_signing_key() -> SigningKey {
        SigningKey::from_slice(&[42; 32]).unwrap()
    }

    fn quorum_public_key() -> QuorumPublicKey {
        let signing_public = quorum_signing_key().verifying_key().to_encoded_point(false);
        // The first half is the quorum encryption key, which export and import bundles don't use.
        QuorumPublicKey::from_bytes([signing_public.as_bytes(), signing_public.as_bytes()].concat())
            .unwrap()
    }

    fn export_bundle(client: &ExportClient, plaintext: &[u8]) -> ServerSendMsgV1 {
        let server = EnclaveEncryptServer::from_enclave_auth_key(
            quorum_signing_key(),
            "org-id".to_string(),
            None,
        );
        let client_target = hex::decode(client.target_public_key()).unwrap();
        server.encrypt(&client_target, plaintext).unwrap()
    }

    fn import_server() -> EnclaveEncryptServer {
        EnclaveEncryptServer::from_enclave_auth_key(
            quorum_signing_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        )
    }

    fn import_bundle(server: &EnclaveEncryptServer) -> String {
        serde_json::to_string(&server.publish_target().unwrap()).unwrap()
    }

    fn other_signature() -> P256Signature {
        let signature: Signature = quorum_signing_key().sign(b"other data");
        signature.to_der().as_bytes().to_vec().into()
    }

    #[test]
    fn export_private_key_round_trips() {
        let client = ExportClient::new(&quorum_public_key()).unwrap();
        let bundle = serde_json::to_string(&export_bundle(&client, &[0x67; 32])).unwrap();

        assert_eq!(
            *client.decrypt_private_key(&bundle, "org-id").unwrap(),
            [0x67; 32]
        );
    }

    #[test]
    fn export_wallet_round_trips() {
        let client = ExportClient::new(&quorum_public_key()).unwrap();
        let bundle = serde_json::to_string(&export_bundle(&client, MNEMONIC.as_bytes())).unwrap();

        assert_eq!(
            *client
                .decrypt_wallet_mnemonic_phrase(&bundle, "org-id")
                .unwrap(),
            MNEMONIC
        );
    }

    #[test]
    fn export_bundle_has_v2_version_and_mlkem768_p256_sizes() {
        let client = ExportClient::new(&quorum_public_key()).unwrap();
        let bundle = export_bundle(&client, &[0x67; 32]);
        let data: ServerSendData = serde_json::from_slice(&bundle.data).unwrap();

        assert_eq!(bundle.version, "v2.0.0");
        assert_eq!(client.target_public_key().len(), 2 * 1249);
        assert_eq!(data.encapped_public.len(), 1153);
    }

    // Also pins the key derivation: input key material persisted by a released version must
    // still rebuild a client that decrypts its bundle.
    #[test]
    fn export_decrypts_static_bundle() {
        let client = ExportClient::dangerous_from_bytes(&[7; 32], &quorum_public_key()).unwrap();

        assert_eq!(
            *client
                .decrypt_private_key(STATIC_EXPORT_BUNDLE, "org-id")
                .unwrap(),
            [0x67; 32]
        );
    }

    #[test]
    fn export_client_rebuilt_from_same_bytes_decrypts() {
        let ikm = [3; 32];
        let requesting_client =
            ExportClient::dangerous_from_bytes(&ikm, &quorum_public_key()).unwrap();
        let bundle =
            serde_json::to_string(&export_bundle(&requesting_client, &[0x67; 32])).unwrap();
        drop(requesting_client);

        let rebuilt_client =
            ExportClient::dangerous_from_bytes(&ikm, &quorum_public_key()).unwrap();
        assert_eq!(
            *rebuilt_client
                .decrypt_private_key(&bundle, "org-id")
                .unwrap(),
            [0x67; 32]
        );
    }

    #[test]
    fn export_client_rejects_short_input_key_material() {
        assert_eq!(
            ExportClient::dangerous_from_bytes(&[3; 31], &quorum_public_key()).err(),
            Some(EnclaveEncryptError::InputKeyMaterialTooShort(31))
        );
    }

    #[test]
    fn export_rejects_wrong_organization() {
        let client = ExportClient::new(&quorum_public_key()).unwrap();
        let bundle = serde_json::to_string(&export_bundle(&client, &[0x67; 32])).unwrap();

        assert_eq!(
            client
                .decrypt_private_key(&bundle, "other-org-id")
                .unwrap_err(),
            EnclaveEncryptError::InvalidOrganization
        );
    }

    #[test]
    fn export_rejects_bad_signature() {
        let client = ExportClient::new(&quorum_public_key()).unwrap();
        let mut bundle = export_bundle(&client, &[0x67; 32]);
        bundle.data_signature = other_signature();
        let bundle = serde_json::to_string(&bundle).unwrap();

        assert_eq!(
            client.decrypt_private_key(&bundle, "org-id").unwrap_err(),
            EnclaveEncryptError::ServerEncappedKeySignatureVerificationFail
        );
    }

    #[test]
    fn export_rejects_other_quorum_key() {
        let other_quorum_public_key = QuorumPublicKey::dev_signer();
        let client = ExportClient::new(&other_quorum_public_key).unwrap();
        let bundle = serde_json::to_string(&export_bundle(&client, &[0x67; 32])).unwrap();

        assert_eq!(
            client.decrypt_private_key(&bundle, "org-id").unwrap_err(),
            EnclaveEncryptError::InvalidEnclaveQuorumPublicKey
        );
    }

    #[test]
    fn export_rejects_v1_version() {
        let client = ExportClient::new(&quorum_public_key()).unwrap();
        let mut bundle = export_bundle(&client, &[0x67; 32]);
        bundle.version = crate::DATA_VERSION.to_string();
        let bundle = serde_json::to_string(&bundle).unwrap();

        assert_eq!(
            client.decrypt_private_key(&bundle, "org-id").unwrap_err(),
            EnclaveEncryptError::InvalidDataVersion
        );
    }

    #[test]
    fn export_rejects_private_key_of_wrong_length() {
        let client = ExportClient::new(&quorum_public_key()).unwrap();
        let bundle = serde_json::to_string(&export_bundle(&client, &[0x67; 4])).unwrap();

        assert_eq!(
            client.decrypt_private_key(&bundle, "org-id").unwrap_err(),
            EnclaveEncryptError::InvalidPrivateKeyByteLength
        );
    }

    #[test]
    fn export_rejects_wallet_that_is_not_utf8() {
        let client = ExportClient::new(&quorum_public_key()).unwrap();
        let bundle = serde_json::to_string(&export_bundle(&client, &[0xff; 32])).unwrap();

        assert_eq!(
            client
                .decrypt_wallet_mnemonic_phrase(&bundle, "org-id")
                .unwrap_err(),
            EnclaveEncryptError::InvalidUtf8Bytes(
                "invalid utf-8 sequence of 1 bytes from index 0".to_string()
            )
        );
    }

    #[test]
    fn classic_export_client_rejects_v2_bundle() {
        let pq_client = ExportClient::new(&quorum_public_key()).unwrap();
        let bundle = serde_json::to_string(&export_bundle(&pq_client, &[0x67; 32])).unwrap();
        let mut classic_client = crate::ExportClient::new(&quorum_public_key());

        assert_eq!(
            classic_client
                .decrypt_private_key(&bundle, "org-id")
                .unwrap_err(),
            EnclaveEncryptError::InvalidDataVersion
        );
    }

    #[test]
    fn import_private_key_round_trips() {
        let server = import_server();
        let encrypted = ImportClient::new(&quorum_public_key())
            .encrypt_private_key_with_bundle(
                [0x67; 32],
                import_bundle(&server),
                "org-id",
                "user-id",
            )
            .unwrap();
        let msg: ClientSendMsg = serde_json::from_str(&encrypted).unwrap();

        assert_eq!(*server.into_recv().decrypt(&msg, &[]).unwrap(), [0x67; 32]);
    }

    #[test]
    fn import_wallet_round_trips() {
        let server = import_server();
        let encrypted = ImportClient::new(&quorum_public_key())
            .encrypt_wallet_with_bundle(MNEMONIC, import_bundle(&server), "org-id", "user-id")
            .unwrap();
        let msg: ClientSendMsg = serde_json::from_str(&encrypted).unwrap();

        assert_eq!(
            *server.into_recv().decrypt(&msg, &[]).unwrap(),
            MNEMONIC.as_bytes()
        );
    }

    #[test]
    fn import_decrypts_static_message() {
        let recv: EnclaveEncryptServerRecv =
            serde_json::from_value(serde_json::json!({ "target_private": vec![9; 32] })).unwrap();
        let msg: ClientSendMsg = serde_json::from_str(STATIC_IMPORT_MSG).unwrap();

        assert_eq!(*recv.decrypt(&msg, &[]).unwrap(), MNEMONIC.as_bytes());
    }

    #[test]
    fn import_server_recv_round_trips_through_serde() {
        let server = import_server();
        let encrypted = ImportClient::new(&quorum_public_key())
            .encrypt_wallet_with_bundle(MNEMONIC, import_bundle(&server), "org-id", "user-id")
            .unwrap();
        let msg: ClientSendMsg = serde_json::from_str(&encrypted).unwrap();
        let persisted = serde_json::to_string(&server.into_recv()).unwrap();
        let recv: EnclaveEncryptServerRecv = serde_json::from_str(&persisted).unwrap();

        assert_eq!(*recv.decrypt(&msg, &[]).unwrap(), MNEMONIC.as_bytes());
    }

    #[test]
    fn import_rejects_wrong_organization() {
        let server = import_server();

        assert_eq!(
            ImportClient::new(&quorum_public_key())
                .encrypt_wallet_with_bundle(
                    MNEMONIC,
                    import_bundle(&server),
                    "other-org-id",
                    "user-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidOrganization
        );
    }

    #[test]
    fn import_rejects_wrong_user() {
        let server = import_server();

        assert_eq!(
            ImportClient::new(&quorum_public_key())
                .encrypt_wallet_with_bundle(
                    MNEMONIC,
                    import_bundle(&server),
                    "org-id",
                    "other-user-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidUser
        );
    }

    #[test]
    fn import_rejects_bad_signature() {
        let mut bundle = import_server().publish_target().unwrap();
        bundle.data_signature = other_signature();
        let bundle = serde_json::to_string(&bundle).unwrap();

        assert_eq!(
            ImportClient::new(&quorum_public_key())
                .encrypt_wallet_with_bundle(MNEMONIC, bundle, "org-id", "user-id")
                .unwrap_err(),
            EnclaveEncryptError::ServerTargetSignatureVerificationFail
        );
    }

    #[test]
    fn import_rejects_v2_bundle_relabeled_v1() {
        let mut bundle = import_server().publish_target().unwrap();
        bundle.version = crate::DATA_VERSION.to_string();
        let bundle = serde_json::to_string(&bundle).unwrap();

        // `version` is outside the signed `data`; the signed MLKEM768-P256 target key doesn't
        // parse as a v1 P-256 key, so relabeling can't downgrade the scheme.
        assert_eq!(
            ImportClient::new(&quorum_public_key())
                .encrypt_wallet_with_bundle(MNEMONIC, bundle, "org-id", "user-id")
                .unwrap_err(),
            EnclaveEncryptError::FailedToDeserializeData
        );
    }

    #[test]
    fn import_secret_decrypts_with_its_binding() {
        let server = EnclaveEncryptServer::from_enclave_auth_key(
            quorum_signing_key(),
            "org-id".to_string(),
            Some(String::new()),
        );
        let encrypted = ImportClient::new(&quorum_public_key())
            .encrypt_secret_bundle(
                "4111",
                import_bundle(&server),
                "org-id",
                Some("card"),
                PROPERTIES,
            )
            .unwrap();
        let msg: ClientSendMsg = serde_json::from_str(&encrypted).unwrap();
        let binding = purpose_binding::import_secrets(Some("card"), PROPERTIES).unwrap();

        assert_eq!(
            *server.into_recv().decrypt(&msg, &binding).unwrap(),
            b"4111"
        );
    }

    #[test]
    fn import_secret_rejects_other_binding() {
        let server = EnclaveEncryptServer::from_enclave_auth_key(
            quorum_signing_key(),
            "org-id".to_string(),
            Some(String::new()),
        );
        let encrypted = ImportClient::new(&quorum_public_key())
            .encrypt_secret_bundle(
                "4111",
                import_bundle(&server),
                "org-id",
                Some("card"),
                PROPERTIES,
            )
            .unwrap();
        let msg: ClientSendMsg = serde_json::from_str(&encrypted).unwrap();
        let other_binding =
            purpose_binding::import_secrets(Some("other-card"), PROPERTIES).unwrap();

        assert_eq!(
            server
                .into_recv()
                .decrypt(&msg, &other_binding)
                .unwrap_err(),
            EnclaveEncryptError::FailedToDecrypt
        );
    }
}
