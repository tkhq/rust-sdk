use super::{
    TvcProvenanceError,
    facts::{
        AttestationEvidence, BootObservation, CheckOutcome, CheckTrace, FailedCheck, ProofCheck,
    },
};
use crate::{
    EXPECTED_EPHEMERAL_PUBLIC_KEY_LENGTH, EphemeralPublicKey,
    verifier::{INVALID_ENDORSEMENT, TurnkeySigner, VerificationError},
    verify_payload_signature,
};
use turnkey_client::generated::external::data::v1::{AppProof, BootProof, SignatureScheme};

/// Domain separation for Signer endorsements of raw boot attestation documents.
pub const ENDORSEMENT_PREFIX: &[u8] = b"turnkey.boot-proof.attestation.v1\0";

/// Original app-proof payload with a verified ephemeral-key signature and boot chain.
/// The chain includes AWS attestation and its endorsement by the pinned Signer quorum key.
/// Its claims still need to match the original request and returned result.
pub(super) struct AuthenticatedPayload {
    payload: String,
}

impl AuthenticatedPayload {
    pub(super) fn into_inner(self) -> String {
        self.payload
    }
}

/// App envelope with its canonical full composite key parsed once at the boundary.
pub(super) struct ParsedAppProof {
    proof: AppProof,
    ephemeral_key: EphemeralPublicKey,
}
impl TryFrom<AppProof> for ParsedAppProof {
    type Error = TvcProvenanceError;
    fn try_from(proof: AppProof) -> Result<Self, Self::Error> {
        // Bound the hex input before decoding. EphemeralPublicKey validates both SEC1 points.
        if proof.public_key.len() != EXPECTED_EPHEMERAL_PUBLIC_KEY_LENGTH * 2 {
            return Err(TvcProvenanceError::MalformedEvidence(
                "composite key must contain two uncompressed 65-byte points".into(),
            ));
        }
        let ephemeral_key = proof
            .public_key
            .parse::<EphemeralPublicKey>()
            .map_err(|e| TvcProvenanceError::MalformedEvidence(e.to_string()))?;
        Ok(Self {
            proof,
            ephemeral_key,
        })
    }
}
impl ParsedAppProof {
    /// Requires the app proof's ephemeral key to contain two valid uncompressed P-256 public keys.
    pub(super) fn check_ephemeral_key(proof: AppProof) -> CheckOutcome<Self> {
        CheckOutcome::new(ProofCheck::EphemeralKeyFormat, Self::try_from(proof))
    }

    pub(super) fn ephemeral_key(&self) -> &EphemeralPublicKey {
        &self.ephemeral_key
    }
    pub(super) fn proof(&self) -> &AppProof {
        &self.proof
    }
}

/// Successful pinned-Signer/AWS binding. Construction is restricted to boot authentication.
pub(super) struct VerifiedBoot {
    key: EphemeralPublicKey,
}
impl VerifiedBoot {
    /// Checks the signature on the exact app-proof payload using the signing key
    /// from the verified boot proof. The full ephemeral key must also match.
    pub(super) fn check_application_signature(
        &self,
        parsed: ParsedAppProof,
    ) -> CheckOutcome<AuthenticatedPayload> {
        CheckOutcome::new(ProofCheck::ApplicationSignature, self.authenticate(parsed))
    }

    pub(super) fn key(&self) -> &EphemeralPublicKey {
        &self.key
    }

    pub(super) fn authenticate(
        &self,
        parsed: ParsedAppProof,
    ) -> Result<AuthenticatedPayload, TvcProvenanceError> {
        let proof = parsed.proof;
        if self.key != parsed.ephemeral_key || proof.scheme != SignatureScheme::EphemeralKeyP256 {
            return Err(TvcProvenanceError::EndorsementFailure);
        }
        verify_payload_signature(
            proof.proof_payload.as_bytes(),
            &proof.signature,
            self.key.0.signing_key(),
        )
        .map_err(|_| TvcProvenanceError::EndorsementFailure)?;
        Ok(AuthenticatedPayload {
            payload: proof.proof_payload,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum SignerEnvironment {
    Production,
    Preproduction,
    Development,
    #[cfg(test)]
    Synthetic,
}

impl SignerEnvironment {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Production => "production",
            Self::Preproduction => "preproduction",
            Self::Development => "development",
            #[cfg(test)]
            Self::Synthetic => "synthetic test policy",
        }
    }
}

pub(super) struct SelectedEndorsement {
    pub(super) signer: TurnkeySigner,
    pub(super) environment: SignerEnvironment,
}
impl TryFrom<&str> for SelectedEndorsement {
    type Error = TvcProvenanceError;

    fn try_from(api_url: &str) -> Result<Self, Self::Error> {
        let (signer, environment) = match api_url {
            "https://api.turnkey.com" => {
                (TurnkeySigner::production(), SignerEnvironment::Production)
            }
            "https://api.preprod.turnkey.engineering" => {
                (TurnkeySigner::preprod(), SignerEnvironment::Preproduction)
            }
            "https://api.dev.turnkey.engineering" => {
                (TurnkeySigner::dev(), SignerEnvironment::Development)
            }
            _ => return Err(TvcProvenanceError::UnsupportedEnvironment),
        };
        Ok(Self {
            signer,
            environment,
        })
    }
}

impl SelectedEndorsement {
    /// Report only checks established by the shared Signer verification.
    pub(super) fn authenticate_boot(
        &self,
        key: &EphemeralPublicKey,
        boot: BootProof,
        trace: &mut CheckTrace,
        observed: &mut BootObservation,
    ) -> Result<VerifiedBoot, FailedCheck> {
        let evidence = match self.signer.boot_proof(&boot) {
            Ok(evidence) => evidence,
            Err(error) => return trace.record(boot_failure(error)),
        };
        observed.boot = Some(super::BootEvidence::from(&evidence.parsed));
        let (enclave, attestation) = match evidence.verify_at_issuance() {
            Ok(verified) => verified,
            Err(error) => return trace.record(boot_failure(error)),
        };
        trace.record(CheckOutcome::new(ProofCheck::DocumentEndorsement, Ok(())))?;
        trace.record(CheckOutcome::new(
            ProofCheck::AwsAttestationAtIssuance,
            Ok(()),
        ))?;
        observed.attestation = Some(AttestationEvidence {
            issued_at_ms: attestation.timestamp,
            public_key: attestation.public_key.map(|value| value.into_vec()),
            manifest_commitment: attestation.user_data.map(|value| value.into_vec()),
            pcrs: attestation
                .pcrs
                .into_iter()
                .map(|(index, value)| (index, value.into_vec()))
                .collect(),
        });
        trace.record(CheckOutcome::run(ProofCheck::BootBinding, || {
            evidence
                .check_key(&enclave)
                .map_err(|_| TvcProvenanceError::EndorsementFailure)?;
            if &evidence.parsed.ephemeral_key != key {
                return Err(TvcProvenanceError::EndorsementFailure);
            }
            Ok(VerifiedBoot { key: key.clone() })
        }))
    }
}

// The QOS reason distinguishes AWS authentication from boot binding for reporting.
fn boot_failure(error: VerificationError) -> CheckOutcome<VerifiedBoot> {
    use ProofCheck::{AwsAttestationAtIssuance, BootBinding, DocumentEndorsement};
    use TvcProvenanceError::{EndorsementFailure, ProofUnavailable};
    use VerificationError::{InvalidAttestation, NoMatchingSigner, UnsupportedProof};

    let (check, cause) = match error {
        UnsupportedProof(_) => (DocumentEndorsement, ProofUnavailable),
        NoMatchingSigner | INVALID_ENDORSEMENT => (DocumentEndorsement, EndorsementFailure),
        InvalidAttestation(
            "manifest hash"
            | "nonce"
            | "live key"
            | "PCR0–3 measurements"
            | "PCR17"
            | "PCR18"
            | "missing register"
            | "unused register",
        ) => (BootBinding, EndorsementFailure),
        InvalidAttestation(_) => (AwsAttestationAtIssuance, EndorsementFailure),
        _ => (BootBinding, EndorsementFailure),
    };
    CheckOutcome::new(check, Err(cause))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tvc::{ClaimEvidence, fixture};

    #[test]
    fn claim_decode_requires_a_supported_claim_and_request_context() {
        let proofs: Vec<AppProof> = serde_json::from_str(include_str!(
            "../../tests/fixtures/tvc_request_bound_proofs.json"
        ))
        .unwrap();
        let check = |bytes| {
            CheckTrace::default()
                .record(ClaimEvidence::decode(fixture::authenticate_payload(bytes)))
        };
        assert!(matches!(
            check(proofs[0].proof_payload.clone()),
            Ok(ClaimEvidence::Operator { .. })
        ));
        assert!(matches!(
            check(proofs[2].proof_payload.clone()),
            Ok(ClaimEvidence::Quorum { .. })
        ));
        let mut missing_context: serde_json::Value =
            serde_json::from_str(&proofs[0].proof_payload).unwrap();
        missing_context
            .as_object_mut()
            .unwrap()
            .remove("requestContext");
        for payload in [
            missing_context.to_string(),
            r#"{"type":"APP_PROOF_TYPE_POLICY_OUTCOME"}"#.into(),
        ] {
            assert!(matches!(
                check(payload),
                Err(FailedCheck {
                    source: TvcProvenanceError::MalformedEvidence(_),
                    ..
                })
            ));
        }
    }
}
