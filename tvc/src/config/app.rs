//! App configuration file format for `tvc app create`.

use crate::prompts;
use anyhow::Result;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::fmt::{self, Display, Formatter};
use thiserror::Error;

pub const MIN_SHARE_SET_THRESHOLD: u32 = 2;

/// App configuration loaded from JSON file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub name: String,
    pub quorum_public_key: String,
    #[serde(default = "default_enable_egress")]
    pub enable_egress: bool,
    /// Use static IPs for outbound connections. Requires egress to be enabled
    /// and is fixed at app creation.
    #[serde(default)]
    pub enable_static_egress_ips: bool,
    #[serde(default)]
    pub manifest_set_id: Option<String>,
    #[serde(default)]
    pub manifest_set_params: Option<OperatorSetParams>,
    #[serde(default)]
    pub share_set_id: Option<String>,
    #[serde(default)]
    pub share_set_params: Option<OperatorSetParams>,
    /// Whether this app permits debug-mode deployments. Must be set at app
    /// creation and cannot be changed after. Setting this true means the app's
    /// quorum key is considered permanently insecure.
    #[serde(default)]
    pub dangerous_enable_debug_mode_deployments: bool,
    /// Region the app runs in. Fixed at app creation and cannot be changed
    /// after. `ap-southeast-1` requires the organization to be enabled for it.
    #[serde(default)]
    pub region: Region,
}

/// Region a TVC app runs in, as accepted by app creation.
///
/// Closed on purpose: a region the server adds needs a new variant here
/// before the CLI can request it.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, ValueEnum)]
pub enum Region {
    /// US East (N. Virginia). The default.
    #[default]
    #[serde(rename = "us-east-1")]
    #[value(name = "us-east-1")]
    UsEast1,
    /// Asia Pacific (Singapore). Requires the organization to be enabled for it.
    #[serde(rename = "ap-southeast-1")]
    #[value(name = "ap-southeast-1")]
    ApSoutheast1,
}

impl Display for Region {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UsEast1 => "us-east-1",
            Self::ApSoutheast1 => "ap-southeast-1",
        })
    }
}

fn default_enable_egress() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperatorSetParams {
    pub name: String,
    pub threshold: u32,
    #[serde(default)]
    pub new_operators: Vec<OperatorParams>,
    #[serde(default)]
    pub existing_operator_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperatorParams {
    pub name: String,
    pub public_key: String,
}

/// Known share set public keys. This is for known share keys
/// that encrypt known operator keys. Assume the secrets are well known
pub const KNOWN_SHARE_SET_KEYS: [(&str, &str); 2] = [
    (
        "1",
        "044af8b082b9ef41a238037811a188309d8c8b00b6d49c0574538d7746d7383739e67e1107f134bc102a48301b07e7c53280decbe9c16c9fc1f19b9832018e1485048139aa5de49d9505465bcf1a879954c51ba7b258b669f4e42697088cbbca54aeb888d61e65b2602ce92ae945a0160533acc94942511f8e5b1940ed89cc8f141f",
    ),
    (
        "2",
        "04c1c4b4eb784505f167affae00e18b1521e7a0bfa3be46e6a6b43ba1f386afce48d964c885480cb197e3538fd30ebe38a07f76b6a286b37ba6d2abddbbd6c9c8304e492ca7bce95912a7b2565c8553e38cf3a4b1f858171900ed81888282db13d41e214dd6def2de2aacb1fcf92e3ae5a83e1b0ffa660fc59b9dd10e277cfd128dc",
    ),
];

/// Well known Quorum Key. This is for applications that do not need secure quorum keys
pub const KNOWN_QUORUM_KEY: &str = "04451028fc9d42cef6d8f2a3ebe17d65783c470dbc6f04663d500c12009930cf9b209e733f6ac6103cc28f07ecde2dbb55095738b828d6b7a55caf4ddf9d67f2ae047827dcd2325b8d58694c2ea14e8f1e1f8a36c84438d291ff9b1b067debdb3e2ba3822984cde8bed4de2c237bd323526da4961d368bcc63cbd2d37d00e936683e";

impl AppConfig {
    /// Generate a default template config with placeholders.
    pub fn template(operator_public_key: Option<&str>) -> Self {
        Self {
            name: "<FILL_IN_APP_NAME>".to_string(),
            quorum_public_key: KNOWN_QUORUM_KEY.to_string(),
            enable_egress: true,
            enable_static_egress_ips: false,
            manifest_set_id: None,
            manifest_set_params: Some(OperatorSetParams {
                name: "<FILL_IN_MANIFEST_SET_NAME>".to_string(),
                threshold: 1,
                new_operators: vec![OperatorParams {
                    name: "operator-1".to_string(),
                    public_key: operator_public_key
                        .unwrap_or("<FILL_IN_OPERATOR_PUBLIC_KEY>")
                        .to_string(),
                }],
                existing_operator_ids: vec![],
            }),
            share_set_id: None,
            share_set_params: None,
            dangerous_enable_debug_mode_deployments: false,
            region: Region::default(),
        }
    }

    /// Get the hardcoded share set params using known share set keys.
    pub fn share_set_params() -> OperatorSetParams {
        OperatorSetParams {
            name: "dev-known-share-set".to_string(),
            threshold: 2,
            new_operators: KNOWN_SHARE_SET_KEYS
                .iter()
                .map(|(name, key)| OperatorParams {
                    name: name.to_string(),
                    public_key: key.to_string(),
                })
                .collect(),
            existing_operator_ids: vec![],
        }
    }

    /// Walk the user through any placeholder fields and fill them in.
    /// Non-placeholder fields are preserved unchanged so partial edits work.
    ///
    /// `saved_operator_public_key` is offered as the default when prompting
    /// for a `<FILL_IN>` operator public key.
    ///
    /// # Errors
    /// Returns an error if prompting fails or a required value is blank.
    pub fn fill_interactively(&mut self, saved_operator_public_key: Option<&str>) -> Result<()> {
        if self.name.starts_with("<FILL_IN") {
            self.name = prompts::required_text("App name", None)?;
        }
        if let Some(set_params) = self.manifest_set_params.as_mut() {
            if set_params.name.starts_with("<FILL_IN") {
                set_params.name = prompts::required_text("Manifest set name", None)?;
            }
            for op in set_params.new_operators.iter_mut() {
                if op.public_key.starts_with("<FILL_IN") {
                    let prompt = format!("Operator '{}' public key", op.name);
                    op.public_key = prompts::required_text(&prompt, saved_operator_public_key)?;
                }
            }
        }
        if let Some(set_params) = self.share_set_params.as_mut() {
            if set_params.name.starts_with("<FILL_IN") {
                set_params.name = prompts::required_text("Share set name", None)?;
            }
            for op in set_params.new_operators.iter_mut() {
                if op.public_key.starts_with("<FILL_IN") {
                    let prompt = format!("Share set operator '{}' public key", op.name);
                    op.public_key = prompts::required_text(&prompt, None)?;
                }
            }
        }
        Ok(())
    }

    /// Check if config contains placeholder values.
    pub fn has_placeholders(&self) -> bool {
        self.name.starts_with("<FILL_IN")
            || self.manifest_set_params.as_ref().is_some_and(|p| {
                p.name.starts_with("<FILL_IN")
                    || p.new_operators
                        .iter()
                        .any(|o| o.public_key.starts_with("<FILL_IN"))
            })
            || self.share_set_params.as_ref().is_some_and(|p| {
                p.name.starts_with("<FILL_IN")
                    || p.new_operators
                        .iter()
                        .any(|o| o.public_key.starts_with("<FILL_IN"))
            })
    }

    /// # Errors
    /// Returns [`AppConfigValidationErrors`] with all configuration violations,
    /// including static egress IPs requested without egress enabled.
    pub fn validate(&self) -> Result<(), AppConfigValidationErrors> {
        let Self {
            name,
            quorum_public_key: _,
            enable_egress,
            enable_static_egress_ips,
            manifest_set_id,
            manifest_set_params,
            share_set_id,
            share_set_params,
            dangerous_enable_debug_mode_deployments: _,
            region: _,
        } = self;
        let mut errors = Vec::new();

        if *enable_static_egress_ips && !enable_egress {
            errors.push(AppConfigValidationError::StaticEgressRequiresEgress);
        }

        if name.starts_with("<FILL_IN") {
            errors.push(AppConfigValidationError::Placeholder {
                field: "name",
                placeholder: name.clone(),
            });
        }

        if let Some(params) = manifest_set_params {
            collect_operator_set_placeholder_errors("manifestSetParams", params, &mut errors);
        }

        if let Some(params) = share_set_params {
            collect_operator_set_placeholder_errors("shareSetParams", params, &mut errors);
        }
        // TODO: use types to make this smarter
        if manifest_set_id.is_some() && manifest_set_params.is_some() {
            errors.push(AppConfigValidationError::ConflictingFields {
                first: "manifestSetId",
                second: "manifestSetParams",
            });
        }

        if manifest_set_id.is_none() && manifest_set_params.is_none() {
            errors.push(AppConfigValidationError::MissingOneOf {
                first: "manifestSetId",
                second: "manifestSetParams",
            });
        }

        if share_set_id.is_some() && share_set_params.is_some() {
            errors.push(AppConfigValidationError::ConflictingFields {
                first: "shareSetId",
                second: "shareSetParams",
            });
        }

        // It is fine if both share set id and params are none since we support a default dev share set
        if let Some(params) = share_set_params
            && params.threshold < MIN_SHARE_SET_THRESHOLD
        {
            errors.push(AppConfigValidationError::ThresholdTooLow {
                field: "shareSetParams.threshold",
                minimum: MIN_SHARE_SET_THRESHOLD,
                actual: params.threshold,
            });
        }

        AppConfigValidationErrors::ok_or_errors(errors)
    }

    pub fn effective_share_set_params(&self) -> Option<OperatorSetParams> {
        if self.share_set_id.is_some() {
            None
        } else {
            Some(
                self.share_set_params
                    .clone()
                    .unwrap_or_else(Self::share_set_params),
            )
        }
    }
}

fn collect_operator_set_placeholder_errors(
    prefix: &'static str,
    params: &OperatorSetParams,
    errors: &mut Vec<AppConfigValidationError>,
) {
    if params.name.starts_with("<FILL_IN") {
        errors.push(AppConfigValidationError::Placeholder {
            field: if prefix == "manifestSetParams" {
                "manifestSetParams.name"
            } else {
                "shareSetParams.name"
            },
            placeholder: params.name.clone(),
        });
    }

    for (index, operator) in params.new_operators.iter().enumerate() {
        if operator.public_key.starts_with("<FILL_IN") {
            errors.push(AppConfigValidationError::OperatorPublicKeyPlaceholder {
                set: prefix,
                index,
                placeholder: operator.public_key.clone(),
            });
        }
    }
}

#[derive(Debug, Clone, Error)]
pub enum AppConfigValidationError {
    #[error("enableStaticEgressIps requires enableEgress to be true")]
    StaticEgressRequiresEgress,
    #[error("{field} contains placeholder value {placeholder}")]
    Placeholder {
        field: &'static str,
        placeholder: String,
    },
    #[error("{set}.newOperators[{index}].publicKey contains placeholder value {placeholder}")]
    OperatorPublicKeyPlaceholder {
        set: &'static str,
        index: usize,
        placeholder: String,
    },
    #[error("Cannot specify both {first} and {second}")]
    ConflictingFields {
        first: &'static str,
        second: &'static str,
    },
    #[error("Must specify either {first} or {second}")]
    MissingOneOf {
        first: &'static str,
        second: &'static str,
    },
    #[error("{field} must be >= {minimum}, got {actual}")]
    ThresholdTooLow {
        field: &'static str,
        minimum: u32,
        actual: u32,
    },
}

#[derive(Debug)]
pub struct AppConfigValidationErrors(Vec<AppConfigValidationError>);

impl AppConfigValidationErrors {
    // a bit of a hack, removes need for empty checks
    fn ok_or_errors(errors: Vec<AppConfigValidationError>) -> Result<(), Self> {
        if errors.is_empty() {
            return Ok(());
        }

        Err(Self(errors))
    }

    pub fn has_non_placeholder_error(&self) -> bool {
        self.0.iter().any(|e| !e.is_placeholder())
    }
}

impl AppConfigValidationError {
    pub fn is_placeholder(&self) -> bool {
        matches!(
            self,
            Self::Placeholder { .. } | Self::OperatorPublicKeyPlaceholder { .. }
        )
    }
}

impl Display for AppConfigValidationErrors {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s = self
            .0
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");

        Display::fmt(&s, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn valid_config_json() -> serde_json::Value {
        json!({
            "name": "test-app",
            "quorumPublicKey": KNOWN_QUORUM_KEY,
            "manifestSetParams": {
                "name": "manifest-set",
                "threshold": 1,
                "newOperators": [{
                    "name": "operator-1",
                    "publicKey": "operator-public-key"
                }]
            }
        })
    }

    #[test]
    fn validate_accepts_omitted_share_set_params() {
        let config: AppConfig = serde_json::from_value(valid_config_json()).unwrap();

        config.validate().unwrap();
        assert_eq!(config.effective_share_set_params().unwrap().threshold, 2);
    }

    #[test]
    fn validate_rejects_static_egress_without_egress() {
        let mut json = valid_config_json();
        json["enableEgress"] = json!(false);
        json["enableStaticEgressIps"] = json!(true);
        let config: AppConfig = serde_json::from_value(json).unwrap();

        assert!(config.validate().is_err());
    }

    #[test]
    fn validate_accepts_static_egress_with_egress() {
        let mut json = valid_config_json();
        json["enableStaticEgressIps"] = json!(true);
        let config: AppConfig = serde_json::from_value(json).unwrap();

        assert!(config.validate().is_ok());
    }

    #[test]
    fn validate_accepts_disabled_egress_without_static_ips() {
        let mut json = valid_config_json();
        json["enableEgress"] = json!(false);
        let config: AppConfig = serde_json::from_value(json).unwrap();

        assert!(config.validate().is_ok());
    }

    #[test]
    fn config_deserializes_enable_egress() {
        let mut json = valid_config_json();
        json["enableEgress"] = json!(false);
        let config: AppConfig = serde_json::from_value(json).unwrap();

        assert!(!config.enable_egress);
    }

    #[test]
    fn config_defaults_enable_egress_to_true() {
        let config: AppConfig = serde_json::from_value(valid_config_json()).unwrap();

        assert!(config.enable_egress);
    }

    #[test]
    fn config_deserializes_enable_static_egress_ips() {
        let config: AppConfig = serde_json::from_value(valid_config_json()).unwrap();
        assert!(!config.enable_static_egress_ips);

        for enabled in [false, true] {
            let mut json = valid_config_json();
            json["enableStaticEgressIps"] = json!(enabled);
            let config: AppConfig = serde_json::from_value(json).unwrap();

            assert_eq!(config.enable_static_egress_ips, enabled);
            assert_eq!(
                serde_json::to_value(config).unwrap()["enableStaticEgressIps"],
                json!(enabled)
            );
        }
    }

    #[test]
    fn config_rejects_non_boolean_enable_static_egress_ips() {
        let mut json = valid_config_json();
        json["enableStaticEgressIps"] = json!("true");

        let error = serde_json::from_value::<AppConfig>(json).unwrap_err();

        assert!(error.is_data());
    }

    #[test]
    fn config_deserializes_region() {
        let config: AppConfig = serde_json::from_value(valid_config_json()).unwrap();

        assert_eq!(config.region, Region::UsEast1);

        let mut json = valid_config_json();
        json["region"] = json!("ap-southeast-1");
        let config: AppConfig = serde_json::from_value(json).unwrap();

        assert_eq!(config.region, Region::ApSoutheast1);
    }

    #[test]
    fn config_rejects_unknown_region() {
        let mut json = valid_config_json();
        json["region"] = json!("eu-west-1");

        let error = serde_json::from_value::<AppConfig>(json).unwrap_err();

        assert!(error.is_data());
        let message = error.to_string();
        for expected in ["eu-west-1", "us-east-1", "ap-southeast-1"] {
            assert!(message.contains(expected), "{message}");
        }
    }

    #[test]
    fn config_rejects_non_string_region() {
        let mut json = valid_config_json();
        json["region"] = json!(1);

        let error = serde_json::from_value::<AppConfig>(json).unwrap_err();

        assert!(error.is_data());
    }

    /// The config file, the CLI flag, and the API request must all spell each
    /// region the same way.
    #[test]
    fn region_wire_names_agree() {
        for &region in Region::value_variants() {
            let name = region.to_string();
            assert_eq!(serde_json::to_value(region).unwrap(), json!(name));
            assert_eq!(Region::from_str(&name, false), Ok(region));
        }
    }

    #[test]
    fn validate_accepts_share_set_id() {
        let mut json = valid_config_json();
        json["shareSetId"] = json!("share-set-id");
        let config: AppConfig = serde_json::from_value(json).unwrap();

        config.validate().unwrap();
        assert_eq!(config.share_set_id.as_deref(), Some("share-set-id"));
        assert!(config.effective_share_set_params().is_none());
    }

    #[test]
    fn validate_rejects_share_set_id_and_params() {
        let mut json = valid_config_json();
        json["shareSetId"] = json!("share-set-id");
        json["shareSetParams"] = json!({
            "name": "custom-share-set",
            "threshold": 2,
            "newOperators": []
        });
        let config: AppConfig = serde_json::from_value(json).unwrap();

        assert!(
            config
                .validate()
                .unwrap_err()
                .to_string()
                .contains("Cannot specify both shareSetId and shareSetParams")
        );
    }

    #[test]
    fn validate_rejects_low_share_set_threshold() {
        let mut json = valid_config_json();
        json["shareSetParams"] = json!({
            "name": "custom-share-set",
            "threshold": 1,
            "newOperators": []
        });
        let config: AppConfig = serde_json::from_value(json).unwrap();

        assert!(
            config
                .validate()
                .unwrap_err()
                .to_string()
                .contains("shareSetParams.threshold must be")
        );
    }
}
