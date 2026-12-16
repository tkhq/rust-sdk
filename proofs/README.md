# `turnkey_proofs`

This crate contains utilities to parse and verify Turnkey secure enclave proofs. To learn more about Turnkey verification, check out our [Turnkey Verified docs](https://docs.turnkey.com/security/turnkey-verified). As outlined in that doc, there are two types of proofs:
* App proofs, signing structured data with enclave ephemeral keys.
* Boot proofs, which are proofs that a given enclave was provisioned correctly. Boot proofs reference via their `public_key` field the enclave ephemeral key. This links App and Boot proofs together.

## Verify your own TVC app

`turnkey_proofs::verifier` exposes the QOS verifier. This price oracle
signs canonical QOS JSON with its enclave's live key. Obtain the trusted
manifest hash independently of the response.

Pin only a manifest whose measured code commits the live key and manifest
hash to PCR17, commits the manifest hash to PCR18 and locks the PCR bank
before starting the app. It must release the live key only upon provisioning.
The verifier cannot check these properties of the code.

Both enclave chains check the AWS certificate chain at signed issuance.
The boot must be no later than `at`. There is no maximum age.
All 32 PCRs must be present. PCR0–3 must match the manifest and PCR0–2
must each be nonzero. PCR5–15 and PCR19–31 must be zero. PCR4 (host)
and PCR16 (setup key) have no expected value in a live proof.

```rust
use std::time::SystemTime;
use serde::{Deserialize, Serialize};
use turnkey_proofs::verifier::{
    Attestation, ExactManifest, HasManifestHash, Manifest, ManifestHash,
    PayloadWithSignature, Signature, SignedByEnclaveKey, TrustPolicy,
    TrustedApp, VerificationError,
};

struct Oracle(ManifestHash);

impl HasManifestHash for Oracle {
    fn manifest_hash(&self) -> &ManifestHash { &self.0 }
}

impl TrustedApp<ExactManifest> for Oracle {
    fn trust_policy(&self) -> TrustPolicy<Self, ExactManifest> {
        TrustPolicy::builder(self).exact_manifest().build()
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Quote {
    pair: String,
    price: String,
}

fn verify_quote(
    trusted_hash_hex: &str,
    document: &[u8],
    manifest_bytes: &[u8],
    quote_json: &[u8],
    signature_hex: &str,
    at: SystemTime,
) -> Result<SignedByEnclaveKey<Oracle, Quote>, VerificationError> {
    let pin: ManifestHash = ManifestHash::from_hex(trusted_hash_hex)?;
    let oracle: Oracle = Oracle(pin);
    let attestation: Attestation = Attestation::from_nitro_document(document)?;
    let manifest: Manifest = Manifest::from_bytes(manifest_bytes)?;
    let signature: Signature = Signature::from_p256_hex(signature_hex)?;
    let payload: PayloadWithSignature<Quote> =
        PayloadWithSignature::from_qos_json_bytes(quote_json, signature)?;
    oracle.verifier()
        .with_attestation(&attestation)
        .with_manifest(&manifest)
        .with_payload(&payload)
        .verify(at)
}
```

On success, `payload()` returns the authenticated quote and `enclave()`
identifies the boot. Check the pair, price and freshness separately.
The attestation time does not date the quote.

## Verify a Turnkey Signer proof

Select `TurnkeySigner::production()`, `preprod()` or `dev()` independently
of the proof.
The manifest must name the selected quorum key, which must endorse the
original Nitro document. Both methods check the boot time as above,
manifest approvals, both manifest hashes and the full ephemeral key.
Use `verify_app_proof` directly when you have both proofs. It also verifies
the exact bytes of `proof_payload` under the enclave key.

```rust
use std::time::SystemTime;
use turnkey_client::generated::external::data::v1::{AppProof, BootProof};
use turnkey_proofs::verifier::{
    ExactBytes, SignedByEnclaveKey, TurnkeySigner, VerificationError,
    VerifiedEnclave,
};

fn verify_boot(
    boot: &BootProof,
    at: SystemTime,
) -> Result<VerifiedEnclave<TurnkeySigner>, VerificationError> {
    let signer: TurnkeySigner = TurnkeySigner::production();
    signer.verify_boot_proof(boot, at)
}

fn verify_app(
    app: &AppProof,
    boot: &BootProof,
    at: SystemTime,
) -> Result<SignedByEnclaveKey<TurnkeySigner, ExactBytes>, VerificationError> {
    let signer: TurnkeySigner = TurnkeySigner::production();
    signer.verify_app_proof(app, boot, at)
}
```

The boot timestamp does not date the app proof.
Decode the bytes from `payload().as_bytes()` and match the claims to your
request. For TVC key creation, use the request-bound acceptance
methods below. `turnkey_proofs::verify` checks proof consistency
and AWS authenticity without requiring the pinned Signer endorsement.

## Request-bound TVC acceptance

Before you use a hosted operator's public keys or a quorum public key, verify
that the Turnkey Signer produced them for the creation request you signed.
`TvcProvenance::try_from(client)` selects the pinned Signer quorum key for your
API environment. For a custom transport URL, pass `(client, api_url)` to
`try_from` with the supported API URL you intend to trust. The verifier checks
the Signer's endorsement on the AWS Nitro attestation document and verifies
the AWS certificate chain at the signed issuance time. It checks that the
attestation binds the enclave's ephemeral public key and the QOS manifest.
It then uses the ephemeral key to verify the app proofs. TVC acceptance
requires the Signer endorsement.

The [client's two creation methods](../client/README.md) take an organization
`Uuid` and a stamper that implements `UniqueStamp`. The built-in keys use fresh
randomness, and custom stampers can supply their own way to produce a fresh
signature in the supported `X-Stamp` format. The fingerprint includes that
signature, so two attempts with identical request bytes can be distinguished.
The client gives your application a `SubmissionCheckpoint` to save before
sending each signed attempt.

Once the activity completes, the verifier checks for a fingerprint that appears
in every relevant signed claim and in the checkpoint your application saved.
It also checks that the claims match your original intent and the public keys in
the response. Keep the intent and checkpoint in storage you control so that
verification can use the same evidence after a restart.

### Quorum-key creation with a second approver

1. Alice requests a quorum key with threshold `2` and two operator encryption
   keys. Her application saves the organization UUID, threshold, and operator
   keys in their submitted order. It builds a verifier with
   `TvcProvenance::try_from(client.with_app_proofs())` and calls
   `verifier.client().create_tvc_quorum_key_with_receipt(...)`. The save callback
   persists the checkpoint before the client sends the request.
2. The organization's policy requires Bob's approval, so Alice's client
   returns `Pending`. Alice's application saves the updated checkpoint with
   the activity ID. Bob approves the activity using his own credentials.
3. After approval, Alice's application reloads the checkpoint and original
   intent from local storage. It calls `resume_submission` to look up the result
   by activity ID. The ID selects the activity to fetch. The saved fingerprints
   identify the original creation attempts.
   If the activity is still pending, the application saves the returned
   checkpoint and tries the lookup again later.
4. Once the activity completes, Alice's application passes the receipt and
   a `QuorumExpectation` built from the saved intent to
   `verifier.accept_quorum(expected, receipt)`. Use the organization UUID's
   string form when building the expectation. Alice uses the quorum key only after
   verification succeeds. If creation completes immediately, it proceeds
   directly to this step with the receipt from the creation result. Both
   acceptance and rejection include the facts collected during verification.

Hosted operator creation follows the same flow with
`create_tvc_operator_with_receipt` and `TvcProvenance::accept_operator`.
The verifier checks each public key against its derivation path and requires
both signed claims to match the same creation attempt.

## Boot proofs

Boot Proof: a proof that a particular AWS Nitro Enclave booted with a particular approved manifest envelope and configuration.

A boot proof contains
- AWS attestation document, which contains PCR measurements, a certification chain that proves the document was signed by AWS's root cert, a public key which is the ephemeral key unique to this particular enclave, and `user_data` containing the approved QOS manifest hash.
- A QOS manifest and manifest envelope. The envelope is the authoritative source for the schema-aware manifest hash and approval set; the standalone manifest is checked for consistency with that envelope.

Resources on AWS Nitro Enclaves, attestations, and verifying attestations can be found at the following:

- <https://docs.aws.amazon.com/enclaves/latest/user/nitro-enclave.html>
- <https://docs.aws.amazon.com/enclaves/latest/user/set-up-attestation.html>
- <https://aws.amazon.com/blogs/compute/validating-attestation-documents-produced-by-aws-nitro-enclaves/>
- <https://docs.aws.amazon.com/enclaves/latest/user/verify-root.html>


## App Proofs

App Proof: a signature by an enclave ephemeral key to prove application-specific facts about functionality. An app proof, when combined with a boot proof, proves that your request was processed:
- by the enclave ephemeral key named in the AWS attestation document
- inside of an AWS Nitro Enclave whose attestation chain verifies to the AWS Nitro root
- with PCR measurements, including the live manifest/key commitment, that match the approved QOS manifest envelope
- with a standalone QOS manifest that is consistent with the approved manifest envelope

This is a cryptographic self-consistency and AWS enclave authenticity claim. It is not, by itself, a global proof that a manifest set is the canonical Turnkey production manifest set. Callers that need that claim must pin or independently obtain the expected manifest policy, operator set, or other Turnkey trust anchor they intend to trust.

## Usage

### Verifying App Proofs

Given an app proof, you can request the boot proof for that app proof using `get_boot_proof_for_app_proof`.

To verify a Signer app proof, use `TurnkeySigner::verify_app_proof`, described above. The deprecated `verify(appProof, bootProof)` checks only that the proofs agree with each other.
This verification goes through the following steps:
 - Verify app proof signature
 - Verify the boot proof
   - Attestation doc was signed by AWS
   - Manifest envelope approvals are internally valid
   - Standalone QOS manifest hash matches the manifest envelope hash
   - Attestation doc's `user_data` is the approved manifest envelope hash
   - Attestation PCRs match the manifest enclave PCRs and PCR17 live manifest/key commitment
 - Verify the app proof / boot proof connection - that the ephemeral keys match

### Attestation Document Verification

If you have a Turnkey organization you can request a an attestation document from Amazon, signed by a root certificate associated with AWS Nitro Attestation PKI (located in [`aws_root.pem`](./static/aws_root.pem)). This top-level certificate can be downloaded from <https://aws-nitro-enclaves.amazonaws.com/AWS_NitroEnclaves_Root-G1.zip>.

You may request a fresh attestation with the `turnkey` CLI (available [here](https://github.com/tkhq/tkcli)):
```sh
$ turnkey request --host api.turnkey.com --path /public/v1/query/get_attestation --body '{ "organizationId": "<your organization ID>", "enclaveType": "signer" }' --organization <your organization ID>

{
   "attestationDocument": "<base64-encoded attestation document>"
}
```

This crate contains a function to parse and verify this attestation: `parse_and_verify_aws_nitro_attestation`. This returns an `AttestationDoc` containing PCR values. You can display these values like so:

```rust,no_run
use hex;
use turnkey_proofs::parse_and_verify_aws_nitro_attestation;

let attestation_document = "<base64-encoded attestation doc>".to_string();
let attestation = parse_and_verify_aws_nitro_attestation(attestation_document, None)
   .expect("cannot parse and verify attestation document");

// Display PCR values
println!("PCR0: {}", hex::encode(attestation.pcrs.get(&0).unwrap()));
println!("PCR1: {}", hex::encode(attestation.pcrs.get(&1).unwrap()));
println!("PCR2: {}", hex::encode(attestation.pcrs.get(&2).unwrap()));
println!("PCR3: {}", hex::encode(attestation.pcrs.get(&3).unwrap()));
println!("PCR16: {}", hex::encode(attestation.pcrs.get(&16).unwrap()));
println!("PCR17: {}", hex::encode(attestation.pcrs.get(&17).unwrap()));

// Display user data and public key fields
println!("user_data: {}", hex::encode(attestation.user_data.unwrap()));
println!(
   "public_key: {}",
   hex::encode(attestation.public_key.unwrap())
);
```

For full QoS manifest verification of a parsed attestation document, use the
phase-specific helpers re-exported from QoS:
`verify_attestation_doc_against_manifest_live` checks the live/app
manifest/key commitment in PCR17 and is almost always the right choice for
application proof verification. `verify_attestation_doc_against_manifest_setup`
checks the setup/boot manifest/key commitment in PCR16 for provisioning and
bootstrap flows.

Head over to the [QuorumOS](https://github.com/tkhq/qos) repository if you're looking to reproduce these PCR values independently.
