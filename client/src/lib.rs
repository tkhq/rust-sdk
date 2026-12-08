#![doc = include_str!("../README.md")]
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::StatusCode;
use reqwest::header::{CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue, LOCATION};
use thiserror::Error;

use generated::Activity;
use generated::ActivityResponse;
use generated::ActivityStatus;
use generated::ExportSecretParams;
use generated::ExportSecretsIntent;
use generated::ImportSecretParams;
use generated::ImportSecretsIntent;
use generated::InitImportSecretsIntent;
use generated::external::data::v1::AppProof;
use generated::google::rpc::Status;
use generated::immutable::models::v1::{KeyValue, TransportEncryptionSuite};
use generated::result::Inner as ActivityResultInner;

use turnkey_api_key_stamper::{Stamp, StampHeader, StamperError, UniqueStamp};
use turnkey_enclave_encrypt::errors::EnclaveEncryptError;
use turnkey_enclave_encrypt::{
    ExportClient, ImportClient, QuorumPublicKey, ServerTargetData, ServerTargetMsgV1,
};
use zeroize::Zeroizing;

/// Result of an activity request, containing both the typed result and activity metadata.
///
/// All activity methods return this wrapper, which provides access to:
/// - The typed result specific to each activity (e.g., `CreateWalletResult`)
/// - The activity ID
/// - The activity status
/// - App proofs (if `with_app_proofs()` was called on the client)
///
/// # Example
///
/// ```rust,ignore
/// let client = TurnkeyClient::builder()
///     .api_key(api_key)
///     .build()?
///     .with_app_proofs();
///
/// let activity_result = client
///     .create_wallet(org_id, timestamp, params)
///     .await?;
///
/// // Access the typed result
/// println!("Wallet ID: {}", activity_result.result.wallet_id);
///
/// // Access activity metadata
/// println!("Activity ID: {}", activity_result.activity_id);
///
/// // Access app proofs for verification
/// for app_proof in &activity_result.app_proofs {
///     verify(&app_proof, &boot_proof)?;
/// }
/// ```
#[derive(Debug, Clone)]
pub struct ActivityResult<T> {
    /// The typed result specific to this activity (e.g., `CreateWalletResult`, `SignTransactionResult`)
    pub result: T,

    /// The unique identifier for this activity
    pub activity_id: String,

    /// The status of the activity
    pub status: ActivityStatus,

    /// Proofs that can be used to verify the activity was performed in a secure Turnkey enclave.
    pub app_proofs: Vec<AppProof>,
}

// Re-export this for convenience
pub use turnkey_api_key_stamper::{
    ApiKeyAlgorithm, TurnkeyApiKey, TurnkeyMlDsa44ApiKey, TurnkeyP256ApiKey, TurnkeySecp256k1ApiKey,
};

pub mod generated;

mod receipts;
pub use receipts::{
    ActivityReceipt, ReceiptCreationError, RequestFingerprint, SubmissionCheckpoint,
    SubmissionFailure, SubmissionFailureCause, SubmissionOutcome, SubmissionPendingReason,
    SubmissionState, SubmittedActivityResult,
};

mod environment;
pub mod retry;
pub mod well_known;
pub use environment::TurnkeyEnvironment;
pub use retry::RetryConfig;

const TURNKEY_RUST_SDK_USER_AGENT: &str =
    concat!("turnkey-rust-client/", env!("CARGO_PKG_VERSION"));

/// Maximum number of redirects followed for a single request.
const MAX_REDIRECTS: usize = 10;

/// The kind of failure reported by a [`TurnkeyClientError`].
#[derive(Debug, Error)]
pub enum TurnkeyClientErrorKind {
    #[error("Client builder is missing its API key. Call .api_key(...) to configure it.")]
    BuilderMissingApiKey,

    #[error("HTTP client builder failed: {0}")]
    ReqwestBuilder(reqwest::Error),

    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("HTTP response was not successful: {0} ({1})")]
    UnexpectedHttpStatus(u16, String),

    #[error("HTTP response does not have a Content-Type header")]
    MissingContentTypeHeader,

    #[error("HTTP response header could not be converted to str: {0}")]
    HeaderToStrError(String),

    #[error("HTTP response header could not be parsed from str: {0}")]
    HeaderFromStrError(String),

    #[error("HTTP response MIME type is not application/json (found {0})")]
    UnexpectedMimeType(String),

    #[error("Failed to decode response {0} ({1})")]
    Decode(String, serde_json::Error),

    #[error("Serde JSON failure: {0}")]
    SerdeJsonFailure(#[from] serde_json::Error),

    #[error("Missing activity from response")]
    MissingActivity,

    #[error("Missing result from activity")]
    MissingResult,

    #[error("Missing inner result from activity result")]
    MissingInnerResult,

    #[error("Activity status unexpected: {0}")]
    UnexpectedActivityStatus(String),

    #[error("Unexpected inner activity result: {0}")]
    UnexpectedInnerActivityResult(String),

    #[error("Activity failed processing: {0:?}")]
    ActivityFailed(Option<Status>),

    #[error("This activity ({0}) requires extra approvals")]
    ActivityRequiresApproval(String),

    #[error("Maximum number of attempts reached (after {0} retries)")]
    ExceededRetries(i32),

    #[error("Refused to follow redirect (status {0}) to {1}")]
    RefusedRedirect(u16, String),

    #[error("invalid stamp for a submission receipt: {0}")]
    InvalidReceiptStamp(&'static str),

    #[error("invalid activity for submission: {0}")]
    InvalidSubmissionActivity(&'static str),

    #[error(transparent)]
    SubmissionFailed(#[from] SubmissionFailure),

    #[error("Stamper error")]
    StamperError(#[from] StamperError),

    #[error("Expected exactly one {0} in the activity result, got {1}")]
    UnexpectedSingletonCount(&'static str, usize),

    #[error("Expected {1} {0} in the activity result, got {2}")]
    UnexpectedResultCount(&'static str, usize, usize),

    #[error("Enclave-encrypt failure while handling a secret: {0}")]
    EnclaveEncrypt(#[from] EnclaveEncryptError),
}

/// An opaque request identifier supplied in the HTTP response's `Cf-Ray` header.
#[derive(Debug)]
pub struct RequestId(Box<str>);

impl RequestId {
    fn from_header(header: &HeaderValue) -> Option<Self> {
        header
            .to_str()
            .ok()
            .filter(|val| !val.trim().is_empty())
            .map(Box::from)
            .map(Self)
    }

    /// The complete header value, including any data center suffix.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A client failure, including the identifier supplied by the failed HTTP response, if any.
#[derive(Debug)]
pub struct TurnkeyClientError {
    pub kind: TurnkeyClientErrorKind,
    request_id: Option<RequestId>,
}

impl TurnkeyClientError {
    /// Split the failure into its kind and the failed response's request ID.
    pub fn into_parts(self) -> (TurnkeyClientErrorKind, Option<RequestId>) {
        (self.kind, self.request_id)
    }

    /// The raw `Cf-Ray` identifier from the failed response, when supplied.
    pub fn request_id(&self) -> Option<&RequestId> {
        self.request_id.as_ref()
    }
}

impl std::fmt::Display for TurnkeyClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.kind, f)
    }
}

impl std::error::Error for TurnkeyClientError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.kind.source()
    }
}

impl<E> From<E> for TurnkeyClientError
where
    TurnkeyClientErrorKind: From<E>,
{
    fn from(error: E) -> Self {
        Self {
            kind: TurnkeyClientErrorKind::from(error),
            request_id: None,
        }
    }
}

struct SignedRequest {
    body: String,
    stamp: StampHeader,
}

/// Builder for [`TurnkeyClient<S>`].
pub struct TurnkeyClientBuilder<S: Stamp> {
    api_key: Option<S>,
    base_url: Option<String>,
    retry_config: Option<RetryConfig>,
    reqwest_builder: reqwest::ClientBuilder,
    timeout: Option<Duration>,
}

impl<S: Stamp> std::fmt::Debug for TurnkeyClientBuilder<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            api_key: _,
            base_url,
            retry_config: _,
            reqwest_builder: _,
            timeout: _,
        } = self;

        f.debug_struct("TurnkeyClientBuilder")
            .field("base_url", base_url)
            .finish()
    }
}

impl<S: Stamp> TurnkeyClientBuilder<S> {
    pub fn new() -> Self {
        let headers = HeaderMap::from_iter([(
            HeaderName::from_static("x-tvc-client-version"),
            HeaderValue::from_static(env!("CARGO_PKG_VERSION")),
        )]);
        Self {
            api_key: None,
            base_url: None,
            retry_config: None,
            reqwest_builder: reqwest::Client::builder()
                .default_headers(headers)
                .redirect(same_origin_redirect_policy()),
            timeout: None,
        }
    }

    /// Sets the API key for the Turnkey client.
    #[must_use]
    pub fn api_key(mut self, api_key: S) -> Self {
        self.api_key = Some(api_key);
        self
    }

    /// Sets the API base URL. Defaults to the [production environment](TurnkeyEnvironment::Production).
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Sets the retry configuration for the Turnkey client
    #[must_use]
    pub fn retry_config(mut self, retry_config: RetryConfig) -> Self {
        self.retry_config = Some(retry_config);
        self
    }

    /// Sets the connect timeout for the underlying `reqwest` client
    #[must_use]
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.reqwest_builder = self.reqwest_builder.connect_timeout(timeout);
        self
    }

    /// Sets the HTTP timeout for the underlying `reqwest` client
    /// Default: 20 seconds
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self.reqwest_builder = self.reqwest_builder.timeout(timeout);
        self
    }

    /// Provide your own `reqwest::ClientBuilder` (useful for power users who need to configure reqwest in specific ways)
    #[must_use]
    pub fn with_reqwest_builder(
        mut self,
        f: impl FnOnce(reqwest::ClientBuilder) -> reqwest::ClientBuilder,
    ) -> Self {
        self.reqwest_builder = f(self.reqwest_builder);
        self
    }

    /// # Errors
    ///
    /// Returns an error if no API key was configured or the HTTP client could
    /// not be built.
    pub fn build(mut self) -> Result<TurnkeyClient<S>, TurnkeyClientError> {
        if self.timeout.is_none() {
            self.reqwest_builder = self.reqwest_builder.timeout(Duration::from_secs(20));
        }

        self.reqwest_builder = self.reqwest_builder.user_agent(TURNKEY_RUST_SDK_USER_AGENT);

        Ok(TurnkeyClient {
            api_key: self
                .api_key
                .ok_or(TurnkeyClientErrorKind::BuilderMissingApiKey)?,
            base_url: self
                .base_url
                .unwrap_or_else(|| TurnkeyEnvironment::Production.api_base_url().to_string()),
            http: self
                .reqwest_builder
                .build()
                .map_err(TurnkeyClientErrorKind::ReqwestBuilder)?,
            retry_config: self.retry_config.unwrap_or_default(),
            generate_app_proofs: None,
        })
    }
}

impl<S: Stamp> Default for TurnkeyClientBuilder<S> {
    fn default() -> Self {
        Self::new()
    }
}

/// The redirect policy applied to every client built by [`TurnkeyClientBuilder`].
///
/// Requests carry the API key stamp and the full activity payload. `reqwest` only strips
/// `Authorization` and `Cookie` when a redirect crosses origins, so without this policy a
/// redirect could hand a valid stamp and its signed body to another host. Redirects are
/// therefore only followed back to the origin of the *original* request, which also stops a
/// server from walking the client off-origin one same-origin-looking hop at a time.
///
/// Only 307 and 308 are followed: the other redirect statuses rewrite the POST as a GET and
/// drop the body, leaving a stamp the server cannot verify.
///
/// A redirect that is not followed is returned to the caller as
/// [`TurnkeyClientErrorKind::RefusedRedirect`].
fn same_origin_redirect_policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() > MAX_REDIRECTS {
            return attempt.error("too many redirects");
        }
        let preserves_body = matches!(
            attempt.status(),
            StatusCode::TEMPORARY_REDIRECT | StatusCode::PERMANENT_REDIRECT
        );
        let same_origin = attempt
            .previous()
            .first()
            .is_some_and(|original| original.origin() == attempt.url().origin());
        if preserves_body && same_origin {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// Base client. To create a new client, see `TurnkeyClient::<S>::builder`.
///
/// Ordinary API methods accept any [`Stamp`] implementation. Creation methods
/// that return a submission receipt require [`UniqueStamp`].
pub struct TurnkeyClient<S: Stamp> {
    http: reqwest::Client,
    base_url: String,
    api_key: S,
    retry_config: RetryConfig,
    generate_app_proofs: Option<bool>,
}

impl<S: Stamp> std::fmt::Debug for TurnkeyClient<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            http: _,
            base_url,
            api_key: _,
            retry_config: _,
            generate_app_proofs: _,
        } = self;

        f.debug_struct("TurnkeyClient")
            .field("base_url", base_url)
            .finish()
    }
}

impl<S: Stamp> TurnkeyClient<S> {
    /// Creates a new `TurnkeyClientBuilder<S>`. Configure with `.api_key(...)` and other options, then call `.build()`.
    ///
    /// The type parameter `S` must implement the [`Stamp`](trait.Stamp.html) trait.
    pub fn builder() -> TurnkeyClientBuilder<S> {
        TurnkeyClientBuilder::new()
    }

    /// The configured API base URL used for requests.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Enable app proof generation for all activity requests.
    ///
    /// When enabled, the server will return app proofs with each response
    /// that can be independently verified.
    ///
    /// # Example
    /// ```rust,ignore
    /// let client = TurnkeyClient::builder()
    ///     .api_key(api_key)
    ///     .build()?
    ///     .with_app_proofs();
    /// ```
    #[must_use]
    pub fn with_app_proofs(mut self) -> Self {
        self.generate_app_proofs = Some(true);
        self
    }

    /// Returns the current `generate_app_proofs` setting.
    pub fn generate_app_proofs(&self) -> Option<bool> {
        self.generate_app_proofs
    }

    /// Submits an activity and resubmits it while its status is `Pending`.
    ///
    /// Accepts an arbitrary serializable request and endpoint path. Retries stop
    /// at the configured retry limit. Returns the activity without a local
    /// submission receipt; receipt-bearing creation methods retain fingerprints
    /// for subsequent proof verification.
    ///
    /// Given the Turnkey API is backwards-compatible, this function can be used to submit old versions of activities.
    /// For example, if the latest version for `create_sub_organization` is "`ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V7`",
    /// you may want to use `process_activity` to process `ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V6`. Note that this
    /// requires manually setting the correct URL and activity request type.
    /// The response is a generic Activity. If you're invoking this function manually you'll have to manually look at
    /// the correct `.activity.result` enum.
    ///
    /// Generated client methods supply the request type and URL, then extract
    /// the typed result from the returned activity.
    /// Unless you have good reasons, prefer the type-safe client methods such as `sign_raw_payload`.
    ///
    /// # Returns
    ///
    /// This function returns an `Activity` object which contains the deserialized version of the response.
    ///
    /// # Errors
    ///
    /// If the server errors with a validation error, a server error, a deserialization error, the kind of failure is available in [`TurnkeyClientError::kind`].
    /// If the activity is pending and exceeds the maximum amount of retries allowed, `TurnkeyClientErrorKind::ExceededRetries` is returned.
    /// If the activity requires consensus or authenticators, `TurnkeyClientErrorKind::ActivityRequiresApproval` is returned.
    pub async fn process_activity<Request: Serialize>(
        &self,
        request: Request,
        path: String,
    ) -> Result<Activity, TurnkeyClientError> {
        let mut retry_count = 0;

        loop {
            let response: ActivityResponse = self.process_request(&request, path.clone()).await?;
            let activity = response
                .activity
                .ok_or_else(|| TurnkeyClientErrorKind::MissingActivity)?;

            match activity.status {
                ActivityStatus::Completed => return Ok(activity),
                ActivityStatus::Pending => {
                    if retry_count >= self.retry_config.max_retries {
                        return Err(TurnkeyClientErrorKind::ExceededRetries(retry_count).into());
                    }
                    retry_count += 1;

                    let delay = self.retry_config.compute_delay(retry_count);
                    tokio::time::sleep(delay).await;
                }
                ActivityStatus::Failed => {
                    return Err(TurnkeyClientErrorKind::ActivityFailed(activity.failure).into());
                }
                ActivityStatus::ConsensusNeeded | ActivityStatus::AuthenticatorsNeeded => {
                    return Err(
                        TurnkeyClientErrorKind::ActivityRequiresApproval(activity.id).into(),
                    );
                }
                ActivityStatus::Unspecified
                | ActivityStatus::Created
                | ActivityStatus::Rejected => {
                    return Err(TurnkeyClientErrorKind::UnexpectedActivityStatus(
                        activity.status.as_str_name().to_string(),
                    )
                    .into());
                }
            }
        }
    }

    /// Returns the current timestamp as a u128.
    ///
    /// # Panics
    ///
    /// Panics if the system clock is before the Unix epoch.
    pub fn current_timestamp(&self) -> u128 {
        let now = SystemTime::now();

        now.duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_millis()
    }

    /// Processes a `Request` (at `path`) by:
    /// * Serializing the request to JSON
    /// * Signing the request with the client's API key
    /// * `POSTing` the POST body and the associated stamp to the Turnkey API
    ///
    /// This function is generic and can handle `POSTing` queries or activities.
    /// It does not retry based on activity status or return a local submission
    /// receipt. Use an activity method when Pending retries are needed.
    ///
    /// # Errors
    ///
    /// Returns an error if request serialization, stamping, or transport fails,
    /// or if the server returns a refused redirect, an unsuccessful HTTP
    /// status, or a response with an invalid content type or body.
    pub async fn process_request<Request, Response>(
        &self,
        request: &Request,
        path: String,
    ) -> Result<Response, TurnkeyClientError>
    where
        Request: Serialize,
        Response: DeserializeOwned,
    {
        let signed = self.prepare_request(request)?;
        let request = self.build_request(&path, signed)?;
        self.execute_request(request).await
    }

    fn prepare_request<Request: Serialize>(
        &self,
        request: &Request,
    ) -> Result<SignedRequest, TurnkeyClientError> {
        let body = serde_json::to_string(request)?;
        let stamp = self.api_key.stamp(body.as_bytes())?;
        Ok(SignedRequest { body, stamp })
    }

    fn build_request(
        &self,
        path: &str,
        signed: SignedRequest,
    ) -> Result<reqwest::Request, TurnkeyClientError> {
        let request = self.http.post(format!("{}{}", self.base_url, path));
        Ok(request
            .header(signed.stamp.name, signed.stamp.value)
            .body(signed.body)
            .build()?)
    }

    async fn execute_request<Response: DeserializeOwned>(
        &self,
        request: reqwest::Request,
    ) -> Result<Response, TurnkeyClientError> {
        use TurnkeyClientErrorKind::{
            Decode, HeaderFromStrError, HeaderToStrError, Http, MissingContentTypeHeader,
            RefusedRedirect, UnexpectedHttpStatus, UnexpectedMimeType,
        };

        let mut res = self.http.execute(request).await.map_err(Http)?;
        let ray = res.headers_mut().remove("cf-ray");
        let response_error = |kind| TurnkeyClientError {
            kind,
            request_id: ray.as_ref().and_then(RequestId::from_header),
        };

        let status = res.status();

        if status.is_redirection() {
            let location = res
                .headers()
                .get(LOCATION)
                .and_then(|location| location.to_str().ok())
                .unwrap_or("an unreadable location");
            return Err(response_error(RefusedRedirect(
                status.as_u16(),
                location.to_string(),
            )));
        }

        let content_type = res
            .headers()
            .get(CONTENT_TYPE)
            .ok_or_else(|| response_error(MissingContentTypeHeader))?
            .to_str()
            .map_err(|e| response_error(HeaderToStrError(e.to_string())))?
            .parse::<mime::Mime>()
            .map_err(|e| response_error(HeaderFromStrError(e.to_string())))?;
        let text = res.text().await.map_err(|e| response_error(Http(e)))?;

        if !status.is_success() {
            return Err(response_error(UnexpectedHttpStatus(status.as_u16(), text)));
        }

        if content_type != mime::APPLICATION_JSON {
            return Err(response_error(UnexpectedMimeType(content_type.to_string())));
        }

        serde_json::from_str(&text).map_err(|e| response_error(Decode(text, e)))
    }
}

impl<S: Stamp> TurnkeyClient<S> {
    /// Imports one UTF-8 secret and returns the created secret ID.
    ///
    /// # Errors
    ///
    /// Returns an error if either activity fails, the server returns an
    /// unexpected result, or the secret cannot be encrypted for the enclave.
    pub async fn import_secret(
        &self,
        organization_id: String,
        name: Option<String>,
        plaintext: String,
        static_properties: BTreeMap<String, String>,
        signer_quorum_public_key: &QuorumPublicKey,
    ) -> Result<ActivityResult<String>, TurnkeyClientError> {
        let encryption_suite = TransportEncryptionSuite::EnclaveEncryptV2;
        // `init_import_secrets` is marked INTERNAL in the proto and has no
        // generated client method; submit it directly through `process_activity`.
        let init_activity = self
            .process_activity(
                generated::external::activity::v1::InitImportSecretsRequest {
                    r#type: "ACTIVITY_TYPE_INIT_IMPORT_SECRETS".to_string(),
                    timestamp_ms: self.current_timestamp().to_string(),
                    organization_id: organization_id.clone(),
                    parameters: Some(InitImportSecretsIntent {
                        encryption_suite,
                        num_secrets: 1,
                    }),
                },
                "/public/v1/submit/init_import_secrets".to_string(),
            )
            .await?;
        let init_result = match init_activity
            .result
            .ok_or(TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or(TurnkeyClientErrorKind::MissingInnerResult)?
        {
            ActivityResultInner::InitImportSecretsResult(inner) => inner,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        let target = exactly_one(
            init_result.enclave_target_messages,
            "init import target message",
        )?;

        let target_data = target_data(&target)?;
        let static_properties: Vec<KeyValue> = static_properties
            .into_iter()
            .map(|(key, value)| KeyValue { key, value })
            .collect();
        let bound_properties: Vec<(&str, &str)> = static_properties
            .iter()
            .map(|kv| (kv.key.as_str(), kv.value.as_str()))
            .collect();
        let secret_payload = ImportClient::new(signer_quorum_public_key)?.encrypt_secret_bundle(
            &plaintext,
            &target,
            &organization_id,
            name.as_deref(),
            &bound_properties,
        )?;
        let target_public_key = hex::encode(target_data.target_public);

        let batch = self
            .import_secrets(
                organization_id,
                self.current_timestamp(),
                ImportSecretsIntent {
                    secrets: vec![ImportSecretParams {
                        name,
                        secret_payload,
                        target_public_key,
                        encryption_suite,
                        static_properties,
                    }],
                },
            )
            .await?;

        let secret_id = exactly_one(batch.result.secret_ids, "imported secret ID")?;
        Ok(ActivityResult {
            result: secret_id,
            activity_id: batch.activity_id,
            status: batch.status,
            app_proofs: batch.app_proofs,
        })
    }

    /// Exports secrets and returns their decrypted UTF-8 plaintexts, in the
    /// order of `secret_ids`.
    ///
    /// Takes a slice so that any number of secrets exports in a single
    /// activity. The singular name is only because `export_secrets` is the
    /// generated method this one is built on.
    ///
    /// # Errors
    ///
    /// Returns an error if the export activity fails, the server returns an
    /// unexpected result, or the encrypted transport cannot be set up or used
    /// to decrypt the returned secrets.
    pub async fn export_secret(
        &self,
        organization_id: String,
        secret_ids: &[impl AsRef<str>],
        signer_quorum_public_key: &QuorumPublicKey,
    ) -> Result<ActivityResult<Vec<Zeroizing<String>>>, TurnkeyClientError> {
        let timestamp_ms = self.current_timestamp();

        let mut recipients = Vec::with_capacity(secret_ids.len());
        let mut secrets = Vec::with_capacity(secret_ids.len());
        for secret_id in secret_ids {
            let recipient = ExportClient::new(signer_quorum_public_key)?;
            secrets.push(ExportSecretParams {
                secret_id: secret_id.as_ref().to_string(),
                target_public_key: recipient.target_public_key()?,
                encryption_suite: TransportEncryptionSuite::EnclaveEncryptV1,
                request_context: Vec::new(),
            });
            recipients.push(recipient);
        }

        let batch = self
            .export_secrets(
                organization_id.clone(),
                timestamp_ms,
                ExportSecretsIntent { secrets },
            )
            .await?;

        let secret_payloads = batch.result.secret_payloads;
        if secret_payloads.len() != secret_ids.len() {
            return Err(TurnkeyClientErrorKind::UnexpectedResultCount(
                "exported secret payloads",
                secret_ids.len(),
                secret_payloads.len(),
            )
            .into());
        }

        let plaintexts = secret_payloads
            .into_iter()
            .zip(&mut recipients)
            .map(|(payload, recipient)| recipient.decrypt_secret(payload, &organization_id))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(ActivityResult {
            result: plaintexts,
            activity_id: batch.activity_id,
            status: batch.status,
            app_proofs: batch.app_proofs,
        })
    }
}

/// Reads the signed data out of an enclave ingress bundle.
fn target_data(bundle: &str) -> Result<ServerTargetData, TurnkeyClientError> {
    let msg: ServerTargetMsgV1 = serde_json::from_str(bundle)?;
    Ok(serde_json::from_slice(&msg.data)?)
}

fn exactly_one<T>(items: Vec<T>, label: &'static str) -> Result<T, TurnkeyClientError> {
    let mut iter = items.into_iter();
    let value = iter
        .next()
        .ok_or(TurnkeyClientErrorKind::UnexpectedSingletonCount(label, 0))?;
    let extra = iter.count();
    if extra > 0 {
        return Err(TurnkeyClientErrorKind::UnexpectedSingletonCount(label, 1 + extra).into());
    }
    Ok(value)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::generated::external::data::v1::ApiKey;
    use crate::generated::immutable::common::v1::{HashFunction, PayloadEncoding};
    use crate::generated::result::Inner;
    use crate::generated::{
        DeleteSubOrganizationIntent, OauthProviderParamsV2, OidcClaims, SignRawPayloadIntentV2,
    };
    use std::sync::Arc;
    use std::time::Duration;
    use wiremock::matchers::{body_string_contains, header, header_exists, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn simple_activity_intent() -> SignRawPayloadIntentV2 {
        SignRawPayloadIntentV2 {
            sign_with: "0x123456".to_string(),
            payload: "hello".to_string(),
            encoding: PayloadEncoding::TextUtf8,
            hash_function: HashFunction::Keccak256,
            external_signer_pubkey: None,
        }
    }

    async fn setup_client_and_server() -> (TurnkeyClient<TurnkeyP256ApiKey>, MockServer) {
        let server = MockServer::start().await;
        let client = TurnkeyClient::<TurnkeyP256ApiKey>::builder()
            .api_key(TurnkeyP256ApiKey::generate())
            .base_url(server.uri())
            .retry_config(RetryConfig {
                initial_delay: Duration::from_millis(50),
                multiplier: 2.0,
                max_delay: Duration::from_secs(1),
                max_retries: 3,
            })
            .build()
            .unwrap();
        (client, server)
    }

    async fn setup_secp256k1_client_and_server()
    -> (TurnkeyClient<TurnkeySecp256k1ApiKey>, MockServer) {
        let server = MockServer::start().await;
        let client = TurnkeyClient::<TurnkeySecp256k1ApiKey>::builder()
            .api_key(TurnkeySecp256k1ApiKey::generate())
            .base_url(server.uri())
            .retry_config(RetryConfig {
                initial_delay: Duration::from_millis(50),
                multiplier: 2.0,
                max_delay: Duration::from_secs(1),
                max_retries: 3,
            })
            .build()
            .unwrap();
        (client, server)
    }

    #[test]
    fn client_requires_an_api_key() {
        assert!(matches!(
            TurnkeyClient::<TurnkeyP256ApiKey>::builder()
                .build()
                .unwrap_err()
                .kind,
            TurnkeyClientErrorKind::BuilderMissingApiKey
        ));
    }

    #[test]
    fn api_key_serialization_and_parsing() {
        // `expirationSeconds` is sent as a JSON string, not an integer.
        // That's expected: u64 do not fit in standard JSON ints.
        // See https://github.com/grpc-ecosystem/grpc-gateway/issues/438#issuecomment-330739676
        assert_eq!(
            serde_json::from_str::<ApiKey>(
                r#"{"apiKeyId":"id","apiKeyName":"n","expirationSeconds":"123"}"#
            )
            .unwrap()
            .expiration_seconds,
            Some(123)
        );

        // Check that serialization of a u64 produces a string
        let api_key = ApiKey {
            api_key_id: "id".into(),
            api_key_name: "n".into(),
            expiration_seconds: Some(123),
            credential: None,
            created_at: None,
            updated_at: None,
        };
        assert!(
            serde_json::to_string(&api_key)
                .unwrap()
                .contains(r#""expirationSeconds":"123""#)
        );
    }

    #[tokio::test]
    async fn test_raw_http_error() {
        let (client, server) = setup_client_and_server().await;

        // Simulate 500 Internal Server Error
        let response = ResponseTemplate::new(500).set_body_string("internal server error");
        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::UnexpectedHttpStatus(status, body) => {
                assert_eq!(status, 500);
                assert_eq!(body, "internal server error");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_bad_encoding() {
        let (client, server) = setup_client_and_server().await;

        // Simulate 500 Internal Server Error
        let response = ResponseTemplate::new(200).set_body_string("success but not JSON");
        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::UnexpectedMimeType(mime_type) => {
                assert_eq!(mime_type, "text/plain");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_http_error_with_valid_json() {
        let (client, server) = setup_client_and_server().await;

        // Simulate 500 Internal Server Error
        let response = ResponseTemplate::new(401).set_body_json(serde_json::json!({
            "code":2,
            "message": "some error",
            "details":[],
            "turnkeyErrorCode":"SOME_ERROR_CODE",
        }));

        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::UnexpectedHttpStatus(status, body) => {
                assert_eq!(status, 401);
                assert_eq!(
                    body,
                    "{\"code\":2,\"details\":[],\"message\":\"some error\",\"turnkeyErrorCode\":\"SOME_ERROR_CODE\"}"
                );
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_missing_activity() {
        let (client, server) = setup_client_and_server().await;

        let response =
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "activity": null }));
        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        assert!(matches!(
            result.unwrap_err().kind,
            TurnkeyClientErrorKind::MissingActivity
        ));
    }

    #[tokio::test]
    async fn test_activity_failed() {
        let (client, server) = setup_client_and_server().await;

        let response = ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "activity": {
                "type": "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD_V2",
                "status": "ACTIVITY_STATUS_FAILED",
                "id": "some-activity-id",
                "organizationId": "org-id",
                "fingerprint": "fingerprint",
                "failure": {
                    "code": 1,
                    "message": "failure reason",
                },
            }
        }));

        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::ActivityFailed(status) => {
                assert_eq!(
                    status,
                    Some(Status {
                        code: 1,
                        message: "failure reason".to_string(),
                        details: vec![]
                    })
                );
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_activity_needs_consensus() {
        let (client, server) = setup_client_and_server().await;

        let response = ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "activity": {
                "type": "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD_V2",
                "status": "ACTIVITY_STATUS_CONSENSUS_NEEDED",
                "id": "some-activity-id",
                "organizationId": "org-id",
                "fingerprint": "fingerprint",
            }
        }));

        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::ActivityRequiresApproval(activity_id) => {
                assert_eq!(activity_id, "some-activity-id");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_activity_needs_authenticators() {
        let (client, server) = setup_client_and_server().await;

        let response = ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "activity": {
                "type": "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD_V2",
                "status": "ACTIVITY_STATUS_AUTHENTICATORS_NEEDED",
                "id": "some-activity-id",
                "organizationId": "org-id",
                "fingerprint": "fingerprint",
            }
        }));

        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::ActivityRequiresApproval(activity_id) => {
                assert_eq!(activity_id, "some-activity-id");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_unexpected_activity_status() {
        let (client, server) = setup_client_and_server().await;

        // Status that is REJECTED triggers UnexpectedActivityStatus
        let response = ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "activity": {
                "type": "ACTIVITY_TYPE_CREATE_POLICY_V3",
                "status": "ACTIVITY_STATUS_REJECTED",
                "id": "some-activity-id",
                "organizationId": "org-id",
                "fingerprint": "fingerprint",
            }
        }));

        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::UnexpectedActivityStatus(status) => {
                assert_eq!(status, "ACTIVITY_STATUS_REJECTED");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_successful_activity() {
        let (client, server) = setup_client_and_server().await;

        // Real activity response captured from the network
        let raw_activity_response = "{\"activity\":{\"id\":\"019660f7-801d-75d8-a40e-e4f69944b711\", \"organizationId\":\"651b573c-861b-4f10-a478-cbcfe0c226af\", \"status\":\"ACTIVITY_STATUS_COMPLETED\", \"type\":\"ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V7\", \"intent\":{\"createSubOrganizationIntentV7\":{\"subOrganizationName\":\"New sub-organization\", \"rootUsers\":[{\"userName\":\"Root User\", \"apiKeys\":[{\"apiKeyName\":\"Test API Key\", \"publicKey\":\"03bf162576eb8dfecf33d9275d09595284f6c4df0db6156c3c582777886a0ee0ac\", \"curveType\":\"API_KEY_CURVE_P256\"}], \"authenticators\":[], \"oauthProviders\":[]}], \"rootQuorumThreshold\":1, \"wallet\":{\"walletName\":\"New wallet\", \"accounts\":[{\"curve\":\"CURVE_SECP256K1\", \"pathFormat\":\"PATH_FORMAT_BIP32\", \"path\":\"m/44'/60'/0'/0\", \"addressFormat\":\"ADDRESS_FORMAT_ETHEREUM\"}]}}}, \"result\":{\"createSubOrganizationResultV7\":{\"subOrganizationId\":\"d047f3a2-6c66-40ee-ab71-95f8a0148fe3\", \"wallet\":{\"walletId\":\"ac651e99-579f-5c7c-8e06-16430bc25dc1\", \"addresses\":[\"0x4Cb785085B399570F9Ccc0d145eeE0359CC74aCC\"]}, \"rootUserIds\":[\"00f2d4f0-0bb8-4f77-bf7e-013c76e9302d\"]}}, \"votes\":[{\"id\":\"da7460b7-9871-45bf-8ef5-c42aab01fc77\", \"userId\":\"72465bbd-469d-4f78-94d5-7920a2141641\", \"user\":{\"userId\":\"72465bbd-469d-4f78-94d5-7920a2141641\", \"userName\":\"Root user\", \"userEmail\":\"rno+rust@turnkey.io\", \"authenticators\":[{\"transports\":[\"AUTHENTICATOR_TRANSPORT_HYBRID\", \"AUTHENTICATOR_TRANSPORT_INTERNAL\"], \"attestationType\":\"none\", \"aaguid\":\"-_wwBxVOTsyMC24CBVfXvQ\", \"credentialId\":\"u2oC6Kaoo39ozqvSVZHH1-mWpLI\", \"model\":\"Security key\", \"credential\":{\"publicKey\":\"pQECAyYgASFYIOt5O_a9z7xo9u1xbvg35vywIaB06uWWTvSwxeu26dGAIlggEOmdA0TqzU7AMSuIiHKy2r7TFzKhdGR-CUJRXqGnV00\", \"type\":\"CREDENTIAL_TYPE_WEBAUTHN_AUTHENTICATOR\"}, \"authenticatorId\":\"b34b8c49-3a6c-4b31-a93d-42c0d263d987\", \"authenticatorName\":\"Laptop\", \"createdAt\":{\"seconds\":\"1743191135\", \"nanos\":\"0\"}, \"updatedAt\":{\"seconds\":\"1743191135\", \"nanos\":\"0\"}}], \"apiKeys\":[{\"credential\":{\"publicKey\":\"03bf162576eb8dfecf33d9275d09595284f6c4df0db6156c3c582777886a0ee0ac\", \"type\":\"CREDENTIAL_TYPE_API_KEY_P256\"}, \"apiKeyId\":\"7a6c2199-4903-4fe2-94da-e3f89a5e2a56\", \"apiKeyName\":\"Test\", \"createdAt\":{\"seconds\":\"1743191268\", \"nanos\":\"0\"}, \"updatedAt\":{\"seconds\":\"1743191268\", \"nanos\":\"0\"}}], \"userTags\":[], \"oauthProviders\":[], \"createdAt\":{\"seconds\":\"1743191135\", \"nanos\":\"0\"}, \"updatedAt\":{\"seconds\":\"1743191135\", \"nanos\":\"0\"}}, \"activityId\":\"019660f7-801d-75d8-a40e-e4f69944b711\", \"selection\":\"VOTE_SELECTION_APPROVED\", \"message\":\"{\\\"type\\\":\\\"ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V7\\\",\\\"timestampMs\\\":\\\"1745383554864\\\",\\\"organizationId\\\":\\\"651b573c-861b-4f10-a478-cbcfe0c226af\\\",\\\"parameters\\\":{\\\"subOrganizationName\\\":\\\"New sub-organization\\\",\\\"rootUsers\\\":[{\\\"userName\\\":\\\"Root User\\\",\\\"userEmail\\\":null,\\\"userPhoneNumber\\\":null,\\\"apiKeys\\\":[{\\\"apiKeyName\\\":\\\"Test API Key\\\",\\\"publicKey\\\":\\\"03bf162576eb8dfecf33d9275d09595284f6c4df0db6156c3c582777886a0ee0ac\\\",\\\"curveType\\\":\\\"API_KEY_CURVE_P256\\\",\\\"expirationSeconds\\\":null}],\\\"authenticators\\\":[],\\\"oauthProviders\\\":[]}],\\\"rootQuorumThreshold\\\":1,\\\"wallet\\\":{\\\"walletName\\\":\\\"New wallet\\\",\\\"accounts\\\":[{\\\"curve\\\":\\\"CURVE_SECP256K1\\\",\\\"pathFormat\\\":\\\"PATH_FORMAT_BIP32\\\",\\\"path\\\":\\\"m/44'/60'/0'/0\\\",\\\"addressFormat\\\":\\\"ADDRESS_FORMAT_ETHEREUM\\\"}],\\\"mnemonicLength\\\":null},\\\"disableEmailRecovery\\\":null,\\\"disableEmailAuth\\\":null,\\\"disableSmsAuth\\\":null,\\\"disableOtpEmailAuth\\\":null}}\", \"publicKey\":\"03bf162576eb8dfecf33d9275d09595284f6c4df0db6156c3c582777886a0ee0ac\", \"signature\":\"30450221008787fb627333f4299f28720775e447e6f6dcdb9c0f21f006aa3d59c90741a7de02205247df721eae2550f3569205b3dd155e693070ea95ae794e87b7e1684eb91814\", \"scheme\":\"SIGNATURE_SCHEME_TK_API_P256\", \"createdAt\":{\"seconds\":\"1745383555\", \"nanos\":\"0\"}}], \"fingerprint\":\"sha256:5a2d45e700283d37f537b4ce0888f1ee93cb90d794de1426c3bc033da120fe53\", \"canApprove\":false, \"canReject\":true, \"createdAt\":{\"seconds\":\"1745383555\", \"nanos\":\"0\"}, \"updatedAt\":{\"seconds\":\"1745383555\", \"nanos\":\"0\"}, \"failure\":null}}";
        let response = ResponseTemplate::new(200)
            .set_body_raw(raw_activity_response.as_bytes(), "application/json");

        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        let activity = result.unwrap();
        assert_eq!(
            activity.id,
            "019660f7-801d-75d8-a40e-e4f69944b711".to_string()
        );

        // Now assert that we can access the inner result, and assert that it's the correct result type and content
        match activity.result.unwrap().inner.unwrap() {
            Inner::CreateSubOrganizationResultV7(res) => {
                assert_eq!(
                    res.sub_organization_id,
                    "d047f3a2-6c66-40ee-ab71-95f8a0148fe3"
                );
            }
            _other => {
                panic!("didn't match on the right type!")
            }
        }
    }

    #[tokio::test]
    async fn test_successful_sub_organization_deletion_parsing() {
        let (client, server) = setup_client_and_server().await;

        // Real activity response captured from the network, deleting a sub-organization
        let raw_activity_response = "{\"activity\":{\"id\":\"01989b4a-d95c-7569-87dc-e35ffc34497f\",\"organizationId\":\"35e5c619-ba95-417c-bb48-b16f1543aea0\",\"status\":\"ACTIVITY_STATUS_COMPLETED\",\"type\":\"ACTIVITY_TYPE_DELETE_SUB_ORGANIZATION\",\"intent\":{\"deleteSubOrganizationIntent\":{\"deleteWithoutExport\":true}},\"result\":{\"deleteSubOrganizationResult\":{\"subOrganizationUuid\":\"35e5c619-ba95-417c-bb48-b16f1543aea0\"}},\"votes\":[{\"id\":\"f59219dc-1d20-40eb-b1c0-8ce9b97a45bb\",\"userId\":\"071875c1-229b-4544-b2b2-028367c4c447\",\"user\":{\"userId\":\"071875c1-229b-4544-b2b2-028367c4c447\",\"userName\":\"Root User\",\"authenticators\":[],\"apiKeys\":[{\"credential\":{\"publicKey\":\"020404a8505f87edc73f7a8f7a6dca61eb1b0b3617720c7161fab7970ce31c4e12\",\"type\":\"CREDENTIAL_TYPE_API_KEY_P256\"},\"apiKeyId\":\"be541f4a-c9fc-46ec-89f2-ad26e74968b0\",\"apiKeyName\":\"Permanent API Key\",\"createdAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"},\"updatedAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"}},{\"credential\":{\"publicKey\":\"03c2125f68301a986cbcaf44401288eb395d0df94b0daede710ae61ab4386816a3\",\"type\":\"CREDENTIAL_TYPE_API_KEY_P256\"},\"apiKeyId\":\"70630e5c-ab9b-43d2-9de5-d97f527c92e0\",\"apiKeyName\":\"Expiring API Key\",\"createdAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"},\"updatedAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"},\"expirationSeconds\":\"3600\"}],\"userTags\":[],\"oauthProviders\":[],\"createdAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"},\"updatedAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"}},\"activityId\":\"01989b4a-d95c-7569-87dc-e35ffc34497f\",\"selection\":\"VOTE_SELECTION_APPROVED\",\"message\":\"{\\\"type\\\":\\\"ACTIVITY_TYPE_DELETE_SUB_ORGANIZATION\\\",\\\"timestampMs\\\":\\\"1754952030221\\\",\\\"organizationId\\\":\\\"35e5c619-ba95-417c-bb48-b16f1543aea0\\\",\\\"parameters\\\":{\\\"deleteWithoutExport\\\":true}}\",\"publicKey\":\"020404a8505f87edc73f7a8f7a6dca61eb1b0b3617720c7161fab7970ce31c4e12\",\"signature\":\"3046022100d8188e89ef1330881fc2d951f2284467a462840acafc80115ae871847f6a1f93022100a07fcacd0614e2ea729fc7f5e7378a108a8267a18fa1551845487acabcd97403\",\"scheme\":\"SIGNATURE_SCHEME_TK_API_P256\",\"createdAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"}}],\"fingerprint\":\"sha256:143e777f907453d71c5a3213059d641f54b28737276c4bc6b405ef06831876cb\",\"canApprove\":false,\"canReject\":true,\"createdAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"},\"updatedAt\":{\"seconds\":\"1754952030\",\"nanos\":\"0\"},\"failure\":null}}";
        let response = ResponseTemplate::new(200)
            .set_body_raw(raw_activity_response.as_bytes(), "application/json");

        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;

        let result = client
            .process_activity(
                DeleteSubOrganizationIntent {
                    delete_without_export: Some(true),
                },
                "/delete_sub_organization".to_string(),
            )
            .await;

        let activity = result.unwrap();
        assert_eq!(
            activity.id,
            "01989b4a-d95c-7569-87dc-e35ffc34497f".to_string()
        );

        // Now assert that we can access the inner result, and assert that it's the correct result type and content
        match activity.result.unwrap().inner.unwrap() {
            Inner::DeleteSubOrganizationResult(res) => {
                assert_eq!(
                    res.sub_organization_uuid,
                    "35e5c619-ba95-417c-bb48-b16f1543aea0"
                );
            }
            _other => {
                panic!("didn't match on the right type!")
            }
        }
    }

    #[tokio::test]
    async fn test_oauth_params_v2_serialization() {
        // Ensure the serialization skips the "oneof" and doesn't produce a "tokenOrClaim" key.
        assert_eq!(
            serde_json::to_string(&OauthProviderParamsV2 {
                provider_name: "test provider".to_string(),
                token_or_claims: Some(
                    generated::oauth_provider_params_v2::TokenOrClaims::OidcToken(
                        "test-token".to_string(),
                    ),
                ),
            })
            .unwrap(),
            "{\"providerName\":\"test provider\",\"oidcToken\":\"test-token\"}".to_string(),
        );

        // Same thing with the other variant (OIDC claims)
        assert_eq!(
            serde_json::to_string(
                &OauthProviderParamsV2 {
                    provider_name: "test provider".to_string(),
                    token_or_claims: Some(
                        generated::oauth_provider_params_v2::TokenOrClaims::OidcClaims(
                            OidcClaims{
                                iss: "test-issuer".to_string(),
                                sub: "test-subject".to_string(),
                                aud: "test-audience".to_string(),
                            }
                        ),
                    ),
                }
            ).unwrap(),
            "{\"providerName\":\"test provider\",\"oidcClaims\":{\"iss\":\"test-issuer\",\"sub\":\"test-subject\",\"aud\":\"test-audience\"}}".to_string(),
        );
    }

    #[tokio::test]
    async fn same_origin_redirects_are_followed() {
        let (client, server) = setup_client_and_server().await;

        Mock::given(method("POST"))
            .and(path("/start"))
            .respond_with(
                ResponseTemplate::new(307).insert_header("Location", "/finish".to_string()),
            )
            .mount(&server)
            .await;

        Mock::given(method("POST"))
            .and(path("/finish"))
            .and(header_exists("X-Stamp"))
            .and(body_string_contains("0x123456"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "activity": {
                    "type": "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD_V2",
                    "status": "ACTIVITY_STATUS_COMPLETED",
                    "id": "redirected-activity-id",
                    "organizationId": "org-id",
                    "fingerprint": "fingerprint",
                }
            })))
            .mount(&server)
            .await;

        let res: ActivityResponse = client
            .process_request(&simple_activity_intent(), "/start".to_string())
            .await
            .unwrap();
        assert_eq!(res.activity.unwrap().id, "redirected-activity-id");
    }

    #[tokio::test]
    async fn cross_origin_redirects_are_not_followed() {
        let (client, server) = setup_client_and_server().await;
        let other_server = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(307)
                    .insert_header("Location", format!("{}/elsewhere", other_server.uri()))
                    .set_body_string("moved"),
            )
            .mount(&server)
            .await;

        let result: Result<ActivityResponse, TurnkeyClientError> = client
            .process_request(&simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::RefusedRedirect(status, location) => {
                assert_eq!(status, 307);
                assert_eq!(location, format!("{}/elsewhere", other_server.uri()));
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert!(other_server.received_requests().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn body_dropping_redirects_are_not_followed() {
        let (client, server) = setup_client_and_server().await;

        Mock::given(method("POST"))
            .and(path("/start"))
            .respond_with(
                ResponseTemplate::new(302).insert_header("Location", "/finish".to_string()),
            )
            .mount(&server)
            .await;

        let result: Result<ActivityResponse, TurnkeyClientError> = client
            .process_request(&simple_activity_intent(), "/start".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::RefusedRedirect(status, location) => {
                assert_eq!(status, 302);
                assert_eq!(location, "/finish");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn client_respects_custom_timeout() {
        let server = MockServer::start().await;

        // This response takes 2 seconds to return
        let delayed_response = ResponseTemplate::new(200)
            .set_delay(Duration::from_secs(2))
            .set_body_string("OK");

        // Register the mock handler
        Mock::given(method("POST"))
            .respond_with(delayed_response)
            .mount(&server)
            .await;

        // Build client with a short timeout (e.g. 1s -- intentionally shorter than the server delay of 2s)
        let client = TurnkeyClient::<TurnkeyP256ApiKey>::builder()
            .api_key(TurnkeyP256ApiKey::generate())
            .base_url(server.uri())
            .timeout(Duration::from_secs(1))
            .build()
            .unwrap();

        let result: Result<ActivityResponse, TurnkeyClientError> = client
            .process_request(&simple_activity_intent(), "/sign_raw_payload".to_string())
            .await;

        match result.unwrap_err().kind {
            TurnkeyClientErrorKind::Http(err) => {
                assert!(err.is_timeout());
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn client_has_custom_user_agent() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            // Expect the request is made with the custom user agent
            .and(header("User-Agent", TURNKEY_RUST_SDK_USER_AGENT))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "activity": {
                    "type": "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD",
                    "status": "ACTIVITY_STATUS_COMPLETED",
                    "id": "some-activity-id",
                    "organizationId": "org-id",
                    "fingerprint": "fingerprint",
                }
            })))
            .mount(&server)
            .await;

        let client = TurnkeyClient::builder()
            .api_key(TurnkeyP256ApiKey::generate())
            .base_url(server.uri())
            .build()
            .unwrap();

        let res: ActivityResponse = client
            .process_request(&simple_activity_intent(), "/sign_raw_payload".to_string())
            .await
            .unwrap();
        assert_eq!(res.activity.unwrap().id, "some-activity-id".to_string());
    }

    mod secrets {
        use super::*;
        use crate::generated::ExportSecretsRequest;
        use p256::ecdsa::SigningKey;
        use turnkey_enclave_encrypt::server::EnclaveEncryptServer;
        use turnkey_enclave_encrypt::{P256Public, QuorumPublicKey};
        use wiremock::matchers::path;

        fn test_quorum_private_key() -> SigningKey {
            SigningKey::from_slice(
                &hex::decode("28ebf311b27f34cdf078489584d336423e09c522342f5b067dea36823c2cc5ed")
                    .unwrap(),
            )
            .unwrap()
        }

        fn test_quorum_public_key() -> QuorumPublicKey {
            concat!(
                "04",
                "ca7c0d624c75de6f34af342e87a21e0d8c83efd1bd5b5da0c0177c147f744fba6",
                "f01f9f37356f9c617659aafa55f6e0af8d169a8f054d153ab3201901fb63ecb",
                "04",
                "8ee67fa8ae8e5fac0e343c84fa0921ecb3a31a67aee2e6a0880a09072eaaf2ae",
                "ffa43f73fa021fa4d0b550072ba1f9011ff7cf917e4bf2708670e5ac57a81c78",
            )
            .parse()
            .unwrap()
        }

        #[tokio::test]
        async fn import_secret_runs_init_encrypt_and_import() {
            let (client, server) = setup_client_and_server().await;

            let enclave = EnclaveEncryptServer::from_enclave_auth_key(
                test_quorum_private_key(),
                "org-1".to_string(),
                Some(String::new()),
            );
            let target = serde_json::to_string(&enclave.publish_target().unwrap()).unwrap();

            Mock::given(method("POST"))
                .and(path("/public/v1/submit/init_import_secrets"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "activity": {
                        "type": "ACTIVITY_TYPE_INIT_IMPORT_SECRETS",
                        "status": "ACTIVITY_STATUS_COMPLETED",
                        "id": "activity-init",
                        "organizationId": "org-1",
                        "fingerprint": "fingerprint",
                        "result": {
                            "initImportSecretsResult": {
                                "enclaveTargetMessages": [target],
                            }
                        }
                    }
                })))
                .expect(1)
                .mount(&server)
                .await;

            Mock::given(method("POST"))
                .and(path("/public/v1/submit/import_secrets"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "activity": {
                        "type": "ACTIVITY_TYPE_IMPORT_SECRETS",
                        "status": "ACTIVITY_STATUS_COMPLETED",
                        "id": "activity-import",
                        "organizationId": "org-1",
                        "fingerprint": "fingerprint",
                        "result": {
                            "importSecretsResult": {"secretIds": ["secret-abc"]}
                        }
                    }
                })))
                .expect(1)
                .mount(&server)
                .await;

            let mut static_properties = BTreeMap::new();
            static_properties.insert("environment".to_string(), "production".to_string());

            let result = client
                .import_secret(
                    "org-1".to_string(),
                    Some("my-secret".to_string()),
                    "super secret".to_string(),
                    static_properties,
                    &test_quorum_public_key(),
                )
                .await
                .unwrap();

            assert_eq!(result.result, "secret-abc");

            let requests = server.received_requests().await.unwrap();
            let body: serde_json::Value = serde_json::from_slice(&requests[1].body).unwrap();
            let secret = &body["parameters"]["secrets"][0];
            assert_eq!(
                secret["targetPublicKey"],
                hex::encode(target_data(&target).unwrap().target_public)
            );

            let payload = secret["secretPayload"].as_str().unwrap();
            let binding = turnkey_enclave_encrypt::purpose_binding::import_secrets(
                Some("my-secret"),
                &[("environment", "production")],
            )
            .unwrap();
            assert_eq!(
                secret["encryptionSuite"],
                "TRANSPORT_ENCRYPTION_SUITE_ENCLAVE_ENCRYPT_V2"
            );
            assert_eq!(
                *enclave
                    .into_recv()
                    .decrypt_with_purpose_binding(&serde_json::from_str(payload).unwrap(), &binding)
                    .unwrap(),
                b"super secret",
            );
        }

        #[tokio::test]
        async fn export_secret_decrypts_returned_payloads() {
            let (client, server) = setup_client_and_server().await;

            Mock::given(method("POST"))
                .and(path("/public/v1/submit/export_secrets"))
                .respond_with(|request: &wiremock::Request| {
                    let export_request: ExportSecretsRequest =
                        serde_json::from_slice(&request.body).unwrap();
                    let secrets = export_request.parameters.unwrap().secrets;
                    assert_eq!(secrets[0].secret_id, "secret-abc");
                    assert_eq!(secrets[1].secret_id, "secret-def");
                    // Each secret must get its own one-shot target key.
                    assert_ne!(secrets[0].target_public_key, secrets[1].target_public_key);

                    let payloads: Vec<String> = secrets
                        .iter()
                        .zip([b"super secret".as_slice(), b"other secret".as_slice()])
                        .map(|(secret, plaintext)| {
                            let target: P256Public = hex::decode(&secret.target_public_key)
                                .unwrap()
                                .try_into()
                                .unwrap();
                            let enclave = EnclaveEncryptServer::from_enclave_auth_key(
                                test_quorum_private_key(),
                                "org-1".to_string(),
                                None,
                            );
                            serde_json::to_string(&enclave.encrypt(&target, plaintext).unwrap())
                                .unwrap()
                        })
                        .collect();

                    ResponseTemplate::new(200).set_body_json(serde_json::json!({
                        "activity": {
                            "type": "ACTIVITY_TYPE_EXPORT_SECRETS",
                            "status": "ACTIVITY_STATUS_COMPLETED",
                            "id": "activity-export",
                            "organizationId": "org-1",
                            "fingerprint": "fingerprint",
                            "result": {
                                "exportSecretsResult": {"secretPayloads": payloads},
                            }
                        }
                    }))
                })
                .expect(1)
                .mount(&server)
                .await;

            let result = client
                .export_secret(
                    "org-1".to_string(),
                    &["secret-abc", "secret-def"],
                    &test_quorum_public_key(),
                )
                .await
                .unwrap();

            assert_eq!(*result.result[0], "super secret");
            assert_eq!(*result.result[1], "other secret");
        }
    }

    mod retry {
        use super::*;
        use wiremock::{Request, Respond};

        // Custom Responder: fail N times, then succeed
        struct FailThenSucceedResponder {
            failures_left: Arc<std::sync::Mutex<usize>>,
        }

        impl Respond for FailThenSucceedResponder {
            fn respond(&self, _req: &Request) -> ResponseTemplate {
                let mut lock = self.failures_left.lock().unwrap();
                if *lock > 0 {
                    *lock -= 1;
                    ResponseTemplate::new(200).set_body_json(serde_json::json!({
                        "activity": {
                            "type": "ACTIVITY_TYPE_CREATE_POLICY_V3",
                            "status": "ACTIVITY_STATUS_PENDING",
                            "id": "retried-activity-id",
                            "organizationId": "org-id",
                            "fingerprint": "fingerprint",
                        }
                    }))
                } else {
                    ResponseTemplate::new(200).set_body_json(serde_json::json!({
                        "activity": {
                            "type": "ACTIVITY_TYPE_CREATE_POLICY_V3",
                            "status": "ACTIVITY_STATUS_COMPLETED",
                            "id": "retried-activity-id",
                            "organizationId": "org-id",
                            "fingerprint": "fingerprint",
                        }
                    }))
                }
            }
        }

        #[tokio::test]
        async fn test_retry_then_success() {
            let (client, server) = setup_client_and_server().await;

            let failures_left = Arc::new(std::sync::Mutex::new(2)); // Fail 2 times
            let responder = FailThenSucceedResponder {
                failures_left: failures_left.clone(),
            };

            Mock::given(method("POST"))
                .respond_with(responder)
                .mount(&server)
                .await;

            let result = client
                .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
                .await;

            assert!(result.is_ok());
            assert_eq!(result.unwrap().id, "retried-activity-id");
        }

        #[tokio::test]
        async fn test_retry_exceeds_max_retries() {
            let (client, server) = setup_client_and_server().await;

            // Always pending, no success
            let response = ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "activity": {
                    "type": "ACTIVITY_TYPE_CREATE_POLICY_V3",
                    "status": "ACTIVITY_STATUS_PENDING",
                    "id": "some-activity-id",
                    "organizationId": "org-id",
                    "fingerprint": "fingerprint",
                }
            }));

            Mock::given(method("POST"))
                .respond_with(response)
                .mount(&server)
                .await;

            let result = client
                .process_activity(simple_activity_intent(), "/sign_raw_payload".to_string())
                .await;

            match result.unwrap_err().kind {
                TurnkeyClientErrorKind::ExceededRetries(n) => {
                    // Our retry configuration has 3 retries configured
                    assert_eq!(n, 3);
                }
                other => panic!("unexpected error: {other:?}"),
            }
        }

        #[tokio::test]
        async fn test_secp256k1_stamping_sends_correct_scheme() {
            use base64::prelude::{BASE64_URL_SAFE_NO_PAD, Engine as _};

            struct ValidateSecpStamp;
            impl wiremock::Respond for ValidateSecpStamp {
                fn respond(&self, req: &wiremock::Request) -> wiremock::ResponseTemplate {
                    let hdr = req
                        .headers
                        .get_all("X-Stamp")
                        .iter()
                        .next()
                        .and_then(|hv| hv.to_str().ok());
                    match hdr {
                        Some(val) => {
                            let Ok(decoded) = BASE64_URL_SAFE_NO_PAD.decode(val.as_bytes()) else {
                                return wiremock::ResponseTemplate::new(400)
                                    .set_body_string("bad base64url in X-Stamp");
                            };
                            let Ok(json) = serde_json::from_slice::<serde_json::Value>(&decoded)
                            else {
                                return wiremock::ResponseTemplate::new(400)
                                    .set_body_string("bad json in X-Stamp");
                            };
                            let scheme = json.get("scheme").and_then(|s| s.as_str()).unwrap_or("");
                            if scheme != turnkey_api_key_stamper::SIGNATURE_SCHEME_SECP256K1 {
                                return wiremock::ResponseTemplate::new(400)
                                    .set_body_string(format!("wrong scheme: {scheme}"));
                            }
                            wiremock::ResponseTemplate::new(200).set_body_json(serde_json::json!({
                                "activity": {
                                    "type": "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD",
                                    "status": "ACTIVITY_STATUS_COMPLETED",
                                    "id": "ok",
                                    "organizationId": "org",
                                    "fingerprint": "fp"
                                }
                            }))
                        }
                        None => {
                            wiremock::ResponseTemplate::new(400).set_body_string("missing X-Stamp")
                        }
                    }
                }
            }

            let server = wiremock::MockServer::start().await;

            wiremock::Mock::given(wiremock::matchers::method("POST"))
                .respond_with(ValidateSecpStamp)
                .mount(&server)
                .await;

            // Build a client using secp256k1 stamper
            let secp_api = TurnkeySecp256k1ApiKey::generate();
            let client = TurnkeyClient::<TurnkeySecp256k1ApiKey>::builder()
                .api_key(secp_api)
                .base_url(server.uri())
                .build()
                .unwrap();

            // Send any request body as we just want to validate the X-Stamp header
            let _: ActivityResponse = client
                .process_request(&simple_activity_intent(), "/sign_raw_payload".to_string())
                .await
                .unwrap();
        }

        #[tokio::test]
        async fn test_secp256k1_retry_then_success() {
            let (client, server) = super::setup_secp256k1_client_and_server().await;

            let failures_left = Arc::new(std::sync::Mutex::new(2));
            let responder = FailThenSucceedResponder {
                failures_left: failures_left.clone(),
            };

            Mock::given(method("POST"))
                .respond_with(responder)
                .mount(&server)
                .await;

            let result = client
                .process_activity(
                    super::simple_activity_intent(),
                    "/sign_raw_payload".to_string(),
                )
                .await;

            assert!(result.is_ok());
            assert_eq!(result.unwrap().id, "retried-activity-id");
        }

        #[tokio::test]
        async fn test_secp256k1_raw_http_error() {
            let (client, server) = super::setup_secp256k1_client_and_server().await;

            let response = ResponseTemplate::new(500).set_body_string("internal server error");
            Mock::given(method("POST"))
                .respond_with(response)
                .mount(&server)
                .await;

            let result = client
                .process_activity(
                    super::simple_activity_intent(),
                    "/sign_raw_payload".to_string(),
                )
                .await;

            match result.unwrap_err().kind {
                super::TurnkeyClientErrorKind::UnexpectedHttpStatus(status, body) => {
                    assert_eq!(status, 500);
                    assert_eq!(body, "internal server error");
                }
                other => panic!("unexpected error: {other:?}"),
            }
        }
    }

    #[test]
    fn ml_dsa_registration() {
        use crate::generated::immutable::common::v1::ApiKeyCurve;
        let name = crate::ApiKeyAlgorithm::MlDsa44.api_name();
        let curve = ApiKeyCurve::from_str_name(name).unwrap();
        assert_eq!(serde_json::to_value(curve).unwrap(), name);
    }

    #[test]
    fn ml_dsa_credential() {
        let _: crate::generated::external::data::v1::Credential =
            serde_json::from_value(serde_json::json!({
                "publicKey": "11".repeat(32),
                "type": "CREDENTIAL_TYPE_API_KEY_ML_DSA_44"
            }))
            .unwrap();
    }
}
