//! Enclave Encryption Server
use hpke::kem::MlKem1024P384;
use hpke::{Deserializable, Kem as KemTrait, Serializable};
use p256::ecdsa::SigningKey;
use p256::elliptic_curve::sec1::ToSec1Point;
use std::mem;
use zeroize::Zeroizing;

use crate::{
    ClientSendMsg, Kem, P256Public, ServerSendData, ServerSendMsgV1, ServerTargetData,
    ServerTargetMsgV1, TURNKEY_HPKE_INFO, TargetKeyPair, V2EncryptionScheme, compress_p256_public,
    decrypt, encrypt, errors::EnclaveEncryptError, sign_envelope, version_from_scheme,
};

/// An instance of the server side for `EnclaveEncrypt`. This should only be used for either
/// a SINGLE send or a single receive.
pub struct EnclaveEncryptServer {
    // The underlying type is zero on drop
    enclave_auth_key: SigningKey,
    target: TargetKeyPair,
    // Organization
    organization_id: String,
    // User
    user_id: Option<String>,
}

impl EnclaveEncryptServer {
    /// This should be the quorum signing secret derived from the quorum
    /// master seed.
    #[must_use]
    pub fn from_enclave_auth_key(
        enclave_auth_key: SigningKey,
        organization_id: String,
        user_id: Option<String>,
    ) -> Self {
        let (target_private, target_public) = Kem::gen_keypair();
        Self {
            enclave_auth_key,
            target: TargetKeyPair::p256(target_private, target_public),
            organization_id,
            user_id,
        }
    }

    /// Like [`Self::from_enclave_auth_key`], with an `MLKEM1024-P384` target key, so
    /// [`Self::publish_target`] returns a `v2.0.0` import bundle.
    #[must_use]
    pub fn from_enclave_auth_key_ml_kem_1024_p384(
        enclave_auth_key: SigningKey,
        organization_id: String,
        user_id: Option<String>,
    ) -> Self {
        let (target_private, _) = MlKem1024P384::gen_keypair();
        Self {
            enclave_auth_key,
            target: TargetKeyPair::ml_kem_1024_p384(target_private),
            organization_id,
            user_id,
        }
    }

    /// Create a server from the enclave quorum public key and the target key.
    #[must_use]
    pub fn from_enclave_auth_key_and_target_key(
        enclave_auth_key: SigningKey,
        target_public_key: <Kem as KemTrait>::PublicKey,
        target_private_key: <Kem as KemTrait>::PrivateKey,
        organization_id: String,
        user_id: Option<String>,
    ) -> Self {
        Self {
            enclave_auth_key,
            target: TargetKeyPair::p256(target_private_key, target_public_key),
            organization_id,
            user_id,
        }
    }

    /// Encrypt a message to the `client_target_public` key.
    pub fn encrypt(
        &self,
        client_target: &P256Public,
        plaintext: &[u8],
    ) -> Result<ServerSendMsgV1, EnclaveEncryptError> {
        self.encrypt_to::<Kem>(None, &**client_target, plaintext)
    }

    /// Encrypt a message to `client_target`, an `MLKEM1024-P384` public key, in a `v2.0.0` export
    /// bundle.
    pub fn encrypt_ml_kem_1024_p384(
        &self,
        client_target: &[u8],
        plaintext: &[u8],
    ) -> Result<ServerSendMsgV1, EnclaveEncryptError> {
        self.encrypt_to::<MlKem1024P384>(
            Some(V2EncryptionScheme::MlKem1024P384),
            client_target,
            plaintext,
        )
    }

    fn encrypt_to<K: KemTrait>(
        &self,
        scheme: Option<V2EncryptionScheme>,
        client_target: &[u8],
        plaintext: &[u8],
    ) -> Result<ServerSendMsgV1, EnclaveEncryptError> {
        let client_target = K::PublicKey::from_bytes(client_target)
            .map_err(EnclaveEncryptError::InvalidClientTarget)?;
        let (ciphertext, encapped_public) =
            encrypt::<K>(&client_target, plaintext, TURNKEY_HPKE_INFO, &[])?;

        let data = ServerSendData {
            encapped_public: encapped_public.to_bytes().to_vec(),
            ciphertext,
            organization_id: self.organization_id.clone(),
            scheme,
        };
        let data_bytes = serde_json::to_string(&data)
            .map_err(|_| EnclaveEncryptError::FailedToSerializeData)?
            .into_bytes();
        let (data_signature, enclave_quorum_public) =
            sign_envelope(&self.enclave_auth_key, &data_bytes)?;
        Ok(ServerSendMsgV1 {
            version: version_from_scheme(scheme).to_string(),
            data: data_bytes,
            data_signature,
            enclave_quorum_public,
        })
    }

    /// Encrypt `plaintext`, returning a payload that omits the enclave auth key signature. This
    /// should only be used for email recovery and auth since other use cases will want to verify enclave
    /// authentication. Enclave authentication doesn't matter for email recovery or auth because an
    /// inauthentic ciphertext will just result in being unable to register a new authenticator.
    ///
    /// The returned payload has has the goal of minimizing payload size.
    /// In email recovery and auth we don't need to verify the payload came from the
    /// enclave, so we forego the enclave auth signature. Additionally we use base64 encoding.
    ///
    /// The payload is in the format of `CompressedEncappedPublicKey||Ciphertext`.
    pub fn auth_encrypt(
        client_target: &P256Public,
        plaintext: &[u8],
    ) -> Result<String, EnclaveEncryptError> {
        let client_target = <Kem as KemTrait>::PublicKey::from_bytes(&**client_target)
            .map_err(EnclaveEncryptError::InvalidClientTarget)?;
        let (ciphertext, encapped_public) =
            encrypt::<Kem>(&client_target, plaintext, TURNKEY_HPKE_INFO, &[])?;

        let encapped_public_bytes = encapped_public.to_bytes().to_vec();
        let compressed_encapped_public = compress_p256_public(&encapped_public_bytes)?;

        let payload_bytes: Vec<_> = compressed_encapped_public
            .iter()
            .copied()
            .chain(ciphertext)
            .collect();

        Ok(bs58::encode(&payload_bytes).with_check().into_string())
    }

    /// Return the servers encryption target key and a signature over it from
    /// the quorum key. The bundle is `v2.0.0` if the server was created with
    /// [`Self::from_enclave_auth_key_ml_kem_1024_p384`], and `v1.0.0` otherwise.
    pub fn publish_target(&self) -> Result<ServerTargetMsgV1, EnclaveEncryptError> {
        let user_id = self
            .user_id
            .as_ref()
            .ok_or(EnclaveEncryptError::InvalidUser)?
            .clone();
        let data = ServerTargetData {
            target_public: self
                .target
                .public_bytes()
                .ok_or(EnclaveEncryptError::ServerAlreadyUsedToDecrypt)?,
            organization_id: self.organization_id.clone(),
            user_id,
            scheme: self.target.scheme(),
        };
        let data_bytes = serde_json::to_string(&data)
            .map_err(|_| EnclaveEncryptError::FailedToSerializeData)?
            .into_bytes();
        let (data_signature, enclave_quorum_public) =
            sign_envelope(&self.enclave_auth_key, &data_bytes)?;
        Ok(ServerTargetMsgV1 {
            version: version_from_scheme(data.scheme).to_string(),
            data: data_bytes,
            data_signature,
            enclave_quorum_public,
        })
    }

    /// Convert into `EnclaveEncryptServerRecv`. We expect `EnclaveEncryptServerRecv` will be serialized,
    /// encrypted, and persisted in org data while waiting for the client to send a message.
    #[must_use]
    pub fn into_recv(self) -> EnclaveEncryptServerRecv {
        EnclaveEncryptServerRecv {
            target: self.target,
        }
    }
}

/// The receiving side of the server. After the server published its target key,
/// this should be serialized & encrypted; later being decrypted and used to
/// decrypt the clients message.
///
/// N.B. Encrypt may only be called once; after encrypt is called the target key pair is wiped.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct EnclaveEncryptServerRecv {
    target: TargetKeyPair,
}

impl EnclaveEncryptServerRecv {
    /// Decrypt a message from a client.
    ///
    /// *N.B.* We assume the authenticity of the message contents is verified
    /// out of band in the Ump policy engine.
    pub fn decrypt(&mut self, msg: &ClientSendMsg) -> Result<Vec<u8>, EnclaveEncryptError> {
        self.decrypt_with_purpose_binding(msg, &[])
            .map(|mut plaintext| mem::take(&mut *plaintext))
    }

    /// Decrypt a message from a client that was encrypted with `purpose_binding` appended to the
    /// AAD. Fails if `purpose_binding` differs from the one the client used.
    pub fn decrypt_with_purpose_binding(
        &mut self,
        msg: &ClientSendMsg,
        purpose_binding: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, EnclaveEncryptError> {
        self.target
            .decrypt(
                msg.scheme,
                &msg.encapped_public,
                &msg.ciphertext,
                purpose_binding,
                EnclaveEncryptError::ServerAlreadyUsedToDecrypt,
            )
            .map(Zeroizing::new)
    }
}

/// A reusable receiving-side server abstraction backed by a stable target keypair.
///
/// Unlike [`EnclaveEncryptServerRecv`], this type does not consume its key material after a
/// successful decrypt. It is intended for request transport decryption where the server key is
/// derived from durable signer key material (e.g. a encryption quorum key)
pub struct ReusableEnclaveEncryptServerRecv {
    /// Server's encryption target secret.
    target_private: <Kem as KemTrait>::PrivateKey,
    /// Server's encryption target that the client encrypts to.
    target_public: <Kem as KemTrait>::PublicKey,
}

impl ReusableEnclaveEncryptServerRecv {
    /// Decrypt a message from a client.
    pub fn decrypt(&self, msg: &ClientSendMsg) -> Result<Vec<u8>, EnclaveEncryptError> {
        if msg.scheme.is_some() {
            return Err(EnclaveEncryptError::SchemeMismatch);
        }
        let encapped_public = <Kem as KemTrait>::EncappedKey::from_bytes(&msg.encapped_public)
            .map_err(EnclaveEncryptError::InvalidEncappedKey)?;

        decrypt::<Kem>(
            &encapped_public,
            &self.target_private,
            &self.target_public,
            &msg.ciphertext,
            TURNKEY_HPKE_INFO,
            &[],
        )
    }
}

impl TryFrom<&qos_p256::P256Pair> for ReusableEnclaveEncryptServerRecv {
    type Error = EnclaveEncryptError;

    /// Create a server receiver from QOS `P256Pair`.
    fn try_from(qos_pair: &qos_p256::P256Pair) -> Result<Self, Self::Error> {
        let encryption_secret = qos_pair.encryption_key();
        let target_public_bytes = encryption_secret
            .public_key()
            .to_sec1_point(false)
            .to_bytes();

        let target_private_bytes = Zeroizing::new(encryption_secret.to_bytes());

        let target_private = <Kem as KemTrait>::PrivateKey::from_bytes(&target_private_bytes)
            .map_err(EnclaveEncryptError::InvalidTargetPrivateKey)?;
        let target_public = <Kem as KemTrait>::PublicKey::from_bytes(&target_public_bytes)
            .map_err(EnclaveEncryptError::InvalidServerTarget)?;

        Ok(Self {
            target_private,
            target_public,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use p256::ecdsa::SigningKey;

    use super::*;

    /// `EnclaveEncryptServerRecv` for the key pair derived from `[5; 32]`, as serialized by releases
    /// built on `hpke` 0.10. Ensures that consumers who persist JSON bytes can keep parsing them correctly.
    const RECEIVER_KEY: &str = r#"{"target_private":[10,143,30,15,163,247,188,83,50,36,151,251,162,228,54,100,163,66,158,72,27,138,119,52,105,128,211,229,71,24,157,95],"target_public":[4,108,184,52,192,142,79,20,16,12,145,182,12,168,94,255,138,117,124,141,95,165,47,166,146,239,172,148,77,146,58,18,228,167,168,198,177,29,135,115,165,106,155,133,69,60,209,134,198,143,189,172,194,63,144,129,51,197,15,78,3,95,31,163,12]}"#;

    /// `RECEIVER_KEY` after it decrypted a message ("zero'd out").
    const RECEIVER_KEY_USED: &str = r#"{"target_private":null,"target_public":null}"#;

    /// Example of a message encrypted to `RECEIVER_KEY`
    const ENCRYPTED_MSG: &str = r#"{"encappedPublic":"04a200d7878f4c746314c2189b4ddb0bc660467f344a706f781c9082ab935f55df2dae9b494b523039f87a9f6af3167a031a788fc4911a2531363f57563e8ef3bf","ciphertext":"a6e10da3d3f571599416d00eeb278a7d231f3f40235a3c267b02b9ba83bd97baa458ab675b69"}"#;

    /// Plaintext for `ENCRYPTED_MSG`
    const PLAINTEXT_MSG: &[u8] = b"persisted by hpke 0.10";

    #[test]
    fn recv_persisted_by_hpke_0_10_decrypts() {
        let mut receiver: EnclaveEncryptServerRecv = serde_json::from_str(RECEIVER_KEY).unwrap();
        let encrypted = serde_json::from_str(ENCRYPTED_MSG).unwrap();

        assert_eq!(receiver.decrypt(&encrypted).unwrap(), PLAINTEXT_MSG);
    }

    #[test]
    fn receiver_key_serializes_like_hpke_0_10() {
        let (target_private, target_public) = Kem::derive_keypair(&[5; 32]);
        let server = EnclaveEncryptServer::from_enclave_auth_key_and_target_key(
            SigningKey::from_slice(&[42; 32]).unwrap(),
            target_public,
            target_private,
            "org-id".to_string(),
            Some("user-id".to_string()),
        );

        assert_eq!(
            serde_json::to_string(&server.into_recv()).unwrap(),
            RECEIVER_KEY,
        );
    }

    #[test]
    fn used_key_serializes_like_hpke_0_10() {
        let mut recv: EnclaveEncryptServerRecv = serde_json::from_str(RECEIVER_KEY).unwrap();
        recv.decrypt(&serde_json::from_str(ENCRYPTED_MSG).unwrap())
            .unwrap();

        assert_eq!(serde_json::to_string(&recv).unwrap(), RECEIVER_KEY_USED);
    }

    #[test]
    fn used_receiver_key_refuses_to_decrypt() {
        let mut recv: EnclaveEncryptServerRecv = serde_json::from_str(RECEIVER_KEY_USED).unwrap();

        assert_eq!(
            recv.decrypt(&serde_json::from_str(ENCRYPTED_MSG).unwrap()),
            Err(EnclaveEncryptError::ServerAlreadyUsedToDecrypt)
        );
    }

    /// `EnclaveEncryptServerRecv` holding the `MLKEM1024-P384` target key with seed `[9; 32]`.
    const ML_KEM_1024_P384_RECEIVER_KEY: &str = r#"{"target_private":null,"target_public":null,"ml_kem_1024_p384_target_private":[9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9]}"#;

    /// Example of a message encrypted to `ML_KEM_1024_P384_RECEIVER_KEY`
    const ML_KEM_1024_P384_ENCRYPTED_MSG: &str =
        include_str!("../testdata/ml_kem_1024_p384_import_msg.json");

    /// Plaintext for `ML_KEM_1024_P384_ENCRYPTED_MSG`
    const ML_KEM_1024_P384_PLAINTEXT_MSG: &[u8] = b"remember wallet wallet remember";

    #[test]
    fn ml_kem_1024_p384_receiver_key_decrypts_static_message() {
        let mut receiver: EnclaveEncryptServerRecv =
            serde_json::from_str(ML_KEM_1024_P384_RECEIVER_KEY).unwrap();
        let encrypted = serde_json::from_str(ML_KEM_1024_P384_ENCRYPTED_MSG).unwrap();

        assert_eq!(
            receiver.decrypt(&encrypted).unwrap(),
            ML_KEM_1024_P384_PLAINTEXT_MSG
        );
    }

    #[test]
    fn ml_kem_1024_p384_receiver_key_rejects_p256_message() {
        let mut receiver: EnclaveEncryptServerRecv =
            serde_json::from_str(ML_KEM_1024_P384_RECEIVER_KEY).unwrap();

        assert_eq!(
            receiver
                .decrypt(&serde_json::from_str(ENCRYPTED_MSG).unwrap())
                .unwrap_err(),
            EnclaveEncryptError::SchemeMismatch
        );
    }

    #[test]
    fn p256_receiver_key_rejects_ml_kem_1024_p384_message() {
        let mut receiver: EnclaveEncryptServerRecv = serde_json::from_str(RECEIVER_KEY).unwrap();

        assert_eq!(
            receiver
                .decrypt(&serde_json::from_str(ML_KEM_1024_P384_ENCRYPTED_MSG).unwrap())
                .unwrap_err(),
            EnclaveEncryptError::SchemeMismatch
        );
    }

    #[test]
    fn reusable_receiver_rejects_ml_kem_1024_p384_message() {
        let receiver: ReusableEnclaveEncryptServerRecv = (&qos_p256::P256Pair::generate().unwrap())
            .try_into()
            .unwrap();

        assert_eq!(
            receiver
                .decrypt(&serde_json::from_str(ML_KEM_1024_P384_ENCRYPTED_MSG).unwrap())
                .unwrap_err(),
            EnclaveEncryptError::SchemeMismatch
        );
    }

    #[test]
    fn client_message_with_version_but_no_scheme_fails_to_parse() {
        let mut message: serde_json::Value = serde_json::from_str(ENCRYPTED_MSG).unwrap();
        message["version"] = "v2.0.0".into();

        assert!(serde_json::from_value::<ClientSendMsg>(message).is_err());
    }

    #[test]
    fn ml_kem_1024_p384_receiver_key_serializes_unchanged() {
        let receiver: EnclaveEncryptServerRecv =
            serde_json::from_str(ML_KEM_1024_P384_RECEIVER_KEY).unwrap();

        assert_eq!(
            serde_json::to_string(&receiver).unwrap(),
            ML_KEM_1024_P384_RECEIVER_KEY
        );
    }

    #[test]
    fn ml_kem_1024_p384_receiver_key_round_trips_through_serde() {
        let server = EnclaveEncryptServer::from_enclave_auth_key_ml_kem_1024_p384(
            SigningKey::from_slice(&[42; 32]).unwrap(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let client = crate::client::EnclaveEncryptClient::from_enclave_auth_key(
            *SigningKey::from_slice(&[42; 32]).unwrap().verifying_key(),
        );
        let encrypted = client
            .encrypt(
                ML_KEM_1024_P384_PLAINTEXT_MSG,
                &serde_json::to_vec(&server.publish_target().unwrap()).unwrap(),
                "org-id",
                "user-id",
            )
            .unwrap();
        let persisted = serde_json::to_string(&server.into_recv()).unwrap();
        let mut receiver: EnclaveEncryptServerRecv = serde_json::from_str(&persisted).unwrap();

        assert_eq!(
            receiver.decrypt(&encrypted).unwrap(),
            ML_KEM_1024_P384_PLAINTEXT_MSG
        );
    }
}
