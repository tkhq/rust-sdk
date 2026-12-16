//! Verify an app against its own pins, or select an environment with
//! [`TurnkeySigner`] to verify Turnkey boot and app proofs.
//!
//! For request-bound TVC key acceptance, use [`crate::tvc::TvcProvenance`].

use aws_nitro_enclaves_nsm_api::api::AttestationDoc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use qos_attestation::verifier::{
    Attestation, AwaitingEndorsement, AwaitingManifest, ChainBuilder, DirectQuorumKey,
    EnclavePayload, EnclaveProof, EndorsedBoot, EndorsesOwnAttestations, ExactBytes, ExactManifest,
    HasManifestHash, HasQuorumKey, Manifest, ManifestHash, PayloadWithSignature, PolicyBuilder,
    PublicKey, QuorumKeyEndorsement, QuorumPayload, Sha256Input, Signature, SignedByEnclaveKey,
    SignedByQuorumKey, TrustChain, TrustPolicy, TrustedApp, VerificationError, VerifiedEnclave,
    Verifier,
};
use turnkey_client::generated::external::data::v1::{AppProof, BootProof, SignatureScheme};
use turnkey_enclave_encrypt::QuorumPublicKey;

use crate::{ParsedBootProof, VerifyError, is_lowercase_hex, tvc::ENDORSEMENT_PREFIX};
use VerificationError::{
    InvalidAttestation, MalformedInput, TrustRequirementNotMet, UnsupportedProof,
};

#[cfg(test)]
mod tests;

pub(crate) const INVALID_ENDORSEMENT: VerificationError = MalformedInput("Signer endorsement");

/// The Turnkey Signer in one explicitly selected environment.
///
/// Choose the environment independently of the proof. The result's
/// `provisioned_quorum_key()` identifies the particular Signer pin.
/// The Signer chain requires an endorsed boot for every app payload.
///
/// ```compile_fail,E0599
/// use turnkey_proofs::verifier::{ExactBytes, PayloadWithSignature, TrustedApp, TurnkeySigner};
/// fn bare_signer(payload: &PayloadWithSignature<ExactBytes>) {
///     TurnkeySigner::production().verifier().with_payload(payload);
/// }
/// ```
#[derive(Debug)]
pub struct TurnkeySigner {
    pin: QuorumPublicKey,
    key: PublicKey,
    #[cfg(test)]
    test_root: Option<&'static [u8]>,
}

impl HasQuorumKey for TurnkeySigner {
    fn quorum_key(&self) -> &PublicKey {
        &self.key
    }
}

impl EndorsesOwnAttestations for TurnkeySigner {
    const ENDORSEMENT_MESSAGE_PREFIX: &'static [u8] = ENDORSEMENT_PREFIX;
}

impl TrustedApp<EndorsedBoot> for TurnkeySigner {
    fn trust_policy(&self) -> TrustPolicy<Self, EndorsedBoot> {
        let builder = TrustPolicy::builder(self).endorsing_quorum_key();
        #[cfg(test)]
        if let Some(root) = self.test_root {
            return builder.with_test_nitro_root(root).build();
        }
        builder.build()
    }
}

impl TurnkeySigner {
    /// Pin the production Signer.
    #[must_use]
    pub fn production() -> Self {
        Self::new(QuorumPublicKey::production_signer())
    }

    /// Pin the preproduction Signer.
    #[must_use]
    pub fn preprod() -> Self {
        Self::new(QuorumPublicKey::preprod_signer())
    }

    /// Pin the development Signer.
    #[must_use]
    pub fn dev() -> Self {
        Self::new(QuorumPublicKey::dev_signer())
    }

    fn new(pin: QuorumPublicKey) -> Self {
        Self {
            key: PublicKey::from_qos_p256_bytes(pin.as_ref())
                .expect("the built-in Signer key is a valid QOS P-256 key"),
            pin,
            #[cfg(test)]
            test_root: None,
        }
    }

    pub(crate) fn pin(&self) -> &QuorumPublicKey {
        &self.pin
    }

    #[cfg(test)]
    pub(crate) fn with_test_root(pin: QuorumPublicKey, root: &'static [u8]) -> Self {
        Self {
            test_root: Some(root),
            ..Self::new(pin)
        }
    }

    /// Verify the Signer's endorsement of the original Nitro document, the
    /// approved manifest and the full ephemeral key. The AWS chain is checked
    /// at signed issuance. Choose any `at` no earlier than that timestamp.
    /// Both commitments and all register checks in
    /// [`qos_attestation::VerifiedAttestationDocument::verify_at`] apply.
    ///
    /// # Errors
    /// Fails if the endorsement is missing, any binding disagrees or the
    /// evidence fails verification under this environment's pins.
    pub fn verify_boot_proof(
        &self,
        boot: &BootProof,
        at: SystemTime,
    ) -> Result<VerifiedEnclave<Self>, VerificationError> {
        let evidence = self.boot_proof(boot)?;
        let enclave = evidence.proof.verify(at)?;
        evidence.check_key(&enclave)?;
        Ok(enclave)
    }

    /// Verify the exact bytes of `proof_payload` under the Signer enclave's
    /// attested key. As in [`Self::verify_boot_proof`], `at` bounds the boot's
    /// signed timestamp. Match the payload claims to the request and result.
    ///
    /// # Errors
    /// Fails on an invalid boot proof, unsupported scheme, key disagreement
    /// or invalid signature.
    pub fn verify_app_proof(
        &self,
        app: &AppProof,
        boot: &BootProof,
        at: SystemTime,
    ) -> Result<SignedByEnclaveKey<Self, ExactBytes>, VerificationError> {
        if app.scheme != SignatureScheme::EphemeralKeyP256 {
            return Err(UnsupportedProof("app proof signature scheme"));
        }
        // Match the full canonical boot key, including the encryption point
        // that a valid payload signature alone cannot authenticate.
        if app.public_key != boot.ephemeral_public_key_hex {
            return Err(TrustRequirementNotMet("app and boot ephemeral keys differ"));
        }
        let payload = PayloadWithSignature::from_exact_bytes(
            app.proof_payload.as_bytes(),
            Signature::from_p256_hex(&app.signature)?,
        );
        let evidence = self.boot_proof(boot)?;
        let verified = evidence.proof.with_payload(&payload).verify(at)?;
        evidence.check_key(verified.enclave())?;
        Ok(verified)
    }

    pub(crate) fn boot_proof(&self, boot: &BootProof) -> Result<SignerBoot, VerificationError> {
        let signature = boot
            .quorum_key_attestation_signature_hex
            .as_deref()
            .ok_or(UnsupportedProof("missing Signer endorsement"))?;
        if !is_lowercase_hex(signature) {
            return Err(INVALID_ENDORSEMENT);
        }
        let endorsement = QuorumKeyEndorsement::from_prefixed_signature(
            Signature::from_p256_hex(signature).map_err(|_| INVALID_ENDORSEMENT)?,
        );
        let document = base64::decode(&boot.aws_attestation_doc_b64)
            .map_err(|_| InvalidAttestation("attestation base64"))?;
        let attestation = Attestation::from_nitro_document(&document)
            .map_err(|_| InvalidAttestation("Nitro document"))?;

        let parsed = ParsedBootProof::parse(boot)
            .map_err(|_| MalformedInput("boot manifest, envelope or ephemeral key"))?;
        parsed.approved_manifest_hash().map_err(|err| match err {
            VerifyError::DifferentManifest(_) => {
                TrustRequirementNotMet("standalone and approved manifests differ")
            }
            _ => MalformedInput("manifest approvals"),
        })?;
        let manifest = Manifest::from_bytes(&parsed.manifest_bytes)?;
        let proof = self
            .verifier()
            .with_attestation(&attestation)
            .with_manifest(&manifest)
            .with_quorum_key_endorsement(&endorsement);
        Ok(SignerBoot {
            parsed,
            document,
            proof,
        })
    }
}

// TVC also reports the operands of the boot binding. Keep them alongside
// the proof built from those exact bytes.
pub(crate) struct SignerBoot {
    pub(crate) parsed: ParsedBootProof,
    document: Vec<u8>,
    proof: EnclaveProof<TurnkeySigner>,
}

impl SignerBoot {
    // TVC has no caller-supplied time. Use the claimed issuance as its bound
    // and expose the document only after QOS authenticates the exact bytes.
    pub(crate) fn verify_at_issuance(
        &self,
    ) -> Result<(VerifiedEnclave<TurnkeySigner>, AttestationDoc), VerificationError> {
        let document = qos_nsm::nitro::unsafe_attestation_doc_from_der(&self.document)
            .map_err(|_| InvalidAttestation("Nitro document"))?;
        let at = UNIX_EPOCH
            .checked_add(Duration::from_millis(document.timestamp))
            .ok_or(InvalidAttestation("timestamp"))?;
        Ok((self.proof.verify(at)?, document))
    }

    pub(crate) fn check_key(
        &self,
        enclave: &VerifiedEnclave<TurnkeySigner>,
    ) -> Result<(), VerificationError> {
        let key = PublicKey::from_qos_p256_bytes(&self.parsed.ephemeral_key.0.to_bytes())?;
        if &key != enclave.enclave_key() {
            return Err(TrustRequirementNotMet(
                "boot and attested ephemeral keys differ",
            ));
        }
        Ok(())
    }
}
