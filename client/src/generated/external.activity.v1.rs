#[derive(Debug)]
/// An action that can that can be taken within the Turnkey infrastructure.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Activity {
    pub id: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    pub status: super::super::super::immutable::activity::v1::ActivityStatus,
    pub r#type: super::super::super::immutable::activity::v1::ActivityType,
    #[serde(default)]
    pub intent: ::core::option::Option<
        super::super::super::immutable::activity::v1::Intent,
    >,
    #[serde(default)]
    pub result: ::core::option::Option<
        super::super::super::immutable::activity::v1::Result,
    >,
    #[serde(default)]
    pub votes: ::prost::alloc::vec::Vec<Vote>,
    #[serde(default)]
    pub app_proofs: ::prost::alloc::vec::Vec<super::super::data::v1::AppProof>,
    pub fingerprint: ::prost::alloc::string::String,
    #[serde(default)]
    pub can_approve: bool,
    #[serde(default)]
    pub can_reject: bool,
    #[serde(default)]
    pub created_at: ::core::option::Option<super::super::data::v1::Timestamp>,
    #[serde(default)]
    pub updated_at: ::core::option::Option<super::super::data::v1::Timestamp>,
    #[serde(default)]
    pub failure: ::core::option::Option<super::super::super::google::rpc::Status>,
}
#[derive(Debug)]
/// Object representing a particular User's approval or rejection of a Consensus request, including all relevant metadata.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Vote {
    pub id: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub user: ::core::option::Option<super::super::data::v1::User>,
    pub activity_id: ::prost::alloc::string::String,
    pub selection: ::prost::alloc::string::String,
    pub message: ::prost::alloc::string::String,
    pub public_key: ::prost::alloc::string::String,
    pub signature: ::prost::alloc::string::String,
    pub scheme: ::prost::alloc::string::String,
    #[serde(default)]
    pub created_at: ::core::option::Option<super::super::data::v1::Timestamp>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePaymentMethodRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::billing::DeletePaymentMethodIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ActivateBillingTierRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::billing::ActivateBillingTierIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SetPaymentMethodRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::billing::SetPaymentMethodIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePaymentMethodRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::billing::UpdatePaymentMethodIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EnableAuthProxyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EnableAuthProxyIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DisableAuthProxyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DisableAuthProxyIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePolicyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreatePolicyIntentV3,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePoliciesRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreatePoliciesIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePolicyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdatePolicyIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePolicyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeletePolicyIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateReadOnlySessionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateReadOnlySessionIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateReadWriteSessionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateReadWriteSessionIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateInvitationsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateInvitationsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteInvitationRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteInvitationIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AcceptInvitationRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::AcceptInvitationIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateApiOnlyUsersRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateApiOnlyUsersIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePrivateKeysRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreatePrivateKeysIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignRawPayloadRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SignRawPayloadIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignRawPayloadsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SignRawPayloadsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsersRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateUsersIntentV4,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateUserIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserNameRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateUserNameIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserEmailRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateUserEmailIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserPhoneNumberRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateUserPhoneNumberIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateOrganizationNameRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateOrganizationNameIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUsersRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteUsersIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateAuthenticatorsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateAuthenticatorsIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteAuthenticatorsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteAuthenticatorsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateApiKeysRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateApiKeysIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteApiKeysRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteApiKeysIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUserTagRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateUserTagIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserTagRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateUserTagIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUserTagsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteUserTagsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePrivateKeyTagRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreatePrivateKeyTagIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePrivateKeyTagRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdatePrivateKeyTagIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateAuthProxyConfigRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateAuthProxyConfigIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePrivateKeyTagsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeletePrivateKeyTagsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOrganizationRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateOrganizationIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOrganizationRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteOrganizationIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignTransactionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SignTransactionIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSmartContractInterfaceRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateSmartContractInterfaceIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteSmartContractInterfaceRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteSmartContractInterfaceIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ApproveActivityRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ApproveActivityIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RejectActivityRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::RejectActivityIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateRootQuorumRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateRootQuorumIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateAllowedOriginsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateAllowedOriginsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateSubOrganizationIntentV8,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitUserEmailRecoveryRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::InitUserEmailRecoveryIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RecoverUserRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::RecoverUserIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportPrivateKeyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ExportPrivateKeyIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportWalletRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ExportWalletIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportWalletAccountRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ExportWalletAccountIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SetOrganizationFeatureRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SetOrganizationFeatureIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RemoveOrganizationFeatureRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::RemoveOrganizationFeatureIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateWalletIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletAccountsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateWalletAccountsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OauthRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::OauthIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OauthLoginRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::OauthLoginIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct StampLoginRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::StampLoginIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OtpLoginRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::OtpLoginIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::InitOtpIntentV3,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapFeeSponsorshipLimitConfigRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpsertSwapFeeSponsorshipLimitConfigIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapFixedRateLimitConfigRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpsertSwapFixedRateLimitConfigIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertGasUsageConfigRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpsertGasUsageConfigIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct MintJwtRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::MintJwtIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOffRampSessionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateFiatOffRampSessionIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
/// Deprecated: use CreateFiatOnRampSessionRequest.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitFiatOnRampRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::InitFiatOnRampIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOnRampSessionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateFiatOnRampSessionIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletAuthenticatorsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateWalletAuthenticatorsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletAuthenticatorsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteWalletAuthenticatorsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerifyWalletAuthenticatorRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::VerifyWalletAuthenticatorIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerifyOtpRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::VerifyOtpIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpAuthRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::InitOtpAuthIntentV3,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OtpAuthRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::OtpAuthIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailAuthRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EmailAuthIntentV3,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitImportWalletRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::InitImportWalletIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportWalletRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ImportWalletIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitImportPrivateKeyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::InitImportPrivateKeyIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportPrivateKeyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ImportPrivateKeyIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOauthProvidersRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateOauthProvidersIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOauthProvidersRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteOauthProvidersIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePrivateKeysRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeletePrivateKeysIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteWalletsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteSubOrganizationRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteSubOrganizationIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWalletRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateWalletIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWalletAccountNameRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateWalletAccountNameIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOauth2CredentialRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateOauth2CredentialIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateOauth2CredentialRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateOauth2CredentialIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOauth2CredentialRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteOauth2CredentialIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
/// Deprecated: use CreateFiatRampCredentialRequest.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOnRampCredentialRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateFiatOnRampCredentialIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
/// Deprecated: use UpdateFiatRampCredentialRequest.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateFiatOnRampCredentialRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateFiatOnRampCredentialIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatRampCredentialRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateFiatRampCredentialIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateFiatRampCredentialRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateFiatRampCredentialIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteFiatOnRampCredentialRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteFiatOnRampCredentialIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
/// Represents a PolicyEvaluation which contains a set of policy evaluations for a given activity.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct PolicyEvaluation {
    pub id: ::prost::alloc::string::String,
    /// The Activity this evaluation belongs to.
    pub activity_id: ::prost::alloc::string::String,
    /// The Organization this evaluation belongs to.
    pub organization_id: ::prost::alloc::string::String,
    /// The Vote associated with this evaluation.
    pub vote_id: ::prost::alloc::string::String,
    /// Individual policy evaluations (one entry per policy).
    #[serde(default)]
    pub policy_evaluations: ::prost::alloc::vec::Vec<
        super::super::super::immutable::common::v1::PolicyEvaluation,
    >,
    /// Time at which this evaluation was recorded.
    #[serde(default)]
    pub created_at: ::core::option::Option<super::super::data::v1::Timestamp>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOauth2AuthenticateRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::InitOauth2AuthenticateIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Oauth2AuthenticateRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::Oauth2AuthenticateIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletAccountsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteWalletAccountsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePoliciesRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeletePoliciesIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendRawTransactionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EthSendRawTransactionIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendTransactionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EthSendTransactionIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolSendTransactionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SolSendTransactionIntentV2,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TronSendTransactionRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::TronSendTransactionIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExecuteSwapRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ExecuteSwapIntentV4,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSwapQuoteRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateSwapQuoteIntentV3,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ClaimSwapFeesRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ClaimSwapFeesIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapConfigRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpsertSwapConfigIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcOperatorRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateTvcOperatorIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcAppRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateTvcAppIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcDeploymentRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateTvcDeploymentIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteTvcAppAndDeploymentsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteTvcAppAndDeploymentsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcManifestApprovalsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateTvcManifestApprovalsIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct PostTvcQuorumKeyShareRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::PostTvcQuorumKeyShareIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcQuorumKeyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateTvcQuorumKeyIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ReEncryptTvcQuorumKeyShareRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ReEncryptTvcQuorumKeyShareIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWebhookEndpointRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateWebhookEndpointIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWebhookEndpointRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateWebhookEndpointIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWebhookEndpointRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteWebhookEndpointIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SetIpAllowlistRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SetIpAllowlistIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RemoveIpAllowlistRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::RemoveIpAllowlistIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteTvcDeploymentRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteTvcDeploymentIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteAppRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteTvcAppAndDeploymentsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateTvcAppLiveDeploymentRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateTvcAppLiveDeploymentIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RestoreTvcDeploymentRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::RestoreTvcDeploymentIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkSignFrostRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SparkSignFrostIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitImportSecretsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::InitImportSecretsIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportSecretsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ImportSecretsIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteSecretsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteSecretsIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateExternalSignerRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateExternalSignerIntentV1,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteExternalSignerRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteExternalSignerIntentV1,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportSecretsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ExportSecretsIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkPrepareTransferRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SparkPrepareTransferIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkClaimTransferRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SparkClaimTransferIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkPrepareLightningReceiveRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SparkPrepareLightningReceiveIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateMfaPolicyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateMfaPolicyIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateMfaPolicyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateMfaPolicyIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteMfaPolicyRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteMfaPolicyIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSessionProfileRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateSessionProfileIntent,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnDeployWrapperRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EarnDeployWrapperIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnDepositRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EarnDepositIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnWithdrawRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EarnWithdrawIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnSetWrapperStateRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EarnSetWrapperStateIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ClaimEarnFeesRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::ClaimEarnFeesIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnClaimRewardsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EarnClaimRewardsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ActivityFilter {
    #[serde(default)]
    pub statuses: Vec<super::super::super::immutable::activity::v1::ActivityStatus>,
    #[serde(default)]
    pub types: Vec<super::super::super::immutable::activity::v1::ActivityType>,
    #[serde(default)]
    pub created_after: ::core::option::Option<crate::well_known::Timestamp>,
    #[serde(default)]
    pub created_until: ::core::option::Option<crate::well_known::Timestamp>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ActivityCursor {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub created_at: ::core::option::Option<crate::well_known::Timestamp>,
    pub id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ActivityPagination {
    pub limit: ::prost::alloc::string::String,
    pub before: ::prost::alloc::string::String,
    pub after: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthUndelegate7702Request {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EthUndelegate7702Intent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsageControlRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateUsageControlIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUsageControlsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteUsageControlsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EnableSmsForCountriesRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::EnableSmsForCountriesIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DisableSmsForCountriesRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DisableSmsForCountriesIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AddNotificationDomainsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::AddNotificationDomainsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteNotificationDomainsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteNotificationDomainsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateIpAllowlistsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::CreateIpAllowlistsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateIpAllowlistRulesRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::UpdateIpAllowlistRulesIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SetIpAllowlistEnforcementRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::SetIpAllowlistEnforcementIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteIpAllowlistsRequest {
    pub r#type: ::prost::alloc::string::String,
    pub timestamp_ms: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub parameters: ::core::option::Option<
        super::super::super::immutable::activity::v1::DeleteIpAllowlistsIntent,
    >,
    #[serde(default)]
    pub generate_app_proofs: ::core::option::Option<bool>,
}
