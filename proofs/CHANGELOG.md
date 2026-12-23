# Changelog

Changes to this crate will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## [0.26.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.25.0...turnkey_proofs-v0.26.0) - 2026-12-23

### Added

- *(tvc)* include request IDs in JSON errors

### Fixed

- *(proofs)* use standard conversions for QuorumPublicKey

## [0.25.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.24.0...turnkey_proofs-v0.25.0) - 2026-12-17

### Other

- *(clippy)* enable workspace pedantic lints

## [0.23.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.22.0...turnkey_proofs-v0.23.0) - 2026-12-09

### ⚠ Breaking changes

- MSRV is now 1.97.
- `From<p256::PublicKey> for P256PublicKey` takes the p256 0.14 type.
- Re-exported `qos_nsm` items come from 0.17.
- `QuorumPublicKey` is the `turnkey_enclave_encrypt` 0.23 type.

### Changed

- Bump qos crates to 0.17.0 and move the workspace to p256 0.14 ([#367](https://github.com/tkhq/rust-sdk/pull/367))

## [0.21.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.20.0...turnkey_proofs-v0.21.0) - 2026-12-01

### Added

- *(proofs)* authenticate request-bound TVC key claims

### Other

- *(proofs)* address PR comments

## [0.20.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.19.0...turnkey_proofs-v0.20.0) - 2026-11-19

### Other

- *(client)* sync TKMS protocol definitions for TVC-572

## [0.17.2](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.17.1...turnkey_proofs-v0.17.2) - 2026-11-09

### Other

- release v0.17.1

## [0.17.1](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.17.0...turnkey_proofs-v0.17.1) - 2026-10-30

### Other

- release v0.17.1

## [0.17.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.16.0...turnkey_proofs-v0.17.0) - 2026-10-29

### Other

- update Cargo.toml dependencies

## [0.16.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.15.0...turnkey_proofs-v0.16.0) - 2026-09-17

### Fixed

- *(proofs)* return error instead of panic for missing optional fields

## [0.15.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.14.0...turnkey_proofs-v0.15.0) - 2026-08-28

### Other

- Merge pull request #243 from tkhq/zeke/proof-verification-doc-warnings
- *(proofs)* clarify verification scope of attestation and proof verification

## [0.11.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.10.0...turnkey_proofs-v0.11.0) - 2026-07-15

### Other

- update Cargo.toml dependencies

## [0.10.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.9.0...turnkey_proofs-v0.10.0) - 2026-07-07

### Other

- update Cargo.toml dependencies

## [0.8.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.7.0...turnkey_proofs-v0.8.0) - 2026-06-30

### Added

- Re-exported the QoS setup/live manifest attestation verification helpers so
  callers can explicitly verify PCR16 setup commitments or PCR17 live
  commitments.

### Changed

- Verified boot proofs now treat the manifest envelope as the authoritative
  source for the approved manifest hash and reject standalone manifests that do
  not hash to the same value.
- App/boot proof verification now validates the Nitro attestation's live
  manifest/key commitment PCR in addition to the manifest hash in `user_data`.
- Updated the crate to Rust edition 2024.

## [0.7.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.6.2...turnkey_proofs-v0.7.0) - 2026-05-19

### Changed

- Updated Turnkey crate dependencies for compatibility with the 0.7.0 release.

## [0.6.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.5.0...turnkey_proofs-v0.6.0) - 2026-02-20

### Other

- https://github.com/tkhq/rust-sdk/pull/80: Security patch for `bytes` crate

## [0.5.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.4.0...turnkey_proofs-v0.5.0) - 2025-10-17

### Other

- https://github.com/tkhq/rust-sdk/pull/60: Add app proof / boot proof verification logic to proofs crate

## [0.4.0](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.3.0...turnkey_proofs-v0.4.0) - 2025-09-29

### Other

- https://github.com/tkhq/rust-sdk/pull/59: bump Rust Crypto dependencies

## [0.1.1](https://github.com/tkhq/rust-sdk/compare/turnkey_proofs-v0.1.0...turnkey_proofs-v0.1.1) - 2025-08-05

### Added

- https://github.com/tkhq/rust-sdk/pull/25: Add changelogs to published crates

### Other

- https://github.com/tkhq/rust-sdk/pull/37: Release packages with `release-plz`. Going forward all SDK package versions in this repository will stay consistent with each other on each release.
- https://github.com/tkhq/rust-sdk/pull/30: Remove now-redundant lockfile for the proofs subcrate

## 0.1.0

Initial release of this crate.
