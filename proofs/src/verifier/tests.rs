use super::*;
use crate::tvc::fixture::{self, turnkey_signer as signer};
use VerificationError::{InvalidAttestation, NoMatchingSigner};
use qos_core::protocol::QosHash;

const QUOTE: &str = r#"{"pair":"AAA/BBB","price":"12.50"}"#;

fn at() -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(fixture::ISSUED_AT)
}

fn app() -> AppProof {
    fixture::proof(QUOTE.to_owned())
}

#[test]
fn verifies_endorsed_boot_proof() {
    let signer = signer();
    let enclave = signer.verify_boot_proof(&fixture::boot(), at()).unwrap();
    assert_eq!(enclave.provisioned_quorum_key(), Some(signer.quorum_key()));
    assert_eq!(
        enclave.enclave_key(),
        &PublicKey::from_qos_p256_bytes(&fixture::pin()).unwrap()
    );
    assert_eq!(enclave.attested_at(), at());
    assert_eq!(
        enclave.manifest_hash(),
        ManifestHash::from_hex(&hex::encode(fixture::manifest().qos_hash())).unwrap()
    );
}

#[test]
fn verifies_endorsed_app_proof() {
    let app = fixture::proof(format!(" {QUOTE}\n"));
    let signer = signer();
    let verified: SignedByEnclaveKey<TurnkeySigner, ExactBytes> = signer
        .verify_app_proof(&app, &fixture::boot(), at())
        .unwrap();
    assert_eq!(verified.payload().as_bytes(), app.proof_payload.as_bytes());
    assert_eq!(
        verified.enclave().provisioned_quorum_key(),
        Some(signer.quorum_key())
    );
}

#[test]
fn rejects_changed_payload_bytes() {
    let mut app = app();
    app.proof_payload.push(' ');
    assert_eq!(
        signer()
            .verify_app_proof(&app, &fixture::boot(), at())
            .unwrap_err(),
        NoMatchingSigner
    );
}

#[test]
fn rejects_unsupported_signature_scheme() {
    let mut app = app();
    app.scheme = SignatureScheme::Unspecified;
    assert!(matches!(
        signer().verify_app_proof(&app, &fixture::boot(), at()),
        Err(UnsupportedProof(_))
    ));
}

#[test]
fn rejects_changed_encryption_half() {
    let mut app = app();
    app.public_key = format!("{}{}", fixture::point(12), fixture::point(9));
    // A valid signature is insufficient to bind the encryption point.
    crate::verify_app_proof_signature(&app).unwrap();
    assert!(matches!(
        signer().verify_app_proof(&app, &fixture::boot(), at()),
        Err(TrustRequirementNotMet(_))
    ));
}

#[test]
fn rejects_two_matching_keys_that_disagree_with_the_attestation() {
    let mut boot = fixture::boot();
    boot.ephemeral_public_key_hex = format!("{}{}", fixture::point(12), fixture::point(9));
    let app = AppProof {
        public_key: boot.ephemeral_public_key_hex.clone(),
        ..app()
    };
    assert!(matches!(
        signer().verify_app_proof(&app, &boot, at()),
        Err(TrustRequirementNotMet(_))
    ));
}

#[test]
fn boot_only_checks_the_full_attested_key() {
    let mut boot = fixture::boot();
    boot.ephemeral_public_key_hex = format!("{}{}", fixture::point(12), fixture::point(9));
    assert!(matches!(
        signer().verify_boot_proof(&boot, at()),
        Err(TrustRequirementNotMet(_))
    ));
}

#[test]
fn rejects_noncanonical_boot_key() {
    let mut boot = fixture::boot();
    boot.ephemeral_public_key_hex.make_ascii_uppercase();
    assert!(matches!(
        signer().verify_boot_proof(&boot, at()),
        Err(MalformedInput(_))
    ));
}

#[test]
fn rejects_manifest_envelope_disagreement() {
    let mut boot = fixture::boot();
    let mut different = fixture::manifest();
    different.namespace.nonce += 1;
    boot.qos_manifest_b64 = base64::encode(borsh::to_vec(&different).unwrap());
    assert!(matches!(
        signer().verify_app_proof(&app(), &boot, at()),
        Err(TrustRequirementNotMet(_))
    ));
}

#[test]
fn accepts_matching_manifests_in_different_wire_encodings() {
    let mut boot = fixture::boot();
    boot.qos_manifest_b64 = base64::encode(serde_json::to_vec(&fixture::manifest()).unwrap());
    signer().verify_boot_proof(&boot, at()).unwrap();
}

#[test]
fn rejects_invalid_envelope_approval() {
    let mut envelope = fixture::envelope(fixture::manifest());
    envelope.manifest_set_approvals[0].signature[0] ^= 1;
    let mut boot = fixture::boot();
    boot.qos_manifest_envelope_b64 = base64::encode(borsh::to_vec(&envelope).unwrap());
    assert!(matches!(
        signer().verify_boot_proof(&boot, at()),
        Err(MalformedInput(_))
    ));
}

#[test]
fn rejects_missing_endorsement() {
    let mut boot = fixture::boot();
    boot.quorum_key_attestation_signature_hex = None;
    assert!(matches!(
        signer().verify_app_proof(&app(), &boot, at()),
        Err(UnsupportedProof(_))
    ));
}

#[test]
fn rejects_manifest_naming_another_quorum_key() {
    let mut manifest = fixture::manifest();
    manifest.namespace.quorum_key = fixture::pin().to_vec();
    let doc = fixture::attestation(&manifest);
    let boot = fixture::boot_from(manifest, &doc);
    assert!(matches!(
        signer().verify_boot_proof(&boot, at()),
        Err(TrustRequirementNotMet(_))
    ));
}

#[test]
fn rejects_manifest_without_a_quorum_key() {
    let mut manifest = fixture::manifest();
    manifest.namespace.quorum_key.clear();
    let doc = fixture::attestation(&manifest);
    let boot = fixture::boot_from(manifest, &doc);
    assert!(matches!(
        signer().verify_boot_proof(&boot, at()),
        Err(TrustRequirementNotMet(_))
    ));
}

#[test]
fn rejects_wrong_environment() {
    // Keep the synthetic CA so this fails on the environment's quorum key.
    let wrong = TurnkeySigner::with_test_root(QuorumPublicKey::production_signer(), fixture::ROOT);
    assert!(matches!(
        wrong.verify_boot_proof(&fixture::boot(), at()),
        Err(TrustRequirementNotMet(_))
    ));
}

#[test]
fn synthetic_root_is_never_selected_from_the_proof() {
    let verifier = TurnkeySigner::new(QuorumPublicKey::from_bytes(fixture::quorum_key()).unwrap());
    assert!(matches!(
        verifier.verify_boot_proof(&fixture::boot(), at()),
        Err(InvalidAttestation(_))
    ));
}

#[test]
fn rejects_noncanonical_endorsement_hex() {
    let mut boot = fixture::boot();
    boot.quorum_key_attestation_signature_hex
        .as_mut()
        .unwrap()
        .make_ascii_uppercase();
    assert!(matches!(
        signer().verify_boot_proof(&boot, at()),
        Err(MalformedInput(_))
    ));
}

#[test]
fn rejects_endorsement_without_domain_prefix() {
    let mut boot = fixture::boot();
    let document = base64::decode(&boot.aws_attestation_doc_b64).unwrap();
    boot.quorum_key_attestation_signature_hex = Some(fixture::sign_document(&document, b""));
    assert_eq!(
        signer().verify_boot_proof(&boot, at()).unwrap_err(),
        NoMatchingSigner
    );
}

#[test]
fn endorsement_covers_the_original_cose_encoding() {
    let mut boot = fixture::boot();
    let bytes = base64::decode(&boot.aws_attestation_doc_b64).unwrap();
    // Removing CBOR tag 18 leaves a valid Sign1 but changes the endorsed bytes.
    let untagged = bytes.strip_prefix(&[0xd2]).unwrap();
    boot.aws_attestation_doc_b64 = base64::encode(untagged);
    assert_eq!(
        signer().verify_boot_proof(&boot, at()).unwrap_err(),
        NoMatchingSigner
    );
    boot.quorum_key_attestation_signature_hex =
        Some(fixture::sign_document(untagged, ENDORSEMENT_PREFIX));
    signer().verify_boot_proof(&boot, at()).unwrap();
}

#[test]
fn accepts_app_proof_after_boot_certificate_expiry() {
    let later = at() + Duration::from_secs(366 * 24 * 60 * 60);
    let result = signer()
        .verify_app_proof(&app(), &fixture::boot(), later)
        .unwrap();
    assert_eq!(result.enclave().attested_at(), at());
}

#[test]
fn public_endorsement_vector_authenticates_the_prefixed_document() {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Vector {
        document_hex: String,
        message_hex: String,
        quorum_public_key_hex: String,
        signature_hex: String,
    }
    let vector: Vector = serde_json::from_str(include_str!(
        "../../tests/fixtures/boot_endorsement_v1.json"
    ))
    .unwrap();
    let key = QuorumPublicKey::from_string(vector.quorum_public_key_hex).unwrap();
    let document = hex::decode(vector.document_hex).unwrap();
    let message = [TurnkeySigner::ENDORSEMENT_MESSAGE_PREFIX, &document].concat();
    assert_eq!(hex::encode(&message), vector.message_hex);
    let raw = hex::decode(vector.signature_hex).unwrap();
    qos_p256::P256Public::from_bytes(key.as_ref())
        .unwrap()
        .verify(&message, &raw)
        .unwrap();
}

#[test]
fn verifies_a_customer_quote_against_an_exact_manifest() {
    struct Oracle(ManifestHash);
    impl HasManifestHash for Oracle {
        fn manifest_hash(&self) -> &ManifestHash {
            &self.0
        }
    }
    impl TrustedApp<ExactManifest> for Oracle {
        fn trust_policy(&self) -> TrustPolicy<Self, ExactManifest> {
            TrustPolicy::builder(self)
                .exact_manifest()
                .with_test_nitro_root(fixture::ROOT)
                .build()
        }
    }

    #[derive(Clone, serde::Serialize, serde::Deserialize)]
    struct Quote {
        pair: String,
        price: String,
    }

    let manifest = fixture::manifest();
    let pin = ManifestHash::from_hex(&hex::encode(manifest.qos_hash())).unwrap();
    let oracle = Oracle(pin);
    let document = fixture::document(&fixture::attestation(&manifest));
    let attestation = Attestation::from_nitro_document(&document).unwrap();
    let manifest = Manifest::from_bytes(&borsh::to_vec(&manifest).unwrap()).unwrap();
    let response = app();
    let payload: PayloadWithSignature<Quote> = PayloadWithSignature::from_qos_json_bytes(
        response.proof_payload.as_bytes(),
        Signature::from_p256_hex(&response.signature).unwrap(),
    )
    .unwrap();
    let verified: SignedByEnclaveKey<Oracle, Quote> = oracle
        .verifier()
        .with_attestation(&attestation)
        .with_manifest(&manifest)
        .with_payload(&payload)
        .verify(at())
        .unwrap();

    assert_eq!(verified.enclave().manifest_hash(), pin);
    assert_eq!(
        verified.enclave().provisioned_quorum_key(),
        Some(&PublicKey::from_qos_p256_bytes(&fixture::quorum_key()).unwrap())
    );
    assert_eq!(verified.payload().pair, "AAA/BBB");
    assert_eq!(verified.payload().price, "12.50");
}
