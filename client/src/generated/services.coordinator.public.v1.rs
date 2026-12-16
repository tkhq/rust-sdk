#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct NoopCodegenAnchorRequest {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct NoopCodegenAnchorResponse {
    #[serde(default)]
    pub stamp: ::core::option::Option<
        super::super::super::super::external::webauthn::v1::WebAuthnStamp,
    >,
    #[serde(default)]
    pub token_usage: ::core::option::Option<
        super::super::super::super::immutable::sdk_models::v1::TokenUsage,
    >,
    #[serde(default)]
    pub verification_claims: ::core::option::Option<
        super::super::super::super::immutable::sdk_models::v1::VerificationClaims,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TestRateLimitsRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub is_set_limit: bool,
    #[serde(default)]
    pub limit: u32,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct TestRateLimitsResponse {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWhoamiRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWhoamiResponse {
    pub organization_id: ::prost::alloc::string::String,
    pub organization_name: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
    pub username: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSubOrgIdsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub filter_type: ::prost::alloc::string::String,
    pub filter_value: ::prost::alloc::string::String,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetVerifiedSubOrgIdsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub filter_type: ::prost::alloc::string::String,
    pub filter_value: ::prost::alloc::string::String,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSubOrgIdsResponse {
    #[serde(default)]
    pub organization_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetVerifiedSubOrgIdsResponse {
    #[serde(default)]
    pub organization_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOrganizationRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOrganizationResponse {
    #[serde(default)]
    pub organization_data: ::core::option::Option<
        super::super::super::super::external::data::v1::OrganizationData,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetActivityRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub activity_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetActivitiesRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub filter_by_status: Vec<
        super::super::super::super::immutable::activity::v1::ActivityStatus,
    >,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
    #[serde(default)]
    pub filter_by_type: Vec<
        super::super::super::super::immutable::activity::v1::ActivityType,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetActivitiesResponse {
    #[serde(default)]
    pub activities: ::prost::alloc::vec::Vec<
        super::super::super::super::external::activity::v1::Activity,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetUserRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetUserResponse {
    #[serde(default)]
    pub user: ::core::option::Option<
        super::super::super::super::external::data::v1::User,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetUsersRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetUsersResponse {
    #[serde(default)]
    pub users: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::User,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ActivityResponse {
    #[serde(default)]
    pub activity: ::core::option::Option<
        super::super::super::super::external::activity::v1::Activity,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPoliciesRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPoliciesResponse {
    #[serde(default)]
    pub policies: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::Policy,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPolicyRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPolicyResponse {
    #[serde(default)]
    pub policy: ::core::option::Option<
        super::super::super::super::external::data::v1::Policy,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetUsageControlRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub usage_control_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetUsageControlResponse {
    #[serde(default)]
    pub usage_control: ::core::option::Option<
        super::super::super::super::external::data::v1::UsageControl,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListUsageControlsRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListUsageControlsResponse {
    #[serde(default)]
    pub usage_controls: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::UsageControl,
    >,
    #[serde(default)]
    pub page_info: ::core::option::Option<
        super::super::super::super::external::options::v1::PageInfo,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetActivePoliciesRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ActivePolicyStatus {
    pub organization_id: ::prost::alloc::string::String,
    pub policy_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub time_expr: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub error: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetActivePoliciesResponse {
    #[serde(default)]
    pub statuses: ::prost::alloc::vec::Vec<ActivePolicyStatus>,
    #[serde(default)]
    #[serde_as(as = "serde_with::DisplayFromStr")]
    pub evaluated_at_ms: u64,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSmartContractInterfacesRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSmartContractInterfacesResponse {
    #[serde(default)]
    pub smart_contract_interfaces: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::SmartContractInterface,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSmartContractInterfaceRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub smart_contract_interface_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSmartContractInterfaceResponse {
    #[serde(default)]
    pub smart_contract_interface: ::core::option::Option<
        super::super::super::super::external::data::v1::SmartContractInterface,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetAuthenticatorRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub authenticator_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetAuthenticatorResponse {
    #[serde(default)]
    pub authenticator: ::core::option::Option<
        super::super::super::super::external::data::v1::Authenticator,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletAuthenticatorsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletAuthenticatorsResponse {
    #[serde(default)]
    pub wallet_authenticators: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::WalletAuthenticator,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetAuthenticatorsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetAuthenticatorsResponse {
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::Authenticator,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOauthProvidersRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub user_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOauthProvidersResponse {
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::OauthProvider,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetApiKeyRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub api_key_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetApiKeyResponse {
    #[serde(default)]
    pub api_key: ::core::option::Option<
        super::super::super::super::external::data::v1::ApiKey,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetApiKeysRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub user_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetApiKeysResponse {
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::ApiKey,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSendTransactionStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub send_transaction_status_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthTransactionFee {
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::DisplayFromStr>")]
    pub gas_used: ::core::option::Option<u64>,
    #[serde(default)]
    pub effective_gas_price: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub total_cost_usd: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolanaTransactionFee {
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::DisplayFromStr>")]
    pub fee_lamports: ::core::option::Option<u64>,
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::DisplayFromStr>")]
    pub sponsored_rent_lamports: ::core::option::Option<u64>,
    #[serde(default)]
    pub total_cost_usd: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fee_cost_usd: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub rent_cost_usd: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendTransactionStatus {
    #[serde(default)]
    pub tx_hash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fee: ::core::option::Option<EthTransactionFee>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolanaSendTransactionStatus {
    #[serde(default)]
    pub signature: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fee: ::core::option::Option<SolanaTransactionFee>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSendTransactionStatusResponse {
    pub tx_status: ::prost::alloc::string::String,
    #[serde(default)]
    pub tx_error: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub error: ::core::option::Option<TxError>,
    /// VM-specific transaction details
    #[serde(default)]
    pub details: ::core::option::Option<get_send_transaction_status_response::Details>,
}
/// Nested message and enum types in `GetSendTransactionStatusResponse`.
pub mod get_send_transaction_status_response {
    /// VM-specific transaction details
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[derive(Debug)]
    pub enum Details {
        #[serde(rename = "DETAILS_ETH")]
        Eth(super::EthSendTransactionStatus),
        #[serde(rename = "DETAILS_SOLANA")]
        Solana(super::SolanaSendTransactionStatus),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetFiatOffRampQuotesRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub crypto_amount: ::prost::alloc::string::String,
    pub fiat_currency_code: super::super::super::super::immutable::common::v1::FiatRampCurrency,
    pub caip19: ::prost::alloc::string::String,
    #[serde(default)]
    pub country_code: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub country_subdivision_code: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub sandbox_mode: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetFiatOffRampQuotesResponse {
    #[serde(default)]
    pub quotes: ::prost::alloc::vec::Vec<FiatOffRampQuote>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct FiatOffRampQuote {
    pub quote_id: ::prost::alloc::string::String,
    pub provider: super::super::super::super::immutable::common::v1::FiatRampProvider,
    #[serde(default)]
    pub service_provider: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fiat_amount: ::core::option::Option<FiatRampAmount>,
    pub fiat_currency_code: super::super::super::super::immutable::common::v1::FiatRampCurrency,
    #[serde(default)]
    pub crypto_amount: ::core::option::Option<FiatRampAmount>,
    pub caip19: ::prost::alloc::string::String,
    pub payment_method: super::super::super::super::immutable::common::v1::FiatRampPaymentMethod,
    #[serde(default)]
    pub total_fee: ::core::option::Option<FiatRampAmount>,
    #[serde(default)]
    pub expires_at: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOnRampTransactionStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub transaction_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub refresh: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOnRampTransactionStatusResponse {
    pub transaction_status: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPrivateKeysRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPrivateKeysResponse {
    #[serde(default)]
    pub private_keys: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::PrivateKey,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPrivateKeyRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub private_key_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPrivateKeyResponse {
    #[serde(default)]
    pub private_key: ::core::option::Option<
        super::super::super::super::external::data::v1::PrivateKey,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletsResponse {
    #[serde(default)]
    pub wallets: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::Wallet,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub wallet_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletResponse {
    #[serde(default)]
    pub wallet: ::core::option::Option<
        super::super::super::super::external::data::v1::Wallet,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletAccountsRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub wallet_id: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub include_wallet_details: ::core::option::Option<bool>,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletAccountsResponse {
    #[serde(default)]
    pub accounts: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::WalletAccount,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletAccountRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub wallet_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub path: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletAccountResponse {
    #[serde(default)]
    pub account: ::core::option::Option<
        super::super::super::super::external::data::v1::WalletAccount,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListUserTagsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListUserTagsResponse {
    #[serde(default)]
    pub user_tags: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::Tag,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListPrivateKeyTagsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListPrivateKeyTagsResponse {
    #[serde(default)]
    pub private_key_tags: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::Tag,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOrganizationConfigsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOrganizationConfigsResponse {
    #[serde(default)]
    pub configs: ::core::option::Option<
        super::super::super::super::external::data::v1::Config,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPolicyEvaluationsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub activity_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetPolicyEvaluationsResponse {
    #[serde(default)]
    pub policy_evaluations: ::prost::alloc::vec::Vec<
        super::super::super::super::external::activity::v1::PolicyEvaluation,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListOauth2CredentialsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListOauth2CredentialsResponse {
    #[serde(default)]
    pub oauth2_credentials: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::Oauth2Credential,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListWebhookEndpointsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListWebhookEndpointsResponse {
    #[serde(default)]
    pub webhook_endpoints: ::prost::alloc::vec::Vec<
        super::super::super::super::immutable::activity::v1::WebhookEndpointData,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOauth2CredentialRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub oauth2_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetOauth2CredentialResponse {
    #[serde(default)]
    pub oauth2_credential: ::core::option::Option<
        super::super::super::super::external::data::v1::Oauth2Credential,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetBootProofRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub ephemeral_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetLatestBootProofRequest {
    pub organization_id: ::prost::alloc::string::String,
    /// This should really be app_uuid but we are not planning on renaming right now just to avoid overhead of a breaking
    /// change to the REST API.
    pub app_name: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct BootProofResponse {
    #[serde(default)]
    pub boot_proof: ::core::option::Option<
        super::super::super::super::external::data::v1::BootProof,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetAppProofsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub activity_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetAppProofsResponse {
    #[serde(default)]
    pub app_proofs: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::AppProof,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListFiatOnRampCredentialsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListFiatOnRampCredentialsResponse {
    #[serde(default)]
    pub fiat_on_ramp_credentials: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::FiatOnRampCredential,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetFiatOnRampQuotesRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub fiat_amount: ::prost::alloc::string::String,
    pub fiat_currency_code: super::super::super::super::immutable::common::v1::FiatRampCurrency,
    pub caip19: ::prost::alloc::string::String,
    #[serde(default)]
    pub country_code: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub country_subdivision_code: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub sandbox_mode: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetFiatOnRampQuotesResponse {
    #[serde(default)]
    pub quotes: ::prost::alloc::vec::Vec<FiatOnRampQuote>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct FiatOnRampQuote {
    pub quote_id: ::prost::alloc::string::String,
    pub provider: super::super::super::super::immutable::common::v1::FiatRampProvider,
    #[serde(default)]
    pub service_provider: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fiat_amount: ::core::option::Option<FiatRampAmount>,
    pub fiat_currency_code: super::super::super::super::immutable::common::v1::FiatRampCurrency,
    #[serde(default)]
    pub crypto_amount: ::core::option::Option<FiatRampAmount>,
    pub caip19: ::prost::alloc::string::String,
    pub payment_method: super::super::super::super::immutable::common::v1::FiatRampPaymentMethod,
    #[serde(default)]
    pub total_fee: ::core::option::Option<FiatRampAmount>,
    #[serde(default)]
    pub expires_at: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// Atomic amount plus its decimal display.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct FiatRampAmount {
    pub amount: ::prost::alloc::string::String,
    #[serde(default)]
    pub decimals: i32,
    pub display: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetIndicativeSwapQuoteRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub sign_with: ::prost::alloc::string::String,
    pub input_token: ::prost::alloc::string::String,
    pub output_token: ::prost::alloc::string::String,
    pub input_amount: ::prost::alloc::string::String,
    #[serde(default)]
    pub slippage_bps: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub destination_address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fee_sponsorship: ::core::option::Option<bool>,
    #[serde(default)]
    pub fixed_rate: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetIndicativeSwapQuoteResponse {
    pub provider: ::prost::alloc::string::String,
    pub output_amount: ::prost::alloc::string::String,
    pub min_output_amount: ::prost::alloc::string::String,
    #[serde(default)]
    pub slippage_bps: ::core::option::Option<::prost::alloc::string::String>,
    pub client_fee_bps: ::prost::alloc::string::String,
    #[serde(default)]
    pub estimated_time_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fee_sponsorship: bool,
    #[serde(default)]
    pub fixed_rate: bool,
    #[serde(default)]
    pub estimated_fixed_rate_adjustment_usd: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    #[serde(default)]
    pub estimated_charges: ::core::option::Option<
        super::super::super::super::immutable::activity::v1::SwapCharges,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSwapStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub swap_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SwapRefund {
    pub asset: ::prost::alloc::string::String,
    pub amount: ::prost::alloc::string::String,
    #[serde(default)]
    pub tx_hash: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SwapError {
    pub reason: ::prost::alloc::string::String,
    pub message: ::prost::alloc::string::String,
    #[serde(default)]
    pub origin_tx_error: ::core::option::Option<TxError>,
    #[serde(default)]
    pub provider_reason: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSwapStatusResponse {
    pub status: ::prost::alloc::string::String,
    pub swap_kind: ::prost::alloc::string::String,
    pub provider: ::prost::alloc::string::String,
    pub input_token: ::prost::alloc::string::String,
    pub output_token: ::prost::alloc::string::String,
    pub input_amount: ::prost::alloc::string::String,
    #[serde(default)]
    pub origin_tx_hash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub destination_tx_hashes: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub output_amount: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub refund: ::core::option::Option<SwapRefund>,
    pub updated_at: ::prost::alloc::string::String,
    #[serde(default)]
    pub error: ::core::option::Option<SwapError>,
    #[serde(default)]
    pub destination_address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub charges: ::core::option::Option<
        super::super::super::super::immutable::activity::v1::SwapCharges,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSwapSponsorshipUsageRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SwapSpendingWindow {
    #[serde(default)]
    pub window_duration_minutes: i32,
    pub window_limit_usd: ::prost::alloc::string::String,
    pub usage_usd: ::prost::alloc::string::String,
    pub remaining_usd: ::prost::alloc::string::String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub sub_org_window_limit_usd: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SwapSponsorshipFeature {
    #[serde(default)]
    pub permitted: bool,
    #[serde(default)]
    pub window: ::core::option::Option<SwapSpendingWindow>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSwapSponsorshipUsageResponse {
    #[serde(default)]
    pub fee_sponsorship: ::core::option::Option<SwapSponsorshipFeature>,
    #[serde(default)]
    pub fixed_rate: ::core::option::Option<SwapSponsorshipFeature>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetGasUsageRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetGasUsageResponse {
    #[serde(default)]
    pub window_duration_minutes: i32,
    pub window_limit_usd: ::prost::alloc::string::String,
    pub usage_usd: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEarnVaultsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub provider: super::super::super::super::immutable::data::v1::EarnProvider,
    pub caip19: ::prost::alloc::string::String,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEarnVaultsResponse {
    #[serde(default)]
    pub vaults: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::EarnVault,
    >,
    #[serde(default)]
    pub page_info: ::core::option::Option<
        super::super::super::super::external::options::v1::PageInfo,
    >,
}
#[derive(Debug)]
/// Opaque, versioned payload behind a list_earn_vaults pagination cursor:
/// a vault's position in the TVL-ranked catalog, base64-encoded server-side.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnVaultCursor {
    #[serde(default)]
    pub version: u32,
    /// Catalog sort key, descending: (tvl_usd, vault_address).
    pub tvl_usd: f64,
    pub vault_address: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEarnEnabledVaultsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub provider: super::super::super::super::immutable::data::v1::EarnProvider,
    #[serde(default)]
    pub caip19: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub include_exposure: bool,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEarnEnabledVaultsResponse {
    #[serde(default)]
    pub enabled_vaults: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::EarnEnabledVault,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEarnPositionsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub wallet_address: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnPosition {
    pub vault_address: ::prost::alloc::string::String,
    pub wrapper_address: ::prost::alloc::string::String,
    pub provider: super::super::super::super::immutable::data::v1::EarnProvider,
    pub caip19: ::prost::alloc::string::String,
    pub current_value: ::prost::alloc::string::String,
    pub total_deposited: ::prost::alloc::string::String,
    pub total_withdrawn: ::prost::alloc::string::String,
    #[serde(default)]
    pub display: ::core::option::Option<EarnPositionDisplay>,
    #[serde(default)]
    pub deposits_disabled: bool,
}
#[derive(Debug)]
/// EarnPositionDisplay renders a position's current value, total deposited, and
/// total withdrawn for display only, in both USD and the asset's own units.
/// Values are for presentation; do not do arithmetic with them.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnPositionDisplay {
    pub current_value_usd: ::prost::alloc::string::String,
    pub total_deposited_usd: ::prost::alloc::string::String,
    pub total_withdrawn_usd: ::prost::alloc::string::String,
    pub current_value_crypto: ::prost::alloc::string::String,
    pub total_deposited_crypto: ::prost::alloc::string::String,
    pub total_withdrawn_crypto: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEarnPositionsResponse {
    #[serde(default)]
    pub positions: ::prost::alloc::vec::Vec<EarnPosition>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEarnRewardsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub wallet_address: ::prost::alloc::string::String,
    #[serde(default)]
    pub caip2: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// EarnReward is one wallet's rewards in one token on one chain: incentives on
/// top of vault yield, attributed off-chain by Merkl.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnReward {
    pub caip2: ::prost::alloc::string::String,
    pub caip19: ::prost::alloc::string::String,
    pub symbol: ::prost::alloc::string::String,
    #[serde(default)]
    pub decimals: i32,
    pub claimable: ::prost::alloc::string::String,
    pub claimed: ::prost::alloc::string::String,
    pub pending: ::prost::alloc::string::String,
    #[serde(default)]
    pub display: ::core::option::Option<EarnRewardDisplay>,
}
#[derive(Debug)]
/// EarnRewardDisplay renders a reward's amounts in USD and token units, for display only.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnRewardDisplay {
    pub claimable_usd: ::prost::alloc::string::String,
    pub claimable_crypto: ::prost::alloc::string::String,
    pub claimed_usd: ::prost::alloc::string::String,
    pub claimed_crypto: ::prost::alloc::string::String,
    pub pending_usd: ::prost::alloc::string::String,
    pub pending_crypto: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEarnRewardsResponse {
    #[serde(default)]
    pub rewards: ::prost::alloc::vec::Vec<EarnReward>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetEarnWithdrawStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub withdraw_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetEarnWithdrawStatusResponse {
    pub status: ::prost::alloc::string::String,
    #[serde(default)]
    pub withdraw_tx_hash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub error: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetEarnClaimRewardsStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub claim_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetEarnClaimRewardsStatusResponse {
    pub status: ::prost::alloc::string::String,
    #[serde(default)]
    pub claim_tx_hash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub error: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetClaimEarnFeesStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub claim_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetClaimEarnFeesStatusResponse {
    pub status: ::prost::alloc::string::String,
    #[serde(default)]
    pub claim_tx_hash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub error: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetEarnDepositStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub deposit_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetEarnDepositStatusResponse {
    pub status: ::prost::alloc::string::String,
    #[serde(default)]
    pub deposit_tx_hash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub error: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetEarnDeployStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub deploy_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetEarnDeployStatusResponse {
    pub status: ::prost::alloc::string::String,
    #[serde(default)]
    pub deploy_tx_hash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub error: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetNoncesRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub address: ::prost::alloc::string::String,
    pub caip2: ::prost::alloc::string::String,
    #[serde(default)]
    pub nonce: bool,
    #[serde(default)]
    pub gas_station_nonce: bool,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct GetNoncesResponse {
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::DisplayFromStr>")]
    pub nonce: ::core::option::Option<u64>,
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::DisplayFromStr>")]
    pub gas_station_nonce: ::core::option::Option<u64>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TxError {
    pub message: ::prost::alloc::string::String,
    #[serde(default)]
    pub revert_chain: ::prost::alloc::vec::Vec<RevertChainEntry>,
    #[serde(default)]
    pub solana: ::core::option::Option<SolanaFailureDetails>,
    #[serde(default)]
    pub eth: ::core::option::Option<EthFailureDetails>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthFailureDetails {
    #[serde(default)]
    pub revert_chain: ::prost::alloc::vec::Vec<RevertChainEntry>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RevertChainEntry {
    pub address: ::prost::alloc::string::String,
    pub error_type: ::prost::alloc::string::String,
    pub display_message: ::prost::alloc::string::String,
    #[serde(default)]
    pub error_details: ::core::option::Option<revert_chain_entry::ErrorDetails>,
}
/// Nested message and enum types in `RevertChainEntry`.
pub mod revert_chain_entry {
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[derive(Debug)]
    pub enum ErrorDetails {
        #[serde(rename = "ERROR_DETAILS_UNKNOWN")]
        Unknown(super::UnknownRevertError),
        #[serde(rename = "ERROR_DETAILS_NATIVE")]
        Native(super::NativeRevertError),
        #[serde(rename = "ERROR_DETAILS_CUSTOM")]
        Custom(super::CustomRevertError),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UnknownRevertError {
    #[serde(default)]
    pub selector: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub data: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct NativeRevertError {
    #[serde(default)]
    pub native_type: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub message: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::DisplayFromStr>")]
    pub panic_code: ::core::option::Option<u64>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CustomRevertError {
    #[serde(default)]
    pub error_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub params_json: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolanaFailureDetails {
    pub source: ::prost::alloc::string::String,
    #[serde(default)]
    pub rpc_code: ::core::option::Option<i32>,
    #[serde(default)]
    pub rpc_message: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub transaction_error_json: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub logs: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::DisplayFromStr>")]
    pub units_consumed: ::core::option::Option<u64>,
    #[serde(default)]
    pub inner_instructions_json: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcAppsRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub is_live: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcAppsResponse {
    #[serde(default)]
    pub tvc_apps: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::TvcApp,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcAppRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub tvc_app_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcAppResponse {
    #[serde(default)]
    pub tvc_app: ::core::option::Option<
        super::super::super::super::external::data::v1::TvcApp,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcAppDeploymentsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub app_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcAppDeploymentsResponse {
    #[serde(default)]
    pub tvc_deployments: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::TvcDeployment,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcDeploymentRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub deployment_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcDeploymentResponse {
    #[serde(default)]
    pub tvc_deployment: ::core::option::Option<
        super::super::super::super::external::data::v1::TvcDeployment,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ValidateTvcImageRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub pivot_container_image_url: ::prost::alloc::string::String,
    #[serde(default)]
    pub pivot_container_encrypted_pull_secret: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ValidateTvcImageResponse {
    pub resolved_image_digest: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcDeploymentProvisioningDetailsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub deployment_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcDeploymentProvisioningDetailsResponse {
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::base64::Base64>")]
    pub attestation_document: ::core::option::Option<::prost::alloc::vec::Vec<u8>>,
    #[serde(default)]
    #[serde_as(as = "Option<serde_with::base64::Base64>")]
    pub manifest_envelope: ::core::option::Option<::prost::alloc::vec::Vec<u8>>,
    pub provisioning_state: super::super::super::super::external::data::v1::ProvisioningState,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetAppStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub app_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetAppStatusResponse {
    #[serde(default)]
    pub app_status: ::core::option::Option<
        super::super::super::super::external::data::v1::AppStatus,
    >,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcDeploymentDebugLogsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub deployment_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub tail_lines: i32,
    #[serde(default)]
    #[serde_as(as = "serde_with::DisplayFromStr")]
    pub since_seconds: i64,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TvcDeploymentDebugLogEntry {
    #[serde(default)]
    pub line: ::core::option::Option<
        super::super::super::super::external::data::v1::LogLine,
    >,
    pub replica_label: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcDeploymentDebugLogsResponse {
    #[serde(default)]
    pub entries: ::prost::alloc::vec::Vec<TvcDeploymentDebugLogEntry>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct RefreshFeatureFlagsRequest {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct RefreshFeatureFlagsResponse {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletAddressBalancesRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub address: ::prost::alloc::string::String,
    pub caip2: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetWalletAddressBalancesResponse {
    #[serde(default)]
    pub balances: ::prost::alloc::vec::Vec<AssetBalance>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AssetBalance {
    pub caip19: ::prost::alloc::string::String,
    pub symbol: ::prost::alloc::string::String,
    pub balance: ::prost::alloc::string::String,
    #[serde(default)]
    pub decimals: i32,
    #[serde(default)]
    pub display: ::core::option::Option<AssetBalanceDisplay>,
    pub name: ::prost::alloc::string::String,
    pub token_program: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AssetBalanceDisplay {
    pub usd: ::prost::alloc::string::String,
    pub crypto: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListSupportedAssetsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub caip2: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListSupportedAssetsResponse {
    #[serde(default)]
    pub assets: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::AssetMetadata,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetIpAllowlistRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub allowlist_type: super::super::super::super::immutable::common::v1::IpAllowlistType,
    #[serde(default)]
    pub public_key: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct IpAllowlistRule {
    pub cidr: ::prost::alloc::string::String,
    pub label: ::prost::alloc::string::String,
    pub created_at: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct IpAllowlist {
    pub id: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    pub allowlist_type: super::super::super::super::immutable::common::v1::IpAllowlistType,
    #[serde(default)]
    pub public_key: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub enforced: bool,
    #[serde(default)]
    pub rules: ::prost::alloc::vec::Vec<IpAllowlistRule>,
    pub created_at: ::prost::alloc::string::String,
    pub updated_at: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetIpAllowlistResponse {
    #[serde(default)]
    pub allowlist: ::core::option::Option<IpAllowlist>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetMfaPolicyRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
    pub mfa_policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetMfaPolicyResponse {
    #[serde(default)]
    pub mfa_policy: ::core::option::Option<
        super::super::super::super::external::data::v1::MfaPolicy,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetMfaPoliciesRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetMfaPoliciesResponse {
    #[serde(default)]
    pub mfa_policies: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::MfaPolicy,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSessionProfileRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub session_profile_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSessionProfileResponse {
    #[serde(default)]
    pub session_profile: ::core::option::Option<
        super::super::super::super::external::data::v1::SessionProfile,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSessionProfilesRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetSessionProfilesResponse {
    #[serde(default)]
    pub session_profiles: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::SessionProfile,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetMfaStatusRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub activity_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub user_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetMfaStatusResponse {
    #[serde(default)]
    pub mfa_statuses: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::MfaStatus,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEmailEventsRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub email: ::prost::alloc::string::String,
    pub event_type: ::prost::alloc::string::String,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEmailEventsResponse {
    #[serde(default)]
    pub email_events: ::prost::alloc::vec::Vec<EmailEvent>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailEvent {
    pub id: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    pub message_id: ::prost::alloc::string::String,
    pub event_type: ::prost::alloc::string::String,
    pub from_address: ::prost::alloc::string::String,
    pub to_address: ::prost::alloc::string::String,
    pub sender_tenant: ::prost::alloc::string::String,
    pub timestamp: ::prost::alloc::string::String,
    pub created_at: ::prost::alloc::string::String,
    #[serde(default)]
    pub details: ::core::option::Option<EmailEventDetails>,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailEventDetails {
    pub bounce_type: ::prost::alloc::string::String,
    pub bounce_sub_type: ::prost::alloc::string::String,
    pub diagnostic_code: ::prost::alloc::string::String,
    pub delivery_smtp_response: ::prost::alloc::string::String,
    #[serde(default)]
    #[serde_as(as = "serde_with::DisplayFromStr")]
    pub delivery_processing_time_millis: u64,
    pub delivery_delay_type: ::prost::alloc::string::String,
    pub complaint_feedback_type: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListSecretsRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListSecretsResponse {
    #[serde(default)]
    pub secrets: ::prost::alloc::vec::Vec<SecretMetadata>,
}
#[derive(Debug)]
#[serde_with::serde_as]
/// Metadata view of a secret. Excludes the encrypted payload and
/// cryptographic material. For efficiency, the enclave does not authenticate
/// these fields in this view; they are for display only.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SecretMetadata {
    pub secret_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub static_properties: ::prost::alloc::vec::Vec<
        super::super::super::super::immutable::models::v1::KeyValue,
    >,
    #[serde(default)]
    #[serde_as(as = "serde_with::DisplayFromStr")]
    pub created_at_unix_ms: u64,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEthTransactionHistoryRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub address: ::prost::alloc::string::String,
    pub caip2: ::prost::alloc::string::String,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListSolTransactionHistoryRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub address: ::prost::alloc::string::String,
    pub caip2: ::prost::alloc::string::String,
    #[serde(default)]
    pub pagination_options: ::core::option::Option<
        super::super::super::super::external::options::v1::Pagination,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListEthTransactionHistoryResponse {
    #[serde(default)]
    pub transactions: ::prost::alloc::vec::Vec<EthTransactionHistoryItem>,
    #[serde(default)]
    pub page_info: ::core::option::Option<
        super::super::super::super::external::options::v1::PageInfo,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListSolTransactionHistoryResponse {
    #[serde(default)]
    pub transactions: ::prost::alloc::vec::Vec<SolTransactionHistoryItem>,
    #[serde(default)]
    pub page_info: ::core::option::Option<
        super::super::super::super::external::options::v1::PageInfo,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthTransactionHistoryItem {
    pub transaction_hash: ::prost::alloc::string::String,
    #[serde(default)]
    pub block: ::core::option::Option<TransactionHistoryBlock>,
    pub status: ::prost::alloc::string::String,
    pub origin: ::prost::alloc::string::String,
    pub from: ::prost::alloc::string::String,
    #[serde(default)]
    pub to: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fee: ::core::option::Option<TransactionHistoryFee>,
    #[serde(default)]
    pub transfers: ::prost::alloc::vec::Vec<TransactionHistoryTransfer>,
    #[serde(default)]
    pub turnkey: ::core::option::Option<TransactionHistoryTurnkey>,
    #[serde(default)]
    pub execution_failed: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolTransactionHistoryItem {
    pub signature: ::prost::alloc::string::String,
    #[serde(default)]
    pub block: ::core::option::Option<TransactionHistoryBlock>,
    pub status: ::prost::alloc::string::String,
    pub origin: ::prost::alloc::string::String,
    pub fee_payer: ::prost::alloc::string::String,
    #[serde(default)]
    pub signers: ::prost::alloc::vec::Vec<SolTransactionHistorySigner>,
    #[serde(default)]
    pub fee: ::core::option::Option<TransactionHistoryFee>,
    #[serde(default)]
    pub transfers: ::prost::alloc::vec::Vec<TransactionHistoryTransfer>,
    #[serde(default)]
    pub turnkey: ::core::option::Option<TransactionHistoryTurnkey>,
    #[serde(default)]
    pub execution_failed: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolTransactionHistorySigner {
    pub address: ::prost::alloc::string::String,
    #[serde(default)]
    pub writable: bool,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TransactionHistoryBlock {
    #[serde(default)]
    #[serde_as(as = "serde_with::DisplayFromStr")]
    pub number: i64,
    pub hash: ::prost::alloc::string::String,
    pub timestamp: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TransactionHistoryFee {
    pub amount: ::prost::alloc::string::String,
    pub caip19: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TransactionHistoryTransfer {
    pub direction: ::prost::alloc::string::String,
    #[serde(default)]
    pub asset: ::core::option::Option<TransactionHistoryAsset>,
    pub amount: ::prost::alloc::string::String,
    pub counterparty: ::prost::alloc::string::String,
    #[serde(default)]
    pub display: ::core::option::Option<TransactionHistoryDisplay>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TransactionHistoryAsset {
    pub caip19: ::prost::alloc::string::String,
    pub symbol: ::prost::alloc::string::String,
    pub name: ::prost::alloc::string::String,
    #[serde(default)]
    pub decimals: i32,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TransactionHistoryDisplay {
    pub crypto: ::prost::alloc::string::String,
    pub usd: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TransactionHistoryTurnkey {
    #[serde(default)]
    pub sponsored: bool,
    pub activity_fingerprint: ::prost::alloc::string::String,
    pub submitted_at: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcQosVersionsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcQosVersionsResponse {
    #[serde(default)]
    pub available_versions: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    pub latest_version: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcQuorumKeysRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcQuorumKeysResponse {
    #[serde(default)]
    pub tvc_quorum_keys: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::TvcQuorumKey,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcOperatorsRequest {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcOperatorsResponse {
    #[serde(default)]
    pub tvc_operators: ::prost::alloc::vec::Vec<
        super::super::super::super::external::data::v1::TvcOperator,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcManifestGenerationInfoRequest {
    pub organization_id: ::prost::alloc::string::String,
    pub app_id: ::prost::alloc::string::String,
    pub qos_version: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct GetTvcManifestGenerationInfoResponse {
    /// Available when queried; deployment creation enforces uniqueness if another
    /// client creates a deployment with the same nonce first.
    #[serde(default)]
    pub nonce: u32,
    pub namespace: ::prost::alloc::string::String,
    pub pcr0: ::prost::alloc::string::String,
    pub pcr1: ::prost::alloc::string::String,
    pub pcr2: ::prost::alloc::string::String,
    pub pcr3: ::prost::alloc::string::String,
    /// The version these values are for, which the deployment must use.
    pub qos_version: ::prost::alloc::string::String,
    #[serde(default)]
    pub default_dns_resolvers: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListIpAllowlistsRequest {
    pub organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub allowlist_type: Option<
        super::super::super::super::immutable::common::v1::IpAllowlistType,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ListIpAllowlistsResponse {
    #[serde(default)]
    pub allowlists: ::prost::alloc::vec::Vec<IpAllowlist>,
}
