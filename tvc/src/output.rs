//! User-facing output primitives for TVC.

use crate::errors::{Classification, ErrorCode, binary_name, classify, hint, render_error_chain};
use crate::terminal::{TerminalText, terminal_json};
use crate::yubikey::{ConnectedYubiKeys, DeviceError};
use anstyle::{AnsiColor, Color, Style};
use anyhow::Result;
use clap::ValueEnum;
use serde::Serialize;
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io::{self, IsTerminal, Stderr, Stdout, Write};
use turnkey_client::{RequestId, TurnkeyClientError};
use turnkey_proofs::tvc::BootProofLookupError;

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum MessageFormat {
    Human,
    Json,
}

impl MessageFormat {
    pub fn is_json(self) -> bool {
        matches!(self, MessageFormat::Json)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum ColorChoice {
    Auto,
    Always,
    Never,
}

pub struct Shell<Out = Stdout, Err = Stderr> {
    stdout: Out,
    stderr: Err,
    color: ColorChoice,
    use_color: bool,
    message_format: MessageFormat,
}

impl Shell {
    pub fn standard(message_format: MessageFormat, color: ColorChoice) -> Self {
        let use_color = match color {
            ColorChoice::Auto => io::stderr().is_terminal(),
            ColorChoice::Always => true,
            ColorChoice::Never => false,
        };

        Self {
            stdout: io::stdout(),
            stderr: io::stderr(),
            color,
            use_color,
            message_format,
        }
    }
}

impl<W, W2> Shell<W, W2> {
    pub fn message_format(&self) -> MessageFormat {
        self.message_format
    }

    pub fn color(&self) -> ColorChoice {
        self.color
    }

    fn style(&self, color: AnsiColor) -> Style {
        if self.use_color {
            Style::new().bold().fg_color(Some(Color::Ansi(color)))
        } else {
            Style::new()
        }
    }
}

impl<W: Write, W2: Write> Shell<W, W2> {
    /// Emit a machine-consumable message: one JSON line in JSON mode, or its
    /// `Display` rendering in human mode.
    ///
    /// An empty rendering means the message is machine-only; human mode
    /// prints nothing (JSON mode still emits the message). Every message
    /// carries its own `reason` discriminator in its serialized form —
    /// `Outcome` via its serde tag, everything else as a field or
    /// struct-level tag.
    ///
    /// # Errors
    /// Returns an error if JSON serialization or writing the message fails.
    pub fn emit<M: Serialize + Display>(&mut self, message: &M) -> Result<()> {
        match self.message_format {
            MessageFormat::Human => {
                let text = message.to_string();

                if text.is_empty() {
                    return Ok(());
                }

                self.human().line(text)
            }
            MessageFormat::Json => {
                writeln!(self.stdout, "{}", terminal_json(message)?)?;
                Ok(())
            }
        }
    }

    /// Human-only presentation writers.
    ///
    /// Every method on the returned [`Human`] handle writes only when the
    /// message format is [`MessageFormat::Human`] and is a silent no-op
    /// otherwise, so it must never carry machine-readable output — use
    /// [`Shell::emit`] for that.
    pub fn human(&mut self) -> Human<'_, W, W2> {
        Human(self)
    }
}

/// Human-only presentation writers over a borrowed [`Shell`].
///
/// Every method here writes only in [`MessageFormat::Human`] and
/// is a silent no-op otherwise, so it is meant for
/// human-facing output (progress, prompts, spacing) — never for
/// machine-readable JSON output, which must go through [`Shell::emit`].
pub struct Human<'a, W: Write, W2: Write>(&'a mut Shell<W, W2>);

impl<W: Write, W2: Write> Human<'_, W, W2> {
    /// # Errors
    /// Returns an error if writing to standard output fails.
    pub fn line(&mut self, message: impl Display) -> Result<()> {
        if matches!(self.0.message_format, MessageFormat::Human) {
            writeln!(self.0.stdout, "{}", TerminalText(message))?;
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if writing to standard output fails.
    pub fn blank_line(&mut self) -> Result<()> {
        if matches!(self.0.message_format, MessageFormat::Human) {
            writeln!(self.0.stdout)?;
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if writing to standard error fails.
    pub fn status(&mut self, label: &str, message: impl Display) -> Result<()> {
        if matches!(self.0.message_format, MessageFormat::Human) {
            let style = self.0.style(AnsiColor::Green);
            let label = TerminalText(label);
            let message = TerminalText(message);
            writeln!(self.0.stderr, "{style}{label}{style:#}: {message}")?;
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if writing to standard error fails.
    pub fn warn(&mut self, message: impl Display) -> Result<()> {
        if matches!(self.0.message_format, MessageFormat::Human) {
            let style = self.0.style(AnsiColor::Yellow);
            let message = TerminalText(message);
            writeln!(self.0.stderr, "{style}warning{style:#}: {message}")?;
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if writing to standard error fails.
    pub fn err_line(&mut self, message: impl Display) -> Result<()> {
        if matches!(self.0.message_format, MessageFormat::Human) {
            writeln!(self.0.stderr, "{}", TerminalText(message))?;
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if writing the error or its hint to standard error fails.
    pub fn error(&mut self, error: &anyhow::Error) -> Result<()> {
        if matches!(self.0.message_format, MessageFormat::Human) {
            let style = self.0.style(AnsiColor::Red);

            // The backend's client-version rejection collapses to a terse line;
            // its raw HTTP detail rides the `debug!` log at the CLI boundary and
            // the JSON `message`. The remediation `hint:` below carries the
            // actionable text. Everything else renders the full cause chain.
            let message = match classify(error).code {
                ErrorCode::ClientVersionTooOld => format!("`{}` version too old", binary_name()),
                _ => render_error_chain(error),
            };

            writeln!(
                self.0.stderr,
                "{style}error{style:#}: {}",
                TerminalText(message)
            )?;

            if let Some(hint) = hint(error) {
                let style = self.0.style(AnsiColor::Cyan);
                writeln!(
                    self.0.stderr,
                    "{style}hint{style:#}: {}",
                    TerminalText(hint)
                )?;
            }
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if writing to or flushing standard output fails.
    pub fn print(&mut self, message: impl Display) -> Result<()> {
        if matches!(self.0.message_format, MessageFormat::Human) {
            write!(self.0.stdout, "{}", TerminalText(message))?;
            self.0.stdout.flush()?;
        }
        Ok(())
    }
}

/// Bundles the `Shell` with cross-cutting CLI flags and external effects.
pub struct Ctx<W, W2> {
    shell: Shell<W, W2>,
    non_interactive: bool,
    /// YubiKey discovery is an effect of the environment, so it lives here
    /// where a test context can script serials or failures instead of
    /// touching PC/SC.
    connected_yubikeys: Box<dyn FnMut() -> Result<ConnectedYubiKeys, DeviceError> + Send>,
}

pub type StdCtx = Ctx<Stdout, Stderr>;

impl<W: Write, W2: Write> Ctx<W, W2> {
    /// `non_interactive` is the raw `--non-interactive` flag; JSON output mode
    /// always forces non-interactive regardless of the flag, since a piped
    /// consumer can't answer prompts.
    pub fn new(shell: Shell<W, W2>, non_interactive: bool) -> Self {
        let non_interactive = non_interactive || shell.message_format().is_json();
        Self {
            shell,
            non_interactive,
            connected_yubikeys: Box::new(crate::yubikey::connected_serials),
        }
    }

    /// Replace the YubiKey discovery effect, for tests.
    #[cfg(test)]
    pub(crate) fn with_yubikey_discovery(
        mut self,
        discovery: impl FnMut() -> Result<ConnectedYubiKeys, DeviceError> + Send + 'static,
    ) -> Self {
        self.connected_yubikeys = Box::new(discovery);
        self
    }

    /// The connected YubiKeys captured by one discovery pass.
    pub(crate) fn connected_yubikeys(&mut self) -> Result<ConnectedYubiKeys, DeviceError> {
        (self.connected_yubikeys)()
    }

    pub fn shell(&mut self) -> &mut Shell<W, W2> {
        &mut self.shell
    }

    pub fn is_non_interactive(&self) -> bool {
        self.non_interactive
    }
}

/// Writes a formatted line through TVC's output shell.
///
/// This presentation output is suppressed in JSON mode. Use `Shell::emit` for
/// structured command output.
#[macro_export]
macro_rules! shell_println {
    ($ctx:expr $(,)?) => {
        $ctx.shell().human().blank_line()
    };
    ($ctx:expr, $($arg:tt)*) => {
        $ctx.shell().human().line(format_args!($($arg)*))
    };
}

/// Writes formatted text through TVC's output shell without a trailing newline.
///
/// This presentation output is suppressed in JSON mode. Use `Shell::emit` for
/// structured command output.
#[macro_export]
macro_rules! shell_print {
    ($ctx:expr, $($arg:tt)*) => {
        $ctx.shell().human().print(format_args!($($arg)*))
    };
}

/// Writes a formatted line to stderr through TVC's output shell.
///
/// This presentation output is suppressed in JSON mode. Use `Shell::emit` for
/// structured command output.
#[macro_export]
macro_rules! shell_eprintln {
    ($ctx:expr, $($arg:tt)*) => {
        $ctx.shell().human().err_line(format_args!($($arg)*))
    };
}

#[derive(Debug)]
pub struct MissingRequiredInput {
    message: String,
}

impl MissingRequiredInput {
    pub fn new(flag_hint: &str) -> Self {
        Self {
            message: format!(
                "{flag_hint} is required in non-interactive mode \
                 (set {flag_hint} or run in a TTY without --non-interactive \
                 / TVC_NON_INTERACTIVE=true)"
            ),
        }
    }
}

impl Display for MissingRequiredInput {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for MissingRequiredInput {}

#[derive(Serialize)]
pub struct ErrorMessage {
    reason: &'static str,
    code: ErrorCode,
    #[serde(rename = "httpStatus", skip_serializing_if = "Option::is_none")]
    http_status: Option<u16>,
    #[serde(rename = "requestId", skip_serializing_if = "Option::is_none")]
    request_id: Option<String>,
    message: String,
}

impl ErrorMessage {
    /// The message `reason` for every runtime error. `code` carries the finer
    /// classification so the outcome `reason` registry stays unchanged.
    const RUNTIME_REASON: &'static str = "command_error";
    const MISSING_INPUT_REASON: &'static str = "missing_required_input";

    /// Build an emitted error from an [`anyhow::Error`].
    ///
    /// The message summarizes a saved-creation failure or includes the size-capped
    /// error chain. Classification always uses the retained typed causes.
    pub fn from_error(error: &anyhow::Error) -> Self {
        // Preserve the historical special case first: missing required input
        // keeps its own dedicated `reason`.
        if error.downcast_ref::<MissingRequiredInput>().is_some() {
            return Self {
                reason: Self::MISSING_INPUT_REASON,
                code: ErrorCode::MissingRequiredInput,
                http_status: None,
                request_id: None,
                message: render_error_chain(error),
            };
        }

        let Classification { code, http_status } = classify(error);
        let request_id = error
            .chain()
            .find_map(|cause| {
                cause
                    .downcast_ref::<TurnkeyClientError>()
                    .and_then(TurnkeyClientError::request_id)
                    .or_else(|| cause.downcast_ref::<BootProofLookupError>()?.request_id())
            })
            .map(RequestId::as_str)
            .map(str::to_owned);

        Self {
            reason: Self::RUNTIME_REASON,
            code,
            http_status,
            request_id,
            message: render_error_chain(error),
        }
    }

    /// Build a `usage_error` message for a CLI argument-parsing failure.
    pub fn usage_error(message: String) -> Self {
        Self {
            reason: Self::RUNTIME_REASON,
            code: ErrorCode::UsageError,
            http_status: None,
            request_id: None,
            message,
        }
    }
}

impl Display for ErrorMessage {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

#[cfg(test)]
pub use tests::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::turnkey::YubiKeySerial;
    use serde::Serialize;
    use std::io::Empty;

    pub type TestShell = Shell<Vec<u8>, Vec<u8>>;
    pub type EmptyShell = Shell<Empty, Empty>;

    impl<W: Default, W2: Default> Default for Shell<W, W2> {
        fn default() -> Self {
            Self {
                stdout: Default::default(),
                stderr: Default::default(),
                color: ColorChoice::Never,
                use_color: false,
                message_format: MessageFormat::Human,
            }
        }
    }

    impl TestShell {
        pub fn with_json_formatter() -> Self {
            Self {
                message_format: MessageFormat::Json,
                ..Default::default()
            }
        }

        pub fn with_human_formatter() -> Self {
            Self {
                message_format: MessageFormat::Human,
                ..Default::default()
            }
        }

        pub fn into_stdout(self) -> Vec<u8> {
            self.stdout
        }

        pub fn into_stderr(self) -> Vec<u8> {
            self.stderr
        }
    }

    #[derive(Serialize)]
    struct TestMessage {
        value: &'static str,
    }

    impl Display for TestMessage {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "value: {}", self.value)
        }
    }

    #[test]
    fn shell_emit_json_writes_one_line() {
        let mut shell = TestShell::with_json_formatter();

        shell.emit(&TestMessage { value: "ok" }).unwrap();

        assert_eq!(
            shell.into_stdout(),
            concat!(r#"{"value":"ok"}"#, "\n").as_bytes()
        );
    }

    #[test]
    fn shell_emit_human_uses_display() {
        let mut shell = TestShell::with_human_formatter();

        shell.emit(&TestMessage { value: "ok" }).unwrap();

        assert_eq!(shell.into_stdout(), "value: ok\n".as_bytes());
    }

    #[test]
    fn human_status_leaves_both_streams_empty_in_json_mode() {
        let mut shell = TestShell::with_json_formatter();
        shell
            .human()
            .status("Proof verification", "passed")
            .unwrap();
        assert!(shell.stdout.is_empty());
        assert!(shell.stderr.is_empty());
    }

    #[test]
    fn every_human_writer_escapes_controls_before_adding_cli_styles() {
        let mut shell = TestShell::with_human_formatter();
        let value = "name\x1b[2J\r\u{202e}";
        let escaped = r"name\u{1b}[2J\r\u{202e}";
        shell.emit(&TestMessage { value }).unwrap();
        shell.human().line(value).unwrap();
        shell.human().print(value).unwrap();
        shell.human().err_line(value).unwrap();
        shell.human().status(value, value).unwrap();
        shell.human().warn(value).unwrap();
        shell.human().error(&anyhow!(value)).unwrap();
        assert_eq!(
            shell.stdout,
            format!("value: {escaped}\n{escaped}\n{escaped}").as_bytes()
        );
        assert_eq!(
            shell.stderr,
            format!("{escaped}\n{escaped}: {escaped}\nwarning: {escaped}\nerror: {escaped}\n")
                .as_bytes()
        );

        let mut shell = TestShell {
            use_color: true,
            ..TestShell::with_human_formatter()
        };
        shell.human().warn(value).unwrap();
        let style = Style::new()
            .bold()
            .fg_color(Some(Color::Ansi(AnsiColor::Yellow)));
        assert_eq!(
            shell.stderr,
            format!("{style}warning{style:#}: {escaped}\n").as_bytes()
        );
    }

    #[test]
    fn shell_json_keeps_control_characters_in_decoded_values() {
        let mut shell = TestShell::with_json_formatter();
        let value = "name\x1b[2J\u{9b}\u{202e}";
        shell.emit(&TestMessage { value }).unwrap();
        assert_eq!(
            shell.stdout,
            concat!(r#"{"value":"name\u001b[2J\u009b\u202e"}"#, "\n").as_bytes()
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&shell.stdout).unwrap(),
            serde_json::json!({ "value": value })
        );
    }

    #[derive(Serialize)]
    struct MachineOnlyMessage {
        value: &'static str,
    }

    impl Display for MachineOnlyMessage {
        fn fmt(&self, _: &mut Formatter<'_>) -> fmt::Result {
            Ok(())
        }
    }

    #[test]
    fn shell_emit_human_skips_empty_rendering() {
        let mut shell = TestShell::with_human_formatter();

        shell.emit(&MachineOnlyMessage { value: "ok" }).unwrap();

        let output = String::from_utf8(shell.into_stdout()).unwrap();
        assert_eq!(output, "");
    }

    #[test]
    fn shell_emit_json_still_emits_message_with_empty_rendering() {
        let mut shell = TestShell::with_json_formatter();

        shell.emit(&MachineOnlyMessage { value: "ok" }).unwrap();

        let output = String::from_utf8(shell.into_stdout()).unwrap();
        assert_eq!(output, concat!(r#"{"value":"ok"}"#, "\n"));
    }

    use anyhow::anyhow;
    use serde_json::Value;

    /// Emit `error` through a JSON `TestShell` and parse the single NDJSON line.
    fn emit_error_json(error: &anyhow::Error) -> Value {
        let mut shell = TestShell::with_json_formatter();
        shell.emit(&ErrorMessage::from_error(error)).unwrap();
        let line = String::from_utf8(shell.into_stdout()).unwrap();
        // Exactly one NDJSON object, newline-terminated.
        assert_eq!(line.matches('\n').count(), 1, "expected one NDJSON line");
        serde_json::from_str(line.trim_end()).expect("emitted line should be valid JSON")
    }

    // The `code` taxonomy and its classification are owned and unit-tested in
    // `crate::errors`. The tests below only assert the consumer wiring: that
    // `ErrorMessage::from_error` renders the full chain, serializes
    // `code`/`httpStatus` correctly, and preserves the `missing_required_input`
    // reason override.

    #[test]
    fn missing_required_input_keeps_its_reason_and_code() {
        let error = anyhow::Error::new(MissingRequiredInput::new("--app-id"))
            .context("resolving required inputs");
        let json = emit_error_json(&error);

        assert_eq!(json["reason"], "missing_required_input");
        assert_eq!(json["code"], "missing_required_input");
        assert!(json.get("httpStatus").is_none());
        let message = json["message"].as_str().unwrap();
        assert!(message.contains("resolving required inputs"));
        assert!(message.contains("--app-id is required in non-interactive mode"));
    }

    #[test]
    fn unrecognized_error_falls_back_to_command_error() {
        let error = anyhow!("some other failure").context("while doing a thing");
        let json = emit_error_json(&error);
        assert_eq!(json["reason"], "command_error");
        assert_eq!(json["code"], "command_error");
        assert!(json.get("httpStatus").is_none());
    }

    #[test]
    fn message_renders_full_anyhow_chain() {
        // Two context layers stacked on a base error — all three must appear,
        // proving `{:#}` (alternate) rendering rather than only the top layer.
        let error = anyhow!("base failure")
            .context("middle context")
            .context("top context");
        let json = emit_error_json(&error);
        let message = json["message"].as_str().unwrap();
        assert!(message.contains("top context"));
        assert!(message.contains("middle context"));
        assert!(message.contains("base failure"));
    }

    #[test]
    fn ctx_reflects_explicit_non_interactive_flag() {
        let ctx = Ctx::new(TestShell::with_human_formatter(), true);

        assert!(ctx.is_non_interactive());
    }

    #[test]
    fn ctx_forces_non_interactive_in_json_mode_regardless_of_flag() {
        let ctx = Ctx::new(TestShell::with_json_formatter(), false);

        assert!(ctx.is_non_interactive());
    }

    #[test]
    fn ctx_is_interactive_when_flag_unset_and_format_is_human() {
        let ctx = Ctx::new(TestShell::with_human_formatter(), false);

        assert!(!ctx.is_non_interactive());
    }

    #[test]
    fn ctx_yubikey_discovery_can_be_scripted() {
        let serial = YubiKeySerial::from(0x01c9_5c1f);
        let mut ctx = Ctx::new(TestShell::with_human_formatter(), false)
            .with_yubikey_discovery(move || Ok(ConnectedYubiKeys::from(vec![serial])));

        assert_eq!(
            ctx.connected_yubikeys().unwrap(),
            ConnectedYubiKeys::from(vec![serial])
        );
    }
}
