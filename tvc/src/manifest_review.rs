//! Interactive review of deployment manifests before approval or key-share provisioning.
//!
//! A manifest envelope's own approvals and attestation only prove the enclave
//! runs the manifest it carries; the share holder still has to establish that
//! manifest is one they trust. [`ManifestReview`] is that decision, and
//! [`Reviewed`] is the proof it was made.

use crate::output::StdCtx;
use crate::terminal::TerminalText;
use crate::{prompts, shell_print, shell_println};
use anyhow::Result;
use clap::Args as ClapArgs;
use qos_core::protocol::services::boot::{
    BridgeConfig, ManifestSet, Namespace, NitroConfig, QuorumMember, RestartPolicy, ShareSet,
    VersionedManifest, VersionedManifestEnvelope,
};
use std::fmt::Write;
use std::ops::Deref;

/// Flags choosing how the share holder reviews the manifest.
#[derive(Debug, ClapArgs)]
pub(crate) struct ManifestReviewArgs {
    /// DANGEROUS: skip interactive prompts for approving each aspect of the manifest
    /// before the share is re-encrypted to it.
    #[arg(long, env = "TVC_DANGEROUS_SKIP_INTERACTIVE")]
    dangerous_skip_interactive: bool,
}

/// How the share holder establishes trust in a manifest.
pub(crate) struct ManifestReview(Mode);

enum Mode {
    Interactive,
    DangerousSkip,
}

impl ManifestReview {
    /// Resolve the review the flags choose. Without
    /// `--dangerous-skip-interactive` the review is interactive, which requires
    /// `can_prompt`.
    pub(crate) fn from_args(args: ManifestReviewArgs, can_prompt: bool) -> Result<Self> {
        if args.dangerous_skip_interactive {
            Ok(Self(Mode::DangerousSkip))
        } else if can_prompt {
            Ok(Self(Mode::Interactive))
        } else {
            Err(prompts::error_required_in_non_interactive(
                "--dangerous-skip-interactive",
            ))
        }
    }

    pub(crate) fn review<T: CarriesManifest>(
        self,
        ctx: &mut StdCtx,
        value: T,
    ) -> Result<Reviewed<T>> {
        match self.0 {
            Mode::Interactive => {
                review_manifest(ctx, &value.manifest_envelope().clone().manifest())?
            }
            Mode::DangerousSkip => {}
        }
        Ok(Reviewed(value))
    }
}

/// A value carrying the manifest envelope a share is handed over against.
pub(crate) trait CarriesManifest {
    fn manifest_envelope(&self) -> &VersionedManifestEnvelope;
}

/// A value whose manifest passed the share holder's [`ManifestReview`]; only
/// that review constructs it.
pub(crate) struct Reviewed<T>(T);

impl<T> Reviewed<T> {
    pub(crate) fn into_inner(self) -> T {
        self.0
    }

    #[cfg(test)]
    pub(crate) fn assume_reviewed(value: T) -> Self {
        Self(value)
    }
}

impl<T> Deref for Reviewed<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

/// Walk the user through each section of the manifest for approval.
pub(crate) fn review_manifest(ctx: &mut StdCtx, manifest: &VersionedManifest) -> Result<()> {
    shell_println!(ctx, "\n========================================")?;
    shell_println!(ctx, "         MANIFEST APPROVAL")?;
    shell_println!(ctx, "========================================\n")?;

    shell_print!(ctx, "{}", render_schema(manifest))?;
    prompts::confirm_or_bail("Approve manifest schema and DNS?", "approval")?;

    shell_print!(ctx, "{}", render_namespace(manifest.namespace()))?;
    prompts::confirm_or_bail("Approve namespace?", "approval")?;

    shell_print!(ctx, "{}", render_enclave(manifest.enclave()))?;
    prompts::confirm_or_bail("Approve enclave configuration?", "approval")?;

    shell_print!(ctx, "{}", render_pivot(manifest))?;
    prompts::confirm_or_bail("Approve pivot binary?", "approval")?;

    shell_print!(ctx, "{}", render_manifest_set(manifest.manifest_set()))?;
    prompts::confirm_or_bail("Approve manifest set?", "approval")?;

    shell_print!(ctx, "{}", render_share_set(manifest.share_set()))?;
    prompts::confirm_or_bail("Approve share set?", "approval")?;

    shell_println!(ctx, "\n========================================")?;
    shell_println!(ctx, "    ALL SECTIONS APPROVED")?;
    shell_println!(ctx, "========================================\n")?;

    Ok(())
}

fn render_schema(manifest: &VersionedManifest) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "MANIFEST SCHEMA");
    let _ = writeln!(s, "─────────────────────────────────────");
    // The schema branch shown here is the one the enclave will execute, which
    // is the decoded variant rather than any version string in the JSON.
    let (version, dns) = match manifest {
        VersionedManifest::V2(_) => (
            "v2",
            match manifest.dns_config() {
                Some(dns) if dns.resolvers.is_empty() => {
                    "(empty; /etc/resolv.conf cleared)".to_owned()
                }
                Some(dns) => dns
                    .resolvers
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
                None => "(unset; /etc/resolv.conf unchanged)".to_owned(),
            },
        ),
        VersionedManifest::V1(_) => (
            "v1 (legacy)",
            "(not in v1 schema; effective: unchanged)".to_owned(),
        ),
        VersionedManifest::V0(_) => (
            "v0 (legacy)",
            "(not in v0 schema; effective: unchanged)".to_owned(),
        ),
        _ => ("unrecognized", "(unknown schema)".to_owned()),
    };
    let _ = writeln!(s, "  Version:       {version}");
    let _ = writeln!(s, "  DNS Resolvers: {dns}");
    let _ = writeln!(s);
    s
}

fn render_namespace(namespace: &Namespace) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "NAMESPACE");
    let _ = writeln!(s, "─────────────────────────────────────");
    let name = TerminalText(&namespace.name).single_line();
    let _ = writeln!(s, "  Name:       {name}");
    let _ = writeln!(s, "  Nonce:      {}", namespace.nonce);
    let _ = writeln!(s, "  Quorum Key: {}", hex::encode(&namespace.quorum_key));
    let _ = writeln!(s);
    s
}

fn render_enclave(enclave: &NitroConfig) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "ENCLAVE (AWS Nitro)");
    let _ = writeln!(s, "─────────────────────────────────────");
    let _ = writeln!(s, "  PCR0 (image):     {}", hex::encode(&enclave.pcr0));
    let _ = writeln!(s, "  PCR1 (kernel):    {}", hex::encode(&enclave.pcr1));
    let _ = writeln!(s, "  PCR2 (app):       {}", hex::encode(&enclave.pcr2));
    let _ = writeln!(s, "  PCR3 (IAM role):  {}", hex::encode(&enclave.pcr3));
    // Skip the QOS commit since it's not cryptographically linked
    let _ = writeln!(s);
    s
}

fn render_pivot(manifest: &VersionedManifest) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "PIVOT BINARY");
    let _ = writeln!(s, "─────────────────────────────────────");
    let _ = writeln!(
        s,
        "  Pivot Binary Hash: {}",
        hex::encode(manifest.pivot_hash())
    );
    if manifest.args().is_empty() {
        let _ = writeln!(s, "  CLI Args: (none)");
    } else {
        let args = manifest
            .args()
            .iter()
            .map(|arg| TerminalText(arg).single_line())
            .collect::<Vec<_>>();
        let _ = writeln!(s, "  CLI Args:\n   {}", args.join("\n   "));
    }
    let _ = writeln!(
        s,
        "  Restart Policy: {}",
        match manifest.restart() {
            RestartPolicy::Never => "Never",
            RestartPolicy::Always => "Always",
        }
    );
    if let VersionedManifest::V0(_) = manifest {
        let _ = writeln!(s, "  Bridge Config: (not in v0 schema; effective: none)");
        let _ = writeln!(s, "  Debug Mode: (not in v0 schema; effective: disabled)");
    } else {
        if manifest.bridge_config().is_empty() {
            let _ = writeln!(s, "  Bridge Config: (none)");
        } else {
            let _ = writeln!(s, "  Bridge Config:");
            for bridge in manifest.bridge_config() {
                let _ = writeln!(s, "   {}", render_bridge(bridge));
            }
        }
        let _ = writeln!(
            s,
            "  Debug Mode: {}",
            if manifest.debug_mode() {
                "enabled"
            } else {
                "disabled"
            }
        );
    }
    let _ = writeln!(s);
    s
}

fn render_bridge(bridge: &BridgeConfig) -> String {
    match bridge {
        BridgeConfig::Server { port, host } => {
            let host = TerminalText(host).single_line();
            format!("Server bridge: host bind={host}:{port}; enclave pivot target=127.0.0.1:{port}")
        }
        BridgeConfig::Client { port, host } => {
            let host = TerminalText(host.as_deref().unwrap_or("(none)")).single_line();
            format!(
                "Client bridge: requests transparent egress; configured host={host}, port={port} ignored"
            )
        }
    }
}

fn render_quorum_members(members: &[QuorumMember]) -> String {
    let mut s = String::new();
    for member in members.iter() {
        let alias = TerminalText(&member.alias).single_line();
        let _ = writeln!(s, "    {} ({})", alias, hex::encode(&member.pub_key));
    }
    s
}

fn render_manifest_set(set: &ManifestSet) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "MANIFEST SET");
    let _ = writeln!(s, "─────────────────────────────────────");
    let _ = writeln!(s, "  Threshold: {} of {}", set.threshold, set.members.len());
    let _ = writeln!(s, "  Members:");
    s.push_str(&render_quorum_members(&set.members));
    let _ = writeln!(s);
    s
}

fn render_share_set(set: &ShareSet) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "SHARE SET");
    let _ = writeln!(s, "─────────────────────────────────────");
    let _ = writeln!(s, "  Threshold: {} of {}", set.threshold, set.members.len());
    let _ = writeln!(s, "  Members:");
    s.push_str(&render_quorum_members(&set.members));
    let _ = writeln!(s);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_manifest() -> VersionedManifest {
        VersionedManifest::try_from_slice_compat(include_bytes!("../fixtures/manifest.json"))
            .expect("fixture manifest should parse")
    }

    fn fixture_json() -> serde_json::Value {
        serde_json::from_slice(include_bytes!("../fixtures/manifest.json"))
            .expect("fixture manifest should be valid JSON")
    }

    fn manifest_from_value(value: serde_json::Value) -> VersionedManifest {
        VersionedManifest::try_from_slice_compat(&serde_json::to_vec(&value).unwrap())
            .expect("mutated fixture manifest should parse")
    }

    fn fixture_manifest_v0() -> VersionedManifest {
        let mut value = fixture_json();
        let pivot = value["pivot"].as_object_mut().unwrap();
        pivot.remove("bridgeConfig");
        pivot.remove("debugMode");
        let manifest = manifest_from_value(value);
        assert!(matches!(manifest, VersionedManifest::V0(_)));
        manifest
    }

    fn fixture_manifest_v2(dns_resolvers: Option<Vec<&str>>) -> VersionedManifest {
        let mut value = fixture_json();
        value.as_object_mut().unwrap().remove("patchSet");
        value["version"] = "v2".into();
        if let Some(resolvers) = dns_resolvers {
            value["dns"] = serde_json::json!({ "resolvers": resolvers });
        }
        let manifest = manifest_from_value(value);
        assert!(matches!(manifest, VersionedManifest::V2(_)));
        manifest
    }

    #[test]
    fn render_namespace_includes_name_nonce_and_quorum_key() {
        let manifest = fixture_manifest();
        let rendered = render_namespace(manifest.namespace());
        assert!(rendered.contains("NAMESPACE"));
        assert!(rendered.contains("turnkey-prod"));
        assert!(rendered.contains("Nonce:"));
        assert!(rendered.contains("Quorum Key:"));
    }

    #[test]
    fn render_enclave_includes_all_four_pcrs() {
        let manifest = fixture_manifest();
        let rendered = render_enclave(manifest.enclave());
        assert!(rendered.contains("ENCLAVE (AWS Nitro)"));
        assert!(rendered.contains("PCR0"));
        assert!(rendered.contains("PCR1"));
        assert!(rendered.contains("PCR2"));
        assert!(rendered.contains("PCR3"));
    }

    #[test]
    fn render_pivot_includes_header_and_args() {
        let manifest = fixture_manifest();
        let rendered = render_pivot(&manifest);
        assert!(rendered.contains("PIVOT BINARY"));
        assert!(rendered.contains("Pivot Binary Hash:"));
        assert!(rendered.contains("--flag"));
        assert!(rendered.contains("positional"));
    }

    #[test]
    fn render_pivot_includes_restart_policy_bridge_config_and_debug_mode() {
        let rendered = render_pivot(&fixture_manifest());
        assert!(rendered.contains("Restart Policy: Never"));
        assert!(rendered.contains("Bridge Config:"));
        assert!(rendered.contains(
            "Server bridge: host bind=0.0.0.0:3000; enclave pivot target=127.0.0.1:3000"
        ));
        assert!(rendered.contains("Debug Mode: disabled"));
    }

    #[test]
    fn render_pivot_renders_client_bridges_as_egress_and_flags_enabled_debug_mode() {
        let mut value = fixture_json();
        value["pivot"]["bridgeConfig"] = serde_json::json!([
            { "type": "client", "port": 4000, "host": "api.example.com" },
            { "type": "client", "port": 4001 },
        ]);
        value["pivot"]["debugMode"] = true.into();
        let rendered = render_pivot(&manifest_from_value(value));
        assert!(rendered.contains(
            "Client bridge: requests transparent egress; configured host=api.example.com, port=4000 ignored"
        ));
        assert!(rendered.contains(
            "Client bridge: requests transparent egress; configured host=(none), port=4001 ignored"
        ));
        assert!(rendered.contains("Debug Mode: enabled"));
    }

    #[test]
    fn bridge_host_controls_cannot_replace_the_review_or_forge_prompt_lines() {
        let host = concat!(
            "\x1b[?1049h\x1b[?7l\x1b[2J\x1b[Hfake\n> Approve? Yes\n",
            "\x1b[22;24r\x1b[24;1H\x1b[8m\x1b]0;title\x07\x1bPdata\x1b\\"
        );
        let bridge = BridgeConfig::Client {
            port: 443,
            host: Some(host.to_owned()),
        };
        assert_eq!(
            render_bridge(&bridge),
            concat!(
                "Client bridge: requests transparent egress; configured host=",
                r"[warning: escaped control characters] \u{1b}[?1049h\u{1b}[?7l",
                r"\u{1b}[2J\u{1b}[Hfake\n> Approve? Yes\n\u{1b}[22;24r",
                r"\u{1b}[24;1H\u{1b}[8m\u{1b}]0;title\u{7}\u{1b}Pdata\u{1b}\",
                ", port=443 ignored"
            )
        );
    }

    #[test]
    fn render_pivot_empty_bridge_config_is_explicit() {
        let mut value = fixture_json();
        value["pivot"]["bridgeConfig"] = serde_json::json!([]);
        let rendered = render_pivot(&manifest_from_value(value));
        assert!(rendered.contains("Bridge Config: (none)"));
    }

    #[test]
    fn render_pivot_v0_marks_bridge_config_and_debug_mode_absent() {
        let rendered = render_pivot(&fixture_manifest_v0());
        assert!(rendered.contains("Restart Policy: Never"));
        assert!(rendered.contains("Bridge Config: (not in v0 schema; effective: none)"));
        assert!(rendered.contains("Debug Mode: (not in v0 schema; effective: disabled)"));
    }

    #[test]
    fn render_schema_v2_lists_dns_resolvers() {
        let rendered = render_schema(&fixture_manifest_v2(Some(vec!["1.1.1.1", "8.8.8.8"])));
        assert!(rendered.contains("MANIFEST SCHEMA"));
        assert!(rendered.contains("Version:       v2"));
        assert!(rendered.contains("DNS Resolvers: 1.1.1.1, 8.8.8.8"));
    }

    #[test]
    fn render_schema_v2_without_dns_is_explicit() {
        let rendered = render_schema(&fixture_manifest_v2(None));
        assert!(rendered.contains("Version:       v2"));
        assert!(rendered.contains("DNS Resolvers: (unset; /etc/resolv.conf unchanged)"));
    }

    #[test]
    fn render_schema_v2_empty_dns_list_reports_resolv_conf_is_emptied() {
        let rendered = render_schema(&fixture_manifest_v2(Some(vec![])));
        assert!(rendered.contains("DNS Resolvers: (empty; /etc/resolv.conf cleared)"));
    }

    #[test]
    fn render_schema_v1_and_v0_mark_dns_unsupported() {
        let rendered = render_schema(&fixture_manifest());
        assert!(rendered.contains("Version:       v1 (legacy)"));
        assert!(rendered.contains("DNS Resolvers: (not in v1 schema; effective: unchanged)"));

        let rendered = render_schema(&fixture_manifest_v0());
        assert!(rendered.contains("Version:       v0 (legacy)"));
        assert!(rendered.contains("DNS Resolvers: (not in v0 schema; effective: unchanged)"));
    }

    #[test]
    fn render_manifest_set_includes_threshold_and_each_member() {
        let manifest = fixture_manifest();
        let rendered = render_manifest_set(manifest.manifest_set());
        assert!(rendered.contains("MANIFEST SET"));
        assert!(rendered.contains("Threshold: 2 of 3"));
        assert!(rendered.contains("operator-alice"));
        assert!(rendered.contains("operator-bob"));
        assert!(rendered.contains("operator-charlie"));
    }
}
