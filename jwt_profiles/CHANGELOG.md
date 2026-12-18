# Changelog

Changes to this crate will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## [0.25.0](https://github.com/tkhq/rust-sdk/compare/turnkey_jwt_profiles-v0.24.0...turnkey_jwt_profiles-v0.25.0) - 2026-12-17

### Other

- *(clippy)* enable workspace pedantic lints

## [0.23.0](https://github.com/tkhq/rust-sdk/compare/turnkey_jwt_profiles-v0.22.0...turnkey_jwt_profiles-v0.23.0) - 2026-12-09

### ⚠ Breaking changes

- MSRV is now 1.97.

### Changed

- Bump qos crates to 0.17.0 and move the workspace to p256 0.14 ([#367](https://github.com/tkhq/rust-sdk/pull/367))

## [0.21.0](https://github.com/tkhq/rust-sdk/compare/turnkey_jwt_profiles-v0.20.0...turnkey_jwt_profiles-v0.21.0) - 2026-12-02

### Other

- release v0.21.0

## [0.17.1](https://github.com/tkhq/rust-sdk/compare/turnkey_jwt_profiles-v0.16.0...turnkey_jwt_profiles-v0.17.1) - 2026-10-30

### Other

- Validate organization, user, and issuer ids as UUIDs
- Lead the profiles README with the http-authz description
- Address review: bound headers, trailers, body read errors
- Make the crate docs unconditional and move the example to the module
- Cap the body limit the axum layer accepts
- Move the digest helpers to a top-level rfc9530 module
- Address review: workspace dependencies, README, drop the verify_tokens example
- Document the memory cost of the body limit
- Address review: claims struct guidance, constants, docs
- Update the token size in the profiles README
- Address review: key type, token size cap, docs
- Address review: docs, README, changelogs, release config, checked arithmetic
- Verify iss as the top-level org and require the org claim
- Polish turnkey_jwt_verify and turnkey_jwt_profiles
- Address review: strict JSON objects, public body limit, expiry recheck
- Split http-authz verifier into turnkey_jwt_verify and turnkey_jwt_profiles
