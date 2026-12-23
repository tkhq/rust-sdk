# Changelog

Changes to this crate will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## [0.26.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.25.0...turnkey_client-v0.26.0) - 2026-12-23

### Added

- *(tvc)* include request IDs in JSON errors
- *(client)* add jitter to RetryConfig backoff

### Fixed

- *(proofs)* use standard conversions for QuorumPublicKey

### Other

- Merge pull request #339 from tkhq/daniil/tvc-675-rust-sdk-add-jitter-to-retryconfig-backoff

## [0.25.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.24.0...turnkey_client-v0.25.0) - 2026-12-17

### Other

- *(clippy)* enable workspace pedantic lints
- standardize ApiKeyAlgorithm
- fingerprint ml-dsa-44 stamps
- Add generic ML-DSA and TurnkeyApiKey stamp type
- Sync protos and keep ML_DSA_44 serde names

## [0.23.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.22.0...turnkey_client-v0.23.0) - 2026-12-09

### ⚠ Breaking changes

- MSRV is now 1.97.
- `export_secret` returns `Vec<Zeroizing<String>>`.
- `QuorumPublicKey` and `TurnkeyClientError::EnclaveEncrypt` use `turnkey_enclave_encrypt` 0.23 types.

### Added

- Introduce ML-KEM into `enclave_encrypt` ([#365](https://github.com/tkhq/rust-sdk/pull/365))

### Changed

- Bump qos crates to 0.17.0 and move the workspace to p256 0.14 ([#367](https://github.com/tkhq/rust-sdk/pull/367))

## [0.22.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.21.0...turnkey_client-v0.22.0) - 2026-12-07

### Other

- *(tvc)* sync protos 12.4.26

## [0.21.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.20.0...turnkey_client-v0.21.0) - 2026-12-01

### Breaking changes

- Update exhaustive matches on `TurnkeyClientError` to handle three new variants:
  `InvalidReceiptStamp`, `InvalidSubmissionActivity`, and `SubmissionFailed`.

### Added

- *(client)* support resumable TVC submission receipts
- *(client)* return request receipts for TVC creation

### Fixed

- *(client)* return the original checkpoint save error with recovery state

### Other

- *(client)* rm table tests from Rust code
- *(client)* address TVC receipt review feedback
- *(client)* cover receipt binding, retries and compatibility

## [0.20.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.19.0...turnkey_client-v0.20.0) - 2026-11-19

### Fixed

- *(client)* use standard JSON for absent proof fields

### Other

- *(client)* sync TKMS protocol definitions for TVC-572

### Changed

- **Breaking generated Rust API:** import request-bound TVC proof schema from the
  frozen producer. `AppProofPayload` gains optional `request_context`, its oneof
  gains `TvcQuorumKeyCreateProof`, and `AppProofType` gains `TvcQuorumKeyCreate`.
  Exhaustive struct literals and enum matches must be updated. The request
  context and boot endorsement accept missing and null JSON fields and
  serialize absent values as null. Release/semver treatment must account for
  these source breaks before publication.

## [0.19.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.18.0...turnkey_client-v0.19.0) - 2026-11-18

### Other

- Import secrets with enclave_encrypt_v2 only.

## [0.17.1](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.17.0...turnkey_client-v0.17.1) - 2026-10-30

### Other

- update Cargo.toml dependencies

## [0.17.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.16.0...turnkey_client-v0.17.0) - 2026-10-29

### Other

- support region
- sync release protos
- sync release protos

## [0.16.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.15.0...turnkey_client-v0.16.0) - 2026-09-17

### Other

- fix enclave size info proto and data source
- Merge pull-request #271
- add instance size as deployment option

## [0.15.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.14.0...turnkey_client-v0.15.0) - 2026-08-28

### Other

- Merge pull request #250 from tkhq/swag/client-transport
- sync protos from tkhq/mono fd98e55aa01e (make -C proto sync/rust-sdk)

## [0.14.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.13.1...turnkey_client-v0.14.0) - 2026-08-05

### Other

- Vendor a serde-capable google.protobuf.Timestamp instead of depending on pbjson-types
- Sync protos from mono and map google.protobuf.Timestamp to pbjson-types for serde support

## [0.10.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.9.0...turnkey_client-v0.10.0) - 2026-07-07

### Other

- sync new release protos

## [0.8.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.7.0...turnkey_client-v0.8.0) - 2026-06-30

### Changed

- Synced protos to update the generated client API.
- Updated the crate to Rust edition 2024.

## [0.7.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.6.2...turnkey_client-v0.7.0) - 2026-05-19

### Added

- Added generated client methods for the latest public TVC, IP allowlist, and Spark APIs.

### Changed

- Corrected `init_otp` to submit the V3 OTP activity and return the V2 OTP result type.

## [0.6.2](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.6.1...turnkey_client-v0.6.2) - 2026-04-09

### Other

- Synced protos v2025.4.0: adds validation endpoint for tvc image URLs and new fields for deployment statuses

## [0.6.1](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.6.0...turnkey_client-v0.6.1) - 2026-03-31

### Other

- Flatten and fix serialization of TokenOrClaims enum
- Sync with v2025.3.6
- Sync protos with v2026.3.5 + manually adjust result/intent types for create sub-org, create users, and create oauth providers endpoints
- Sync protos v2026.3.0
- TvcOperatorApproval.approval is a base64 field

## [0.6.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.5.0...turnkey_client-v0.6.0) - 2026-02-20

### Added

- https://github.com/tkhq/rust-sdk/pull/66: [**breaking**] Update to mono v2025.12.2, and create create a wrapper for all activity results to accommodate for app proofs.
- https://github.com/tkhq/rust-sdk/pull/84: Update to mono v2026.2.5

### Other

- https://github.com/tkhq/rust-sdk/pull/62: Use Rustls by default (remove openssl)
- https://github.com/tkhq/rust-sdk/pull/77: Support bytes as base64 in codegen
- https://github.com/tkhq/rust-sdk/pull/80: Security patch for `bytes` crate

## [0.5.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.4.0...turnkey_client-v0.5.0) - 2025-10-17

### Other

- https://github.com/tkhq/rust-sdk/pull/62: Use rustls by default, remove openssl dependency (Thank you @rplusq)
  - The existing `reqwest_native_tls` feature flag remains available for users who need native-tls.

## [0.4.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.3.0...turnkey_client-v0.4.0) - 2025-09-29

### Other

- https://github.com/tkhq/rust-sdk/pull/59: bump Rust Crypto dependencies

### Changed

- Update codegen for debug derive and sync
- Update protos and run gen script

### Remove

- Remove generated private.ump.v1.rs

## [0.3.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.2.0...turnkey_client-v0.3.0) - 2025-08-28

### Added

- https://github.com/tkhq/rust-sdk/pull/50: Sync proto folder with latest. New client functions:
  - `oauth_login`, `stamp_login`, `otp_login`: authentication methods to resolve sub-organization ID and establish a session.
  - `init_otp`, `verify_otp`: new generic OTP endpoints to init and verify an email or phone number. The result is a verification token that can be used with login endpoints above.
  - `update_user_name`, `update_user_email`, `update_user_phone_number`: user management utilities
  - `create_smart_contract_interface`, `delete_smart_contract_interface`, `get_smart_contract_interface`, `get_smart_contract_interfaces`: management of Ethereum ABI and Solana IDLs (see https://docs.turnkey.com/concepts/policies/smart-contract-interfaces#using-abis-and-idls-to-control-transaction-signing)
  - `init_fiat_on_ramp`: related to on-ramp APIs (https://docs.turnkey.com/products/embedded-wallets/features/fiat-on-ramp)
  - `get_policy_evaluations`: get evaluation traces for activities
  - `create_oauth2_credential`, `update_oauth2_credential`, `delete_oauth2_credential`, `list_oauth2_credentials`, `get_oauth2_credential`, `oauth2_authenticate`: related to the upcoming OAuth2.0 support

## [0.2.0](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.1.1...turnkey_client-v0.2.0) - 2025-08-15

### Added

- https://github.com/tkhq/rust-sdk/pull/41: add support for secp256k1 API key stamping. **Breaking**: consumers of this crate will have to import the new `Stamp` trait to use `TurnkeyClient`.

### Fixes

- https://github.com/tkhq/rust-sdk/pull/42: fix code generation for large integers so we parse from, and serialize to JSON strings. This is using `serde_with::serde_as`.

## [0.1.1](https://github.com/tkhq/rust-sdk/compare/turnkey_client-v0.0.2...turnkey_client-v0.1.1) - 2025-08-05

### Added

- https://github.com/tkhq/rust-sdk/pull/34: implement additional `reqwest` features through features, and switch to `default-tls` as a default TLS feature.
* https://github.com/tkhq/rust-sdk/pull/28: Add summary and description to generated method docs
* https://github.com/tkhq/rust-sdk/pull/27: Re-export `turnkey_api_key_stamper::TurnkeyP256ApiKey` from `turnkey_client`
- https://github.com/tkhq/rust-sdk/pull/25: Add changelogs to published crates

### Other

- https://github.com/tkhq/rust-sdk/pull/37: Release packages with `release-plz`. Going forward all SDK package versions in this repository will stay consistent with each other on each release.

## 0.0.2

Initial release of this crate.
