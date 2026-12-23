//! Turnkey Client to interact with the Turnkey API
//! See <https://docs.turnkey.com>
use crate::generated::external::activity::v1 as external_activity;
use crate::generated::immutable::activity::v1 as immutable_activity;
use crate::generated::services::coordinator::public::v1 as coordinator;
use crate::receipts::SubmissionKind;
use crate::{
    ActivityResult, ReceiptCreationError, Stamp, SubmissionCheckpoint, SubmissionOutcome,
    SubmittedActivityResult, TurnkeyClient, TurnkeyClientError, TurnkeyClientErrorKind,
    UniqueStamp,
};
impl<S: Stamp> TurnkeyClient<S> {
    /// Who am I?
    ///
    /// Get basic information about your current API or WebAuthn user and their organization. Affords sub-organization lookups via parent organization for WebAuthn or API key users.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_whoami(
        &self,
        request: coordinator::GetWhoamiRequest,
    ) -> Result<coordinator::GetWhoamiResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/whoami".to_string())
            .await
    }
    /// Get sub-organizations
    ///
    /// Get all suborg IDs (verified and unverified) associated with a given parent organization ID and an optional filter.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_sub_org_ids(
        &self,
        request: coordinator::GetSubOrgIdsRequest,
    ) -> Result<coordinator::GetSubOrgIdsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_suborgs".to_string())
            .await
    }
    /// Get verified sub-organizations
    ///
    /// Get all verified suborg IDs associated with a given parent organization ID and an optional filter.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_verified_sub_org_ids(
        &self,
        request: coordinator::GetVerifiedSubOrgIdsRequest,
    ) -> Result<coordinator::GetVerifiedSubOrgIdsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_verified_suborgs".to_string(),
        )
        .await
    }
    /// Get activity
    ///
    /// Get details about an activity.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_activity(
        &self,
        request: coordinator::GetActivityRequest,
    ) -> Result<coordinator::ActivityResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_activity".to_string())
            .await
    }
    /// List activities
    ///
    /// List all activities within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_activities(
        &self,
        request: coordinator::GetActivitiesRequest,
    ) -> Result<coordinator::GetActivitiesResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_activities".to_string())
            .await
    }
    /// Approve activity
    ///
    /// Approve an activity.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`].
    pub async fn approve_activity(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ApproveActivityIntent,
    ) -> Result<external_activity::Activity, TurnkeyClientError> {
        let request = external_activity::ApproveActivityRequest {
            r#type: "ACTIVITY_TYPE_APPROVE_ACTIVITY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        self.process_activity(&request, "/public/v1/submit/approve_activity".to_string())
            .await
    }
    /// Reject activity
    ///
    /// Reject an activity.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`].
    pub async fn reject_activity(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::RejectActivityIntent,
    ) -> Result<external_activity::Activity, TurnkeyClientError> {
        let request = external_activity::RejectActivityRequest {
            r#type: "ACTIVITY_TYPE_REJECT_ACTIVITY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        self.process_activity(&request, "/public/v1/submit/reject_activity".to_string())
            .await
    }
    /// Get user
    ///
    /// Get details about a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_user(
        &self,
        request: coordinator::GetUserRequest,
    ) -> Result<coordinator::GetUserResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_user".to_string())
            .await
    }
    /// List users
    ///
    /// List all users within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_users(
        &self,
        request: coordinator::GetUsersRequest,
    ) -> Result<coordinator::GetUsersResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_users".to_string())
            .await
    }
    /// Delete users
    ///
    /// Delete users within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_users(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteUsersIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteUsersResult>, TurnkeyClientError> {
        let request = external_activity::DeleteUsersRequest {
            r#type: "ACTIVITY_TYPE_DELETE_USERS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_users".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteUsersResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create policy
    ///
    /// Create a new policy.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_policy(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreatePolicyIntentV3,
    ) -> Result<ActivityResult<immutable_activity::CreatePolicyResult>, TurnkeyClientError> {
        let request = external_activity::CreatePolicyRequest {
            r#type: "ACTIVITY_TYPE_CREATE_POLICY_V3".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_policy".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreatePolicyResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create policies
    ///
    /// Create new policies.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_policies(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreatePoliciesIntent,
    ) -> Result<ActivityResult<immutable_activity::CreatePoliciesResult>, TurnkeyClientError> {
        let request = external_activity::CreatePoliciesRequest {
            r#type: "ACTIVITY_TYPE_CREATE_POLICIES".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_policies".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreatePoliciesResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update policy
    ///
    /// Update an existing policy.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_policy(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdatePolicyIntentV2,
    ) -> Result<ActivityResult<immutable_activity::UpdatePolicyResultV2>, TurnkeyClientError> {
        let request = external_activity::UpdatePolicyRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_POLICY_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/update_policy".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdatePolicyResultV2(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete policy
    ///
    /// Delete an existing policy.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_policy(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeletePolicyIntent,
    ) -> Result<ActivityResult<immutable_activity::DeletePolicyResult>, TurnkeyClientError> {
        let request = external_activity::DeletePolicyRequest {
            r#type: "ACTIVITY_TYPE_DELETE_POLICY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_policy".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeletePolicyResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete policies
    ///
    /// Delete existing policies.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_policies(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeletePoliciesIntent,
    ) -> Result<ActivityResult<immutable_activity::DeletePoliciesResult>, TurnkeyClientError> {
        let request = external_activity::DeletePoliciesRequest {
            r#type: "ACTIVITY_TYPE_DELETE_POLICIES".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_policies".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeletePoliciesResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List policies
    ///
    /// List all policies within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_policies(
        &self,
        request: coordinator::GetPoliciesRequest,
    ) -> Result<coordinator::GetPoliciesResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_policies".to_string())
            .await
    }
    /// Get policy
    ///
    /// Get details about a policy.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_policy(
        &self,
        request: coordinator::GetPolicyRequest,
    ) -> Result<coordinator::GetPolicyResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_policy".to_string())
            .await
    }
    /// Get active policies
    ///
    /// For each policy in an organization, report whether it is currently active based on the enclave's trusted timestamp and the policy's time window (if any). Policies without a time field are always active.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_active_policies(
        &self,
        request: coordinator::GetActivePoliciesRequest,
    ) -> Result<coordinator::GetActivePoliciesResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_active_policies".to_string())
            .await
    }
    /// Create read only session
    ///
    /// Create a read only session for a user (valid for 1 hour).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_read_only_session(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateReadOnlySessionIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateReadOnlySessionResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateReadOnlySessionRequest {
            r#type: "ACTIVITY_TYPE_CREATE_READ_ONLY_SESSION".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_read_only_session".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateReadOnlySessionResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create read write session
    ///
    /// Create a read write session for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_read_write_session(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateReadWriteSessionIntentV2,
    ) -> Result<
        ActivityResult<immutable_activity::CreateReadWriteSessionResultV2>,
        TurnkeyClientError,
    > {
        let request = external_activity::CreateReadWriteSessionRequest {
            r#type: "ACTIVITY_TYPE_CREATE_READ_WRITE_SESSION_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_read_write_session".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateReadWriteSessionResultV2(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Login with OAuth
    ///
    /// Create an Oauth session for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn oauth_login(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::OauthLoginIntent,
    ) -> Result<ActivityResult<immutable_activity::OauthLoginResult>, TurnkeyClientError> {
        let request = external_activity::OauthLoginRequest {
            r#type: "ACTIVITY_TYPE_OAUTH_LOGIN".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/oauth_login".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::OauthLoginResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Login with a stamp
    ///
    /// Create a session for a user through stamping client side (API key, wallet client, or passkey client).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn stamp_login(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::StampLoginIntent,
    ) -> Result<ActivityResult<immutable_activity::StampLoginResult>, TurnkeyClientError> {
        let request = external_activity::StampLoginRequest {
            r#type: "ACTIVITY_TYPE_STAMP_LOGIN".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/stamp_login".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::StampLoginResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Login with OTP
    ///
    /// Create an OTP session for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn otp_login(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::OtpLoginIntentV2,
    ) -> Result<ActivityResult<immutable_activity::OtpLoginResult>, TurnkeyClientError> {
        let request = external_activity::OtpLoginRequest {
            r#type: "ACTIVITY_TYPE_OTP_LOGIN_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/otp_login".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::OtpLoginResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create private keys
    ///
    /// Create new private keys.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_private_keys(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreatePrivateKeysIntentV2,
    ) -> Result<ActivityResult<immutable_activity::CreatePrivateKeysResultV2>, TurnkeyClientError>
    {
        let request = external_activity::CreatePrivateKeysRequest {
            r#type: "ACTIVITY_TYPE_CREATE_PRIVATE_KEYS_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_private_keys".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreatePrivateKeysResultV2(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get private key
    ///
    /// Get details about a private key.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_private_key(
        &self,
        request: coordinator::GetPrivateKeyRequest,
    ) -> Result<coordinator::GetPrivateKeyResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_private_key".to_string())
            .await
    }
    /// List private keys
    ///
    /// List all private keys within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_private_keys(
        &self,
        request: coordinator::GetPrivateKeysRequest,
    ) -> Result<coordinator::GetPrivateKeysResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_private_keys".to_string())
            .await
    }
    /// Create API keys
    ///
    /// Add API keys to an existing user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_api_keys(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateApiKeysIntentV2,
    ) -> Result<ActivityResult<immutable_activity::CreateApiKeysResult>, TurnkeyClientError> {
        let request = external_activity::CreateApiKeysRequest {
            r#type: "ACTIVITY_TYPE_CREATE_API_KEYS_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_api_keys".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateApiKeysResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete API keys
    ///
    /// Remove API keys from a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_api_keys(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteApiKeysIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteApiKeysResult>, TurnkeyClientError> {
        let request = external_activity::DeleteApiKeysRequest {
            r#type: "ACTIVITY_TYPE_DELETE_API_KEYS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_api_keys".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteApiKeysResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get OAuth providers
    ///
    /// Get details about Oauth providers for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_oauth_providers(
        &self,
        request: coordinator::GetOauthProvidersRequest,
    ) -> Result<coordinator::GetOauthProvidersResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_oauth_providers".to_string())
            .await
    }
    /// Get API keys
    ///
    /// Get details about API keys for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_api_keys(
        &self,
        request: coordinator::GetApiKeysRequest,
    ) -> Result<coordinator::GetApiKeysResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_api_keys".to_string())
            .await
    }
    /// List Fiat Off Ramp quotes
    ///
    /// Quote enabled fiat off-ramp providers for a sell. Returns one quote per payment method the provider can offer for this route. Providers and methods that cannot serve the route are omitted.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_fiat_off_ramp_quotes(
        &self,
        request: coordinator::GetFiatOffRampQuotesRequest,
    ) -> Result<coordinator::GetFiatOffRampQuotesResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_fiat_off_ramp_quotes".to_string(),
        )
        .await
    }
    /// Create Fiat Off Ramp Session
    ///
    /// Open a fiat off-ramp session for a saved quote.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_fiat_off_ramp_session(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateFiatOffRampSessionIntent,
    ) -> Result<
        ActivityResult<immutable_activity::CreateFiatOffRampSessionResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::CreateFiatOffRampSessionRequest {
            r#type: "ACTIVITY_TYPE_CREATE_FIAT_OFF_RAMP_SESSION".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_fiat_off_ramp_session".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateFiatOffRampSessionResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get On Ramp transaction status
    ///
    /// Get the status of an on ramp transaction.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_on_ramp_transaction_status(
        &self,
        request: coordinator::GetOnRampTransactionStatusRequest,
    ) -> Result<coordinator::GetOnRampTransactionStatusResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_onramp_transaction_status".to_string(),
        )
        .await
    }
    /// Get send transaction status
    ///
    /// Get the status of a send transaction request.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_send_transaction_status(
        &self,
        request: coordinator::GetSendTransactionStatusRequest,
    ) -> Result<coordinator::GetSendTransactionStatusResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_send_transaction_status".to_string(),
        )
        .await
    }
    /// Get API key
    ///
    /// Get details about an API key.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_api_key(
        &self,
        request: coordinator::GetApiKeyRequest,
    ) -> Result<coordinator::GetApiKeyResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_api_key".to_string())
            .await
    }
    /// Create authenticators
    ///
    /// Create authenticators to authenticate requests to Turnkey.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_authenticators(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateAuthenticatorsIntentV2,
    ) -> Result<ActivityResult<immutable_activity::CreateAuthenticatorsResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateAuthenticatorsRequest {
            r#type: "ACTIVITY_TYPE_CREATE_AUTHENTICATORS_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_authenticators".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateAuthenticatorsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete authenticators
    ///
    /// Remove authenticators from a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_authenticators(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteAuthenticatorsIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteAuthenticatorsResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteAuthenticatorsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_AUTHENTICATORS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_authenticators".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteAuthenticatorsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create wallet authenticators
    ///
    /// Add wallet authenticators to an existing user. Omit verification_token to attach unverified.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_wallet_authenticators(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateWalletAuthenticatorsIntent,
    ) -> Result<
        ActivityResult<immutable_activity::CreateWalletAuthenticatorsResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::CreateWalletAuthenticatorsRequest {
            r#type: "ACTIVITY_TYPE_CREATE_WALLET_AUTHENTICATORS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_wallet_authenticators".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateWalletAuthenticatorsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete wallet authenticators
    ///
    /// Remove wallet authenticators from a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_wallet_authenticators(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteWalletAuthenticatorsIntent,
    ) -> Result<
        ActivityResult<immutable_activity::DeleteWalletAuthenticatorsResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::DeleteWalletAuthenticatorsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_WALLET_AUTHENTICATORS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_wallet_authenticators".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteWalletAuthenticatorsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get wallet authenticators
    ///
    /// Get wallet authenticators for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_wallet_authenticators(
        &self,
        request: coordinator::GetWalletAuthenticatorsRequest,
    ) -> Result<coordinator::GetWalletAuthenticatorsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_wallet_authenticators".to_string(),
        )
        .await
    }
    /// Get authenticators
    ///
    /// Get details about authenticators for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_authenticators(
        &self,
        request: coordinator::GetAuthenticatorsRequest,
    ) -> Result<coordinator::GetAuthenticatorsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_authenticators".to_string())
            .await
    }
    /// Get authenticator
    ///
    /// Get details about an authenticator.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_authenticator(
        &self,
        request: coordinator::GetAuthenticatorRequest,
    ) -> Result<coordinator::GetAuthenticatorResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_authenticator".to_string())
            .await
    }
    /// Create invitations
    ///
    /// Create invitations to join an existing organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_invitations(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateInvitationsIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateInvitationsResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateInvitationsRequest {
            r#type: "ACTIVITY_TYPE_CREATE_INVITATIONS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_invitations".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateInvitationsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete invitation
    ///
    /// Delete an existing invitation.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_invitation(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteInvitationIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteInvitationResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteInvitationRequest {
            r#type: "ACTIVITY_TYPE_DELETE_INVITATION".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_invitation".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteInvitationResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create users
    ///
    /// Create users in an existing organization. Each user must have at least one valid credential: an API key, an authenticator, an OAuth provider, or an email or phone number with a login method enabled on the organization (email, email OTP, or SMS).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_users(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateUsersIntentV4,
    ) -> Result<ActivityResult<immutable_activity::CreateUsersResult>, TurnkeyClientError> {
        let request = external_activity::CreateUsersRequest {
            r#type: "ACTIVITY_TYPE_CREATE_USERS_V4".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_users".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateUsersResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update user
    ///
    /// Update a user in an existing organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_user(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateUserIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateUserResult>, TurnkeyClientError> {
        let request = external_activity::UpdateUserRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_USER".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/update_user".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateUserResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update user's name
    ///
    /// Update a user's name in an existing organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_user_name(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateUserNameIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateUserNameResult>, TurnkeyClientError> {
        let request = external_activity::UpdateUserNameRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_USER_NAME".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/update_user_name".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateUserNameResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update user's email
    ///
    /// Update a user's email in an existing organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_user_email(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateUserEmailIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateUserEmailResult>, TurnkeyClientError> {
        let request = external_activity::UpdateUserEmailRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_USER_EMAIL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/update_user_email".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateUserEmailResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update user's phone number
    ///
    /// Update a user's phone number in an existing organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_user_phone_number(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateUserPhoneNumberIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateUserPhoneNumberResult>, TurnkeyClientError>
    {
        let request = external_activity::UpdateUserPhoneNumberRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_USER_PHONE_NUMBER".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/update_user_phone_number".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateUserPhoneNumberResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create user tag
    ///
    /// Create a user tag and add it to users.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_user_tag(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateUserTagIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateUserTagResult>, TurnkeyClientError> {
        let request = external_activity::CreateUserTagRequest {
            r#type: "ACTIVITY_TYPE_CREATE_USER_TAG".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_user_tag".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateUserTagResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create private key tag
    ///
    /// Create a private key tag and add it to private keys.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_private_key_tag(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreatePrivateKeyTagIntent,
    ) -> Result<ActivityResult<immutable_activity::CreatePrivateKeyTagResult>, TurnkeyClientError>
    {
        let request = external_activity::CreatePrivateKeyTagRequest {
            r#type: "ACTIVITY_TYPE_CREATE_PRIVATE_KEY_TAG".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_private_key_tag".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreatePrivateKeyTagResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update user tag
    ///
    /// Update human-readable name or associated users. Note that this activity is atomic: all of the updates will succeed at once, or all of them will fail.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_user_tag(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateUserTagIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateUserTagResult>, TurnkeyClientError> {
        let request = external_activity::UpdateUserTagRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_USER_TAG".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/update_user_tag".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateUserTagResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List user tags
    ///
    /// List all user tags within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_user_tags(
        &self,
        request: coordinator::ListUserTagsRequest,
    ) -> Result<coordinator::ListUserTagsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_user_tags".to_string())
            .await
    }
    /// Delete user tags
    ///
    /// Delete user tags within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_user_tags(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteUserTagsIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteUserTagsResult>, TurnkeyClientError> {
        let request = external_activity::DeleteUserTagsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_USER_TAGS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_user_tags".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteUserTagsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update private key tag
    ///
    /// Update human-readable name or associated private keys. Note that this activity is atomic: all of the updates will succeed at once, or all of them will fail.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_private_key_tag(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdatePrivateKeyTagIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdatePrivateKeyTagResult>, TurnkeyClientError>
    {
        let request = external_activity::UpdatePrivateKeyTagRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_PRIVATE_KEY_TAG".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/update_private_key_tag".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdatePrivateKeyTagResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List private key tags
    ///
    /// List all private key tags within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_private_key_tags(
        &self,
        request: coordinator::ListPrivateKeyTagsRequest,
    ) -> Result<coordinator::ListPrivateKeyTagsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_private_key_tags".to_string(),
        )
        .await
    }
    /// Delete private key tags
    ///
    /// Delete private key tags within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_private_key_tags(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeletePrivateKeyTagsIntent,
    ) -> Result<ActivityResult<immutable_activity::DeletePrivateKeyTagsResult>, TurnkeyClientError>
    {
        let request = external_activity::DeletePrivateKeyTagsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_PRIVATE_KEY_TAGS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_private_key_tags".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeletePrivateKeyTagsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Sign raw payload
    ///
    /// Sign a raw payload.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn sign_raw_payload(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SignRawPayloadIntentV2,
    ) -> Result<ActivityResult<immutable_activity::SignRawPayloadResult>, TurnkeyClientError> {
        let request = external_activity::SignRawPayloadRequest {
            r#type: "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/sign_raw_payload".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SignRawPayloadResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Sign raw payloads
    ///
    /// Sign multiple raw payloads with the same signing parameters.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn sign_raw_payloads(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SignRawPayloadsIntent,
    ) -> Result<ActivityResult<immutable_activity::SignRawPayloadsResult>, TurnkeyClientError> {
        let request = external_activity::SignRawPayloadsRequest {
            r#type: "ACTIVITY_TYPE_SIGN_RAW_PAYLOADS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/sign_raw_payloads".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SignRawPayloadsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Sign transaction
    ///
    /// Sign a transaction.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn sign_transaction(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SignTransactionIntentV2,
    ) -> Result<ActivityResult<immutable_activity::SignTransactionResult>, TurnkeyClientError> {
        let request = external_activity::SignTransactionRequest {
            r#type: "ACTIVITY_TYPE_SIGN_TRANSACTION_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/sign_transaction".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SignTransactionResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create smart contract interface
    ///
    /// Create an ABI/IDL in JSON.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_smart_contract_interface(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateSmartContractInterfaceIntent,
    ) -> Result<
        ActivityResult<immutable_activity::CreateSmartContractInterfaceResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::CreateSmartContractInterfaceRequest {
            r#type: "ACTIVITY_TYPE_CREATE_SMART_CONTRACT_INTERFACE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_smart_contract_interface".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateSmartContractInterfaceResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete smart contract interface
    ///
    /// Delete a smart contract interface.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_smart_contract_interface(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteSmartContractInterfaceIntent,
    ) -> Result<
        ActivityResult<immutable_activity::DeleteSmartContractInterfaceResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::DeleteSmartContractInterfaceRequest {
            r#type: "ACTIVITY_TYPE_DELETE_SMART_CONTRACT_INTERFACE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_smart_contract_interface".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteSmartContractInterfaceResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List smart contract interfaces
    ///
    /// List all smart contract interfaces within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_smart_contract_interfaces(
        &self,
        request: coordinator::GetSmartContractInterfacesRequest,
    ) -> Result<coordinator::GetSmartContractInterfacesResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_smart_contract_interfaces".to_string(),
        )
        .await
    }
    /// Get smart contract interface
    ///
    /// Get details about a smart contract interface.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_smart_contract_interface(
        &self,
        request: coordinator::GetSmartContractInterfaceRequest,
    ) -> Result<coordinator::GetSmartContractInterfaceResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_smart_contract_interface".to_string(),
        )
        .await
    }
    /// Update root quorum
    ///
    /// Set the threshold and members of the root quorum. This activity must be approved by the current root quorum.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_root_quorum(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateRootQuorumIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateRootQuorumResult>, TurnkeyClientError>
    {
        let request = external_activity::UpdateRootQuorumRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_ROOT_QUORUM".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/update_root_quorum".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateRootQuorumResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create wallet
    ///
    /// Create a wallet and derive addresses.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_wallet(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateWalletIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateWalletResult>, TurnkeyClientError> {
        let request = external_activity::CreateWalletRequest {
            r#type: "ACTIVITY_TYPE_CREATE_WALLET".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_wallet".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateWalletResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List wallets
    ///
    /// List all wallets within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_wallets(
        &self,
        request: coordinator::GetWalletsRequest,
    ) -> Result<coordinator::GetWalletsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_wallets".to_string())
            .await
    }
    /// Get wallet
    ///
    /// Get details about a wallet.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_wallet(
        &self,
        request: coordinator::GetWalletRequest,
    ) -> Result<coordinator::GetWalletResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_wallet".to_string())
            .await
    }
    /// Create wallet accounts
    ///
    /// Derive additional addresses using an existing wallet.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_wallet_accounts(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateWalletAccountsIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateWalletAccountsResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateWalletAccountsRequest {
            r#type: "ACTIVITY_TYPE_CREATE_WALLET_ACCOUNTS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_wallet_accounts".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateWalletAccountsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List wallet accounts
    ///
    /// List all accounts within a wallet.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_wallet_accounts(
        &self,
        request: coordinator::GetWalletAccountsRequest,
    ) -> Result<coordinator::GetWalletAccountsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_wallet_accounts".to_string(),
        )
        .await
    }
    /// Get wallet account
    ///
    /// Get a single wallet account.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_wallet_account(
        &self,
        request: coordinator::GetWalletAccountRequest,
    ) -> Result<coordinator::GetWalletAccountResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_wallet_account".to_string())
            .await
    }
    /// Create sub-organization
    ///
    /// Create a new sub-organization. Each root user must have at least one valid credential: an API key, an authenticator, an OAuth provider, a wallet authenticator, or an email or phone number with a login method enabled on the sub-organization (email, email OTP, or SMS).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_sub_organization(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateSubOrganizationIntentV8,
    ) -> Result<ActivityResult<immutable_activity::CreateSubOrganizationResultV8>, TurnkeyClientError>
    {
        let request = external_activity::CreateSubOrganizationRequest {
            r#type: "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V8".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_sub_organization".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateSubOrganizationResultV8(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update organization name
    ///
    /// Update the name of an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_organization_name(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateOrganizationNameIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateOrganizationNameResult>, TurnkeyClientError>
    {
        let request = external_activity::UpdateOrganizationNameRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_ORGANIZATION_NAME".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/update_organization_name".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateOrganizationNameResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Init email recovery
    ///
    /// Initialize a new email recovery.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn init_user_email_recovery(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::InitUserEmailRecoveryIntentV2,
    ) -> Result<ActivityResult<immutable_activity::InitUserEmailRecoveryResult>, TurnkeyClientError>
    {
        let request = external_activity::InitUserEmailRecoveryRequest {
            r#type: "ACTIVITY_TYPE_INIT_USER_EMAIL_RECOVERY_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/init_user_email_recovery".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::InitUserEmailRecoveryResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Recover a user
    ///
    /// Complete the process of recovering a user by adding an authenticator.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn recover_user(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::RecoverUserIntent,
    ) -> Result<ActivityResult<immutable_activity::RecoverUserResult>, TurnkeyClientError> {
        let request = external_activity::RecoverUserRequest {
            r#type: "ACTIVITY_TYPE_RECOVER_USER".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/recover_user".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::RecoverUserResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Set organization feature
    ///
    /// Set an organization feature. This activity must be approved by the current root quorum.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn set_organization_feature(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SetOrganizationFeatureIntent,
    ) -> Result<ActivityResult<immutable_activity::SetOrganizationFeatureResult>, TurnkeyClientError>
    {
        let request = external_activity::SetOrganizationFeatureRequest {
            r#type: "ACTIVITY_TYPE_SET_ORGANIZATION_FEATURE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/set_organization_feature".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SetOrganizationFeatureResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Remove organization feature
    ///
    /// Remove an organization feature. This activity must be approved by the current root quorum.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn remove_organization_feature(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::RemoveOrganizationFeatureIntent,
    ) -> Result<
        ActivityResult<immutable_activity::RemoveOrganizationFeatureResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::RemoveOrganizationFeatureRequest {
            r#type: "ACTIVITY_TYPE_REMOVE_ORGANIZATION_FEATURE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/remove_organization_feature".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::RemoveOrganizationFeatureResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Export private key
    ///
    /// Export a private key.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn export_private_key(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ExportPrivateKeyIntent,
    ) -> Result<ActivityResult<immutable_activity::ExportPrivateKeyResult>, TurnkeyClientError>
    {
        let request = external_activity::ExportPrivateKeyRequest {
            r#type: "ACTIVITY_TYPE_EXPORT_PRIVATE_KEY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/export_private_key".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ExportPrivateKeyResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Export wallet
    ///
    /// Export a wallet.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn export_wallet(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ExportWalletIntent,
    ) -> Result<ActivityResult<immutable_activity::ExportWalletResult>, TurnkeyClientError> {
        let request = external_activity::ExportWalletRequest {
            r#type: "ACTIVITY_TYPE_EXPORT_WALLET".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/export_wallet".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ExportWalletResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Perform email auth
    ///
    /// Authenticate a user via email.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn email_auth(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::EmailAuthIntentV3,
    ) -> Result<ActivityResult<immutable_activity::EmailAuthResult>, TurnkeyClientError> {
        let request = external_activity::EmailAuthRequest {
            r#type: "ACTIVITY_TYPE_EMAIL_AUTH_V3".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/email_auth".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::EmailAuthResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Export wallet account
    ///
    /// Export a wallet account.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn export_wallet_account(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ExportWalletAccountIntent,
    ) -> Result<ActivityResult<immutable_activity::ExportWalletAccountResult>, TurnkeyClientError>
    {
        let request = external_activity::ExportWalletAccountRequest {
            r#type: "ACTIVITY_TYPE_EXPORT_WALLET_ACCOUNT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/export_wallet_account".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ExportWalletAccountResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Init Fiat On Ramp
    ///
    /// Deprecated: use CreateFiatOnRampSession with a quote from GetFiatOnRampQuotes.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn init_fiat_on_ramp(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::InitFiatOnRampIntent,
    ) -> Result<ActivityResult<immutable_activity::InitFiatOnRampResult>, TurnkeyClientError> {
        let request = external_activity::InitFiatOnRampRequest {
            r#type: "ACTIVITY_TYPE_INIT_FIAT_ON_RAMP".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/init_fiat_on_ramp".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::InitFiatOnRampResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create Fiat On Ramp Session
    ///
    /// Open a fiat on-ramp session for a saved quote.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_fiat_on_ramp_session(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateFiatOnRampSessionIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateFiatOnRampSessionResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateFiatOnRampSessionRequest {
            r#type: "ACTIVITY_TYPE_CREATE_FIAT_ON_RAMP_SESSION".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_fiat_on_ramp_session".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateFiatOnRampSessionResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Init import wallet
    ///
    /// Initialize a new wallet import.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn init_import_wallet(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::InitImportWalletIntent,
    ) -> Result<ActivityResult<immutable_activity::InitImportWalletResult>, TurnkeyClientError>
    {
        let request = external_activity::InitImportWalletRequest {
            r#type: "ACTIVITY_TYPE_INIT_IMPORT_WALLET".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/init_import_wallet".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::InitImportWalletResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Import wallet
    ///
    /// Import a wallet.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn import_wallet(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ImportWalletIntent,
    ) -> Result<ActivityResult<immutable_activity::ImportWalletResult>, TurnkeyClientError> {
        let request = external_activity::ImportWalletRequest {
            r#type: "ACTIVITY_TYPE_IMPORT_WALLET".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/import_wallet".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ImportWalletResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Init import private key
    ///
    /// Initialize a new private key import.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn init_import_private_key(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::InitImportPrivateKeyIntent,
    ) -> Result<ActivityResult<immutable_activity::InitImportPrivateKeyResult>, TurnkeyClientError>
    {
        let request = external_activity::InitImportPrivateKeyRequest {
            r#type: "ACTIVITY_TYPE_INIT_IMPORT_PRIVATE_KEY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/init_import_private_key".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::InitImportPrivateKeyResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Import private key
    ///
    /// Import a private key.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn import_private_key(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ImportPrivateKeyIntent,
    ) -> Result<ActivityResult<immutable_activity::ImportPrivateKeyResult>, TurnkeyClientError>
    {
        let request = external_activity::ImportPrivateKeyRequest {
            r#type: "ACTIVITY_TYPE_IMPORT_PRIVATE_KEY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/import_private_key".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ImportPrivateKeyResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// OAuth
    ///
    /// Authenticate a user with an OIDC token (Oauth).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn oauth(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::OauthIntent,
    ) -> Result<ActivityResult<immutable_activity::OauthResult>, TurnkeyClientError> {
        let request = external_activity::OauthRequest {
            r#type: "ACTIVITY_TYPE_OAUTH".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/oauth".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::OauthResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Init generic OTP
    ///
    /// Initiate a generic OTP activity.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn init_otp(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::InitOtpIntentV3,
    ) -> Result<ActivityResult<immutable_activity::InitOtpResultV2>, TurnkeyClientError> {
        let request = external_activity::InitOtpRequest {
            r#type: "ACTIVITY_TYPE_INIT_OTP_V3".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/init_otp".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::InitOtpResultV2(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Verify wallet authenticator
    ///
    /// Verify a SIWE or SIWS login and return an enclave-signed wallet verification token.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn verify_wallet_authenticator(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::VerifyWalletAuthenticatorIntent,
    ) -> Result<
        ActivityResult<immutable_activity::VerifyWalletAuthenticatorResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::VerifyWalletAuthenticatorRequest {
            r#type: "ACTIVITY_TYPE_VERIFY_WALLET_AUTHENTICATOR".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/verify_wallet_authenticator".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::VerifyWalletAuthenticatorResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Verify generic OTP
    ///
    /// Verify a generic OTP.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn verify_otp(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::VerifyOtpIntentV2,
    ) -> Result<ActivityResult<immutable_activity::VerifyOtpResult>, TurnkeyClientError> {
        let request = external_activity::VerifyOtpRequest {
            r#type: "ACTIVITY_TYPE_VERIFY_OTP_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/verify_otp".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::VerifyOtpResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Init OTP auth
    ///
    /// Initiate an OTP auth activity.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn init_otp_auth(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::InitOtpAuthIntentV3,
    ) -> Result<ActivityResult<immutable_activity::InitOtpAuthResultV2>, TurnkeyClientError> {
        let request = external_activity::InitOtpAuthRequest {
            r#type: "ACTIVITY_TYPE_INIT_OTP_AUTH_V3".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/init_otp_auth".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::InitOtpAuthResultV2(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// OTP auth
    ///
    /// Authenticate a user with an OTP code sent via email or SMS.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn otp_auth(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::OtpAuthIntent,
    ) -> Result<ActivityResult<immutable_activity::OtpAuthResult>, TurnkeyClientError> {
        let request = external_activity::OtpAuthRequest {
            r#type: "ACTIVITY_TYPE_OTP_AUTH".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/otp_auth".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::OtpAuthResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create OAuth providers
    ///
    /// Create Oauth providers for a specified user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_oauth_providers(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateOauthProvidersIntentV2,
    ) -> Result<ActivityResult<immutable_activity::CreateOauthProvidersResultV2>, TurnkeyClientError>
    {
        let request = external_activity::CreateOauthProvidersRequest {
            r#type: "ACTIVITY_TYPE_CREATE_OAUTH_PROVIDERS_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_oauth_providers".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateOauthProvidersResultV2(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete OAuth providers
    ///
    /// Remove Oauth providers for a specified user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_oauth_providers(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteOauthProvidersIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteOauthProvidersResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteOauthProvidersRequest {
            r#type: "ACTIVITY_TYPE_DELETE_OAUTH_PROVIDERS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_oauth_providers".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteOauthProvidersResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get configs
    ///
    /// Get quorum settings and features for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_organization_configs(
        &self,
        request: coordinator::GetOrganizationConfigsRequest,
    ) -> Result<coordinator::GetOrganizationConfigsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_organization_configs".to_string(),
        )
        .await
    }
    /// Delete private keys
    ///
    /// Delete private keys for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_private_keys(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeletePrivateKeysIntent,
    ) -> Result<ActivityResult<immutable_activity::DeletePrivateKeysResult>, TurnkeyClientError>
    {
        let request = external_activity::DeletePrivateKeysRequest {
            r#type: "ACTIVITY_TYPE_DELETE_PRIVATE_KEYS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_private_keys".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeletePrivateKeysResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update wallet
    ///
    /// Update a wallet for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_wallet(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateWalletIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateWalletResult>, TurnkeyClientError> {
        let request = external_activity::UpdateWalletRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_WALLET".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/update_wallet".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateWalletResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete wallets
    ///
    /// Delete wallets for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_wallets(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteWalletsIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteWalletsResult>, TurnkeyClientError> {
        let request = external_activity::DeleteWalletsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_WALLETS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_wallets".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteWalletsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete sub-organization
    ///
    /// Delete a sub-organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_sub_organization(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteSubOrganizationIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteSubOrganizationResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteSubOrganizationRequest {
            r#type: "ACTIVITY_TYPE_DELETE_SUB_ORGANIZATION".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_sub_organization".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteSubOrganizationResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get policy evaluations
    ///
    /// Get the policy evaluations for an activity.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_policy_evaluations(
        &self,
        request: coordinator::GetPolicyEvaluationsRequest,
    ) -> Result<coordinator::GetPolicyEvaluationsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_policy_evaluations".to_string(),
        )
        .await
    }
    /// Create an OAuth 2.0 credential
    ///
    /// Enable authentication for end users with an OAuth 2.0 provider.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_oauth2_credential(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateOauth2CredentialIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateOauth2CredentialResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateOauth2CredentialRequest {
            r#type: "ACTIVITY_TYPE_CREATE_OAUTH2_CREDENTIAL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_oauth2_credential".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateOauth2CredentialResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update an OAuth 2.0 credential
    ///
    /// Update an OAuth 2.0 provider credential.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_oauth2_credential(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateOauth2CredentialIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateOauth2CredentialResult>, TurnkeyClientError>
    {
        let request = external_activity::UpdateOauth2CredentialRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_OAUTH2_CREDENTIAL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/update_oauth2_credential".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateOauth2CredentialResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete an OAuth 2.0 credential
    ///
    /// Disable authentication for end users with an OAuth 2.0 provider.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_oauth2_credential(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteOauth2CredentialIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteOauth2CredentialResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteOauth2CredentialRequest {
            r#type: "ACTIVITY_TYPE_DELETE_OAUTH2_CREDENTIAL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_oauth2_credential".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteOauth2CredentialResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create webhook endpoint
    ///
    /// Create a webhook endpoint for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_webhook_endpoint(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateWebhookEndpointIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateWebhookEndpointResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateWebhookEndpointRequest {
            r#type: "ACTIVITY_TYPE_CREATE_WEBHOOK_ENDPOINT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_webhook_endpoint".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateWebhookEndpointResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update webhook endpoint
    ///
    /// Update a webhook endpoint for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_webhook_endpoint(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateWebhookEndpointIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateWebhookEndpointResult>, TurnkeyClientError>
    {
        let request = external_activity::UpdateWebhookEndpointRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_WEBHOOK_ENDPOINT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/update_webhook_endpoint".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateWebhookEndpointResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete webhook endpoint
    ///
    /// Delete a webhook endpoint for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_webhook_endpoint(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteWebhookEndpointIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteWebhookEndpointResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteWebhookEndpointRequest {
            r#type: "ACTIVITY_TYPE_DELETE_WEBHOOK_ENDPOINT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_webhook_endpoint".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteWebhookEndpointResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get a specific Boot Proof
    ///
    /// Get the Boot Proof for a given ephemeral key.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_boot_proof(
        &self,
        request: coordinator::GetBootProofRequest,
    ) -> Result<coordinator::BootProofResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_boot_proof".to_string())
            .await
    }
    /// Get the latest Boot Proof for an app
    ///
    /// Get the latest Boot Proof for a given enclave app name.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_latest_boot_proof(
        &self,
        request: coordinator::GetLatestBootProofRequest,
    ) -> Result<coordinator::BootProofResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_latest_boot_proof".to_string(),
        )
        .await
    }
    /// List App Proofs for an activity
    ///
    /// List the App Proofs for the given activity.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_app_proofs(
        &self,
        request: coordinator::GetAppProofsRequest,
    ) -> Result<coordinator::GetAppProofsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_app_proofs".to_string())
            .await
    }
    /// List OAuth 2.0 credentials
    ///
    /// List all OAuth 2.0 credentials within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_oauth2_credentials(
        &self,
        request: coordinator::ListOauth2CredentialsRequest,
    ) -> Result<coordinator::ListOauth2CredentialsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_oauth2_credentials".to_string(),
        )
        .await
    }
    /// List webhook endpoints
    ///
    /// List webhook endpoints within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_webhook_endpoints(
        &self,
        request: coordinator::ListWebhookEndpointsRequest,
    ) -> Result<coordinator::ListWebhookEndpointsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_webhook_endpoints".to_string(),
        )
        .await
    }
    /// Get OAuth 2.0 credential
    ///
    /// Get details about an OAuth 2.0 credential.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_oauth2_credential(
        &self,
        request: coordinator::GetOauth2CredentialRequest,
    ) -> Result<coordinator::GetOauth2CredentialResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_oauth2_credential".to_string(),
        )
        .await
    }
    /// Initialize OAuth 2.0 authentication
    ///
    /// Create an encryption target for confidential OAuth 2.0 authentication inputs.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn init_oauth2_authenticate(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::InitOauth2AuthenticateIntent,
    ) -> Result<ActivityResult<immutable_activity::InitOauth2AuthenticateResult>, TurnkeyClientError>
    {
        let request = external_activity::InitOauth2AuthenticateRequest {
            r#type: "ACTIVITY_TYPE_INIT_OAUTH2_AUTHENTICATE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/init_oauth2_authenticate".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::InitOauth2AuthenticateResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// OAuth 2.0 authentication
    ///
    /// Authenticate a user with an OAuth 2.0 provider and receive an OIDC token to use with the LoginWithOAuth or CreateSubOrganization activities.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn oauth2_authenticate(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::Oauth2AuthenticateIntentV2,
    ) -> Result<ActivityResult<immutable_activity::Oauth2AuthenticateResult>, TurnkeyClientError>
    {
        let request = external_activity::Oauth2AuthenticateRequest {
            r#type: "ACTIVITY_TYPE_OAUTH2_AUTHENTICATE_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/oauth2_authenticate".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::Oauth2AuthenticateResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete wallet accounts
    ///
    /// Delete wallet accounts for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_wallet_accounts(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteWalletAccountsIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteWalletAccountsResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteWalletAccountsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_WALLET_ACCOUNTS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_wallet_accounts".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteWalletAccountsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create a Fiat On Ramp credential
    ///
    /// Deprecated: use CreateFiatRampCredential.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_fiat_on_ramp_credential(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateFiatOnRampCredentialIntent,
    ) -> Result<
        ActivityResult<immutable_activity::CreateFiatOnRampCredentialResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::CreateFiatOnRampCredentialRequest {
            r#type: "ACTIVITY_TYPE_CREATE_FIAT_ON_RAMP_CREDENTIAL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_fiat_on_ramp_credential".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateFiatOnRampCredentialResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update a Fiat On Ramp credential
    ///
    /// Deprecated: use UpdateFiatRampCredential.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_fiat_on_ramp_credential(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateFiatOnRampCredentialIntent,
    ) -> Result<
        ActivityResult<immutable_activity::UpdateFiatOnRampCredentialResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::UpdateFiatOnRampCredentialRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_FIAT_ON_RAMP_CREDENTIAL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/update_fiat_on_ramp_credential".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateFiatOnRampCredentialResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create a Fiat Ramp credential
    ///
    /// Create a fiat ramp provider credential.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_fiat_ramp_credential(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateFiatRampCredentialIntent,
    ) -> Result<
        ActivityResult<immutable_activity::CreateFiatRampCredentialResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::CreateFiatRampCredentialRequest {
            r#type: "ACTIVITY_TYPE_CREATE_FIAT_RAMP_CREDENTIAL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_fiat_ramp_credential".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateFiatRampCredentialResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update a Fiat Ramp credential
    ///
    /// Update a fiat ramp provider credential.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_fiat_ramp_credential(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateFiatRampCredentialIntent,
    ) -> Result<
        ActivityResult<immutable_activity::UpdateFiatRampCredentialResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::UpdateFiatRampCredentialRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_FIAT_RAMP_CREDENTIAL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/update_fiat_ramp_credential".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateFiatRampCredentialResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete a Fiat On Ramp credential
    ///
    /// Delete a fiat on ramp provider credential.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_fiat_on_ramp_credential(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteFiatOnRampCredentialIntent,
    ) -> Result<
        ActivityResult<immutable_activity::DeleteFiatOnRampCredentialResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::DeleteFiatOnRampCredentialRequest {
            r#type: "ACTIVITY_TYPE_DELETE_FIAT_ON_RAMP_CREDENTIAL".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_fiat_on_ramp_credential".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteFiatOnRampCredentialResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List Fiat On Ramp credentials
    ///
    /// List all fiat on ramp provider credentials within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_fiat_on_ramp_credentials(
        &self,
        request: coordinator::ListFiatOnRampCredentialsRequest,
    ) -> Result<coordinator::ListFiatOnRampCredentialsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_fiat_on_ramp_credentials".to_string(),
        )
        .await
    }
    /// List Fiat On Ramp quotes
    ///
    /// Quote enabled fiat on-ramp providers for a buy. Returns one quote per payment method the provider can offer for this route. Providers and methods that cannot serve the route are omitted.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_fiat_on_ramp_quotes(
        &self,
        request: coordinator::GetFiatOnRampQuotesRequest,
    ) -> Result<coordinator::GetFiatOnRampQuotesResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_fiat_on_ramp_quotes".to_string(),
        )
        .await
    }
    /// Broadcast EVM transaction
    ///
    /// Submit a transaction intent describing an EVM transaction you would like to broadcast.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn eth_send_transaction(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::EthSendTransactionIntent,
    ) -> Result<ActivityResult<immutable_activity::EthSendTransactionResult>, TurnkeyClientError>
    {
        #[derive(::serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        struct PinnedActivityRequest<P> {
            r#type: String,
            timestamp_ms: String,
            organization_id: String,
            parameters: Option<P>,
            #[serde(skip_serializing_if = "Option::is_none")]
            generate_app_proofs: Option<bool>,
        }
        let request = PinnedActivityRequest {
            r#type: "ACTIVITY_TYPE_ETH_SEND_TRANSACTION".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/eth_send_transaction".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::EthSendTransactionResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Broadcast SVM transaction
    ///
    /// Submit a transaction intent describing an SVM transaction you would like to broadcast. Supports single- and multi-signer intents via activity type versioning.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn sol_send_transaction(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SolSendTransactionIntentV2,
    ) -> Result<ActivityResult<immutable_activity::SolSendTransactionResultV2>, TurnkeyClientError>
    {
        let request = external_activity::SolSendTransactionRequest {
            r#type: "ACTIVITY_TYPE_SOL_SEND_TRANSACTION_V2".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/sol_send_transaction".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SolSendTransactionResultV2(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Deploy Earn wrapper
    ///
    /// Enable a yield vault for an organization by deploying its fee wrapper. Must be called before any deposits into the vault.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn earn_deploy_wrapper(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::EarnDeployWrapperIntent,
    ) -> Result<ActivityResult<immutable_activity::EarnDeployWrapperResult>, TurnkeyClientError>
    {
        let request = external_activity::EarnDeployWrapperRequest {
            r#type: "ACTIVITY_TYPE_EARN_DEPLOY_WRAPPER".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/earn_deploy_wrapper".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::EarnDeployWrapperResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Deposit into Earn vault
    ///
    /// Deposit assets from a wallet into an enabled yield vault.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn earn_deposit(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::EarnDepositIntent,
    ) -> Result<ActivityResult<immutable_activity::EarnDepositResult>, TurnkeyClientError> {
        let request = external_activity::EarnDepositRequest {
            r#type: "ACTIVITY_TYPE_EARN_DEPOSIT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/earn_deposit".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::EarnDepositResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Withdraw from Earn vault
    ///
    /// Withdraw assets or redeem shares from an enabled yield vault.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn earn_withdraw(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::EarnWithdrawIntent,
    ) -> Result<ActivityResult<immutable_activity::EarnWithdrawResult>, TurnkeyClientError> {
        let request = external_activity::EarnWithdrawRequest {
            r#type: "ACTIVITY_TYPE_EARN_WITHDRAW".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/earn_withdraw".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::EarnWithdrawResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Set Earn wrapper state
    ///
    /// Enable or disable deposits to a deployed Earn wrapper. Withdrawals are always allowed.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn earn_set_wrapper_state(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::EarnSetWrapperStateIntent,
    ) -> Result<ActivityResult<immutable_activity::EarnSetWrapperStateResult>, TurnkeyClientError>
    {
        let request = external_activity::EarnSetWrapperStateRequest {
            r#type: "ACTIVITY_TYPE_EARN_SET_WRAPPER_STATE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/earn_set_wrapper_state".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::EarnSetWrapperStateResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Claim Earn fees
    ///
    /// Claim earn fees through the activity pipeline.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn claim_earn_fees(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ClaimEarnFeesIntent,
    ) -> Result<ActivityResult<immutable_activity::ClaimEarnFeesResult>, TurnkeyClientError> {
        let request = external_activity::ClaimEarnFeesRequest {
            r#type: "ACTIVITY_TYPE_CLAIM_EARN_FEES".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/claim_earn_fees".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ClaimEarnFeesResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Claim Earn rewards
    ///
    /// Claim the Merkl protocol rewards attributed to a wallet's Earn positions. The claim is signed by the wallet itself and every reward token is transferred to it; see ListEarnRewards for what is claimable.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn earn_claim_rewards(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::EarnClaimRewardsIntent,
    ) -> Result<ActivityResult<immutable_activity::EarnClaimRewardsResult>, TurnkeyClientError>
    {
        let request = external_activity::EarnClaimRewardsRequest {
            r#type: "ACTIVITY_TYPE_EARN_CLAIM_REWARDS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/earn_claim_rewards".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::EarnClaimRewardsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get Earn vault catalog
    ///
    /// Get the catalog of all wrappable yield vaults across supported chains, enriched with live TVL and APY. Annotates which vaults the organization has already enabled.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_earn_vaults(
        &self,
        request: coordinator::ListEarnVaultsRequest,
    ) -> Result<coordinator::ListEarnVaultsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_earn_vaults".to_string())
            .await
    }
    /// Get Earn enabled vaults
    ///
    /// Get the organization's deployed wrappers with on-chain total deposited and live APY. The management view, distinct from per-wallet positions.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_earn_enabled_vaults(
        &self,
        request: coordinator::ListEarnEnabledVaultsRequest,
    ) -> Result<coordinator::ListEarnEnabledVaultsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_earn_enabled_vaults".to_string(),
        )
        .await
    }
    /// Get Earn positions
    ///
    /// Get the active Earn positions for a specific wallet, including current value, cost basis, yield, and projected fees.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_earn_positions(
        &self,
        request: coordinator::ListEarnPositionsRequest,
    ) -> Result<coordinator::ListEarnPositionsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_earn_positions".to_string())
            .await
    }
    /// List Earn rewards
    ///
    /// List the protocol rewards (e.g. MORPHO and third-party campaign tokens, distributed off-chain via Merkl) attributed to a wallet: claimable, lifetime claimed, and pending amounts per reward token.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_earn_rewards(
        &self,
        request: coordinator::ListEarnRewardsRequest,
    ) -> Result<coordinator::ListEarnRewardsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_earn_rewards".to_string())
            .await
    }
    /// Get Earn withdraw status
    ///
    /// Poll the status of a withdrawal by its withdraw_request_id.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_earn_withdraw_status(
        &self,
        request: coordinator::GetEarnWithdrawStatusRequest,
    ) -> Result<coordinator::GetEarnWithdrawStatusResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_earn_withdraw_status".to_string(),
        )
        .await
    }
    /// Get Earn deposit status
    ///
    /// Poll the status of a deposit by its deposit_request_id (for the async/sponsored deposit path).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_earn_deposit_status(
        &self,
        request: coordinator::GetEarnDepositStatusRequest,
    ) -> Result<coordinator::GetEarnDepositStatusResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_earn_deposit_status".to_string(),
        )
        .await
    }
    /// Get Earn claim fees status
    ///
    /// Poll the status of a fee claim by its claim_request_id.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_claim_earn_fees_status(
        &self,
        request: coordinator::GetClaimEarnFeesStatusRequest,
    ) -> Result<coordinator::GetClaimEarnFeesStatusResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_claim_earn_fees_status".to_string(),
        )
        .await
    }
    /// Get Earn claim rewards status
    ///
    /// Poll the status of a rewards claim by its claim_request_id.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_earn_claim_rewards_status(
        &self,
        request: coordinator::GetEarnClaimRewardsStatusRequest,
    ) -> Result<coordinator::GetEarnClaimRewardsStatusResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_earn_claim_rewards_status".to_string(),
        )
        .await
    }
    /// Get Earn deploy status
    ///
    /// Poll the status of a wrapper deployment by its deploy_request_id.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_earn_deploy_status(
        &self,
        request: coordinator::GetEarnDeployStatusRequest,
    ) -> Result<coordinator::GetEarnDeployStatusResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_earn_deploy_status".to_string(),
        )
        .await
    }
    /// Create Swap quote
    ///
    /// Create a swap quote. Asset chains are derived from CAIP-19 asset IDs; cross-chain quotes are supported. Requests must use ACTIVITY_TYPE_CREATE_SWAP_QUOTE_V3, which returns its quotes in createSwapQuoteResultV2.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_swap_quote(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateSwapQuoteIntentV3,
    ) -> Result<ActivityResult<immutable_activity::CreateSwapQuoteResultV2>, TurnkeyClientError>
    {
        let request = external_activity::CreateSwapQuoteRequest {
            r#type: "ACTIVITY_TYPE_CREATE_SWAP_QUOTE_V3".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_swap_quote".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateSwapQuoteResultV2(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get Swap status
    ///
    /// Poll the status of a swap by its swap_request_id. Covers same-chain and cross-chain swaps.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_swap_status(
        &self,
        request: coordinator::GetSwapStatusRequest,
    ) -> Result<coordinator::GetSwapStatusResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_swap_status".to_string())
            .await
    }
    /// Get indicative swap quote
    ///
    /// Preview the provider's current price for a swap without creating an activity. The quote is not binding and has no quote ID: a market swap executed later fetches its own quote, so its price can differ.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_indicative_swap_quote(
        &self,
        request: coordinator::GetIndicativeSwapQuoteRequest,
    ) -> Result<coordinator::GetIndicativeSwapQuoteResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_indicative_swap_quote".to_string(),
        )
        .await
    }
    /// Execute Swap
    ///
    /// Execute a swap through the activity pipeline and Turnkey broadcasting. With bound_quote, execution is bound to the quote create_swap_quote returned. With market, the swap executes at the provider's price when the activity is approved, within slippage_bps and min_output_amount; use get_indicative_swap_quote to preview that price. Requests must use ACTIVITY_TYPE_EXECUTE_SWAP_V4.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn execute_swap(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ExecuteSwapIntentV4,
    ) -> Result<ActivityResult<immutable_activity::ExecuteSwapResult>, TurnkeyClientError> {
        let request = external_activity::ExecuteSwapRequest {
            r#type: "ACTIVITY_TYPE_EXECUTE_SWAP_V4".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/execute_swap".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ExecuteSwapResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Claim Swap fees
    ///
    /// Claim swap fees through the activity pipeline.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn claim_swap_fees(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ClaimSwapFeesIntent,
    ) -> Result<ActivityResult<immutable_activity::ClaimSwapFeesResult>, TurnkeyClientError> {
        let request = external_activity::ClaimSwapFeesRequest {
            r#type: "ACTIVITY_TYPE_CLAIM_SWAP_FEES".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/claim_swap_fees".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ClaimSwapFeesResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Upsert Swap config
    ///
    /// Enable or disable swap configuration for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn upsert_swap_config(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpsertSwapConfigIntent,
    ) -> Result<ActivityResult<immutable_activity::UpsertSwapConfigResult>, TurnkeyClientError>
    {
        let request = external_activity::UpsertSwapConfigRequest {
            r#type: "ACTIVITY_TYPE_UPSERT_SWAP_CONFIG".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/upsert_swap_config".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpsertSwapConfigResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Upsert swap fee sponsorship limits
    ///
    /// Replace this feature's spending window. Requires the billing parent's signed permission and activity authorization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn upsert_swap_fee_sponsorship_limit_config(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpsertSwapFeeSponsorshipLimitConfigIntent,
    ) -> Result<
        ActivityResult<immutable_activity::UpsertSwapFeeSponsorshipLimitConfigResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::UpsertSwapFeeSponsorshipLimitConfigRequest {
            r#type: "ACTIVITY_TYPE_UPSERT_SWAP_FEE_SPONSORSHIP_LIMIT_CONFIG".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/upsert_swap_fee_sponsorship_limit_config".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpsertSwapFeeSponsorshipLimitConfigResult(res) => {
                res
            }
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Upsert swap fixed rate limits
    ///
    /// Replace this feature's spending window. Requires the billing parent's signed permission and activity authorization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn upsert_swap_fixed_rate_limit_config(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpsertSwapFixedRateLimitConfigIntent,
    ) -> Result<
        ActivityResult<immutable_activity::UpsertSwapFixedRateLimitConfigResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::UpsertSwapFixedRateLimitConfigRequest {
            r#type: "ACTIVITY_TYPE_UPSERT_SWAP_FIXED_RATE_LIMIT_CONFIG".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/upsert_swap_fixed_rate_limit_config".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpsertSwapFixedRateLimitConfigResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get swap sponsorship usage
    ///
    /// Read each swap sponsorship feature's spending window and settled spending in the current rolling window. Parents see aggregate spending; children see their own spending. Pending swaps are not reserved.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_swap_sponsorship_usage(
        &self,
        request: coordinator::GetSwapSponsorshipUsageRequest,
    ) -> Result<coordinator::GetSwapSponsorshipUsageResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_swap_sponsorship_usage".to_string(),
        )
        .await
    }
    /// Get gas usage
    ///
    /// Get gas usage and gas limits for either the parent organization or a sub-organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_gas_usage(
        &self,
        request: coordinator::GetGasUsageRequest,
    ) -> Result<coordinator::GetGasUsageResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_gas_usage".to_string())
            .await
    }
    /// Get nonces
    ///
    /// Get nonce values for an address on a given network. Can fetch the standard on-chain nonce and/or the gas station nonce used for sponsored transactions.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_nonces(
        &self,
        request: coordinator::GetNoncesRequest,
    ) -> Result<coordinator::GetNoncesResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_nonces".to_string())
            .await
    }
    /// Create a TVC app
    ///
    /// Create a new TVC application.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_tvc_app(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcAppIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateTvcAppResult>, TurnkeyClientError> {
        let request = external_activity::CreateTvcAppRequest {
            r#type: "ACTIVITY_TYPE_CREATE_TVC_APP".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_tvc_app".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateTvcAppResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create TVC operator
    ///
    /// Create a TVC operator backed by uncompressed P-256 Turnkey wallet accounts.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_tvc_operator(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcOperatorIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateTvcOperatorResult>, TurnkeyClientError>
    {
        let request = self.create_tvc_operator_request(organization_id, timestamp_ms, params);
        let activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_tvc_operator".to_string(),
            )
            .await?;
        let result = Self::parse_create_tvc_operator_result(activity.result)?;
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    fn create_tvc_operator_request(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcOperatorIntent,
    ) -> external_activity::CreateTvcOperatorRequest {
        external_activity::CreateTvcOperatorRequest {
            r#type: "ACTIVITY_TYPE_CREATE_TVC_OPERATOR".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        }
    }
    fn parse_create_tvc_operator_result(
        result: Option<immutable_activity::Result>,
    ) -> Result<immutable_activity::CreateTvcOperatorResult, TurnkeyClientError> {
        let inner = result
            .ok_or(TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or(TurnkeyClientErrorKind::MissingInnerResult)?;
        match inner {
            immutable_activity::result::Inner::CreateTvcOperatorResult(res) => Ok(res),
            other => Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                serde_json::to_string(&other)?,
            )
            .into()),
        }
    }
    /// Delete a TVC app and all of its deployments
    ///
    /// Delete a TVC app and all of its deployments.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_tvc_app_and_deployments(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteTvcAppAndDeploymentsIntent,
    ) -> Result<
        ActivityResult<immutable_activity::DeleteTvcAppAndDeploymentsResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::DeleteTvcAppAndDeploymentsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_TVC_APP_AND_DEPLOYMENTS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_tvc_app_and_deployments".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteTvcAppAndDeploymentsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List TVC Quorum Keys
    ///
    /// List all hosted TVC Quorum Keys within an organization, newest first.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_quorum_keys(
        &self,
        request: coordinator::GetTvcQuorumKeysRequest,
    ) -> Result<coordinator::GetTvcQuorumKeysResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_tvc_quorum_keys".to_string(),
        )
        .await
    }
    /// List TVC operators
    ///
    /// List all TVC operators within an organization, newest first.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_operators(
        &self,
        request: coordinator::GetTvcOperatorsRequest,
    ) -> Result<coordinator::GetTvcOperatorsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_tvc_operators".to_string())
            .await
    }
    /// List TVC apps
    ///
    /// List all TVC apps within an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_apps(
        &self,
        request: coordinator::GetTvcAppsRequest,
    ) -> Result<coordinator::GetTvcAppsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_tvc_apps".to_string())
            .await
    }
    /// Get TVC app
    ///
    /// Get details about a single TVC app.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_app(
        &self,
        request: coordinator::GetTvcAppRequest,
    ) -> Result<coordinator::GetTvcAppResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_tvc_app".to_string())
            .await
    }
    /// Create a TVC deployment
    ///
    /// Create a new TVC deployment.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_tvc_deployment(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcDeploymentIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateTvcDeploymentResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateTvcDeploymentRequest {
            r#type: "ACTIVITY_TYPE_CREATE_TVC_DEPLOYMENT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_tvc_deployment".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateTvcDeploymentResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Set TVC app live deployment
    ///
    /// Set the live deployment for a TVC app.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_tvc_app_live_deployment(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateTvcAppLiveDeploymentIntent,
    ) -> Result<
        ActivityResult<immutable_activity::UpdateTvcAppLiveDeploymentResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::UpdateTvcAppLiveDeploymentRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_TVC_APP_LIVE_DEPLOYMENT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/set_tvc_app_live_deployment".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateTvcAppLiveDeploymentResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete a TVC deployment
    ///
    /// Delete a TVC deployment.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_tvc_deployment(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteTvcDeploymentIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteTvcDeploymentResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteTvcDeploymentRequest {
            r#type: "ACTIVITY_TYPE_DELETE_TVC_DEPLOYMENT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_tvc_deployment".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteTvcDeploymentResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Restore a TVC deployment
    ///
    /// Restore a deleted TVC deployment.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn restore_tvc_deployment(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::RestoreTvcDeploymentIntent,
    ) -> Result<ActivityResult<immutable_activity::RestoreTvcDeploymentResult>, TurnkeyClientError>
    {
        let request = external_activity::RestoreTvcDeploymentRequest {
            r#type: "ACTIVITY_TYPE_RESTORE_TVC_DEPLOYMENT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/restore_tvc_deployment".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::RestoreTvcDeploymentResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Validate container image for TVC
    ///
    /// Validate a container image URL and pull secret for TVC deployment.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn validate_tvc_image(
        &self,
        request: coordinator::ValidateTvcImageRequest,
    ) -> Result<coordinator::ValidateTvcImageResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/validate_tvc_image".to_string())
            .await
    }
    /// Get TVC QOS versions
    ///
    /// List QOS versions supported for new TVC deployments and the latest recommended QOS version.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_qos_versions(
        &self,
        request: coordinator::GetTvcQosVersionsRequest,
    ) -> Result<coordinator::GetTvcQosVersionsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_tvc_qos_versions".to_string(),
        )
        .await
    }
    /// Get TVC manifest generation info
    ///
    /// Get default values for creating a QOS manifest. Relevant for client manifest generation.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_manifest_generation_info(
        &self,
        request: coordinator::GetTvcManifestGenerationInfoRequest,
    ) -> Result<coordinator::GetTvcManifestGenerationInfoResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_tvc_manifest_generation_info".to_string(),
        )
        .await
    }
    /// List TVC deployments
    ///
    /// List all deployments for a given TVC app.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_app_deployments(
        &self,
        request: coordinator::GetTvcAppDeploymentsRequest,
    ) -> Result<coordinator::GetTvcAppDeploymentsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_tvc_app_deployments".to_string(),
        )
        .await
    }
    /// Get TVC deployment
    ///
    /// Get details about a single TVC deployment.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_deployment(
        &self,
        request: coordinator::GetTvcDeploymentRequest,
    ) -> Result<coordinator::GetTvcDeploymentResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_tvc_deployment".to_string())
            .await
    }
    /// Get TVC deployment's provisioning details
    ///
    /// Get the attestation document and manifest envelope of the provisioning enclave for a TVC deployment.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_deployment_provisioning_details(
        &self,
        request: coordinator::GetTvcDeploymentProvisioningDetailsRequest,
    ) -> Result<coordinator::GetTvcDeploymentProvisioningDetailsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_tvc_deployment_provisioning_details".to_string(),
        )
        .await
    }
    /// Create TVC manifest approvals
    ///
    /// Post one or more manifest approvals for a TVC manifest.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_tvc_manifest_approvals(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcManifestApprovalsIntent,
    ) -> Result<
        ActivityResult<immutable_activity::CreateTvcManifestApprovalsResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::CreateTvcManifestApprovalsRequest {
            r#type: "ACTIVITY_TYPE_CREATE_TVC_MANIFEST_APPROVALS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_tvc_manifest_approvals".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateTvcManifestApprovalsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Post TVC Quorum Key share
    ///
    /// Post re-encrypted Quorum Key share for a TVC deployment.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn post_tvc_quorum_key_share(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::PostTvcQuorumKeyShareIntent,
    ) -> Result<ActivityResult<immutable_activity::PostTvcQuorumKeyShareResult>, TurnkeyClientError>
    {
        let request = external_activity::PostTvcQuorumKeyShareRequest {
            r#type: "ACTIVITY_TYPE_POST_TVC_QUORUM_KEY_SHARE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/post_tvc_quorum_key_share".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::PostTvcQuorumKeyShareResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create TVC Quorum Key
    ///
    /// Create a hosted TVC Quorum Key and encrypted shares.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_tvc_quorum_key(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcQuorumKeyIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateTvcQuorumKeyResult>, TurnkeyClientError>
    {
        let request = self.create_tvc_quorum_key_request(organization_id, timestamp_ms, params);
        let activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_tvc_quorum_key".to_string(),
            )
            .await?;
        let result = Self::parse_create_tvc_quorum_key_result(activity.result)?;
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    fn create_tvc_quorum_key_request(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcQuorumKeyIntent,
    ) -> external_activity::CreateTvcQuorumKeyRequest {
        external_activity::CreateTvcQuorumKeyRequest {
            r#type: "ACTIVITY_TYPE_CREATE_TVC_QUORUM_KEY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        }
    }
    fn parse_create_tvc_quorum_key_result(
        result: Option<immutable_activity::Result>,
    ) -> Result<immutable_activity::CreateTvcQuorumKeyResult, TurnkeyClientError> {
        let inner = result
            .ok_or(TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or(TurnkeyClientErrorKind::MissingInnerResult)?;
        match inner {
            immutable_activity::result::Inner::CreateTvcQuorumKeyResult(res) => Ok(res),
            other => Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                serde_json::to_string(&other)?,
            )
            .into()),
        }
    }
    /// Re-encrypt TVC Quorum Key share
    ///
    /// Re-encrypt a hosted TVC Quorum Key share for a deployment.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn re_encrypt_tvc_quorum_key_share(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ReEncryptTvcQuorumKeyShareIntent,
    ) -> Result<
        ActivityResult<immutable_activity::ReEncryptTvcQuorumKeyShareResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::ReEncryptTvcQuorumKeyShareRequest {
            r#type: "ACTIVITY_TYPE_RE_ENCRYPT_TVC_QUORUM_KEY_SHARE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/re_encrypt_tvc_quorum_key_share".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ReEncryptTvcQuorumKeyShareResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get TVC app status
    ///
    /// Get live runtime status for a TVC app from the cluster.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_app_status(
        &self,
        request: coordinator::GetAppStatusRequest,
    ) -> Result<coordinator::GetAppStatusResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_app_status".to_string())
            .await
    }
    /// Get TVC deployment debug logs
    ///
    /// Get a bounded window of application logs from a debug-mode TVC deployment. Returned lines are collected from every running replica and sorted by platform timestamp.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_tvc_deployment_debug_logs(
        &self,
        request: coordinator::GetTvcDeploymentDebugLogsRequest,
    ) -> Result<coordinator::GetTvcDeploymentDebugLogsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_tvc_deployment_debug_logs".to_string(),
        )
        .await
    }
    /// Get balances
    ///
    /// Get balances of supported assets for an address on the specified network. Only non-zero balances are returned.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_wallet_address_balances(
        &self,
        request: coordinator::GetWalletAddressBalancesRequest,
    ) -> Result<coordinator::GetWalletAddressBalancesResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_wallet_address_balances".to_string(),
        )
        .await
    }
    /// List supported assets
    ///
    /// List supported assets for the specified network.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_supported_assets(
        &self,
        request: coordinator::ListSupportedAssetsRequest,
    ) -> Result<coordinator::ListSupportedAssetsResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_supported_assets".to_string(),
        )
        .await
    }
    /// Set IP Allowlist
    ///
    /// Create or update IP allowlist and rules for organization or API key. The IP allowlist restricts API access to specific CIDR blocks. Organization-level allowlists apply to all API keys unless overridden by a key-specific allowlist.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn set_ip_allowlist(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SetIpAllowlistIntent,
    ) -> Result<ActivityResult<immutable_activity::SetIpAllowlistResult>, TurnkeyClientError> {
        let request = external_activity::SetIpAllowlistRequest {
            r#type: "ACTIVITY_TYPE_SET_IP_ALLOWLIST".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/set_ip_allowlist".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SetIpAllowlistResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Remove IP Allowlist
    ///
    /// Delete IP allowlist and all associated rules for organization or API key. After removal, access will be determined by organization-level allowlist (for API keys) or allowed from all IPs (for organizations).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn remove_ip_allowlist(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::RemoveIpAllowlistIntent,
    ) -> Result<ActivityResult<immutable_activity::RemoveIpAllowlistResult>, TurnkeyClientError>
    {
        let request = external_activity::RemoveIpAllowlistRequest {
            r#type: "ACTIVITY_TYPE_REMOVE_IP_ALLOWLIST".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/remove_ip_allowlist".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::RemoveIpAllowlistResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Init import secrets
    ///
    /// Initialize secret imports by generating Ingress Encryption Target Keys.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn init_import_secrets(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::InitImportSecretsIntent,
    ) -> Result<ActivityResult<immutable_activity::InitImportSecretsResult>, TurnkeyClientError>
    {
        let request = external_activity::InitImportSecretsRequest {
            r#type: "ACTIVITY_TYPE_INIT_IMPORT_SECRETS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/init_import_secrets".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::InitImportSecretsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Import secrets
    ///
    /// Import secrets encrypted to target keys returned from InitImportSecrets.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn import_secrets(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ImportSecretsIntent,
    ) -> Result<ActivityResult<immutable_activity::ImportSecretsResult>, TurnkeyClientError> {
        let request = external_activity::ImportSecretsRequest {
            r#type: "ACTIVITY_TYPE_IMPORT_SECRETS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/import_secrets".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ImportSecretsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Mint JWT
    ///
    /// Mint a Turnkey-signed JWT with a given profile. JWT semantics switch on profile.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn mint_jwt(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::MintJwtIntent,
    ) -> Result<ActivityResult<immutable_activity::MintJwtResult>, TurnkeyClientError> {
        let request = external_activity::MintJwtRequest {
            r#type: "ACTIVITY_TYPE_MINT_JWT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/mint_jwt".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::MintJwtResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete secrets
    ///
    /// Delete secrets by their unique identifiers. All secrets must belong to the organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_secrets(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteSecretsIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteSecretsResult>, TurnkeyClientError> {
        let request = external_activity::DeleteSecretsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_SECRETS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_secrets".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteSecretsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create external signer
    ///
    /// Register an external signer with the organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_external_signer(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateExternalSignerIntentV1,
    ) -> Result<ActivityResult<immutable_activity::CreateExternalSignerResultV1>, TurnkeyClientError>
    {
        let request = external_activity::CreateExternalSignerRequest {
            r#type: "ACTIVITY_TYPE_CREATE_EXTERNAL_SIGNER_V1".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_external_signer".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateExternalSignerResultV1(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete external signer
    ///
    /// Remove an external signer from the organization by its public key.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_external_signer(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteExternalSignerIntentV1,
    ) -> Result<ActivityResult<immutable_activity::DeleteExternalSignerResultV1>, TurnkeyClientError>
    {
        let request = external_activity::DeleteExternalSignerRequest {
            r#type: "ACTIVITY_TYPE_DELETE_EXTERNAL_SIGNER_V1".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_external_signer".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteExternalSignerResultV1(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Export secrets
    ///
    /// Export secrets encrypted to client-provided target public keys.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn export_secrets(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::ExportSecretsIntent,
    ) -> Result<ActivityResult<immutable_activity::ExportSecretsResult>, TurnkeyClientError> {
        let request = external_activity::ExportSecretsRequest {
            r#type: "ACTIVITY_TYPE_EXPORT_SECRETS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/export_secrets".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::ExportSecretsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List secrets
    ///
    /// List secret metadata for an organization. The returned metadata, including static properties, is for display only. For efficiency, the enclave does not authenticate it in this view, so do not use it for security-sensitive decisions.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_secrets(
        &self,
        request: coordinator::ListSecretsRequest,
    ) -> Result<coordinator::ListSecretsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_secrets".to_string())
            .await
    }
    /// Get IP Allowlist
    ///
    /// Get one IP allowlist policy. public_key is required for an API key policy and absent for an organization policy.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_ip_allowlist(
        &self,
        request: coordinator::GetIpAllowlistRequest,
    ) -> Result<coordinator::GetIpAllowlistResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_ip_allowlist".to_string())
            .await
    }
    /// Sign Frost Spark
    ///
    /// Perform pure FROST partial signing for a Spark wallet. Produces partial signatures without constructing operator packages.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn spark_sign_frost(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SparkSignFrostIntent,
    ) -> Result<ActivityResult<immutable_activity::SparkSignFrostResult>, TurnkeyClientError> {
        let request = external_activity::SparkSignFrostRequest {
            r#type: "ACTIVITY_TYPE_SPARK_SIGN_FROST".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/spark_sign_frost".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SparkSignFrostResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Prepare Spark transfer
    ///
    /// Construct sender-side encrypted operator packages for a Spark BTC transfer. Does not perform FROST signing.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn spark_prepare_transfer(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SparkPrepareTransferIntent,
    ) -> Result<ActivityResult<immutable_activity::SparkPrepareTransferResult>, TurnkeyClientError>
    {
        let request = external_activity::SparkPrepareTransferRequest {
            r#type: "ACTIVITY_TYPE_SPARK_PREPARE_TRANSFER".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/spark_prepare_transfer".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SparkPrepareTransferResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Claim Spark transfer
    ///
    /// Construct receiver-side encrypted operator packages to claim a Spark transfer. Does not perform FROST signing.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn spark_claim_transfer(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SparkClaimTransferIntent,
    ) -> Result<ActivityResult<immutable_activity::SparkClaimTransferResult>, TurnkeyClientError>
    {
        let request = external_activity::SparkClaimTransferRequest {
            r#type: "ACTIVITY_TYPE_SPARK_CLAIM_TRANSFER".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/spark_claim_transfer".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SparkClaimTransferResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Spark prepare Lightning receive
    ///
    /// Generate a Lightning preimage and distribute Feldman shares to operators for a Spark Lightning receive. Does not perform FROST signing.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn spark_prepare_lightning_receive(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SparkPrepareLightningReceiveIntent,
    ) -> Result<
        ActivityResult<immutable_activity::SparkPrepareLightningReceiveResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::SparkPrepareLightningReceiveRequest {
            r#type: "ACTIVITY_TYPE_SPARK_PREPARE_LIGHTNING_RECEIVE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/spark_prepare_lightning_receive".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SparkPrepareLightningReceiveResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create MFA policy
    ///
    /// Create a new MFA policy for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_mfa_policy(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateMfaPolicyIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateMfaPolicyResult>, TurnkeyClientError> {
        let request = external_activity::CreateMfaPolicyRequest {
            r#type: "ACTIVITY_TYPE_CREATE_MFA_POLICY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/create_mfa_policy".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateMfaPolicyResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update MFA policy
    ///
    /// Update an MFA policy for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_mfa_policy(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateMfaPolicyIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateMfaPolicyResult>, TurnkeyClientError> {
        let request = external_activity::UpdateMfaPolicyRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_MFA_POLICY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/update_mfa_policy".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateMfaPolicyResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete MFA policy
    ///
    /// Delete an MFA policy for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_mfa_policy(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteMfaPolicyIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteMfaPolicyResult>, TurnkeyClientError> {
        let request = external_activity::DeleteMfaPolicyRequest {
            r#type: "ACTIVITY_TYPE_DELETE_MFA_POLICY".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(&request, "/public/v1/submit/delete_mfa_policy".to_string())
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteMfaPolicyResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get MFA policy
    ///
    /// Get a single MFA policy for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_mfa_policy(
        &self,
        request: coordinator::GetMfaPolicyRequest,
    ) -> Result<coordinator::GetMfaPolicyResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_mfa_policy".to_string())
            .await
    }
    /// Get MFA policies
    ///
    /// Get all MFA policies for a user.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_mfa_policies(
        &self,
        request: coordinator::GetMfaPoliciesRequest,
    ) -> Result<coordinator::GetMfaPoliciesResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_mfa_policies".to_string())
            .await
    }
    /// Create session profile
    ///
    /// Create a new session profile for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_session_profile(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateSessionProfileIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateSessionProfileResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateSessionProfileRequest {
            r#type: "ACTIVITY_TYPE_CREATE_SESSION_PROFILE".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_session_profile".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateSessionProfileResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Get session profile
    ///
    /// Get a single session profile for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_session_profile(
        &self,
        request: coordinator::GetSessionProfileRequest,
    ) -> Result<coordinator::GetSessionProfileResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_session_profile".to_string())
            .await
    }
    /// Get session profiles
    ///
    /// Get all session profiles for an organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_session_profiles(
        &self,
        request: coordinator::GetSessionProfilesRequest,
    ) -> Result<coordinator::GetSessionProfilesResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/get_session_profiles".to_string(),
        )
        .await
    }
    /// Get MFA status
    ///
    /// Get the MFA status of an activity for a specific user or all voting users.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn get_mfa_status(
        &self,
        request: coordinator::GetMfaStatusRequest,
    ) -> Result<coordinator::GetMfaStatusResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/get_mfa_status".to_string())
            .await
    }
    /// List email events
    ///
    /// List email events for the organization.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_email_events(
        &self,
        request: coordinator::ListEmailEventsRequest,
    ) -> Result<coordinator::ListEmailEventsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_email_events".to_string())
            .await
    }
    /// List Eth transaction history
    ///
    /// List Ethereum transaction history for a wallet address on the specified network.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_eth_transaction_history(
        &self,
        request: coordinator::ListEthTransactionHistoryRequest,
    ) -> Result<coordinator::ListEthTransactionHistoryResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_eth_transaction_history".to_string(),
        )
        .await
    }
    /// List Sol transaction history
    ///
    /// List Solana transaction history for a wallet address on the specified network.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_sol_transaction_history(
        &self,
        request: coordinator::ListSolTransactionHistoryRequest,
    ) -> Result<coordinator::ListSolTransactionHistoryResponse, TurnkeyClientError> {
        self.process_request(
            &request,
            "/public/v1/query/list_sol_transaction_history".to_string(),
        )
        .await
    }
    /// Undelegate an EVM account
    ///
    /// Submit an EIP-7702 undelegation transaction.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn eth_undelegate7702(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::EthUndelegate7702Intent,
    ) -> Result<ActivityResult<immutable_activity::EthUndelegate7702Result>, TurnkeyClientError>
    {
        let request = external_activity::EthUndelegate7702Request {
            r#type: "ACTIVITY_TYPE_ETH_UNDELEGATE_7702".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/eth_undelegate_7702".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::EthUndelegate7702Result(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Create IP Allowlists
    ///
    /// Create IP allowlist policies. An API key policy replaces the organization policy for that key.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn create_ip_allowlists(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::CreateIpAllowlistsIntent,
    ) -> Result<ActivityResult<immutable_activity::CreateIpAllowlistsResult>, TurnkeyClientError>
    {
        let request = external_activity::CreateIpAllowlistsRequest {
            r#type: "ACTIVITY_TYPE_CREATE_IP_ALLOWLISTS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/create_ip_allowlists".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::CreateIpAllowlistsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Update IP Allowlist Rules
    ///
    /// Add and remove CIDRs on an IP allowlist policy.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn update_ip_allowlist_rules(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::UpdateIpAllowlistRulesIntent,
    ) -> Result<ActivityResult<immutable_activity::UpdateIpAllowlistRulesResult>, TurnkeyClientError>
    {
        let request = external_activity::UpdateIpAllowlistRulesRequest {
            r#type: "ACTIVITY_TYPE_UPDATE_IP_ALLOWLIST_RULES".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/update_ip_allowlist_rules".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::UpdateIpAllowlistRulesResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Set IP Allowlist Enforcement
    ///
    /// Set whether an IP allowlist policy is enforced.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn set_ip_allowlist_enforcement(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::SetIpAllowlistEnforcementIntent,
    ) -> Result<
        ActivityResult<immutable_activity::SetIpAllowlistEnforcementResult>,
        TurnkeyClientError,
    > {
        let request = external_activity::SetIpAllowlistEnforcementRequest {
            r#type: "ACTIVITY_TYPE_SET_IP_ALLOWLIST_ENFORCEMENT".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/set_ip_allowlist_enforcement".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::SetIpAllowlistEnforcementResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// Delete IP Allowlists
    ///
    /// Delete IP allowlist policies and their CIDRs.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_activity`]. Also returns an error
    /// if the activity result is missing or has an unexpected type.
    pub async fn delete_ip_allowlists(
        &self,
        organization_id: String,
        timestamp_ms: u128,
        params: immutable_activity::DeleteIpAllowlistsIntent,
    ) -> Result<ActivityResult<immutable_activity::DeleteIpAllowlistsResult>, TurnkeyClientError>
    {
        let request = external_activity::DeleteIpAllowlistsRequest {
            r#type: "ACTIVITY_TYPE_DELETE_IP_ALLOWLISTS".to_string(),
            timestamp_ms: timestamp_ms.to_string(),
            parameters: Some(params),
            organization_id,
            generate_app_proofs: self.generate_app_proofs(),
        };
        let activity: external_activity::Activity = self
            .process_activity(
                &request,
                "/public/v1/submit/delete_ip_allowlists".to_string(),
            )
            .await?;
        let inner = activity
            .result
            .ok_or_else(|| TurnkeyClientErrorKind::MissingResult)?
            .inner
            .ok_or_else(|| TurnkeyClientErrorKind::MissingInnerResult)?;
        let result = match inner {
            immutable_activity::result::Inner::DeleteIpAllowlistsResult(res) => res,
            other => {
                return Err(TurnkeyClientErrorKind::UnexpectedInnerActivityResult(
                    serde_json::to_string(&other)?,
                )
                .into());
            }
        };
        Ok(ActivityResult {
            result,
            activity_id: activity.id,
            status: activity.status,
            app_proofs: activity.app_proofs,
        })
    }
    /// List IP Allowlists
    ///
    /// List IP allowlist policies. An omitted type returns both.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::process_request`].
    pub async fn list_ip_allowlists(
        &self,
        request: coordinator::ListIpAllowlistsRequest,
    ) -> Result<coordinator::ListIpAllowlistsResponse, TurnkeyClientError> {
        self.process_request(&request, "/public/v1/query/list_ip_allowlists".to_string())
            .await
    }
}
impl<S: UniqueStamp> TurnkeyClient<S> {
    /// Create TVC operator. Persists local origin evidence before each signed POST.
    ///
    /// The callback must durably save the checkpoint before succeeding.
    /// Pending hints require caller persistence. Returned proofs remain unverified.
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptCreationError::CheckpointSave`] if the save callback fails.
    /// Also returns an error if submission fails or the completed result is
    /// missing or has an unexpected type.
    pub async fn create_tvc_operator_with_receipt<E>(
        &self,
        organization_id: uuid::Uuid,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcOperatorIntent,
        save: impl AsyncFnMut(&SubmissionCheckpoint) -> Result<(), E>,
    ) -> Result<
        SubmissionOutcome<SubmittedActivityResult<immutable_activity::CreateTvcOperatorResult>>,
        ReceiptCreationError<E>,
    > {
        let request =
            self.create_tvc_operator_request(organization_id.to_string(), timestamp_ms, params);
        self.process_activity_with_receipt(
            &request,
            "/public/v1/submit/create_tvc_operator".to_string(),
            organization_id,
            SubmissionKind::CreateTvcOperator,
            save,
        )
        .await?
        .try_map_completed(|receipt| {
            SubmittedActivityResult::from_receipt(receipt, Self::parse_create_tvc_operator_result)
        })
        .map_err(ReceiptCreationError::Client)
    }
    /// Create TVC Quorum Key. Persists local origin evidence before each signed POST.
    ///
    /// The callback must durably save the checkpoint before succeeding.
    /// Pending hints require caller persistence. Returned proofs remain unverified.
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptCreationError::CheckpointSave`] if the save callback fails.
    /// Also returns an error if submission fails or the completed result is
    /// missing or has an unexpected type.
    pub async fn create_tvc_quorum_key_with_receipt<E>(
        &self,
        organization_id: uuid::Uuid,
        timestamp_ms: u128,
        params: immutable_activity::CreateTvcQuorumKeyIntent,
        save: impl AsyncFnMut(&SubmissionCheckpoint) -> Result<(), E>,
    ) -> Result<
        SubmissionOutcome<SubmittedActivityResult<immutable_activity::CreateTvcQuorumKeyResult>>,
        ReceiptCreationError<E>,
    > {
        let request =
            self.create_tvc_quorum_key_request(organization_id.to_string(), timestamp_ms, params);
        self.process_activity_with_receipt(
            &request,
            "/public/v1/submit/create_tvc_quorum_key".to_string(),
            organization_id,
            SubmissionKind::CreateTvcQuorumKey,
            save,
        )
        .await?
        .try_map_completed(|receipt| {
            SubmittedActivityResult::from_receipt(receipt, Self::parse_create_tvc_quorum_key_result)
        })
        .map_err(ReceiptCreationError::Client)
    }
}
