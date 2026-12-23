//! Error taxonomy and classification.
//!
//! This module is the single home for TVC's machine-readable error taxonomy:
//! the [`ErrorCode`] enum and its stable `snake_case` wire names, the typed
//! [`MissingResource`] error, and the [`classify`] logic that walks an
//! [`anyhow::Error`] chain and maps recognized causes to a [`Classification`]
//! `(code, http_status)`. It also owns [`render_error_chain`], the shared
//! human/JSON renderer that summarizes saved-creation failures, preserves other
//! source chains, and caps messages before they cross the CLI output boundary.

use crate::pending_creation::CreationFailure;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::path::Path;
use turnkey_client::{TurnkeyClientError, TurnkeyClientErrorKind};
use turnkey_proofs::tvc::TvcProvenanceError;

/// Cap on rendered error messages. Large enough for any real API error body
/// (typical Turnkey error JSON is < 1 KB); small enough that a runaway body
/// (HTML error page, proxy dump) cannot bloat a single NDJSON line.
const MAX_ERROR_MESSAGE_CHARS: usize = 8 * 1024;

/// A resource lookup that returned successfully but found nothing — e.g. an API
/// `Ok` response whose optional payload is `None`. Downcast in [`classify`] to
/// classify these as [`ErrorCode::NotFound`], alongside HTTP 404s.
#[derive(Debug, thiserror::Error)]
#[error("{resource} not found: {id}")]
pub struct MissingResource {
    resource: &'static str,
    id: String,
}

impl MissingResource {
    pub fn new(resource: &'static str, id: impl Into<String>) -> Self {
        Self {
            resource,
            id: id.into(),
        }
    }
}

/// A lookup by ID that the backend answered with HTTP 404, annotated with the
/// organization the request was scoped to. The usual cause is credentials that
/// point at a different organization than the one owning the resource, so the
/// message names the organization the caller's own credentials are scoped to
/// (never any other). The client error stays attached as the source, so
/// [`classify`] still sees the 404 and the rendered chain keeps the response
/// body.
#[derive(Debug, thiserror::Error)]
#[error("cannot find {resource} {id} in organization {organization_id}")]
pub struct NotFoundInOrganization {
    resource: &'static str,
    id: String,
    organization_id: String,
    #[source]
    source: TurnkeyClientError,
}

impl NotFoundInOrganization {
    pub fn new(
        resource: &'static str,
        id: impl Into<String>,
        organization_id: impl Into<String>,
        source: TurnkeyClientError,
    ) -> Self {
        Self {
            resource,
            id: id.into(),
            organization_id: organization_id.into(),
            source,
        }
    }
}

/// The stable, machine-readable classification of a runtime error, carried in
/// the `code` field of a `command_error` (or `missing_required_input`) message.
///
/// `code` is the taxonomy axis; the message `reason` stays stable
/// (`command_error` for all runtime errors) so the outcome registry is
/// unaffected. Serde derives each variant's stable `snake_case` wire name
/// directly from the enum.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// A required value was absent in non-interactive mode.
    MissingRequiredInput,
    /// Bad flags/args — a clap parse failure
    UsageError,
    /// Semantic validation failure in command code.
    InvalidInput,
    /// Coordinator routing metadata cannot be converted to the required types.
    MalformedResponse,
    /// Required evidence could not authenticate the returned TVC output.
    ProofVerificationFailed,
    /// HTTP 401/403.
    Unauthorized,
    /// HTTP 404, or an OK response with an empty resource.
    NotFound,
    /// Any other non-success HTTP status, or a failed/unexpected activity.
    ApiError,
    /// The backend rejected this tvc release as older than the minimum
    /// version it supports. Remediation: upgrade tvc.
    ClientVersionTooOld,
    /// An activity needs more approvals.
    ApprovalRequired,
    /// A connect, timeout, or DNS failure. Submission state is reported separately.
    NetworkError,
    /// Fallback for everything else.
    CommandError,
}

/// The result of classifying an error: its taxonomy [`ErrorCode`] and, when the
/// cause is an HTTP failure, the numeric status.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Classification {
    pub code: ErrorCode,
    pub http_status: Option<u16>,
}

impl Classification {
    fn new(code: ErrorCode, http_status: Option<u16>) -> Self {
        Self { code, http_status }
    }
}

/// Walk the cause chain and classify the first typed error we recognize.
///
/// Classification does not alter the original error or its rendered cause
/// chain. Unrecognized errors use [`ErrorCode::CommandError`] with no HTTP
/// status; callers still render the complete original chain.
pub fn classify(error: &anyhow::Error) -> Classification {
    for cause in error.chain() {
        if cause
            .downcast_ref::<crate::commands::operator::create::MalformedHostedOperatorResponse>()
            .is_some()
        {
            return Classification::new(ErrorCode::MalformedResponse, None);
        }
        if let Some(error) = cause.downcast_ref::<TvcProvenanceError>() {
            let code = match error {
                TvcProvenanceError::InvalidExpectation(_) => ErrorCode::InvalidInput,
                TvcProvenanceError::UnsupportedEnvironment
                | TvcProvenanceError::ProofUnavailable
                | TvcProvenanceError::BootProofLookup(_)
                | TvcProvenanceError::UnsupportedContext
                | TvcProvenanceError::MalformedEvidence(_)
                | TvcProvenanceError::EndorsementFailure
                | TvcProvenanceError::ReceiptMismatch
                | TvcProvenanceError::ClaimMismatch(_) => ErrorCode::ProofVerificationFailed,
            };
            return Classification::new(code, None);
        }
        if cause.downcast_ref::<MissingResource>().is_some() {
            return Classification::new(ErrorCode::NotFound, None);
        }
        if let Some(client_error) = cause.downcast_ref::<TurnkeyClientError>() {
            return classify_turnkey_client_error(client_error);
        }
    }
    Classification::new(ErrorCode::CommandError, None)
}

/// A remediation hint for recognized error causes, rendered by the human
/// output layer beneath the error line. Today only the backend's
/// client-version rejection produces one: the hint is the server's own
/// message (it names the running and minimum versions), so the reader does
/// not have to dig it out of the raw response body in the chain.
pub fn hint(error: &anyhow::Error) -> Option<String> {
    error.chain().find_map(|cause| {
        let _envelope = client_version_rejection(cause.downcast_ref::<TurnkeyClientError>()?)?;
        let name = binary_name();

        format!(
            "`{name}` is older than the minimum version the backend supports; \
             upgrade `{name}` to the latest release"
        )
        .into()
    })
}

/// The invoked binary's name for user-facing version messaging: argv[0]'s file
/// stem (so `/usr/local/bin/tvc` and `./tvc` both read as `tvc`), falling back
/// to `tvc` when argv is empty.
pub(crate) fn binary_name() -> String {
    let arg0 = std::env::args().next();

    arg0.as_deref()
        .map(Path::new)
        .and_then(Path::file_stem)
        .map_or_else(
            || "tvc".to_string(),
            |stem| stem.to_string_lossy().into_owned(),
        )
}

/// Summarize saved-creation failures or render the complete cause chain, with a size cap.
pub(crate) fn render_error_chain(error: &anyhow::Error) -> String {
    let mut rendered = String::new();
    for cause in error.chain() {
        let text = cause.to_string();
        if !rendered.is_empty() {
            rendered.push_str(": ");
        }
        rendered.push_str(&text);
        if cause.is::<CreationFailure>() {
            // The creation error already renders its SDK cause and recovery guidance.
            break;
        }
    }
    truncate_message(rendered)
}

fn truncate_message(message: String) -> String {
    if message.len() <= MAX_ERROR_MESSAGE_CHARS {
        return message;
    }

    let total = message.len();
    // Truncate on a char boundary so we never split a UTF-8 sequence.
    let mut cut = MAX_ERROR_MESSAGE_CHARS;
    while !message.is_char_boundary(cut) {
        cut -= 1;
    }
    format!(
        "{}… [error message truncated; {total} bytes total]",
        &message[..cut]
    )
}

/// The `turnkeyErrorCode` the backend attaches when it rejects a tvc release
/// older than the minimum version it supports (the client-version gate).
/// Must match the `TurnkeyErrorCode` enum value name in Turnkey's public
/// error proto.
// TODO(TVC-269): generate `TurnkeyErrorCode` from the synced errors.proto and
// match on the enum variant instead of this string.
const TVC_CLIENT_VERSION_TOO_OLD: &str = "TVC_CLIENT_VERSION_TOO_OLD";

/// The subset of the Turnkey public API error envelope (grpc-gateway's JSON
/// rendering of a gRPC status, plus Turnkey's machine-readable code) that
/// classification reads.
#[derive(Deserialize)]
struct ApiErrorEnvelope {
    // The server's human-readable message. Not consumed today — `hint` templates
    // its own text off the binary name — but kept parsed so we can surface the
    // backend's wording (e.g. the concrete running/minimum versions) once we
    // decide to.
    #[serde(default)]
    _message: String,
    #[serde(default, rename = "turnkeyErrorCode")]
    turnkey_error_code: String,
}

/// Parse the backend's client-version rejection out of a client error, if
/// that is what it is: an HTTP failure whose body is a Turnkey error envelope
/// carrying [`TVC_CLIENT_VERSION_TOO_OLD`]. Shared by [`classify`] and
/// [`hint`] so they cannot disagree on what counts as one.
fn client_version_rejection(error: &TurnkeyClientError) -> Option<ApiErrorEnvelope> {
    if matches!(&error.kind, TurnkeyClientErrorKind::SubmissionFailed(failure)
        if matches!(failure.cause(), turnkey_client::SubmissionFailureCause::ClientVersionTooOld(_)))
    {
        return Some(ApiErrorEnvelope {
            _message: String::new(),
            turnkey_error_code: TVC_CLIENT_VERSION_TOO_OLD.to_string(),
        });
    }
    let TurnkeyClientErrorKind::UnexpectedHttpStatus(_, body) = &error.kind else {
        return None;
    };

    serde_json::from_str::<ApiErrorEnvelope>(body)
        .ok()
        .filter(|envelope| envelope.turnkey_error_code == TVC_CLIENT_VERSION_TOO_OLD)
}

/// Map a [`TurnkeyClientError`] to its taxonomy code and optional HTTP status.
///
/// NOTE: this may fail to compile when new errors are introduced in upstream Turnkey code, which is good.
/// We should explicitly decide what kind of error it is here.
fn classify_turnkey_client_error(error: &TurnkeyClientError) -> Classification {
    match &error.kind {
        TurnkeyClientErrorKind::UnexpectedHttpStatus(status, _) => {
            let code = if client_version_rejection(error).is_some() {
                ErrorCode::ClientVersionTooOld
            } else {
                match StatusCode::from_u16(*status) {
                    Ok(StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => ErrorCode::Unauthorized,
                    Ok(StatusCode::NOT_FOUND) => ErrorCode::NotFound,
                    _ => ErrorCode::ApiError,
                }
            };

            Classification::new(code, Some(*status))
        }
        TurnkeyClientErrorKind::Http(reqwest_error)
            if reqwest_error.is_connect()
                || reqwest_error.is_timeout()
                || reqwest_error.is_request() =>
        {
            Classification::new(ErrorCode::NetworkError, None)
        }
        TurnkeyClientErrorKind::SubmissionFailed(failure) => {
            use turnkey_client::SubmissionFailureCause as Cause;
            match failure.cause() {
                Cause::Transport => Classification::new(ErrorCode::NetworkError, None),
                Cause::HttpStatus(status) => {
                    let code = match StatusCode::from_u16(*status) {
                        Ok(StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => {
                            ErrorCode::Unauthorized
                        }
                        Ok(StatusCode::NOT_FOUND) => ErrorCode::NotFound,
                        _ => ErrorCode::ApiError,
                    };
                    Classification::new(code, Some(*status))
                }
                Cause::ClientVersionTooOld(status) => {
                    Classification::new(ErrorCode::ClientVersionTooOld, Some(*status))
                }
                Cause::ApprovalRequired => Classification::new(ErrorCode::ApprovalRequired, None),
                Cause::InvalidResponse
                | Cause::UnsupportedActivityType
                | Cause::ActivityIdMismatch
                | Cause::ActivityOrganizationMismatch
                | Cause::ActivityTypeMismatch
                | Cause::ActivityResultMismatch
                | Cause::ActivityNotCompleted
                | Cause::ExceededRetries => Classification::new(ErrorCode::ApiError, None),
                Cause::RandomizedSigningFailed | Cause::StampRejected | Cause::InvalidRequest => {
                    Classification::new(ErrorCode::CommandError, None)
                }
            }
        }
        TurnkeyClientErrorKind::ActivityRequiresApproval(_) => {
            Classification::new(ErrorCode::ApprovalRequired, None)
        }
        // The server answered with a redirect the client would not follow, so
        // the request never reached a usable endpoint. Report it as an API
        // error carrying the redirect status.
        TurnkeyClientErrorKind::RefusedRedirect(status, _) => {
            Classification::new(ErrorCode::ApiError, Some(*status))
        }
        // The server responded, but its response violated the expected API
        // protocol or the activity did not complete successfully.
        TurnkeyClientErrorKind::MissingContentTypeHeader
        | TurnkeyClientErrorKind::HeaderToStrError(_)
        | TurnkeyClientErrorKind::HeaderFromStrError(_)
        | TurnkeyClientErrorKind::UnexpectedMimeType(_)
        | TurnkeyClientErrorKind::Decode(_, _)
        | TurnkeyClientErrorKind::ActivityFailed(_)
        | TurnkeyClientErrorKind::UnexpectedActivityStatus(_)
        | TurnkeyClientErrorKind::UnexpectedInnerActivityResult(_)
        | TurnkeyClientErrorKind::UnexpectedSingletonCount(_, _)
        | TurnkeyClientErrorKind::UnexpectedResultCount(_, _, _)
        | TurnkeyClientErrorKind::InvalidSubmissionActivity(_)
        | TurnkeyClientErrorKind::MissingActivity
        | TurnkeyClientErrorKind::MissingResult
        | TurnkeyClientErrorKind::MissingInnerResult
        | TurnkeyClientErrorKind::ExceededRetries(_) => {
            Classification::new(ErrorCode::ApiError, None)
        }
        // These failures happen while configuring the client or constructing
        // and signing the request, before a usable API response is available.
        // A reqwest error that is not request/connect/timeout-related also
        // falls back to a generic command failure.
        TurnkeyClientErrorKind::BuilderMissingApiKey
        | TurnkeyClientErrorKind::ReqwestBuilder(_)
        | TurnkeyClientErrorKind::Http(_)
        | TurnkeyClientErrorKind::SerdeJsonFailure(_)
        | TurnkeyClientErrorKind::InvalidReceiptStamp(_)
        | TurnkeyClientErrorKind::StamperError(_)
        | TurnkeyClientErrorKind::EnclaveEncrypt(_) => {
            Classification::new(ErrorCode::CommandError, None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    #[derive(Debug, thiserror::Error)]
    #[error("connection refused by peer")]
    struct Leaf;

    /// Mirrors `TurnkeyClientErrorKind::Http`: the source is both embedded in
    /// `Display` and linked through `Error::source`.
    #[derive(Debug, thiserror::Error)]
    #[error("HTTP request failed: {0}")]
    struct EmbedsSource(#[from] Leaf);

    fn client_error(error: TurnkeyClientErrorKind) -> anyhow::Error {
        anyhow::Error::new(TurnkeyClientError::from(error))
    }

    #[test]
    fn unexpected_http_404_is_not_found_with_status() {
        let error = client_error(TurnkeyClientErrorKind::UnexpectedHttpStatus(
            404,
            r#"{"message":"missing deployment"}"#.to_string(),
        ))
        .context("failed to fetch deployment abc-123");

        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::NotFound, Some(404))
        );
    }

    #[test]
    fn empty_response_not_found_maps_to_not_found_without_status() {
        let error = anyhow::Error::new(MissingResource::new("deployment", "abc-123"))
            .context("failed to fetch deployment abc-123");

        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::NotFound, None)
        );
    }

    fn not_found_in_organization(body: &str) -> anyhow::Error {
        anyhow::Error::new(NotFoundInOrganization::new(
            "deployment",
            "abc-123",
            "org-1",
            TurnkeyClientErrorKind::UnexpectedHttpStatus(404, body.to_string()).into(),
        ))
    }

    #[test]
    fn not_found_in_organization_keeps_not_found_classification_and_status() {
        assert_eq!(
            classify(&not_found_in_organization(r#"{"message":"missing"}"#)),
            Classification::new(ErrorCode::NotFound, Some(404))
        );
    }

    #[test]
    fn not_found_in_organization_names_the_org_and_keeps_the_response_chain() {
        assert_eq!(
            render_error_chain(&not_found_in_organization(r#"{"message":"missing"}"#)),
            r#"cannot find deployment abc-123 in organization org-1: HTTP response was not successful: 404 ({"message":"missing"})"#
        );
    }

    #[test]
    fn version_rejection_riding_a_404_hints_at_upgrading_like_it_classifies() {
        let error = not_found_in_organization(TOO_OLD_BODY);

        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::ClientVersionTooOld, Some(404))
        );
        assert_eq!(
            hint(&error)
                .as_deref()
                .map(|msg| msg.contains("is older than the minimum version the backend supports")),
            Some(true)
        );
    }

    #[test]
    fn http_401_and_403_map_to_unauthorized() {
        for status in [401u16, 403] {
            let error = client_error(TurnkeyClientErrorKind::UnexpectedHttpStatus(
                status,
                "denied".to_string(),
            ));
            assert_eq!(
                classify(&error),
                Classification::new(ErrorCode::Unauthorized, Some(status)),
                "status {status}"
            );
        }
    }

    const TOO_OLD_BODY: &str = r#"{"code":3,"message":"tvc 0.12.0 is older than the minimum version this backend supports (0.12.2); upgrade tvc to the latest release","details":[],"turnkeyErrorCode":"TVC_CLIENT_VERSION_TOO_OLD"}"#;

    #[test]
    fn client_version_rejection_maps_to_client_version_too_old() {
        let error = client_error(TurnkeyClientErrorKind::UnexpectedHttpStatus(
            400,
            TOO_OLD_BODY.to_string(),
        ));

        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::ClientVersionTooOld, Some(400))
        );
    }

    #[test]
    fn client_version_rejection_hint_is_the_server_message() {
        let error = client_error(TurnkeyClientErrorKind::UnexpectedHttpStatus(
            400,
            TOO_OLD_BODY.to_string(),
        ))
        .context("failed to create TVC deployment");

        assert_eq!(
            hint(&error).as_deref().map(|message| message
                .contains("is older than the minimum version the backend supports")),
            Some(true)
        );
    }

    #[test]
    fn client_version_rejection_without_server_message_still_hints() {
        let error = client_error(TurnkeyClientErrorKind::UnexpectedHttpStatus(
            400,
            r#"{"turnkeyErrorCode":"TVC_CLIENT_VERSION_TOO_OLD"}"#.to_string(),
        ));

        assert_eq!(
            hint(&error)
                .as_deref()
                .map(|msg| msg.contains("is older than the minimum version the backend supports")),
            Some(true)
        );
    }

    #[test]
    fn other_api_errors_do_not_hint_or_reclassify() {
        let bodies = [
            r#"{"code":3,"message":"bad request","details":[],"turnkeyErrorCode":""}"#,
            r#"{"code":3,"message":"bad request","details":[],"turnkeyErrorCode":"REQUEST_INVALID"}"#,
            "not json at all",
        ];

        for body in bodies {
            let error = client_error(TurnkeyClientErrorKind::UnexpectedHttpStatus(
                400,
                body.to_string(),
            ));

            assert_eq!(
                classify(&error),
                Classification::new(ErrorCode::ApiError, Some(400)),
                "body {body:?}"
            );
            assert_eq!(hint(&error), None, "body {body:?}");
        }
    }

    #[test]
    fn other_http_status_maps_to_api_error() {
        let error = client_error(TurnkeyClientErrorKind::UnexpectedHttpStatus(
            500,
            "boom".to_string(),
        ));
        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::ApiError, Some(500))
        );
    }

    #[test]
    fn response_protocol_and_activity_failures_map_to_api_error() {
        let decode_error = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
        let errors = [
            TurnkeyClientErrorKind::MissingContentTypeHeader,
            TurnkeyClientErrorKind::HeaderToStrError("invalid header".to_string()),
            TurnkeyClientErrorKind::HeaderFromStrError("invalid MIME type".to_string()),
            TurnkeyClientErrorKind::UnexpectedMimeType("text/plain".to_string()),
            TurnkeyClientErrorKind::Decode("invalid JSON".to_string(), decode_error),
            TurnkeyClientErrorKind::MissingActivity,
            TurnkeyClientErrorKind::MissingResult,
            TurnkeyClientErrorKind::MissingInnerResult,
            TurnkeyClientErrorKind::UnexpectedActivityStatus("REJECTED".to_string()),
            TurnkeyClientErrorKind::UnexpectedInnerActivityResult("unexpected result".to_string()),
            TurnkeyClientErrorKind::ActivityFailed(None),
            TurnkeyClientErrorKind::ExceededRetries(3),
        ];

        for error in errors {
            let error = client_error(error);
            assert_eq!(
                classify(&error),
                Classification::new(ErrorCode::ApiError, None)
            );
        }
    }

    #[test]
    fn invalid_submission_activity_maps_to_api_error() {
        let error = client_error(TurnkeyClientErrorKind::InvalidSubmissionActivity(
            "activity identity mismatch",
        ));
        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::ApiError, None)
        );
    }

    #[test]
    fn activity_requires_approval_maps_to_approval_required() {
        let error = client_error(TurnkeyClientErrorKind::ActivityRequiresApproval(
            "act-1".to_string(),
        ));
        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::ApprovalRequired, None)
        );
    }

    #[test]
    fn proof_failure_is_classifiable_through_context() {
        let error = anyhow::Error::new(turnkey_proofs::tvc::TvcProvenanceError::ReceiptMismatch)
            .context("proof acceptance failed; no keys were saved");
        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::ProofVerificationFailed, None)
        );
    }

    #[test]
    fn local_client_failures_map_to_command_error() {
        let serialization_error = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
        let errors = [
            TurnkeyClientErrorKind::BuilderMissingApiKey,
            TurnkeyClientErrorKind::SerdeJsonFailure(serialization_error),
            TurnkeyClientErrorKind::StamperError(turnkey_api_key_stamper::StamperError::HexDecode(
                "invalid hex".to_string(),
            )),
        ];

        for error in errors {
            let error = client_error(error);
            assert_eq!(
                classify(&error),
                Classification::new(ErrorCode::CommandError, None)
            );
        }
    }

    #[test]
    fn invalid_receipt_stamp_maps_to_command_error() {
        let error = client_error(TurnkeyClientErrorKind::InvalidReceiptStamp(
            "invalid stamp JSON",
        ));
        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::CommandError, None)
        );
    }

    #[tokio::test]
    async fn receipt_classifies_unauthorized_response() {
        assert_receipt_http_failure(401, ErrorCode::Unauthorized).await;
    }

    #[tokio::test]
    async fn receipt_classifies_forbidden_response() {
        assert_receipt_http_failure(403, ErrorCode::Unauthorized).await;
    }

    #[tokio::test]
    async fn receipt_classifies_not_found_response() {
        assert_receipt_http_failure(404, ErrorCode::NotFound).await;
    }

    #[tokio::test]
    async fn receipt_classifies_server_error() {
        assert_receipt_http_failure(500, ErrorCode::ApiError).await;
    }

    #[tokio::test]
    async fn receipt_classifies_client_version_rejection() {
        let error =
            assert_receipt_http_response(400, TOO_OLD_BODY, ErrorCode::ClientVersionTooOld).await;
        assert!(hint(&error).is_some());
    }

    #[tokio::test]
    async fn receipt_classifies_checkpoint_save_failure() {
        let server = wiremock::MockServer::start().await;
        let error =
            create_operator_receipt_error(&server, Err(std::io::ErrorKind::PermissionDenied)).await;

        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::CommandError, None)
        );
        assert!(hint(&error).is_none());
        assert!(render_error_chain(&error).contains("creation was never submitted"));
        assert!(server.received_requests().await.unwrap().is_empty());
    }

    async fn assert_receipt_http_failure(status: u16, code: ErrorCode) {
        let error =
            assert_receipt_http_response(status, r#"{"message":"private request secret"}"#, code)
                .await;
        assert!(hint(&error).is_none());
        assert!(!render_error_chain(&error).contains("private request secret"));
    }

    async fn assert_receipt_http_response(
        status: u16,
        body: &'static str,
        code: ErrorCode,
    ) -> anyhow::Error {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

        let server = MockServer::start().await;
        Mock::given(path("/public/v1/submit/create_tvc_operator"))
            .respond_with(ResponseTemplate::new(status).set_body_raw(body, "application/json"))
            .expect(1)
            .mount(&server)
            .await;
        let error = create_operator_receipt_error(&server, Ok(())).await;

        assert_eq!(classify(&error), Classification::new(code, Some(status)));
        assert!(render_error_chain(&error).contains("remote creation may have succeeded"));
        error
    }

    async fn create_operator_receipt_error(
        server: &wiremock::MockServer,
        save: Result<(), std::io::ErrorKind>,
    ) -> anyhow::Error {
        use turnkey_client::{
            TurnkeyClient, TurnkeyP256ApiKey, generated::CreateTvcOperatorIntent,
        };
        use uuid::Uuid;

        let client = TurnkeyClient::builder()
            .api_key(TurnkeyP256ApiKey::from_bytes([1; 32], None).unwrap())
            .base_url(server.uri())
            .build()
            .unwrap();
        client
            .create_tvc_operator_with_receipt(
                Uuid::from_u128(1),
                100,
                CreateTvcOperatorIntent {
                    wallet_id: None,
                    wallet_name: Some("wallet".into()),
                    path: "path".into(),
                    operator_name: "operator".into(),
                },
                async |_| save.map_err(std::io::Error::from),
            )
            .await
            .unwrap_err()
            .into()
    }

    #[test]
    fn unrecognized_error_falls_back_to_command_error() {
        let error = anyhow!("some other failure").context("while doing a thing");
        assert_eq!(
            classify(&error),
            Classification::new(ErrorCode::CommandError, None)
        );
    }

    #[test]
    fn render_error_chain_preserves_embedded_source_links() {
        let error = anyhow::Error::new(EmbedsSource(Leaf)).context("failed to list TVC apps");

        assert_eq!(
            render_error_chain(&error),
            "failed to list TVC apps: HTTP request failed: connection refused by peer: connection refused by peer"
        );
    }

    #[test]
    fn render_error_chain_matches_alternate_display_for_short_chain() {
        let error = anyhow!("root cause").context("mid").context("top");
        let alternate_display = format!("{error:#}");

        assert_eq!(render_error_chain(&error), alternate_display);
    }

    #[test]
    fn truncated_message_is_capped_and_labeled() {
        let error = anyhow!("failed: {}", "x".repeat(20_000));
        let rendered = render_error_chain(&error);

        assert!(rendered.len() <= MAX_ERROR_MESSAGE_CHARS + 64);
        assert!(rendered.ends_with("… [error message truncated; 20008 bytes total]"));
    }

    #[test]
    fn truncated_message_preserves_utf8_char_boundaries() {
        let message = format!("a{}", "é".repeat(10_000));
        let error = anyhow!("{message}");
        let rendered = render_error_chain(&error);
        let expected = format!(
            "{}… [error message truncated; 20001 bytes total]",
            &message[..MAX_ERROR_MESSAGE_CHARS - 1]
        );

        assert_eq!(rendered, expected);
    }
}
