// Keep synchronized with the corresponding lint policy in the other TVC crate root.
// TVC has separate library and binary crates, so this attribute must appear in both.
#![deny(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "direct print macros bypass TVC's output protocol; use shell_println!, shell_print!, or shell_eprintln! for presentation output, Shell::emit for structured output, and tracing for diagnostics"
)]
#![deny(clippy::mod_module_files)]

pub(crate) mod approvals;
/// Components of CLI for building with Turnkey Verifiable Cloud.
pub mod cli;
pub mod client;
pub mod commands;
pub mod config;
pub(crate) mod errors;
pub(crate) mod local_operator_key;
pub mod logging;
pub(crate) mod manifest_review;
pub mod operator;
pub mod outcome;
pub mod output;
pub mod pair;
pub(crate) mod pending_creation;
pub mod prompts;
pub(crate) mod proofs;
pub(crate) mod provisioning;
pub mod pull_secret;
pub(crate) mod quorum_key_metadata;
pub(crate) mod terminal;
pub mod util;
pub(crate) mod yubikey;
