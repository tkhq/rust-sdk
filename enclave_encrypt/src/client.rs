//! Enclave Encrypt Client
use crate::{
    ClientSendMsg, Kem, P256Public, ServerSendData, ServerSendMsg, ServerSendMsgV0,
    ServerSendMsgV1, ServerTargetData, ServerTargetMsg, ServerTargetMsgV0, ServerTargetMsgV1,
    TURNKEY_HPKE_INFO, TargetKeyPair, V1_DATA_VERSION, V2_DATA_VERSION, V2EncryptionScheme,
    decompress_p256_public, encrypt, errors::EnclaveEncryptError, purpose_binding,
    quorum_public_key::QuorumPublicKey, verify_envelope, version_from_scheme,
};
use hpke::kem::MlKem1024;
use hpke::{Deserializable, Kem as KemTrait, Serializable};
use p256::ecdsa::{DerSignature, SigningKey, VerifyingKey, signature::Verifier};
use p256::elliptic_curve::{Generate as _, sec1::ToSec1Point};
use std::mem;
use zeroize::Zeroizing;

/// Expected length (in bytes) for imported private keys
const EXPECTED_PRIVATE_KEY_BYTE_LENGTH: usize = 32;

/// Minimum input key material for `ExportClient::dangerous_from_bytes_ml_kem_1024`: `Nsk`, the
/// 64-byte `ML-KEM-1024` private key, as RFC 9180 recommends (<https://www.rfc-editor.org/rfc/rfc9180.html#section-7.1.3>)
const MIN_ML_KEM_1024_IKM_BYTE_LENGTH: usize = 64;

/// Abstraction over `EnclaveEncryptClient` for authentication flows.
pub struct AuthenticationClient {
    encrypt_client: EnclaveEncryptClient,
}

impl Default for AuthenticationClient {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthenticationClient {
    /// Creates a new `AuthenticationClient` with a fresh target key pair.
    #[must_use]
    pub fn new() -> Self {
        // A VerifyingKey is required to construct `EnclaveEncryptClient`, but unused when decrypting auth bundles.
        // This is safe not to verify auth bundles authenticity, because these bundles contain credential private key material.
        // If these bundles are bogus or tampered with they would contain "bad" bytes, which implies the decrypted bytes would either not result in a valid credential, or result in a credential that is not capable to sign Turnkey activities.
        let random_key = SigningKey::generate();
        let encrypt_client =
            EnclaveEncryptClient::from_enclave_auth_key(*random_key.verifying_key());
        Self { encrypt_client }
    }

    /// Creates a new `AuthenticationClient` from known private bytes.
    ///
    /// Note that these private bytes are NOT the same as the private key bytes of the target key pair.
    /// The private bytes are used as ikm (input key material) and used to derive a key pair.
    ///
    /// The size of the input key material SHOULD be >=32 bytes, so we enforce this here and return an error if the ikm is not long enough.
    ///
    /// WARNING: This interface can be misused if the same key material is provided over and over.
    /// Indeed, enclave-to-end-user secure channels assume that encryption is "one-shot". After decryption is done, the key should not be reused.
    /// You may use this interface to allow for ikm persistence and loading if it's not realistic or convenient to hold ikm in memory between initialization and decryption.
    pub fn dangerous_from_bytes<B: AsRef<[u8]>>(private: B) -> Self {
        let random_key = SigningKey::generate();
        let (pair_private_key, pair_public_key) = Kem::derive_keypair(private.as_ref());
        let encrypt_client = EnclaveEncryptClient::from_enclave_auth_key_and_target_key(
            *random_key.verifying_key(),
            pair_public_key,
            pair_private_key,
        );
        Self { encrypt_client }
    }

    /// Returns the target public key bytes, encoded as SEC1 bytes (04 || X || Y)
    /// This value is returned as a string, ready to be inserted in auth-related init activities.
    pub fn target_public_key(&self) -> Result<String, EnclaveEncryptError> {
        Ok(hex::encode(self.encrypt_client.target_bytes()?))
    }

    /// Decrypts an authentication bundle and returns the credential bytes (raw private key bytes)
    pub fn decrypt<S: AsRef<str>>(
        &mut self,
        auth_bundle: S,
    ) -> Result<Vec<u8>, EnclaveEncryptError> {
        self.encrypt_client.auth_decrypt(auth_bundle.as_ref())
    }
}

/// Abstraction over `EnclaveEncryptClient` for private key or wallet export flows.
pub struct ExportClient {
    encrypt_client: EnclaveEncryptClient,
}

impl ExportClient {
    /// Creates a new Export client. Takes in a Quorum public key (use `QuorumPublicKey::production_signer()`)
    ///
    /// Returns `InvalidVerifyingKeyBytes` if the quorum key's signing half isn't a valid P-256
    /// public key.
    pub fn new(quorum_public_key: &QuorumPublicKey) -> Result<Self, EnclaveEncryptError> {
        let encrypt_client =
            EnclaveEncryptClient::from_enclave_auth_key(quorum_public_key.verifying_key()?);
        Ok(Self { encrypt_client })
    }

    /// Like [`Self::new`], with an `ML-KEM-1024` target key: the enclave encrypts to it in a
    /// `v2.0.0` export bundle. Returns `InvalidVerifyingKeyBytes` if the quorum key's signing half
    /// isn't a valid P-256 public key.
    pub fn new_ml_kem_1024(
        quorum_public_key: &QuorumPublicKey,
    ) -> Result<Self, EnclaveEncryptError> {
        let (target_private, _) = MlKem1024::gen_keypair();
        let encrypt_client = EnclaveEncryptClient {
            enclave_auth_key: quorum_public_key.verifying_key()?,
            target: TargetKeyPair::ml_kem_1024(target_private),
        };
        Ok(Self { encrypt_client })
    }

    /// Note that these private bytes are NOT the same as the private key bytes of the target key pair.
    /// The private bytes are used as ikm (input key material) and used to derive a key pair.
    ///
    /// The size of the input key material SHOULD be >=32 bytes, so we enforce this here and return an error if the ikm is not long enough.
    ///
    /// WARNING: This interface can be misused if the same key material is provided over and over.
    /// Indeed, enclave-to-end-user secure channels assume that encryption is "one-shot". After decryption is done, the key should not be reused.
    /// You may use this interface to allow for ikm persistence and loading if it's not realistic or convenient to hold ikm in memory between initialization and decryption.
    ///
    /// Returns `InvalidVerifyingKeyBytes` if the quorum key's signing half isn't a valid P-256
    /// public key.
    pub fn dangerous_from_bytes<B: AsRef<[u8]>>(
        private: B,
        quorum_public_key: &QuorumPublicKey,
    ) -> Result<Self, EnclaveEncryptError> {
        let (pair_private_key, pair_public_key) = Kem::derive_keypair(private.as_ref());
        let encrypt_client = EnclaveEncryptClient::from_enclave_auth_key_and_target_key(
            quorum_public_key.verifying_key()?,
            pair_public_key,
            pair_private_key,
        );
        Ok(Self { encrypt_client })
    }

    /// Like [`Self::dangerous_from_bytes`], with an `ML-KEM-1024` target key pair derived from
    /// `ikm`, which must be at least 64 bytes. The same warning applies: decrypt at most one
    /// bundle per `ikm`.
    ///
    /// Returns `InputKeyMaterialTooShort` below 64 bytes of `ikm`, and `InvalidVerifyingKeyBytes`
    /// if the quorum key's signing half isn't a valid P-256 public key.
    pub fn dangerous_from_bytes_ml_kem_1024<B: AsRef<[u8]>>(
        ikm: B,
        quorum_public_key: &QuorumPublicKey,
    ) -> Result<Self, EnclaveEncryptError> {
        let ikm = ikm.as_ref();
        if ikm.len() < MIN_ML_KEM_1024_IKM_BYTE_LENGTH {
            return Err(EnclaveEncryptError::InputKeyMaterialTooShort(ikm.len()));
        }
        let (target_private, _) = MlKem1024::derive_keypair(ikm);
        let encrypt_client = EnclaveEncryptClient {
            enclave_auth_key: quorum_public_key.verifying_key()?,
            target: TargetKeyPair::ml_kem_1024(target_private),
        };
        Ok(Self { encrypt_client })
    }

    /// Returns the target public key bytes, hex-encoded: SEC1 bytes (04 || X || Y), or an
    /// `ML-KEM-1024` public key for clients created with `new_ml_kem_1024` or
    /// `dangerous_from_bytes_ml_kem_1024`.
    ///
    /// This value is returned as a string, ready to be inserted in `EXPORT_WALLET` or `EXPORT_PRIVATE_KEY` activity params.
    pub fn target_public_key(&self) -> Result<String, EnclaveEncryptError> {
        Ok(hex::encode(self.encrypt_client.target_bytes()?))
    }

    /// Decrypts arbitrary secret bytes from an authenticated, organization-bound v1 bundle.
    /// Legacy bundles without organization binding are not accepted for Secrets.
    pub fn decrypt_secret(
        &mut self,
        bundle: &str,
        organization_id: &str,
    ) -> Result<Vec<u8>, EnclaveEncryptError> {
        let header: ServerSendMsg = serde_json::from_str(bundle)
            .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;
        if header.version.as_deref() != Some(DATA_VERSION) {
            return Err(EnclaveEncryptError::InvalidDataVersion);
        }
        self.encrypt_client
            .decrypt(bundle.as_bytes(), organization_id)
    }

    /// Decrypts a private key bundle.
    ///
    /// Bundles are JSON encoded strings, e.g. "{\"version\":\"v1.0.0\",\"data\":\"7b22656e63617070656450...\"}"
    ///
    /// This function returns the raw private key bytes
    pub fn decrypt_private_key<S: AsRef<str>, T: AsRef<str>>(
        &mut self,
        export_bundle: S,
        organization_id: T,
    ) -> Result<Zeroizing<Vec<u8>>, EnclaveEncryptError> {
        let decrypted_bytes = Zeroizing::new(
            self.encrypt_client
                .decrypt(export_bundle.as_ref().as_bytes(), organization_id.as_ref())?,
        );
        // We expect 32 bytes exactly
        if decrypted_bytes.len() != EXPECTED_PRIVATE_KEY_BYTE_LENGTH {
            return Err(EnclaveEncryptError::InvalidPrivateKeyByteLength);
        }
        Ok(decrypted_bytes)
    }

    /// Decrypts a private key bundle.
    /// Bundles are JSON encoded strings, e.g. "{\"version\":\"v1.0.0\",\"data\":\"7b22656e63617070656450...\"}"
    /// This function returns the mnemonic phrase as a string.
    pub fn decrypt_wallet_mnemonic_phrase<S: AsRef<str>, T: AsRef<str>>(
        &mut self,
        export_bundle: S,
        organization_id: T,
    ) -> Result<Zeroizing<String>, EnclaveEncryptError> {
        let decrypted_bytes = Zeroizing::new(
            self.encrypt_client
                .decrypt(export_bundle.as_ref().as_bytes(), organization_id.as_ref())?,
        );
        // The text should be "whatever word goes here etc..." (valid UTF-8 bytes)
        into_utf8(decrypted_bytes)
    }

    /// Decrypts a secret export bundle.
    /// Bundles are JSON encoded strings, e.g. "{\"version\":\"v1.0.0\",\"data\":\"7b22656e63617070656450...\"}"
    /// This function returns the secret as a string.
    /// - `organization_id` is the expected organization ID. This will be checked against the content of the bundle.
    pub fn decrypt_secret<S: AsRef<str>, T: AsRef<str>>(
        &mut self,
        export_bundle: S,
        organization_id: T,
    ) -> Result<Zeroizing<String>, EnclaveEncryptError> {
        self.decrypt_wallet_mnemonic_phrase(export_bundle, organization_id)
    }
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

/// Abstraction over `EnclaveEncryptClient` for private key or wallet import flows.
///
/// Encrypts with the scheme of the import bundle's version: `ML-KEM-1024` for `v2.0.0` bundles.
pub struct ImportClient {
    encrypt_client: EnclaveEncryptClient,
}

impl ImportClient {
    /// Creates a new Import client. Takes in a Quorum public key (use `QuorumPublicKey::production_signer()`)
    ///
    /// Returns `InvalidVerifyingKeyBytes` if the quorum key's signing half isn't a valid P-256
    /// public key.
    pub fn new(quorum_public_key: &QuorumPublicKey) -> Result<Self, EnclaveEncryptError> {
        let encrypt_client =
            EnclaveEncryptClient::from_enclave_auth_key(quorum_public_key.verifying_key()?);
        Ok(Self { encrypt_client })
    }

    /// Note that these private bytes are NOT the same as the private key bytes of the target key pair.
    /// The private bytes are used as ikm (input key material) and used to derive a key pair.
    ///
    /// The size of the input key material SHOULD be >=32 bytes, so we enforce this here and return an error if the ikm is not long enough.
    ///
    /// WARNING: This interface can be misused if the same key material is provided over and over.
    /// Indeed, enclave-to-end-user secure channels assume that encryption is "one-shot". After decryption is done, the key should not be reused.
    /// You may use this interface to allow for ikm persistence and loading if it's not realistic or convenient to hold ikm in memory between initialization and decryption.
    ///
    /// Returns `InvalidVerifyingKeyBytes` if the quorum key's signing half isn't a valid P-256
    /// public key.
    pub fn dangerous_from_bytes<B: AsRef<[u8]>>(
        private: B,
        quorum_public_key: &QuorumPublicKey,
    ) -> Result<Self, EnclaveEncryptError> {
        let (pair_private_key, pair_public_key) = Kem::derive_keypair(private.as_ref());
        let encrypt_client = EnclaveEncryptClient::from_enclave_auth_key_and_target_key(
            quorum_public_key.verifying_key()?,
            pair_public_key,
            pair_private_key,
        );
        Ok(Self { encrypt_client })
    }

    /// Encrypts arbitrary secret bytes to a signed Secrets ingress target.
    /// Returns the serialized encrypted payload and its uncompressed target public key.
    /// Secrets targets bind the organization, without requiring a user ID.
    /// Only v1 bundles signed by this client's trusted quorum key are accepted.
    pub fn encrypt_secret_with_bundle(
        &self,
        plaintext: &[u8],
        bundle: &str,
        organization_id: &str,
    ) -> Result<(String, String), EnclaveEncryptError> {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct SecretTargetData {
            target_public: P256Public,
            organization_id: String,
        }

        let msg: ServerTargetMsgV1 = serde_json::from_str(bundle)
            .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;
        if msg.version != DATA_VERSION {
            return Err(EnclaveEncryptError::InvalidDataVersion);
        }
        let public = PublicKey::from_sec1_bytes(&*msg.enclave_quorum_public)
            .map_err(|_| EnclaveEncryptError::InvalidEnclaveQuorumPublicKey)?;
        let verifying_key = VerifyingKey::from(public);
        if verifying_key != self.encrypt_client.enclave_auth_key {
            return Err(EnclaveEncryptError::InvalidEnclaveQuorumPublicKey);
        }
        let signature = DerSignature::try_from(&msg.data_signature[..])
            .map_err(|_| EnclaveEncryptError::InvalidServerTargetSignature)?;
        verifying_key
            .verify(&msg.data, &signature)
            .map_err(|_| EnclaveEncryptError::ServerTargetSignatureVerificationFail)?;
        let data: SecretTargetData = serde_json::from_slice(&msg.data)
            .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;
        if data.organization_id != organization_id {
            return Err(EnclaveEncryptError::InvalidOrganization);
        }
        let receiver_public = <Kem as KemTrait>::PublicKey::from_bytes(&*data.target_public)
            .map_err(EnclaveEncryptError::InvalidServerTarget)?;
        let (ciphertext, encapped_public) =
            encrypt(&receiver_public, plaintext, TURNKEY_HPKE_INFO)?;
        let payload = ClientSendMsg {
            encapped_public: encapped_public.to_bytes().to_vec().try_into()?,
            ciphertext,
        };
        let payload = serde_json::to_string(&payload)
            .map_err(|_| EnclaveEncryptError::FailedToSerializeData)?;
        Ok((payload, hex::encode(*data.target_public)))
    }

    /// Encrypts a private key to the public key contained in an import bundle.
    ///
    /// - `private_key` is the key material (bytes) to import. Must be 32 bytes in length.
    /// - `import_bundle` is the import bundle as a string. Bundles are JSON-encoded strings (e.g ""{\"version\":\"v1.0.0\", ....")
    ///   bundles contain a signed public key. The signature over this public key is from Turnkey's signer enclave.
    /// - `organization_id` is the expected organization ID. This will be checked against the content of the bundle, which contains the organization ID where the import flow started (`INIT_IMPORT` activity)
    /// - `user_id` is the expected user ID. This will be checked against the content of the bundle, which contains the user ID who initiated import (`INIT_IMPORT`)
    ///
    /// Returns a string containing the JSON-encoded value, ready-to-use in an `IMPORT_PRIVATE_KEY` activity
    pub fn encrypt_private_key_with_bundle<
        B: AsRef<[u8]>,
        S: AsRef<str>,
        T: AsRef<str>,
        U: AsRef<str>,
    >(
        &mut self,
        private_key: B,
        import_bundle: S,
        organization_id: T,
        user_id: U,
    ) -> Result<String, EnclaveEncryptError> {
        if private_key.as_ref().len() != EXPECTED_PRIVATE_KEY_BYTE_LENGTH {
            return Err(EnclaveEncryptError::InvalidPrivateKeyByteLength);
        }

        self.encrypt_to_bundle(
            private_key.as_ref(),
            import_bundle.as_ref(),
            organization_id.as_ref(),
            user_id.as_ref(),
            &[],
        )
    }

    /// Encrypts a wallet mnemonic phrase to the public key contained in an import bundle.
    ///
    /// - `mnemonic_phrase` is the wallet mnemonic phrase to import, as a string.
    /// - `import_bundle` is the import bundle as a string. Bundles are JSON-encoded strings (e.g ""{\"version\":\"v1.0.0\", ....")
    ///   bundles contain a signed public key. The signature over this public key is from Turnkey's signer enclave.
    /// - `organization_id` is the expected organization ID. This will be checked against the content of the bundle, which contains the organization ID where the import flow started (`INIT_IMPORT` activity)
    /// - `user_id` is the expected user ID. This will be checked against the content of the bundle, which contains the user ID who initiated import (`INIT_IMPORT`)
    ///
    /// Returns a string containing the JSON-encoded value, ready-to-use in an `IMPORT_WALLET` activity
    pub fn encrypt_wallet_with_bundle<
        S: AsRef<str>,
        T: AsRef<str>,
        U: AsRef<str>,
        V: AsRef<str>,
    >(
        &mut self,
        mnemonic_phrase: S,
        import_bundle: T,
        organization_id: U,
        user_id: V,
    ) -> Result<String, EnclaveEncryptError> {
        self.encrypt_to_bundle(
            mnemonic_phrase.as_ref().as_bytes(),
            import_bundle.as_ref(),
            organization_id.as_ref(),
            user_id.as_ref(),
            &[],
        )
    }

    /// Encrypts a secret to the public key contained in a secrets import bundle.
    ///
    /// - `secret` is the secret to import, as a string.
    /// - `import_bundle` is the import bundle as a string. Bundles are JSON-encoded strings (e.g ""{\"version\":\"v1.0.0\", ....")
    ///   bundles contain a signed public key. The signature over this public key is from Turnkey's signer enclave.
    /// - `organization_id` is the expected organization ID. This will be checked against the content of the bundle, which contains the organization ID where the import flow started (`INIT_IMPORT_SECRETS` activity)
    ///
    /// Unlike wallet and private key imports, secrets ingress is scoped to the
    /// organization rather than to the user who initiated it.
    ///
    /// The ciphertext is bound to the secret's `name` and `static_properties` with
    /// [`purpose_binding::import_secrets`]. The `IMPORT_SECRETS` activity must send the same
    /// `name` and the same `static_properties` in the same order, with
    /// `TRANSPORT_ENCRYPTION_SUITE_ENCLAVE_ENCRYPT_V2`.
    ///
    /// Returns a string containing the JSON-encoded value, ready-to-use in an `IMPORT_SECRETS` activity
    pub fn encrypt_secret_bundle<S: AsRef<str>, T: AsRef<str>, U: AsRef<str>>(
        &mut self,
        secret: S,
        import_bundle: T,
        organization_id: U,
        name: Option<&str>,
        static_properties: &[(&str, &str)],
    ) -> Result<String, EnclaveEncryptError> {
        let binding = purpose_binding::import_secrets(name, static_properties)?;
        self.encrypt_to_bundle(
            secret.as_ref().as_bytes(),
            import_bundle.as_ref(),
            organization_id.as_ref(),
            "",
            &binding,
        )
    }

    /// Encrypts `plaintext` to `import_bundle` and returns the JSON-encoded ciphertext.
    fn encrypt_to_bundle(
        &self,
        plaintext: &[u8],
        import_bundle: &str,
        organization_id: &str,
        user_id: &str,
        purpose_binding: &[u8],
    ) -> Result<String, EnclaveEncryptError> {
        let encrypted = self.encrypt_client.encrypt_with_purpose_binding(
            plaintext,
            import_bundle.as_bytes(),
            organization_id,
            user_id,
            purpose_binding,
        )?;

        serde_json::to_string(&encrypted)
            .map_err(|e| EnclaveEncryptError::CannotSerializeBundle(e.to_string()))
    }
}

/// An instance of the client side for `EnclaveEncrypt`. This should only be used for either
/// a SINGLE send or a single receive.
///
/// Use `AuthenticationClient`, `ExportClient` or `ImportClient` for safer interfaces.
pub struct EnclaveEncryptClient {
    enclave_auth_key: VerifyingKey,
    target: TargetKeyPair,
}

impl EnclaveEncryptClient {
    /// Create a client from the quorum public key.
    #[must_use]
    pub fn from_enclave_auth_key(enclave_auth_key: VerifyingKey) -> Self {
        let (target_private, target_public) = Kem::gen_keypair();
        Self {
            enclave_auth_key,
            target: TargetKeyPair::p256(target_private, target_public),
        }
    }

    /// Create a client from the quorum public key and the target key.
    #[must_use]
    pub fn from_enclave_auth_key_and_target_key(
        enclave_auth_key: VerifyingKey,
        target_public_key: <Kem as KemTrait>::PublicKey,
        target_private_key: <Kem as KemTrait>::PrivateKey,
    ) -> Self {
        Self {
            enclave_auth_key,
            target: TargetKeyPair::p256(target_private_key, target_public_key),
        }
    }

    /// Get the encryption target of the client
    pub fn target(&self) -> Result<P256Public, EnclaveEncryptError> {
        self.target_bytes()?.try_into()
    }

    /// Get the encryption target bytes for this client
    pub fn target_bytes(&self) -> Result<Vec<u8>, EnclaveEncryptError> {
        self.target
            .public_bytes()
            .ok_or(EnclaveEncryptError::ClientAlreadyUsedToDecrypt)
    }

    /// Encrypt a message to the given server target.
    pub fn encrypt(
        &self,
        plaintext: &[u8],
        msg_bytes: &[u8],
        organization_id: &str,
        user_id: &str,
    ) -> Result<ClientSendMsg, EnclaveEncryptError> {
        self.encrypt_with_purpose_binding(plaintext, msg_bytes, organization_id, user_id, &[])
    }

    /// Encrypt a message to the given server target with `purpose_binding` appended to the AAD.
    /// The server must decrypt with the same `purpose_binding`.
    pub fn encrypt_with_purpose_binding(
        &self,
        plaintext: &[u8],
        msg_bytes: &[u8],
        organization_id: &str,
        user_id: &str,
        purpose_binding: &[u8],
    ) -> Result<ClientSendMsg, EnclaveEncryptError> {
        let msg: ServerTargetMsg = serde_json::from_slice(msg_bytes)
            .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;

        let (ciphertext, encapped_public, scheme) = match msg.version.as_deref() {
            None => {
                let msg_v0: ServerTargetMsgV0 = serde_json::from_slice(msg_bytes)
                    .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;

                let signature = DerSignature::try_from(&msg_v0.target_public_signature[..])
                    .map_err(|_| EnclaveEncryptError::InvalidServerTargetSignature)?;

                self.enclave_auth_key
                    .verify(&*msg_v0.target_public, &signature)
                    .map_err(|_| EnclaveEncryptError::ServerTargetSignatureVerificationFail)?;

                let (ciphertext, encapped_public) =
                    encrypt_to_target::<Kem>(&*msg_v0.target_public, plaintext, purpose_binding)?;
                (ciphertext, encapped_public, None)
            }
            Some(version @ (V1_DATA_VERSION | V2_DATA_VERSION)) => {
                let msg_v1: ServerTargetMsgV1 = serde_json::from_slice(msg_bytes)
                    .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;

                verify_envelope(
                    &self.enclave_auth_key,
                    &msg_v1.data,
                    &msg_v1.data_signature,
                    &msg_v1.enclave_quorum_public,
                    EnclaveEncryptError::InvalidServerTargetSignature,
                    EnclaveEncryptError::ServerTargetSignatureVerificationFail,
                )?;

                let parsed_data = serde_json::from_slice::<ServerTargetData>(&msg_v1.data)
                    .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;

                // `version` is outside the signed `data`, so it must agree with the signed `scheme`
                if version != version_from_scheme(parsed_data.scheme) {
                    return Err(EnclaveEncryptError::InvalidDataVersion);
                }

                if !parsed_data.organization_id.eq(organization_id) {
                    return Err(EnclaveEncryptError::InvalidOrganization);
                }

                if !parsed_data.user_id.eq(user_id) {
                    return Err(EnclaveEncryptError::InvalidUser);
                }

                let (ciphertext, encapped_public) = match parsed_data.scheme {
                    None => encrypt_to_target::<Kem>(
                        &parsed_data.target_public,
                        plaintext,
                        purpose_binding,
                    )?,
                    Some(V2EncryptionScheme::MlKem1024) => encrypt_to_target::<MlKem1024>(
                        &parsed_data.target_public,
                        plaintext,
                        purpose_binding,
                    )?,
                };
                (ciphertext, encapped_public, parsed_data.scheme)
            }
            Some(_) => return Err(EnclaveEncryptError::InvalidDataVersion),
        };

        Ok(ClientSendMsg {
            scheme,
            encapped_public,
            ciphertext,
        })
    }

    /// Decrypt a message from the server targeted at this client.
    pub fn decrypt(
        &mut self,
        msg_bytes: &[u8],
        organization_id: &str,
    ) -> Result<Vec<u8>, EnclaveEncryptError> {
        let msg: ServerSendMsg = serde_json::from_slice(msg_bytes)
            .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;

        let (encapped_public, ciphertext, scheme) = match msg.version.as_deref() {
            None => {
                let msg_v0: ServerSendMsgV0 = serde_json::from_slice(msg_bytes)
                    .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;

                let signature = DerSignature::try_from(&msg_v0.encapped_public_signature[..])
                    .map_err(|_| EnclaveEncryptError::InvalidSeverEncappedKeySignature)?;

                self.enclave_auth_key
                    .verify(&*msg_v0.encapped_public, &signature)
                    .map_err(|_| EnclaveEncryptError::ServerEncappedKeySignatureVerificationFail)?;

                (msg_v0.encapped_public.to_vec(), msg_v0.ciphertext, None)
            }
            Some(version @ (V1_DATA_VERSION | V2_DATA_VERSION)) => {
                let msg_v1: ServerSendMsgV1 = serde_json::from_slice(msg_bytes)
                    .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;

                verify_envelope(
                    &self.enclave_auth_key,
                    &msg_v1.data,
                    &msg_v1.data_signature,
                    &msg_v1.enclave_quorum_public,
                    EnclaveEncryptError::InvalidSeverEncappedKeySignature,
                    EnclaveEncryptError::ServerEncappedKeySignatureVerificationFail,
                )?;

                let parsed_data = serde_json::from_slice::<ServerSendData>(&msg_v1.data)
                    .map_err(|_| EnclaveEncryptError::FailedToDeserializeData)?;

                // `version` is outside the signed `data`, so it must agree with the signed `scheme`
                if version != version_from_scheme(parsed_data.scheme) {
                    return Err(EnclaveEncryptError::InvalidDataVersion);
                }

                if !parsed_data.organization_id.eq(organization_id) {
                    return Err(EnclaveEncryptError::InvalidOrganization);
                }

                (
                    parsed_data.encapped_public,
                    parsed_data.ciphertext,
                    parsed_data.scheme,
                )
            }
            Some(_) => return Err(EnclaveEncryptError::InvalidDataVersion),
        };

        self.target.decrypt(
            scheme,
            &encapped_public,
            &ciphertext,
            &[],
            EnclaveEncryptError::ClientAlreadyUsedToDecrypt,
        )
    }

    /// Decrypt a base58 serialized email recovery or auth payload.
    pub fn auth_decrypt(&mut self, payload: &str) -> Result<Vec<u8>, EnclaveEncryptError> {
        let payload_bytes = bs58::decode(payload)
            .with_check(None)
            .into_vec()
            .map_err(|e| {
                EnclaveEncryptError::FailedToBase58Decode(format!(
                    "error when decoding payload: {e:?}"
                ))
            })?;
        let raw_encapped = payload_bytes
            .get(0..33)
            .ok_or(EnclaveEncryptError::InvalidEmailRecoveryPayload)?;
        let ciphertext = payload_bytes
            .get(33..)
            .ok_or(EnclaveEncryptError::InvalidEmailRecoveryPayload)?;

        let encapped_public = decompress_p256_public(raw_encapped)?;
        self.target.decrypt(
            None,
            &encapped_public,
            ciphertext,
            &[],
            EnclaveEncryptError::ClientAlreadyUsedToDecrypt,
        )
    }
}

/// Encrypts `plaintext` to `target_public` and returns the ciphertext and encapsulated key bytes.
fn encrypt_to_target<K: KemTrait>(
    target_public: &[u8],
    plaintext: &[u8],
    purpose_binding: &[u8],
) -> Result<(Vec<u8>, Vec<u8>), EnclaveEncryptError> {
    let receiver_public = K::PublicKey::from_bytes(target_public)
        .map_err(EnclaveEncryptError::InvalidServerTarget)?;
    let (ciphertext, encapped_public) = encrypt::<K>(
        &receiver_public,
        plaintext,
        TURNKEY_HPKE_INFO,
        purpose_binding,
    )?;
    Ok((ciphertext, encapped_public.to_bytes().to_vec()))
}

/// Client for encrypting messages directly to a quorum public key.
///
/// This is intended for enclave ingress flows to an enclave with a pre-authenticated
/// quorum public key.
pub struct ReusableEnclaveEncryptClientSend {
    quorum_public_key: QuorumPublicKey,
}

impl ReusableEnclaveEncryptClientSend {
    /// The quorum public key this client encrypts to.
    #[must_use]
    pub fn quorum_public_key(&self) -> &QuorumPublicKey {
        &self.quorum_public_key
    }

    /// Encrypt directly to this client's quorum public key.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<ClientSendMsg, EnclaveEncryptError> {
        let target_public_key_bytes = self
            .quorum_public_key
            .encrypt_public_key()?
            .to_sec1_point(false);

        let receiver_public =
            <Kem as KemTrait>::PublicKey::from_bytes(target_public_key_bytes.as_bytes())
                .map_err(EnclaveEncryptError::InvalidServerTarget)?;
        let (ciphertext, encapped_public) =
            encrypt::<Kem>(&receiver_public, plaintext, TURNKEY_HPKE_INFO, &[])?;

        Ok(ClientSendMsg {
            scheme: None,
            encapped_public: encapped_public.to_bytes().to_vec(),
            ciphertext,
        })
    }
}

impl From<QuorumPublicKey> for ReusableEnclaveEncryptClientSend {
    fn from(quorum_public_key: QuorumPublicKey) -> Self {
        Self { quorum_public_key }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use crate::server::EnclaveEncryptServer;
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

    use super::*;

    fn example_credential() -> Vec<u8> {
        hex::decode("67ee05fc3bdf4161bc70701c221d8d77180294cefcfcea64ba83c4d4c732fcb9").unwrap()
    }

    // Sample Quorum private key which we use to simulate enclave signatures on bundles for tests below
    fn test_quorum_private_key() -> SigningKey {
        SigningKey::from_slice(
            &hex::decode("28ebf311b27f34cdf078489584d336423e09c522342f5b067dea36823c2cc5ed")
                .unwrap(),
        )
        .unwrap()
    }

    fn test_quorum_public_key() -> QuorumPublicKey {
        let quorum_public_key = concat!(
            // first key -- does not matter
            "04", // uncompressed prefix
            "aabbccddeeff00112233445566778899aabbccddeeff00112233445566778899", // x
            "99887766554433221100ffeeddccbbaa99887766554433221100ffeeddccbbaa", // y
            // our _actual_ signing key
            // generated with https://r-n-o.github.io/p256-keygen/
            "04", // uncompressed prefix
            "8ee67fa8ae8e5fac0e343c84fa0921ecb3a31a67aee2e6a0880a09072eaaf2ae", // x
            "ffa43f73fa021fa4d0b550072ba1f9011ff7cf917e4bf2708670e5ac57a81c78"  // y
        );
        QuorumPublicKey::from_string(quorum_public_key).unwrap()
    }

    fn secret_ingress_bundle(enclave: &EnclaveEncryptServer) -> ServerTargetMsgV1 {
        use p256::ecdsa::signature::Signer;
        let mut bundle = enclave.publish_target().unwrap();
        let mut data: serde_json::Value = serde_json::from_slice(&bundle.data).unwrap();
        data.as_object_mut().unwrap().remove("userId");
        bundle.data = serde_json::to_vec(&data).unwrap();
        let signature: p256::ecdsa::Signature = test_quorum_private_key().sign(&bundle.data);
        bundle.data_signature = signature.to_der().to_bytes().to_vec().into();
        bundle
    }

    #[test]
    fn secrets_import_roundtrip_and_authenticated_metadata() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".into(),
            Some("unused-user".into()),
        );
        let mut bundle = secret_ingress_bundle(&enclave);
        let encoded = serde_json::to_string(&bundle).unwrap();
        let customer = ImportClient::new(&test_quorum_public_key());
        let plaintext = b"\x00\xffsecret\n";
        let (payload, target) = customer
            .encrypt_secret_with_bundle(plaintext, &encoded, "org-id")
            .unwrap();
        let data: serde_json::Value = serde_json::from_slice(&bundle.data).unwrap();
        assert_eq!(target, data["targetPublic"].as_str().unwrap());
        assert_eq!(
            enclave
                .into_recv()
                .decrypt(&serde_json::from_str(&payload).unwrap())
                .unwrap(),
            plaintext
        );
        assert!(matches!(
            customer.encrypt_secret_with_bundle(plaintext, &encoded, "wrong-org"),
            Err(EnclaveEncryptError::InvalidOrganization)
        ));
        assert!(
            ImportClient::new(&QuorumPublicKey::production_signer())
                .encrypt_secret_with_bundle(plaintext, &encoded, "org-id")
                .is_err()
        );
        bundle.data[0] ^= 1;
        assert!(
            customer
                .encrypt_secret_with_bundle(
                    plaintext,
                    &serde_json::to_string(&bundle).unwrap(),
                    "org-id"
                )
                .is_err()
        );
        bundle.version = "v2.0.0".into();
        assert!(matches!(
            customer.encrypt_secret_with_bundle(
                plaintext,
                &serde_json::to_string(&bundle).unwrap(),
                "org-id"
            ),
            Err(EnclaveEncryptError::InvalidDataVersion)
        ));
        assert!(
            customer
                .encrypt_secret_with_bundle(plaintext, r#"{"targetPublic":"00"}"#, "org-id")
                .is_err()
        );
    }

    #[test]
    fn secrets_reject_authenticated_invalid_targets_and_ciphertext() {
        use p256::ecdsa::signature::Signer;
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".into(),
            Some("unused-user".into()),
        );
        let mut ingress = secret_ingress_bundle(&enclave);
        let mut data: serde_json::Value = serde_json::from_slice(&ingress.data).unwrap();
        data["targetPublic"] = hex::encode([0u8; 65]).into();
        ingress.data = serde_json::to_vec(&data).unwrap();
        let signature: p256::ecdsa::Signature = test_quorum_private_key().sign(&ingress.data);
        ingress.data_signature = signature.to_der().to_bytes().to_vec().into();
        assert!(
            ImportClient::new(&test_quorum_public_key())
                .encrypt_secret_with_bundle(
                    b"synthetic",
                    &serde_json::to_string(&ingress).unwrap(),
                    "org-id"
                )
                .is_err()
        );

        let mut recipient = ExportClient::new(&test_quorum_public_key());
        let target = hex::decode(recipient.target_public_key().unwrap())
            .unwrap()
            .try_into()
            .unwrap();
        let mut export = enclave.encrypt(&target, b"synthetic").unwrap();
        let mut data: serde_json::Value = serde_json::from_slice(&export.data).unwrap();
        let mut ciphertext = hex::decode(data["ciphertext"].as_str().unwrap()).unwrap();
        ciphertext[0] ^= 1;
        data["ciphertext"] = hex::encode(ciphertext).into();
        export.data = serde_json::to_vec(&data).unwrap();
        let signature: p256::ecdsa::Signature = test_quorum_private_key().sign(&export.data);
        export.data_signature = signature.to_der().to_bytes().to_vec().into();
        assert!(
            recipient
                .decrypt_secret(&serde_json::to_string(&export).unwrap(), "org-id")
                .is_err()
        );
    }

    #[test]
    fn secrets_export_preserves_bytes_and_restores_recipient() {
        use rand_core::RngCore;
        for plaintext in [Vec::new(), vec![0, 255, 10], vec![42; 65536]] {
            let mut ikm = [0u8; 32];
            OsRng.fill_bytes(&mut ikm);
            let original = ExportClient::dangerous_from_bytes(ikm, &test_quorum_public_key());
            let target = original.target_public_key().unwrap();
            let enclave = EnclaveEncryptServer::from_enclave_auth_key(
                test_quorum_private_key(),
                "org-id".into(),
                None,
            );
            let bundle = enclave
                .encrypt(
                    &hex::decode(&target).unwrap().try_into().unwrap(),
                    &plaintext,
                )
                .unwrap();
            let encoded = serde_json::to_string(&bundle).unwrap();
            let mut resumed = ExportClient::dangerous_from_bytes(ikm, &test_quorum_public_key());
            assert_eq!(resumed.target_public_key().unwrap(), target);
            assert!(matches!(
                resumed.decrypt_secret(&encoded, "wrong-org"),
                Err(EnclaveEncryptError::InvalidOrganization)
            ));
            assert_eq!(
                resumed.decrypt_secret(&encoded, "org-id").unwrap(),
                plaintext
            );
            assert!(matches!(
                resumed.decrypt_secret(&encoded, "org-id"),
                Err(EnclaveEncryptError::ClientAlreadyUsedToDecrypt)
            ));
            assert!(
                ExportClient::new(&test_quorum_public_key())
                    .decrypt_secret(&encoded, "org-id")
                    .is_err()
            );
            assert!(
                ExportClient::dangerous_from_bytes(ikm, &QuorumPublicKey::production_signer())
                    .decrypt_secret(&encoded, "org-id")
                    .is_err()
            );
            let mut tampered: serde_json::Value = serde_json::from_str(&encoded).unwrap();
            tampered["version"] = "v2.0.0".into();
            assert!(matches!(
                ExportClient::dangerous_from_bytes(ikm, &test_quorum_public_key())
                    .decrypt_secret(&tampered.to_string(), "org-id"),
                Err(EnclaveEncryptError::InvalidDataVersion)
            ));
            tampered.as_object_mut().unwrap().remove("version");
            assert!(matches!(
                ExportClient::dangerous_from_bytes(ikm, &test_quorum_public_key())
                    .decrypt_secret(&tampered.to_string(), "org-id"),
                Err(EnclaveEncryptError::InvalidDataVersion)
            ));
            let mut tampered_bundle: ServerSendMsgV1 = serde_json::from_str(&encoded).unwrap();
            tampered_bundle.data[0] ^= 1;
            assert!(
                ExportClient::dangerous_from_bytes(ikm, &test_quorum_public_key())
                    .decrypt_secret(&serde_json::to_string(&tampered_bundle).unwrap(), "org-id")
                    .is_err()
            );
        }
    }

    #[test]
    fn test_test_quorum_key() {
        // Sanity check: are test_quorum_private_key and test_quorum_public_key consistent?
        let derived_public_key = test_quorum_private_key()
            .verifying_key()
            .to_sec1_point(false)
            .as_bytes()
            .to_vec();
        let public_key = test_quorum_public_key()
            .verifying_key()
            .unwrap()
            .to_sec1_point(false)
            .as_bytes()
            .to_vec();
        assert_eq!(derived_public_key, public_key);
    }

    #[test]
    fn produce_and_decrypt_auth_bundle() {
        let mut customer = AuthenticationClient::new();
        let customer_target = hex::decode(customer.target_public_key().unwrap()).unwrap();

        let auth_bundle = EnclaveEncryptServer::auth_encrypt(
            &customer_target.try_into().unwrap(),
            &example_credential(),
        )
        .unwrap();

        let decrypted = customer.decrypt(auth_bundle).unwrap();
        assert_eq!(decrypted, example_credential());
    }

    // This test shows how to decrypt an auth bundle.
    // We simulate the case of a client with no access to encryption keys who receives a bundle
    // encrypted to their public key.
    #[test]
    fn static_auth_bundle_decrypt() {
        // Hardcode a random client IKM to get stable test vectors across runs.
        let client_ikm =
            hex::decode("c8e5d3ccbf8c4e62e3bcb984681ce6dda950939905754902a394c1fc2b5c6a9e")
                .unwrap();
        let (client_private_key, client_public_key) = Kem::derive_keypair(&client_ikm);

        // Unlikely but check just in case: same IKM should result in the same private key
        assert_eq!(
            hex::encode(client_private_key.to_bytes()),
            "d2d9239a4bb25d09a6d91822e1d0991f0b21a63b102191bb98b6b77ac6fc6c91"
        );
        // And the same public key
        let expected_target_public_key = "0406f6d27ae62d66358b2b5888a8ccb2a0f4f1f86a5d2e9683b61c418b49e57df446b1518cb1c370e30ee80c61266a56b342b424b26c6b86419001a404d1d5fcc5";
        assert_eq!(
            hex::encode(client_public_key.to_bytes()),
            expected_target_public_key
        );
        assert_eq!(
            AuthenticationClient::dangerous_from_bytes(&client_ikm)
                .target_public_key()
                .unwrap(),
            expected_target_public_key
        );

        // We fix the bundle to a static value, to simulate the case where it's e.g. coming from an activity result or an email
        // This also ensures that future updates to this crate don't break old bundles!
        let bundle = "skr1QFHrNyL7xcvzRpU4t9yhL8rEVPZgDcFM5YW8S1YwLYjedoagnNZwMCyJsxNYzuphKHqQBkZxt4fLWSVsMqnW9XdmLBsK2MhwC5WxuxZD9xE8ezQ";
        let decrypted = AuthenticationClient::dangerous_from_bytes(client_ikm)
            .decrypt(bundle)
            .expect("decryption should succeed");

        // Assert that what we decrypted is what was originally encrypted: our "example_credential"
        assert_eq!(decrypted, example_credential());
    }

    #[test]
    fn produce_and_decrypt_private_key_export_bundle() {
        let mut customer = ExportClient::new(&test_quorum_public_key()).unwrap();
        let customer_target = hex::decode(customer.target_public_key().unwrap()).unwrap();

        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            None,
        );

        let encrypt_bundle = enclave
            .encrypt(&customer_target.try_into().unwrap(), &example_credential())
            .unwrap();

        // This is what is sent over the wire to the customer
        let encoded_bundle = serde_json::to_string(&encrypt_bundle).unwrap();

        // Decrypt the private key and get the same bytes than encrypted earlier
        assert_eq!(
            *customer
                .decrypt_private_key(encoded_bundle, "org-id")
                .unwrap(),
            example_credential()
        );
    }

    #[test]
    fn produce_and_decrypt_wallet_export_bundle() {
        let mut customer = ExportClient::new(&test_quorum_public_key()).unwrap();
        let customer_target = hex::decode(customer.target_public_key().unwrap()).unwrap();

        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            None,
        );
        let mnemonic = "remember wallet wallet remember";
        let encrypt_bundle = enclave
            .encrypt(&customer_target.try_into().unwrap(), mnemonic.as_bytes())
            .unwrap();

        // This is what is sent over the wire to the customer
        let encoded_bundle = serde_json::to_string(&encrypt_bundle).unwrap();

        // Decrypt the private key and get the same bytes than encrypted earlier
        assert_eq!(
            *customer
                .decrypt_wallet_mnemonic_phrase(encoded_bundle, "org-id")
                .unwrap(),
            mnemonic
        );
    }

    #[test]
    fn bad_private_key_export_bundles_fail_decryption() {
        let mut customer = ExportClient::new(&test_quorum_public_key()).unwrap();
        let customer_target = hex::decode(customer.target_public_key().unwrap()).unwrap();

        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            None,
        );

        let encrypt_bundle = enclave
            .encrypt(
                &customer_target.try_into().unwrap(),
                &hex::decode("12345678").unwrap(),
            )
            .unwrap();

        // Trying to decrypt a private key, but we only have 4 bytes. Not 32!
        assert_eq!(
            customer
                .decrypt_private_key(serde_json::to_string(&encrypt_bundle).unwrap(), "org-id")
                .unwrap_err(),
            EnclaveEncryptError::InvalidPrivateKeyByteLength,
        );
    }

    #[test]
    fn bad_private_wallet_bundles_fail_decryption() {
        let mut customer = ExportClient::new(&test_quorum_public_key()).unwrap();
        let customer_target = hex::decode(customer.target_public_key().unwrap()).unwrap();

        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            None,
        );
        let encrypt_bundle = enclave
            .encrypt(&customer_target.try_into().unwrap(), &example_credential())
            .unwrap();

        // Trying to decrypt a wallet, but we have non-utf8 bytes (we encrypted private key bytes!)
        assert_eq!(
            customer
                .decrypt_wallet_mnemonic_phrase(
                    serde_json::to_string(&encrypt_bundle).unwrap(),
                    "org-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidUtf8Bytes(
                "invalid utf-8 sequence of 1 bytes from index 1".to_string()
            ),
        );
    }

    #[test]
    fn export_bundle_decryption_fails_with_incorrect_org_id() {
        let mut customer = ExportClient::new(&test_quorum_public_key()).unwrap();
        let customer_target = hex::decode(customer.target_public_key().unwrap()).unwrap();

        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            None,
        );

        let encrypt_bundle = enclave
            .encrypt(&customer_target.try_into().unwrap(), &example_credential())
            .unwrap();

        assert_eq!(
            customer
                .decrypt_private_key(
                    serde_json::to_string(&encrypt_bundle).unwrap(),
                    "wrong-org-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidOrganization,
        );
        assert_eq!(
            customer
                .decrypt_wallet_mnemonic_phrase(
                    serde_json::to_string(&encrypt_bundle).unwrap(),
                    "wrong-org-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidOrganization,
        );
    }

    #[test]
    fn import_private_key() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let import_bundle = enclave.publish_target().unwrap();
        let encoded_bundle = serde_json::to_string(&import_bundle).unwrap();

        let mut customer = ImportClient::new(&test_quorum_public_key()).unwrap();
        let encrypted_key = customer
            .encrypt_private_key_with_bundle(
                example_credential(),
                encoded_bundle,
                "org-id",
                "user-id",
            )
            .unwrap();

        let mut enclave_receiver = enclave.into_recv();
        assert_eq!(
            enclave_receiver
                .decrypt(&serde_json::from_str(&encrypted_key).unwrap())
                .unwrap(),
            example_credential(),
        );
    }

    #[test]
    fn import_private_key_fails_with_incorrect_metadata_or_bad_bytes() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let import_bundle = enclave.publish_target().unwrap();
        let encoded_bundle = serde_json::to_string(&import_bundle).unwrap();

        let mut customer = ImportClient::new(&test_quorum_public_key()).unwrap();
        assert_eq!(
            customer
                .encrypt_private_key_with_bundle(
                    example_credential(),
                    &encoded_bundle,
                    "wrong-org-id",
                    "user-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidOrganization,
        );
        assert_eq!(
            customer
                .encrypt_private_key_with_bundle(
                    example_credential(),
                    &encoded_bundle,
                    "org-id",
                    "wrong-user-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidUser,
        );
        assert_eq!(
            customer
                .encrypt_private_key_with_bundle(
                    hex::decode("0123").unwrap(),
                    &encoded_bundle,
                    "org-id",
                    "user-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidPrivateKeyByteLength,
        );
    }

    #[test]
    fn import_wallet() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let import_bundle = enclave.publish_target().unwrap();
        let encoded_bundle = serde_json::to_string(&import_bundle).unwrap();

        let mut customer = ImportClient::new(&test_quorum_public_key()).unwrap();
        let mnemonic = "remember wallet wallet remember";
        let encrypted_key = customer
            .encrypt_wallet_with_bundle(mnemonic, encoded_bundle, "org-id", "user-id")
            .unwrap();

        let mut enclave_receiver = enclave.into_recv();
        assert_eq!(
            enclave_receiver
                .decrypt(&serde_json::from_str(&encrypted_key).unwrap())
                .unwrap(),
            mnemonic.as_bytes(),
        );
    }

    #[test]
    fn import_wallet_fails_with_incorrect_metadata() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let import_bundle = enclave.publish_target().unwrap();
        let encoded_bundle = serde_json::to_string(&import_bundle).unwrap();

        let mut customer = ImportClient::new(&test_quorum_public_key()).unwrap();
        let mnemonic = "wallet remember remember wallet";
        assert_eq!(
            customer
                .encrypt_wallet_with_bundle(mnemonic, &encoded_bundle, "wrong-org-id", "user-id")
                .unwrap_err(),
            EnclaveEncryptError::InvalidOrganization,
        );
        assert_eq!(
            customer
                .encrypt_wallet_with_bundle(mnemonic, &encoded_bundle, "org-id", "wrong-user-id")
                .unwrap_err(),
            EnclaveEncryptError::InvalidUser,
        );
    }

    #[test]
    fn import_secret_round_trips_with_its_binding() {
        let properties = [("kind", "credit-card"), ("dual-agent-consensus", "true")];
        let secret = "4111111111111111";
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some(String::new()),
        );
        let bundle = serde_json::to_string(&enclave.publish_target().unwrap()).unwrap();
        let encrypted = ImportClient::new(&test_quorum_public_key())
            .unwrap()
            .encrypt_secret_bundle(secret, bundle, "org-id", Some("card"), &properties)
            .unwrap();
        let msg: ClientSendMsg = serde_json::from_str(&encrypted).unwrap();

        let binding = purpose_binding::import_secrets(Some("card"), &properties).unwrap();
        assert_eq!(
            *enclave
                .into_recv()
                .decrypt_with_purpose_binding(&msg, &binding)
                .unwrap(),
            secret.as_bytes(),
        );
    }

    /// Input key material of the `ML-KEM-1024` export client
    const ML_KEM_1024_INPUT_KEY_MATERIAL: [u8; 64] = [7; 64];

    /// Export bundle written by `v2.0.0`: `example_credential()` for `org-id`, signed by `test_quorum_private_key()`.
    /// Persisted in testdata to ensure stability over time.
    const ML_KEM_1024_EXPORT_BUNDLE: &str =
        include_str!("../testdata/ml_kem_1024_export_bundle.json");

    fn ml_kem_1024_export_bundle(customer: &ExportClient, plaintext: &[u8]) -> String {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            None,
        );
        let customer_target = hex::decode(customer.target_public_key().unwrap()).unwrap();
        let bundle = enclave
            .encrypt_ml_kem_1024(&customer_target, plaintext)
            .unwrap();
        serde_json::to_string(&bundle).unwrap()
    }

    fn ml_kem_1024_import_bundle(enclave: &EnclaveEncryptServer) -> String {
        serde_json::to_string(&enclave.publish_target().unwrap()).unwrap()
    }

    /// Util function to edit the signed `data` of `bundle` and re-sign it.
    fn edit_signed_v2_bundle(
        bundle: &str,
        edit: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>),
    ) -> String {
        let mut envelope: serde_json::Value = serde_json::from_str(bundle).unwrap();
        let encoded_data = envelope["data"].as_str().unwrap();
        let mut data: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(encoded_data).unwrap()).unwrap();
        edit(&mut data);
        let data_bytes = serde_json::to_vec(&data).unwrap();
        let (data_signature, _) =
            crate::sign_envelope(&test_quorum_private_key(), &data_bytes).unwrap();
        envelope["data"] = URL_SAFE_NO_PAD.encode(&data_bytes).into();
        envelope["dataSignature"] = serde_json::to_value(data_signature).unwrap();
        envelope.to_string()
    }

    #[test]
    fn ml_kem_1024_export_private_key_round_trips() {
        let mut customer = ExportClient::new_ml_kem_1024(&test_quorum_public_key()).unwrap();
        let bundle = ml_kem_1024_export_bundle(&customer, &example_credential());

        assert_eq!(
            *customer.decrypt_private_key(bundle, "org-id").unwrap(),
            example_credential()
        );
    }

    #[test]
    fn ml_kem_1024_export_wallet_round_trips() {
        let mnemonic = "remember wallet wallet remember";
        let mut customer = ExportClient::new_ml_kem_1024(&test_quorum_public_key()).unwrap();
        let bundle = ml_kem_1024_export_bundle(&customer, mnemonic.as_bytes());

        assert_eq!(
            *customer
                .decrypt_wallet_mnemonic_phrase(bundle, "org-id")
                .unwrap(),
            mnemonic
        );
    }

    #[test]
    fn ml_kem_1024_export_bundle_encodes_bytes_as_base64url() {
        let customer = ExportClient::new_ml_kem_1024(&test_quorum_public_key()).unwrap();
        let bundle: serde_json::Value =
            serde_json::from_str(&ml_kem_1024_export_bundle(&customer, &example_credential()))
                .unwrap();
        let encoded_data = bundle["data"].as_str().unwrap();
        let data: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(encoded_data).unwrap()).unwrap();
        let encapped_public = data["encappedPublic"].as_str().unwrap();

        assert_eq!(bundle["version"], "v2.0.0");
        assert_eq!(data["scheme"], "ML-KEM-1024");
        assert_eq!(URL_SAFE_NO_PAD.decode(encapped_public).unwrap().len(), 1568);
        assert_eq!(customer.target_public_key().unwrap().len(), 2 * 1568);
    }

    // Also pins the key derivation: input key material persisted by a released version must
    // still rebuild a client that decrypts its bundle.
    #[test]
    fn ml_kem_1024_export_decrypts_static_bundle() {
        let mut customer = ExportClient::dangerous_from_bytes_ml_kem_1024(
            ML_KEM_1024_INPUT_KEY_MATERIAL,
            &test_quorum_public_key(),
        )
        .unwrap();

        assert_eq!(
            *customer
                .decrypt_private_key(ML_KEM_1024_EXPORT_BUNDLE, "org-id")
                .unwrap(),
            example_credential()
        );
    }

    #[test]
    fn ml_kem_1024_export_client_rebuilt_from_same_bytes_decrypts() {
        let requesting_customer = ExportClient::dangerous_from_bytes_ml_kem_1024(
            ML_KEM_1024_INPUT_KEY_MATERIAL,
            &test_quorum_public_key(),
        )
        .unwrap();

        let bundle = ml_kem_1024_export_bundle(&requesting_customer, &example_credential());
        drop(requesting_customer);

        let mut rebuilt_customer = ExportClient::dangerous_from_bytes_ml_kem_1024(
            ML_KEM_1024_INPUT_KEY_MATERIAL,
            &test_quorum_public_key(),
        )
        .unwrap();

        assert_eq!(
            *rebuilt_customer
                .decrypt_private_key(bundle, "org-id")
                .unwrap(),
            example_credential()
        );
    }

    #[test]
    fn export_client_rejects_invalid_quorum_key() {
        // The signing half (`[4; 65]`) isn't a valid point on the P-256 curve
        let quorum_public_key = QuorumPublicKey::from_bytes([4; 130]).unwrap();

        assert_eq!(
            ExportClient::new(&quorum_public_key).err(),
            Some(EnclaveEncryptError::InvalidVerifyingKeyBytes)
        );
    }

    #[test]
    fn import_client_rejects_invalid_quorum_key() {
        // The signing half (`[4; 65]`) isn't a valid point on the P-256 curve
        let quorum_public_key = QuorumPublicKey::from_bytes([4; 130]).unwrap();

        assert_eq!(
            ImportClient::new(&quorum_public_key).err(),
            Some(EnclaveEncryptError::InvalidVerifyingKeyBytes)
        );
    }

    #[test]
    fn ml_kem_1024_export_client_rejects_invalid_quorum_key() {
        // The signing half (`[4; 65]`) isn't a valid point on the P-256 curve
        let quorum_public_key = QuorumPublicKey::from_bytes([4; 130]).unwrap();

        assert_eq!(
            ExportClient::new_ml_kem_1024(&quorum_public_key).err(),
            Some(EnclaveEncryptError::InvalidVerifyingKeyBytes)
        );
    }

    #[test]
    fn ml_kem_1024_export_client_rejects_short_input_key_material() {
        assert_eq!(
            ExportClient::dangerous_from_bytes_ml_kem_1024([7; 63], &test_quorum_public_key())
                .err(),
            Some(EnclaveEncryptError::InputKeyMaterialTooShort(63))
        );
    }

    #[test]
    fn p256_export_client_rejects_ml_kem_1024_bundle() {
        let ml_kem_1024_customer =
            ExportClient::new_ml_kem_1024(&test_quorum_public_key()).unwrap();
        let bundle = ml_kem_1024_export_bundle(&ml_kem_1024_customer, &example_credential());
        let mut p256_customer = ExportClient::new(&test_quorum_public_key()).unwrap();

        assert_eq!(
            p256_customer
                .decrypt_private_key(bundle, "org-id")
                .unwrap_err(),
            EnclaveEncryptError::SchemeMismatch
        );
    }

    #[test]
    fn ml_kem_1024_export_client_rejects_p256_bundle() {
        let mut ml_kem_1024_customer =
            ExportClient::new_ml_kem_1024(&test_quorum_public_key()).unwrap();
        let p256_customer = ExportClient::new(&test_quorum_public_key()).unwrap();
        let enclave = EnclaveEncryptServer::from_enclave_auth_key(
            test_quorum_private_key(),
            "org-id".to_string(),
            None,
        );
        let p256_customer_target = hex::decode(p256_customer.target_public_key().unwrap()).unwrap();
        let bundle = enclave
            .encrypt(
                &p256_customer_target.try_into().unwrap(),
                &example_credential(),
            )
            .unwrap();

        assert_eq!(
            ml_kem_1024_customer
                .decrypt_private_key(serde_json::to_string(&bundle).unwrap(), "org-id")
                .unwrap_err(),
            EnclaveEncryptError::SchemeMismatch
        );
    }

    #[test]
    fn ml_kem_1024_export_bundle_relabeled_v1_is_rejected() {
        let mut customer = ExportClient::new_ml_kem_1024(&test_quorum_public_key()).unwrap();
        let mut bundle: ServerSendMsgV1 =
            serde_json::from_str(&ml_kem_1024_export_bundle(&customer, &example_credential()))
                .unwrap();
        bundle.version = V1_DATA_VERSION.to_string();

        assert_eq!(
            customer
                .decrypt_private_key(serde_json::to_string(&bundle).unwrap(), "org-id")
                .unwrap_err(),
            EnclaveEncryptError::InvalidDataVersion
        );
    }

    #[test]
    fn v2_export_bundle_holding_v1_data_is_rejected() {
        let mut customer = ExportClient::new_ml_kem_1024(&test_quorum_public_key()).unwrap();
        let bundle = edit_signed_v2_bundle(
            &ml_kem_1024_export_bundle(&customer, &example_credential()),
            |data| {
                data.remove("scheme");
                for field in ["encappedPublic", "ciphertext"] {
                    let bytes = URL_SAFE_NO_PAD
                        .decode(data[field].as_str().unwrap())
                        .unwrap();
                    data.insert(field.to_string(), hex::encode(bytes).into());
                }
            },
        );

        assert_eq!(
            customer.decrypt_private_key(bundle, "org-id").unwrap_err(),
            EnclaveEncryptError::InvalidDataVersion
        );
    }

    #[test]
    fn v2_export_bundle_with_unknown_scheme_is_rejected() {
        let mut customer = ExportClient::new_ml_kem_1024(&test_quorum_public_key()).unwrap();
        let bundle = edit_signed_v2_bundle(
            &ml_kem_1024_export_bundle(&customer, &example_credential()),
            |data| {
                data.insert("scheme".to_string(), "MLKEM768-P256".into());
            },
        );

        assert_eq!(
            customer.decrypt_private_key(bundle, "org-id").unwrap_err(),
            EnclaveEncryptError::FailedToDeserializeData
        );
    }

    #[test]
    fn ml_kem_1024_import_private_key_round_trips() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key_ml_kem_1024(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let encrypted_key = ImportClient::new(&test_quorum_public_key())
            .unwrap()
            .encrypt_private_key_with_bundle(
                example_credential(),
                ml_kem_1024_import_bundle(&enclave),
                "org-id",
                "user-id",
            )
            .unwrap();

        assert_eq!(
            enclave
                .into_recv()
                .decrypt(&serde_json::from_str(&encrypted_key).unwrap())
                .unwrap(),
            example_credential(),
        );
    }

    #[test]
    fn ml_kem_1024_import_bundle_encodes_bytes_as_base64url() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key_ml_kem_1024(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let bundle: serde_json::Value =
            serde_json::from_str(&ml_kem_1024_import_bundle(&enclave)).unwrap();
        let encoded_data = bundle["data"].as_str().unwrap();
        let data: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(encoded_data).unwrap()).unwrap();
        let target_public = data["targetPublic"].as_str().unwrap();

        assert_eq!(bundle["version"], "v2.0.0");
        assert_eq!(data["scheme"], "ML-KEM-1024");
        assert_eq!(URL_SAFE_NO_PAD.decode(target_public).unwrap().len(), 1568);
    }

    #[test]
    fn ml_kem_1024_import_message_names_its_scheme_and_encodes_bytes_as_base64url() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key_ml_kem_1024(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let encrypted_wallet = ImportClient::new(&test_quorum_public_key())
            .unwrap()
            .encrypt_wallet_with_bundle(
                "remember wallet wallet remember",
                ml_kem_1024_import_bundle(&enclave),
                "org-id",
                "user-id",
            )
            .unwrap();
        let message: serde_json::Value = serde_json::from_str(&encrypted_wallet).unwrap();
        let encapped_public = message["encappedPublic"].as_str().unwrap();

        assert_eq!(message["version"], "v2.0.0");
        assert_eq!(message["scheme"], "ML-KEM-1024");
        assert_eq!(URL_SAFE_NO_PAD.decode(encapped_public).unwrap().len(), 1568);
    }

    #[test]
    fn ml_kem_1024_import_wallet_round_trips() {
        let mnemonic = "remember wallet wallet remember";
        let enclave = EnclaveEncryptServer::from_enclave_auth_key_ml_kem_1024(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let encrypted_wallet = ImportClient::new(&test_quorum_public_key())
            .unwrap()
            .encrypt_wallet_with_bundle(
                mnemonic,
                ml_kem_1024_import_bundle(&enclave),
                "org-id",
                "user-id",
            )
            .unwrap();

        assert_eq!(
            enclave
                .into_recv()
                .decrypt(&serde_json::from_str(&encrypted_wallet).unwrap())
                .unwrap(),
            mnemonic.as_bytes(),
        );
    }

    #[test]
    fn ml_kem_1024_import_secret_round_trips_with_its_binding() {
        let properties = [("kind", "credit-card")];
        let secret = "4111111111111111";
        let enclave = EnclaveEncryptServer::from_enclave_auth_key_ml_kem_1024(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some(String::new()),
        );
        let encrypted_secret = ImportClient::new(&test_quorum_public_key())
            .unwrap()
            .encrypt_secret_bundle(
                secret,
                ml_kem_1024_import_bundle(&enclave),
                "org-id",
                Some("card"),
                &properties,
            )
            .unwrap();
        let binding = purpose_binding::import_secrets(Some("card"), &properties).unwrap();

        assert_eq!(
            *enclave
                .into_recv()
                .decrypt_with_purpose_binding(
                    &serde_json::from_str(&encrypted_secret).unwrap(),
                    &binding
                )
                .unwrap(),
            secret.as_bytes(),
        );
    }

    #[test]
    fn ml_kem_1024_import_bundle_relabeled_v1_is_rejected() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key_ml_kem_1024(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let mut bundle = enclave.publish_target().unwrap();
        bundle.version = V1_DATA_VERSION.to_string();

        // `version` is outside the signed `data`, but must agree with the signed `scheme`, so
        // relabeling can't downgrade the scheme.
        assert_eq!(
            ImportClient::new(&test_quorum_public_key())
                .unwrap()
                .encrypt_wallet_with_bundle(
                    "remember wallet wallet remember",
                    serde_json::to_string(&bundle).unwrap(),
                    "org-id",
                    "user-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::InvalidDataVersion
        );
    }

    #[test]
    fn v2_import_bundle_with_unknown_scheme_is_rejected() {
        let enclave = EnclaveEncryptServer::from_enclave_auth_key_ml_kem_1024(
            test_quorum_private_key(),
            "org-id".to_string(),
            Some("user-id".to_string()),
        );
        let bundle = edit_signed_v2_bundle(&ml_kem_1024_import_bundle(&enclave), |data| {
            data.insert("scheme".to_string(), "MLKEM768-P256".into());
        });

        assert_eq!(
            ImportClient::new(&test_quorum_public_key())
                .unwrap()
                .encrypt_wallet_with_bundle(
                    "remember wallet wallet remember",
                    bundle,
                    "org-id",
                    "user-id"
                )
                .unwrap_err(),
            EnclaveEncryptError::FailedToDeserializeData
        );
    }
}
