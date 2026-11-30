//! CLI parsing and dispatch.

use crate::commands::{self, Run};
use crate::config::turnkey::{CONFIG_DIR, CONFIG_FILE, Config};
use crate::outcome::Outcome;
use crate::output::{ColorChoice, Ctx, ErrorMessage, MessageFormat, Shell, StdCtx};
use crate::terminal::{TerminalText, terminal_json};
use anyhow::Context;
use clap::{ArgAction, Parser, Subcommand, builder::BoolishValueParser, error::ErrorKind};
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use tracing::debug;

const LONG_ABOUT: &str = r#"CLI for building with Turnkey Verifiable Cloud.

Some commands accept multiple configuration input types.
Configuration values are resolved in this order, highest priority first:
    1. Command-line flag (e.g. --app-id)
    2. Environment variable (e.g. TVC_APP_ID)
    3. Config file value (--config-file)
    4. Built-in default

Special rules (exceptions to the order above):
    --pivot-args replaces the config file's list entirely (does not append)

    Debug-mode flags (--dangerous-deploy-debug-mode and
    --dangerous-enable-debug-mode-deployments) are opt-in only: the flag
    or its env var can turn debug mode ON, but its absence never turns OFF
    a config file that enables it. To disable debug mode, set it false in
    the config file (or omit it) and do not pass the flag.

Authentication:
    Local: run `tvc login` once; commands then read ~/.config/turnkey/.
    CI:    set TVC_ORG_ID, TVC_API_KEY_PUBLIC, and TVC_API_KEY_PRIVATE
         to authenticate without files. Env vars take precedence over local
         config files. Setting some but not all three required vars will error.

Interactive behavior:
    By default, commands may prompt when stdin is a TTY. Use --non-interactive
    or set TVC_NON_INTERACTIVE=true to disable prompts and fail fast instead.

Output format:
    --message-format human (default) prints human-readable text. Use
    --message-format json to emit machine-readable output instead: one JSON
    object per line (newline-delimited JSON), each with a "reason" field
    identifying the message, including errors. JSON mode implies
    --non-interactive, so commands never prompt and fail fast on missing input.

    Errors emit reason "command_error" (or "missing_required_input") plus a
    "code" classifying the failure, an optional numeric "httpStatus", and a
    "message" carrying the full error chain. The "code" taxonomy is:
        missing_required_input  a required value was absent (non-interactive)
        usage_error             bad flags/args (argument parsing failed)
        invalid_input           semantic validation failed in the command
        unauthorized            HTTP 401/403
        not_found               HTTP 404, or a resource that resolved to empty
        api_error               other non-success HTTP status, or a failed or
                                unexpected activity
        approval_required       the activity needs more approvals
        network_error           connect/timeout/DNS: request never reached the
                                server
        command_error           fallback for everything else
    Exit codes are unchanged: 0 success, 1 runtime error, 2 usage error."#;

/// CLI command parsing and dispatch.
#[derive(Debug, Parser)]
#[command(about = "CLI for building with Turnkey Verifiable Cloud", long_about = LONG_ABOUT)]
pub struct Cli {
    /// Disable interactive prompts and fail fast when required values are missing.
    #[arg(
        long,
        global = true,
        env = "TVC_NON_INTERACTIVE",
        action = ArgAction::SetTrue,
        value_parser = BoolishValueParser::new()
    )]
    non_interactive: bool,

    /// Format user-facing output.
    #[arg(long, global = true, value_enum, default_value_t = MessageFormat::Human)]
    message_format: MessageFormat,

    /// Control ANSI color in user-facing output.
    #[arg(long, global = true, value_enum, default_value_t = ColorChoice::Auto)]
    color: ColorChoice,

    #[command(subcommand)]
    command: Commands,
}

impl Cli {
    /// Run the CLI.
    pub async fn run() -> ExitCode {
        let args = match Cli::try_parse() {
            Ok(args) => args,
            Err(error) => return handle_parse_error(&error),
        };
        debug!(
            command = args.command.name(),
            non_interactive = args.non_interactive,
            message_format = ?args.message_format,
            color = ?args.color,
            "dispatching"
        );

        let shell = Shell::standard(args.message_format, args.color);
        let mut ctx = Ctx::new(shell, args.non_interactive);
        let result = args.command.run(&mut ctx).await;
        match result {
            Ok(outcome) => {
                // Fail open: the command itself already succeeded, so a failure
                // to deliver the outcome message should not flip the exit code.
                // Make a best-effort warning on stderr and still exit successfully.
                if let Err(emit_error) = ctx.shell().emit(&outcome) {
                    let mut stderr = std::io::stderr();
                    let _ = writeln!(
                        stderr,
                        "warning: failed to write CLI output: {}",
                        TerminalText(emit_error)
                    );
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                // Log the full cause chain (including any raw HTTP body the
                // human line collapses) before rendering, so `RUST_LOG=tvc=debug`
                // recovers it in both output modes.
                debug!(error = ?error, "command failed");

                let shell = ctx.shell();
                let emit_result = if shell.message_format().is_json() {
                    shell.emit(&ErrorMessage::from_error(&error))
                } else {
                    shell.human().error(&error)
                };
                if let Err(emit_error) = emit_result {
                    let mut stderr = std::io::stderr();
                    let _ = writeln!(
                        stderr,
                        "error: failed to write CLI error: {}",
                        TerminalText(emit_error)
                    );
                }
                ExitCode::FAILURE
            }
        }
    }
}

/// Exit code for a usage error (bad flags/args). Matches clap's default.
const USAGE_ERROR_EXIT_CODE: i32 = 2;

/// Handle a clap parse failure.
///
/// `--help`/`-h` and `--version` also surface as `Err`; those always print
/// clap's own text (never JSON). Real parse failures emit a single
/// `command_error`/`usage_error` NDJSON line on stdout when JSON was requested,
/// otherwise terminal-safe text on clap's chosen stream.
fn handle_parse_error(error: &clap::Error) -> ExitCode {
    match error.kind() {
        // Help/version output must never be JSON.
        ErrorKind::DisplayHelp
        | ErrorKind::DisplayVersion
        | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => print_parse_error(error),
        _ => {
            if args_request_json_output(std::env::args_os()) {
                // StyledStr's Display omits clap's styling. JSON escaping
                // preserves control characters in data without executing them.
                let message = error.render().to_string().trim_end().to_string();
                let error_message = ErrorMessage::usage_error(message);
                let mut stdout = std::io::stdout();

                // it shouldn't be possible for serialization to fail here.
                let msg = terminal_json(&error_message).unwrap_or_else(|e| e.to_string());

                // Best-effort: if writing fails we still exit with the usage code.
                let _ = writeln!(stdout, "{msg}");
                std::process::exit(USAGE_ERROR_EXIT_CODE)
            } else {
                print_parse_error(error)
            }
        }
    }
}

fn print_parse_error(error: &clap::Error) -> ExitCode {
    let text = TerminalText(error.render());
    if error.use_stderr() {
        let _ = write!(std::io::stderr(), "{text}");
    } else {
        let _ = write!(std::io::stdout(), "{text}");
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Preserve conversion to the process exit code's low eight bits"
    )]
    let code = error.exit_code() as u8;
    ExitCode::from(code)
}

/// Check if the command args wanted `json` output.
///
/// Matches both `--message-format json` and `--message-format=json`. This is
/// intentionally a heuristic: it recognizes raw token patterns without
/// reconstructing clap's command grammar, so flag-like positional values (for
/// example, after `--`) can produce a false positive. Emitting JSON in that
/// ambiguous case is preferable to returning non-JSON output to a consumer
/// that may have requested JSON.
fn args_request_json_output(args: impl IntoIterator<Item = OsString>) -> bool {
    const FLAG: &str = "--message-format";
    const JSON_FLAG: &str = "--message-format=json";

    let args: Vec<_> = args.into_iter().collect();

    args.iter().any(|arg| arg == JSON_FLAG)
        || args
            .windows(2)
            .any(|pair| pair[0] == FLAG && pair[1] == "json")
}

impl Commands {
    async fn run(self, ctx: &mut StdCtx) -> anyhow::Result<Outcome> {
        // Device-local certificate creation must not depend on, or create, a
        // TVC configuration file.
        let command = match self {
            Commands::Yubikey {
                command: YubikeyCommands::CreateCerts(args),
            } => return args.run(ctx).await.map(Into::into),
            command => command,
        };

        let home = std::env::var("HOME").context("HOME environment variable not set")?;
        let path = PathBuf::from(home).join(CONFIG_DIR).join(CONFIG_FILE);
        debug!(config_path = %path.display(), "loading tvc config");

        let config = if path.exists() {
            let content = tokio::fs::read_to_string(&path)
                .await
                .with_context(|| format!("failed to read config file: {}", path.display()))?;

            let config = Config::from_toml(&content)
                .with_context(|| format!("failed to parse config file: {}", path.display()))?;

            debug!(
                config_path = %path.display(),
                active_org = ?config.active_org,
                org_count = config.orgs.len(),
                "loaded tvc config"
            );

            config
        } else {
            debug!(config_path = %path.display(), "tvc config not found; using defaults");
            Config::default()
        };

        match command {
            Commands::Deploy { command } => match command {
                DeployCommands::Approve(args) => args.run(ctx, config).await.map(Into::into),
                DeployCommands::GetStatus(args) => {
                    commands::deploy::get_status::run(ctx, args, config).await
                }
                DeployCommands::ProvisioningDetails(args) => {
                    commands::deploy::provisioning_details::run(ctx, args, config).await
                }
                DeployCommands::Provision(args) => {
                    commands::deploy::provision::run(ctx, args, config).await
                }
                DeployCommands::PostShare(args) => {
                    commands::deploy::post_share::run(ctx, args, config).await
                }
                DeployCommands::Status(args) => {
                    commands::deploy::status::run(ctx, args, config).await
                }
                DeployCommands::Create(args) => {
                    commands::deploy::create::run(ctx, args, config).await
                }
                DeployCommands::Init(args) => commands::deploy::init::run(ctx, args, config).await,
                DeployCommands::DebugLogs(args) => {
                    commands::deploy::debug_logs::run(ctx, args, config).await
                }
                DeployCommands::Delete(args) => {
                    commands::deploy::delete::run(ctx, args, config).await
                }
                DeployCommands::Restore(args) => {
                    commands::deploy::restore::run(ctx, args, config).await
                }
            },
            Commands::App { command } => match command {
                AppCommands::Status(args) => commands::app::status::run(ctx, args, config).await,
                AppCommands::List(args) => commands::app::list::run(ctx, args, config).await,
                AppCommands::Create(args) => commands::app::create::run(ctx, args, config).await,
                AppCommands::Init(args) => commands::app::init::run(ctx, args, config).await,
                AppCommands::SetLiveDeploy(args) => {
                    commands::app::set_live_deploy::run(ctx, args, config).await
                }
                AppCommands::Delete(args) => commands::app::delete::run(ctx, args, config).await,
            },
            Commands::Keys { command } => match command {
                KeysCommands::BackupOperatorKey(args) => {
                    args.run(ctx, config).await.map(Into::into)
                }
                KeysCommands::RefreshYubikey(args) => args.run(ctx, config).await.map(Into::into),
                KeysCommands::CreateQuorumKey { args, command } => match command {
                    Some(CreateQuorumKeyCommands::VerifyResult(args)) => {
                        args.run(ctx, config).await
                    }
                    None => args.run(ctx, config).await,
                },
                KeysCommands::GenerateLocalQuorumKey(args) => {
                    commands::keys::generate_local_quorum_key::run(ctx, args).await
                }
                KeysCommands::InitLocalQuorumKey(args) => {
                    commands::keys::init_local_quorum_key::run(ctx, args, config).await
                }
                KeysCommands::ReEncryptLocalShare(args) => {
                    commands::keys::re_encrypt_local_share::run(ctx, args, config).await
                }
            },
            Commands::Login(args) => commands::login::run(ctx, args, config).await,
            Commands::Operator { command } => match command {
                OperatorCommands::Create { args, command } => match command {
                    Some(CreateOperatorCommands::VerifyResult(args)) => args.run(ctx, config).await,
                    None => args.run(ctx, config).await,
                },
            },
            Commands::Profile { command } => match command {
                ProfileCommands::Delete(delete_args) => {
                    commands::login::run_delete(ctx, delete_args, config).await
                }
            },
            Commands::Yubikey { command } => match command {
                YubikeyCommands::Unregister(args) => args.run(ctx, config).await.map(Into::into),
                YubikeyCommands::CreateCerts(_) => {
                    unreachable!("create-certs returned before loading the TVC configuration")
                }
            },
            Commands::Skills { command } => match command {
                SkillsCommands::Save(args) => commands::skills::save::run(args),
            },
            Commands::Version => commands::version::run(),
        }
    }
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Authenticate with Turnkey.
    Login(commands::login::Args),
    /// Manage TVC operators.
    Operator {
        #[command(subcommand)]
        command: OperatorCommands,
    },
    /// Manage saved login profiles.
    Profile {
        #[command(subcommand)]
        command: ProfileCommands,
    },
    /// Manage deployments.
    Deploy {
        #[command(subcommand)]
        command: DeployCommands,
    },
    /// Manage applications.
    App {
        #[command(subcommand)]
        command: AppCommands,
    },
    /// Manage cryptographic keys.
    Keys {
        #[command(subcommand)]
        command: KeysCommands,
    },
    /// Manage YubiKeys.
    Yubikey {
        #[command(subcommand)]
        command: YubikeyCommands,
    },
    /// Manage the agent skills bundled with the CLI.
    Skills {
        #[command(subcommand)]
        command: SkillsCommands,
    },
    /// Print the tvc CLI version.
    Version,
}

impl Commands {
    fn name(&self) -> &'static str {
        match self {
            Commands::Login(_) => "login",
            Commands::Operator { command } => match command {
                OperatorCommands::Create { command, .. } => match command {
                    Some(CreateOperatorCommands::VerifyResult(_)) => {
                        "operator create verify-result"
                    }
                    None => "operator create",
                },
            },
            Commands::Profile { command } => match command {
                ProfileCommands::Delete(_) => "profile delete",
            },
            Commands::Deploy { command } => command.name(),
            Commands::App { command } => command.name(),
            Commands::Keys { command } => command.name(),
            Commands::Yubikey { command } => command.name(),
            Commands::Skills { command } => command.name(),
            Commands::Version => "version",
        }
    }
}

#[derive(Debug, Subcommand)]
enum OperatorCommands {
    /// Create a hosted or YubiKey operator and save it to the active
    /// organization.
    #[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
    Create {
        #[command(flatten)]
        args: commands::operator::create::Args,
        #[command(subcommand)]
        command: Option<CreateOperatorCommands>,
    },
}

#[derive(Debug, Subcommand)]
enum CreateOperatorCommands {
    /// Verify the result of a saved hosted creation.
    VerifyResult(commands::operator::create::verify_result::Args),
}

#[derive(Debug, Subcommand)]
enum ProfileCommands {
    /// Permanently delete a saved login profile and its local key files.
    Delete(commands::login::DeleteArgs),
}

#[derive(Debug, Subcommand)]
enum DeployCommands {
    /// Approve a deployment manifest.
    Approve(commands::deploy::approve::Args),
    /// Get live runtime status for a deployment from the cluster.
    GetStatus(commands::deploy::get_status::Args),
    /// Get provisioning details for a deployment.
    ProvisioningDetails(commands::deploy::provisioning_details::Args),
    /// Provision one hosted quorum-key share for a deployment.
    Provision(commands::deploy::provision::Args),
    /// Post a re-encrypted quorum key share for a deployment.
    PostShare(commands::deploy::post_share::Args),
    /// Get the status of a deployment.
    Status(commands::deploy::status::Args),
    /// Create a new deployment from a config file.
    #[command(
        long_about = commands::deploy::create::LONG_ABOUT,
        after_help = commands::deploy::PORT_GUIDANCE
    )]
    Create(commands::deploy::create::Args),
    /// Generate a deployment configuration file
    #[command(long_about = commands::deploy::init::LONG_ABOUT)]
    Init(commands::deploy::init::Args),
    /// Fetch debug logs for a deployment.
    #[command(long_about = commands::deploy::debug_logs::LONG_ABOUT)]
    DebugLogs(commands::deploy::debug_logs::Args),
    /// Delete a deployment by marking it for deletion.
    Delete(commands::deploy::delete::Args),
    /// Restore a deleted deployment.
    Restore(commands::deploy::restore::Args),
}

impl DeployCommands {
    fn name(&self) -> &'static str {
        match self {
            DeployCommands::Approve(_) => "deploy approve",
            DeployCommands::GetStatus(_) => "deploy get-status",
            DeployCommands::ProvisioningDetails(_) => "deploy provisioning-details",
            DeployCommands::Provision(_) => "deploy provision",
            DeployCommands::PostShare(_) => "deploy post-share",
            DeployCommands::Status(_) => "deploy status",
            DeployCommands::Create(_) => "deploy create",
            DeployCommands::Init(_) => "deploy init",
            DeployCommands::DebugLogs(_) => "deploy debug-logs",
            DeployCommands::Delete(_) => "deploy delete",
            DeployCommands::Restore(_) => "deploy restore",
        }
    }
}

#[derive(Debug, Subcommand)]
enum AppCommands {
    /// Get live runtime status for an app from the cluster.
    Status(commands::app::status::Args),
    /// List applications.
    List(commands::app::list::Args),
    /// Create a new application from a config file.
    Create(commands::app::create::Args),
    /// Generate a template app configuration file.
    Init(commands::app::init::Args),
    /// Set the live deployment for an app.
    SetLiveDeploy(commands::app::set_live_deploy::Args),
    /// Delete an app and all of its deployments.
    Delete(commands::app::delete::Args),
}

#[derive(Debug, Subcommand)]
enum KeysCommands {
    /// Back up a local operator key by copying its key file to a chosen destination.
    BackupOperatorKey(commands::keys::backup_operator_key::Args),
    /// Refresh the registry's cached operator key for a YubiKey from the device.
    RefreshYubikey(commands::keys::refresh_yubikey::Args),
    /// Create a hosted quorum key encrypted to hosted operator keys.
    #[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
    CreateQuorumKey {
        #[command(flatten)]
        args: commands::keys::create_quorum_key::Args,
        #[command(subcommand)]
        command: Option<CreateQuorumKeyCommands>,
    },
    /// Generate and shamir-split a local quorum key, encrypting each share to an operator key.
    GenerateLocalQuorumKey(commands::keys::generate_local_quorum_key::Args),
    /// Generate a template local quorum key configuration file.
    InitLocalQuorumKey(commands::keys::init_local_quorum_key::Args),
    /// Re-encrypt a local share for enclave provisioning.
    ReEncryptLocalShare(commands::keys::re_encrypt_local_share::Args),
}

#[derive(Debug, Subcommand)]
enum CreateQuorumKeyCommands {
    /// Verify the result of a saved hosted creation.
    VerifyResult(commands::keys::create_quorum_key::verify_result::Args),
}

#[derive(Debug, Subcommand)]
enum SkillsCommands {
    /// Save the bundled agent skills to a skills directory.
    #[command(long_about = commands::skills::save::LONG_ABOUT)]
    Save(commands::skills::save::Args),
}

impl SkillsCommands {
    fn name(&self) -> &'static str {
        match self {
            SkillsCommands::Save(_) => "skills save",
        }
    }
}

#[derive(Debug, Subcommand)]
enum YubikeyCommands {
    /// Create certificates for existing keys without modifying the device.
    CreateCerts(commands::yubikey::create_certs::Args),
    /// Remove a YubiKey from the local TVC configuration without modifying it.
    Unregister(commands::yubikey::unregister::Args),
}

impl AppCommands {
    fn name(&self) -> &'static str {
        match self {
            AppCommands::Status(_) => "app status",
            AppCommands::List(_) => "app list",
            AppCommands::Create(_) => "app create",
            AppCommands::Init(_) => "app init",
            AppCommands::SetLiveDeploy(_) => "app set-live-deploy",
            AppCommands::Delete(_) => "app delete",
        }
    }
}

impl KeysCommands {
    fn name(&self) -> &'static str {
        match self {
            KeysCommands::BackupOperatorKey(_) => "keys backup-operator-key",
            KeysCommands::RefreshYubikey(_) => "keys refresh-yubikey",
            KeysCommands::CreateQuorumKey { command, .. } => match command {
                Some(CreateQuorumKeyCommands::VerifyResult(_)) => {
                    "keys create-quorum-key verify-result"
                }
                None => "keys create-quorum-key",
            },
            KeysCommands::GenerateLocalQuorumKey(_) => "keys generate-local-quorum-key",
            KeysCommands::InitLocalQuorumKey(_) => "keys init-local-quorum-key",
            KeysCommands::ReEncryptLocalShare(_) => "keys re-encrypt-local-share",
        }
    }
}

impl YubikeyCommands {
    fn name(&self) -> &'static str {
        match self {
            YubikeyCommands::CreateCerts(_) => "yubikey create-certs",
            YubikeyCommands::Unregister(_) => "yubikey unregister",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPERATION_ID: &str = "11111111-1111-4111-8111-111111111111";
    const VERIFY_RESULT: [&str; 4] = ["verify-result", OPERATION_ID, "--activity-id", "candidate"];

    fn parse_operator_create(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(
            ["tvc", "operator", "create"]
                .into_iter()
                .chain(args.iter().copied()),
        )
    }

    fn parse_quorum_key_create(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(
            ["tvc", "keys", "create-quorum-key"]
                .into_iter()
                .chain(args.iter().copied()),
        )
    }

    #[test]
    fn parses_operator_verify_result() {
        let cli = parse_operator_create(&VERIFY_RESULT).unwrap();
        assert_eq!(cli.command.name(), "operator create verify-result");
    }

    #[test]
    fn parses_quorum_key_verify_result_without_creation_arguments() {
        let cli = parse_quorum_key_create(&VERIFY_RESULT).unwrap();
        assert_eq!(cli.command.name(), "keys create-quorum-key verify-result");
    }

    #[test]
    fn operator_verify_result_requires_an_activity_id() {
        let error = parse_operator_create(&["verify-result", OPERATION_ID]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn quorum_key_verify_result_requires_an_activity_id() {
        let error = parse_quorum_key_create(&["verify-result", OPERATION_ID]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn operator_verify_result_rejects_a_path_as_operation_id() {
        let error = parse_operator_create(&[
            "verify-result",
            "../../untrusted",
            "--activity-id",
            "candidate",
        ])
        .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::ValueValidation);
    }

    #[test]
    fn quorum_key_verify_result_rejects_a_path_as_operation_id() {
        let error = parse_quorum_key_create(&[
            "verify-result",
            "../../untrusted",
            "--activity-id",
            "candidate",
        ])
        .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::ValueValidation);
    }

    #[test]
    fn operator_verify_result_conflicts_with_create_name() {
        let args = [&["--name", "test"][..], &VERIFY_RESULT].concat();
        let error = parse_operator_create(&args).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
    }

    #[test]
    fn quorum_key_verify_result_conflicts_with_create_threshold() {
        let args = [&["--threshold", "2"][..], &VERIFY_RESULT].concat();
        let error = parse_quorum_key_create(&args).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
    }

    #[test]
    fn operator_create_accepts_verbose_proofs() {
        parse_operator_create(&["--verbose-proofs"]).unwrap();
    }

    #[test]
    fn quorum_key_create_accepts_verbose_proofs() {
        parse_quorum_key_create(&[
            "--threshold",
            "2",
            "--operator-ids",
            "11111111-1111-4111-8111-111111111111,22222222-2222-4222-8222-222222222222",
            "--verbose-proofs",
        ])
        .unwrap();
    }

    #[test]
    fn operator_verify_result_accepts_verbose_proofs() {
        let args = [&VERIFY_RESULT[..], &["--verbose-proofs"]].concat();
        parse_operator_create(&args).unwrap();
    }

    #[test]
    fn quorum_key_verify_result_accepts_verbose_proofs() {
        let args = [&VERIFY_RESULT[..], &["--verbose-proofs"]].concat();
        parse_quorum_key_create(&args).unwrap();
    }

    fn argv(tokens: &[&str]) -> Vec<OsString> {
        tokens.iter().map(OsString::from).collect()
    }

    #[test]
    fn argv_human_format_is_not_json() {
        assert!(!args_request_json_output(argv(&[
            "tvc",
            "deploy",
            "status",
            "--message-format",
            "human",
        ])));
        assert!(!args_request_json_output(argv(&[
            "tvc",
            "--message-format=human",
        ])));
    }

    #[test]
    fn args_tolerable_false_positive_after_end_of_options() {
        // Documented, accepted heuristic limitation: the scan does not
        // interpret `--`, so flag-like positional values after it still count
        // as a request for JSON output.
        assert!(args_request_json_output(argv(&[
            "tvc",
            "some-command",
            "--",
            "--message-format",
            "json",
        ])));
    }

    #[test]
    fn parses_yubikey_create_certs() {
        let cli = Cli::try_parse_from(["tvc", "yubikey", "create-certs", "--serial", "01c95c1f"])
            .unwrap();

        assert!(matches!(
            cli.command,
            Commands::Yubikey {
                command: YubikeyCommands::CreateCerts(_),
            }
        ));
    }

    #[test]
    fn rejects_a_non_hex_yubikey_create_certs_serial() {
        let error = Cli::try_parse_from(["tvc", "yubikey", "create-certs", "--serial", "not-hex"])
            .unwrap_err();

        assert_eq!(error.kind(), ErrorKind::ValueValidation);
    }
}
