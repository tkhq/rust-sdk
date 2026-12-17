# Changelog

Changes to this crate will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## [0.24.1](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.24.0...turnkey_api_key_stamper-v0.24.1) - 2026-12-17

### Fixed

- *(api_key_stamper)* zeroize P-256 and secp256k1 private key buffers

### Other

- *(clippy)* enable workspace pedantic lints
- standardize ApiKeyAlgorithm
- Add generic ML-DSA and TurnkeyApiKey stamp type

## [0.23.0](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.22.0...turnkey_api_key_stamper-v0.23.0) - 2026-12-09

### ⚠ Breaking changes

- MSRV is now 1.97.

### Changed

- Bump qos crates to 0.17.0 and move the workspace to p256 0.14 ([#367](https://github.com/tkhq/rust-sdk/pull/367))

## [0.21.0](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.20.0...turnkey_api_key_stamper-v0.21.0) - 2026-12-01

### Added

- *(stamper)* randomize built-in API request stamps

### Other

- *(client)* rm table tests from Rust code
- *(client)* address TVC receipt review feedback

## [0.17.2](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.17.1...turnkey_api_key_stamper-v0.17.2) - 2026-11-09

### Other

- release v0.17.1

## [0.17.1](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.17.0...turnkey_api_key_stamper-v0.17.1) - 2026-10-30

### Other

- release v0.17.1

## [0.15.0](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.14.0...turnkey_api_key_stamper-v0.15.0) - 2026-08-28

### Other

- update Cargo.toml dependencies

## [0.8.0](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.7.0...turnkey_api_key_stamper-v0.8.0) - 2026-06-30

### Changed

- Updated the crate to Rust edition 2024.

## [0.6.0](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.5.0...turnkey_api_key_stamper-v0.6.0) - 2026-02-20

### Other

- https://github.com/tkhq/rust-sdk/pull/80: Security patch for `bytes` crate


## [0.5.0](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.4.0...turnkey_api_key_stamper-v0.5.0) - 2025-10-17

### Other

- https://github.com/tkhq/rust-sdk/pull/63/: trivial import formatting update

## [0.4.0](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.3.0...turnkey_api_key_stamper-v0.4.0) - 2025-09-29

### Other

- https://github.com/tkhq/rust-sdk/pull/59: bump Rust Crypto dependencies

## [0.2.0](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.1.1...turnkey_api_key_stamper-v0.2.0) - 2025-08-15

### Added

- https://github.com/tkhq/rust-sdk/pull/41: add support for secp256k1 API key stamping. **Breaking**: consumers of this crate will have to import the new `Stamp` trait to use API keys.

## [0.1.1](https://github.com/tkhq/rust-sdk/compare/turnkey_api_key_stamper-v0.0.2...turnkey_api_key_stamper-v0.1.1) - 2025-08-05

### Added

- https://github.com/tkhq/rust-sdk/pull/25: Add changelogs to published crates

### Other

- https://github.com/tkhq/rust-sdk/pull/37: Release packages with `release-plz`. Going forward all SDK package versions in this repository will stay consistent with each other on each release.

## turnkey_api_key_stamper-v0.0.2

Initial release of this crate.
