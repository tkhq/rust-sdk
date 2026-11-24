mod common;

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use tempfile::TempDir;
use turnkey_client::TurnkeyEnvironment;
use tvc::config::turnkey::{Config, OperatorKind, OperatorRecord, OrgConfig, YubiKeyRegistry};

const NON_INTERACTIVE_ENV: &str = "TVC_NON_INTERACTIVE";

fn write_login_config(
    home: &TempDir,
    api_key_path: std::path::PathBuf,
    operator_key_path: std::path::PathBuf,
) {
    let turnkey_dir = home.path().join(".config/turnkey");
    fs::create_dir_all(&turnkey_dir).unwrap();
    let config = Config {
        active_org: Some("test".to_string()),
        orgs: BTreeMap::from([(
            "test".to_string(),
            OrgConfig {
                id: "org-test".to_string(),
                api_key_path,
                api_base_url: TurnkeyEnvironment::Production.api_base_url().to_string(),
                default_operator_kind: OperatorKind::Local,
                operators: vec![OperatorRecord::local(operator_key_path)],
                extra: toml::Table::new(),
            },
        )]),
        yubikeys: YubiKeyRegistry::default(),
        last_created_app_id: HashMap::from([("test".to_string(), "app-1".to_string())]),
        last_operator_ids: HashMap::from([("test".to_string(), vec!["operator-1".to_string()])]),
        extra: toml::Table::new(),
    };
    fs::write(
        turnkey_dir.join("tvc.config.toml"),
        format!("version = 1\n{}", toml::to_string_pretty(&config).unwrap()),
    )
    .unwrap();
}

/// When `--org <alias>` points to an alias that is not present in the local
/// config, we fail fast without entering any interactive flow. Exercises the
/// `OrgPlan::Existing` branch in `execute_login`.
#[test]
fn login_errors_when_provided_org_not_found() {
    let temp = TempDir::new().unwrap();

    cargo_bin_cmd!("tvc")
        .env("HOME", temp.path())
        .arg("login")
        .arg("--org")
        .arg("does-not-exist")
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Organization 'does-not-exist' not found",
        ));
}

#[test]
fn login_help_shows_api_base_url_override() {
    cargo_bin_cmd!("tvc")
        .arg("login")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("--api-base-url"))
        .stdout(predicate::str::contains("TVC_API_BASE_URL"));
}

#[test]
fn login_delete_removes_default_registry_key_layout() {
    let temp = TempDir::new().unwrap();
    let org_dir = temp.path().join(".config/turnkey/orgs/test");
    let api_key_path = org_dir.join("api_key.json");
    let operator_key_path = org_dir.join("operator.json");
    fs::create_dir_all(&org_dir).unwrap();
    fs::write(&api_key_path, "not needed for deletion").unwrap();
    fs::write(&operator_key_path, "not needed for deletion").unwrap();
    write_login_config(&temp, api_key_path, operator_key_path);

    cargo_bin_cmd!("tvc")
        .env("HOME", temp.path())
        .env(NON_INTERACTIVE_ENV, "1")
        .arg("profile")
        .arg("delete")
        .arg("--org")
        .arg("test")
        .arg("--yes")
        .assert()
        .success()
        .stdout(predicate::str::contains("Removed key directory"));

    assert!(!org_dir.exists());
    let saved = fs::read_to_string(temp.path().join(".config/turnkey/tvc.config.toml")).unwrap();
    assert!(saved.contains("version = 1"));
    assert!(!saved.contains("org-test"));
    assert!(!saved.contains("app-1"));
    assert!(!saved.contains("operator-1"));
}

/// Deleting a yubikey-default profile removes the org but never the device:
/// the shared [[yubikeys]] registry entry survives and the output points at
/// the explicit local unregistration command.
#[test]
fn login_delete_keeps_the_yubikey_registry_entry() {
    let temp = TempDir::new().unwrap();
    common::write_yubikey_only_config(temp.path(), "test", "org-test");

    cargo_bin_cmd!("tvc")
        .env("HOME", temp.path())
        .env(NON_INTERACTIVE_ENV, "1")
        .args(["profile", "delete", "--org", "test", "--yes"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Kept the YubiKey registry entries (serials 01c95c1f)",
        ))
        .stdout(predicate::str::contains("tvc yubikey unregister"));

    let saved = fs::read_to_string(temp.path().join(".config/turnkey/tvc.config.toml")).unwrap();
    assert!(saved.contains("[[yubikeys]]"), "{saved}");
    assert!(saved.contains("serial = \"01c95c1f\""), "{saved}");
    assert!(!saved.contains("org-test"), "{saved}");
}

/// With two profiles sharing one registered serial, deleting one leaves the
/// other profile and the shared registry entry fully intact.
#[test]
fn login_delete_preserves_a_shared_yubikey_registry_entry() {
    let temp = TempDir::new().unwrap();
    common::write_yubikey_shared_config(temp.path(), &[("one", "org-1"), ("two", "org-2")]);

    cargo_bin_cmd!("tvc")
        .env("HOME", temp.path())
        .env(NON_INTERACTIVE_ENV, "1")
        .args(["profile", "delete", "--org", "one", "--yes"])
        .assert()
        .success();

    let saved = fs::read_to_string(temp.path().join(".config/turnkey/tvc.config.toml")).unwrap();
    assert!(!saved.contains("org-1"), "{saved}");
    assert!(saved.contains("org-2"), "{saved}");
    assert!(saved.contains("[[yubikeys]]"), "{saved}");
    assert!(saved.contains("serial = \"01c95c1f\""), "{saved}");
}
