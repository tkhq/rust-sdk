#[derive(Debug)]
/// Intent object crafted by Turnkey based on the user request, used to assess the permissibility of an action.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Intent {
    #[serde(default)]
    #[serde(flatten)]
    pub inner: ::core::option::Option<intent::Inner>,
}
/// Nested message and enum types in `Intent`.
pub mod intent {
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[serde(rename_all = "camelCase")]
    #[derive(Debug)]
    pub enum Inner {
        CreateOrganizationIntent(super::CreateOrganizationIntent),
        CreateAuthenticatorsIntent(super::CreateAuthenticatorsIntent),
        CreateUsersIntent(super::CreateUsersIntent),
        CreatePrivateKeysIntent(super::CreatePrivateKeysIntent),
        SignRawPayloadIntent(super::SignRawPayloadIntent),
        CreateInvitationsIntent(super::CreateInvitationsIntent),
        AcceptInvitationIntent(super::AcceptInvitationIntent),
        CreatePolicyIntent(super::CreatePolicyIntent),
        DisablePrivateKeyIntent(super::DisablePrivateKeyIntent),
        DeleteUsersIntent(super::DeleteUsersIntent),
        DeleteAuthenticatorsIntent(super::DeleteAuthenticatorsIntent),
        DeleteInvitationIntent(super::DeleteInvitationIntent),
        DeleteOrganizationIntent(super::DeleteOrganizationIntent),
        DeletePolicyIntent(super::DeletePolicyIntent),
        CreateUserTagIntent(super::CreateUserTagIntent),
        DeleteUserTagsIntent(super::DeleteUserTagsIntent),
        SignTransactionIntent(super::SignTransactionIntent),
        CreateApiKeysIntent(super::CreateApiKeysIntent),
        DeleteApiKeysIntent(super::DeleteApiKeysIntent),
        ApproveActivityIntent(super::ApproveActivityIntent),
        RejectActivityIntent(super::RejectActivityIntent),
        CreatePrivateKeyTagIntent(super::CreatePrivateKeyTagIntent),
        DeletePrivateKeyTagsIntent(super::DeletePrivateKeyTagsIntent),
        CreatePolicyIntentV2(super::CreatePolicyIntentV2),
        SetPaymentMethodIntent(super::super::billing::SetPaymentMethodIntent),
        ActivateBillingTierIntent(super::super::billing::ActivateBillingTierIntent),
        DeletePaymentMethodIntent(super::super::billing::DeletePaymentMethodIntent),
        CreatePolicyIntentV3(super::CreatePolicyIntentV3),
        CreateApiOnlyUsersIntent(super::CreateApiOnlyUsersIntent),
        UpdateRootQuorumIntent(super::UpdateRootQuorumIntent),
        UpdateUserTagIntent(super::UpdateUserTagIntent),
        UpdatePrivateKeyTagIntent(super::UpdatePrivateKeyTagIntent),
        CreateAuthenticatorsIntentV2(super::CreateAuthenticatorsIntentV2),
        AcceptInvitationIntentV2(super::AcceptInvitationIntentV2),
        CreateOrganizationIntentV2(super::CreateOrganizationIntentV2),
        CreateUsersIntentV2(super::CreateUsersIntentV2),
        CreateSubOrganizationIntent(super::CreateSubOrganizationIntent),
        CreateSubOrganizationIntentV2(super::CreateSubOrganizationIntentV2),
        UpdateAllowedOriginsIntent(super::UpdateAllowedOriginsIntent),
        CreatePrivateKeysIntentV2(super::CreatePrivateKeysIntentV2),
        UpdateUserIntent(super::UpdateUserIntent),
        UpdatePolicyIntent(super::UpdatePolicyIntent),
        SetPaymentMethodIntentV2(super::super::billing::SetPaymentMethodIntentV2),
        CreateSubOrganizationIntentV3(super::CreateSubOrganizationIntentV3),
        CreateWalletIntent(super::CreateWalletIntent),
        CreateWalletAccountsIntent(super::CreateWalletAccountsIntent),
        InitUserEmailRecoveryIntent(super::InitUserEmailRecoveryIntent),
        RecoverUserIntent(super::RecoverUserIntent),
        SetOrganizationFeatureIntent(super::SetOrganizationFeatureIntent),
        RemoveOrganizationFeatureIntent(super::RemoveOrganizationFeatureIntent),
        SignRawPayloadIntentV2(super::SignRawPayloadIntentV2),
        SignTransactionIntentV2(super::SignTransactionIntentV2),
        ExportPrivateKeyIntent(super::ExportPrivateKeyIntent),
        ExportWalletIntent(super::ExportWalletIntent),
        CreateSubOrganizationIntentV4(super::CreateSubOrganizationIntentV4),
        EmailAuthIntent(super::EmailAuthIntent),
        ExportWalletAccountIntent(super::ExportWalletAccountIntent),
        InitImportWalletIntent(super::InitImportWalletIntent),
        ImportWalletIntent(super::ImportWalletIntent),
        InitImportPrivateKeyIntent(super::InitImportPrivateKeyIntent),
        ImportPrivateKeyIntent(super::ImportPrivateKeyIntent),
        CreatePoliciesIntent(super::CreatePoliciesIntent),
        SignRawPayloadsIntent(super::SignRawPayloadsIntent),
        CreateReadOnlySessionIntent(super::CreateReadOnlySessionIntent),
        CreateOauthProvidersIntent(super::CreateOauthProvidersIntent),
        DeleteOauthProvidersIntent(super::DeleteOauthProvidersIntent),
        CreateSubOrganizationIntentV5(super::CreateSubOrganizationIntentV5),
        OauthIntent(super::OauthIntent),
        CreateApiKeysIntentV2(super::CreateApiKeysIntentV2),
        CreateReadWriteSessionIntent(super::CreateReadWriteSessionIntent),
        EmailAuthIntentV2(super::EmailAuthIntentV2),
        CreateSubOrganizationIntentV6(super::CreateSubOrganizationIntentV6),
        DeletePrivateKeysIntent(super::DeletePrivateKeysIntent),
        DeleteWalletsIntent(super::DeleteWalletsIntent),
        CreateReadWriteSessionIntentV2(super::CreateReadWriteSessionIntentV2),
        DeleteSubOrganizationIntent(super::DeleteSubOrganizationIntent),
        InitOtpAuthIntent(super::InitOtpAuthIntent),
        OtpAuthIntent(super::OtpAuthIntent),
        CreateSubOrganizationIntentV7(super::CreateSubOrganizationIntentV7),
        UpdateWalletIntent(super::UpdateWalletIntent),
        UpdatePolicyIntentV2(super::UpdatePolicyIntentV2),
        CreateUsersIntentV3(super::CreateUsersIntentV3),
        InitOtpAuthIntentV2(super::InitOtpAuthIntentV2),
        InitOtpIntent(super::InitOtpIntent),
        VerifyOtpIntent(super::VerifyOtpIntent),
        OtpLoginIntent(super::OtpLoginIntent),
        StampLoginIntent(super::StampLoginIntent),
        OauthLoginIntent(super::OauthLoginIntent),
        UpdateUserNameIntent(super::UpdateUserNameIntent),
        UpdateUserEmailIntent(super::UpdateUserEmailIntent),
        UpdateUserPhoneNumberIntent(super::UpdateUserPhoneNumberIntent),
        InitFiatOnRampIntent(super::InitFiatOnRampIntent),
        CreateSmartContractInterfaceIntent(super::CreateSmartContractInterfaceIntent),
        DeleteSmartContractInterfaceIntent(super::DeleteSmartContractInterfaceIntent),
        EnableAuthProxyIntent(super::EnableAuthProxyIntent),
        DisableAuthProxyIntent(super::DisableAuthProxyIntent),
        UpdateAuthProxyConfigIntent(super::UpdateAuthProxyConfigIntent),
        CreateOauth2CredentialIntent(super::CreateOauth2CredentialIntent),
        UpdateOauth2CredentialIntent(super::UpdateOauth2CredentialIntent),
        DeleteOauth2CredentialIntent(super::DeleteOauth2CredentialIntent),
        Oauth2AuthenticateIntent(super::Oauth2AuthenticateIntent),
        DeleteWalletAccountsIntent(super::DeleteWalletAccountsIntent),
        DeletePoliciesIntent(super::DeletePoliciesIntent),
        EthSendRawTransactionIntent(super::EthSendRawTransactionIntent),
        EthSendTransactionIntent(super::EthSendTransactionIntent),
        CreateFiatOnRampCredentialIntent(super::CreateFiatOnRampCredentialIntent),
        UpdateFiatOnRampCredentialIntent(super::UpdateFiatOnRampCredentialIntent),
        DeleteFiatOnRampCredentialIntent(super::DeleteFiatOnRampCredentialIntent),
        EmailAuthIntentV3(super::EmailAuthIntentV3),
        InitUserEmailRecoveryIntentV2(super::InitUserEmailRecoveryIntentV2),
        InitOtpIntentV2(super::InitOtpIntentV2),
        InitOtpAuthIntentV3(super::InitOtpAuthIntentV3),
        UpsertGasUsageConfigIntent(super::UpsertGasUsageConfigIntent),
        CreateTvcAppIntent(super::CreateTvcAppIntent),
        CreateTvcDeploymentIntent(super::CreateTvcDeploymentIntent),
        CreateTvcManifestApprovalsIntent(super::CreateTvcManifestApprovalsIntent),
        SolSendTransactionIntent(super::SolSendTransactionIntent),
        InitOtpIntentV3(super::InitOtpIntentV3),
        VerifyOtpIntentV2(super::VerifyOtpIntentV2),
        OtpLoginIntentV2(super::OtpLoginIntentV2),
        UpdateOrganizationNameIntent(super::UpdateOrganizationNameIntent),
        CreateSubOrganizationIntentV8(super::CreateSubOrganizationIntentV8),
        CreateOauthProvidersIntentV2(super::CreateOauthProvidersIntentV2),
        CreateUsersIntentV4(super::CreateUsersIntentV4),
        CreateWebhookEndpointIntent(super::CreateWebhookEndpointIntent),
        UpdateWebhookEndpointIntent(super::UpdateWebhookEndpointIntent),
        DeleteWebhookEndpointIntent(super::DeleteWebhookEndpointIntent),
        SetIpAllowlistIntent(super::SetIpAllowlistIntent),
        RemoveIpAllowlistIntent(super::RemoveIpAllowlistIntent),
        UpdateTvcAppLiveDeploymentIntent(super::UpdateTvcAppLiveDeploymentIntent),
        DeleteTvcDeploymentIntent(super::DeleteTvcDeploymentIntent),
        DeleteTvcAppAndDeploymentsIntent(super::DeleteTvcAppAndDeploymentsIntent),
        RestoreTvcDeploymentIntent(super::RestoreTvcDeploymentIntent),
        SparkSignFrostIntent(super::SparkSignFrostIntent),
        SparkPrepareTransferIntent(super::SparkPrepareTransferIntent),
        SparkClaimTransferIntent(super::SparkClaimTransferIntent),
        SparkPrepareLightningReceiveIntent(super::SparkPrepareLightningReceiveIntent),
        PostTvcQuorumKeyShareIntent(super::PostTvcQuorumKeyShareIntent),
        EthSendTransactionIntentV2(super::EthSendTransactionIntentV2),
        CreateMfaPolicyIntent(super::CreateMfaPolicyIntent),
        UpdateMfaPolicyIntent(super::UpdateMfaPolicyIntent),
        DeleteMfaPolicyIntent(super::DeleteMfaPolicyIntent),
        CreateSessionProfileIntent(super::CreateSessionProfileIntent),
        EarnDeployWrapperIntent(super::EarnDeployWrapperIntent),
        EarnDepositIntent(super::EarnDepositIntent),
        EarnWithdrawIntent(super::EarnWithdrawIntent),
        /// 148 reserved; was UpsertEarnClientFeeConfigIntent upsert_earn_client_fee_config_intent
        ExecuteSwapIntent(super::ExecuteSwapIntent),
        UpsertSwapConfigIntent(super::UpsertSwapConfigIntent),
        CreateTvcOperatorIntent(super::CreateTvcOperatorIntent),
        CreateTvcQuorumKeyIntent(super::CreateTvcQuorumKeyIntent),
        ReEncryptTvcQuorumKeyShareIntent(super::ReEncryptTvcQuorumKeyShareIntent),
        InitImportSecretsIntent(super::InitImportSecretsIntent),
        SolSendTransactionIntentV2(super::SolSendTransactionIntentV2),
        ClaimSwapFeesIntent(super::ClaimSwapFeesIntent),
        EarnSetWrapperStateIntent(super::EarnSetWrapperStateIntent),
        ClaimEarnFeesIntent(super::ClaimEarnFeesIntent),
        UpdateWalletAccountNameIntent(super::UpdateWalletAccountNameIntent),
        EthUndelegate7702Intent(super::EthUndelegate7702Intent),
        ExecuteSwapIntentV2(super::ExecuteSwapIntentV2),
        CreateSwapQuoteIntent(super::CreateSwapQuoteIntent),
        ImportSecretsIntent(super::ImportSecretsIntent),
        ExportSecretsIntent(super::ExportSecretsIntent),
        CreateUsageControlIntent(super::CreateUsageControlIntent),
        DeleteUsageControlsIntent(super::DeleteUsageControlsIntent),
        UpdatePaymentMethodIntent(super::super::billing::UpdatePaymentMethodIntent),
        CreateSwapQuoteIntentV2(super::CreateSwapQuoteIntentV2),
        ExecuteSwapIntentV3(super::ExecuteSwapIntentV3),
        DeleteSecretsIntent(super::DeleteSecretsIntent),
        EarnClaimRewardsIntent(super::EarnClaimRewardsIntent),
        CreateSwapQuoteIntentV3(super::CreateSwapQuoteIntentV3),
        CreateSubOrganizationIntentV9(super::CreateSubOrganizationIntentV9),
        VerifyWalletAuthenticatorIntent(super::VerifyWalletAuthenticatorIntent),
        UpsertSwapFeeSponsorshipLimitConfigIntent(
            super::UpsertSwapFeeSponsorshipLimitConfigIntent,
        ),
        UpsertSwapFixedRateLimitConfigIntent(
            super::UpsertSwapFixedRateLimitConfigIntent,
        ),
        CreateFiatOnRampSessionIntent(super::CreateFiatOnRampSessionIntent),
        CreateFiatOffRampSessionIntent(super::CreateFiatOffRampSessionIntent),
        ExecuteSwapIntentV4(super::ExecuteSwapIntentV4),
        CreateWalletAuthenticatorsIntent(super::CreateWalletAuthenticatorsIntent),
        DeleteWalletAuthenticatorsIntent(super::DeleteWalletAuthenticatorsIntent),
        EnableSmsForCountriesIntent(super::EnableSmsForCountriesIntent),
        DisableSmsForCountriesIntent(super::DisableSmsForCountriesIntent),
        CreateFiatRampCredentialIntent(super::CreateFiatRampCredentialIntent),
        UpdateFiatRampCredentialIntent(super::UpdateFiatRampCredentialIntent),
        CreateExternalSignerIntentV1(super::CreateExternalSignerIntentV1),
        DeleteExternalSignerIntentV1(super::DeleteExternalSignerIntentV1),
        MintJwtIntent(super::MintJwtIntent),
        AddNotificationDomainsIntent(super::AddNotificationDomainsIntent),
        DeleteNotificationDomainsIntent(super::DeleteNotificationDomainsIntent),
        InitOauth2AuthenticateIntent(super::InitOauth2AuthenticateIntent),
        Oauth2AuthenticateIntentV2(super::Oauth2AuthenticateIntentV2),
        CreateIpAllowlistsIntent(super::CreateIpAllowlistsIntent),
        UpdateIpAllowlistRulesIntent(super::UpdateIpAllowlistRulesIntent),
        SetIpAllowlistEnforcementIntent(super::SetIpAllowlistEnforcementIntent),
        DeleteIpAllowlistsIntent(super::DeleteIpAllowlistsIntent),
        VerifyOtpIntentV3(super::VerifyOtpIntentV3),
        TronSendTransactionIntent(super::TronSendTransactionIntent),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateAuthProxyConfigIntent {
    /// @inject_tag: validate:"omitempty,dive"
    #[serde(default)]
    pub allowed_origins: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,dive"
    #[serde(default)]
    pub allowed_auth_methods: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub email_auth_template_id: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,uuid"
    #[serde(default)]
    pub otp_template_id: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub email_customization_params: ::core::option::Option<EmailCustomizationParams>,
    #[serde(default)]
    pub sms_customization_params: ::core::option::Option<SmsCustomizationParams>,
    #[serde(default)]
    pub wallet_kit_settings: ::core::option::Option<WalletKitSettingsParams>,
    /// @inject_tag: validate:"omitempty,numeric"
    #[serde(default)]
    pub otp_expiration_seconds: ::core::option::Option<i32>,
    /// @inject_tag: validate:"omitempty,numeric"
    #[serde(default)]
    pub verification_token_expiration_seconds: ::core::option::Option<i32>,
    /// @inject_tag: validate:"omitempty,numeric"
    #[serde(default)]
    pub session_expiration_seconds: ::core::option::Option<i32>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub otp_alphanumeric: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,numeric,min=6,max=9"
    #[serde(default)]
    pub otp_length: ::core::option::Option<i32>,
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub verification_token_required_for_get_account_pii: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,dive"
    #[serde(default)]
    pub social_linking_client_ids: ::prost::alloc::vec::Vec<
        ::prost::alloc::string::String,
    >,
    #[serde(default)]
    pub captcha_enabled: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateAuthProxyConfigResult {
    /// @inject_tag: validate:"required,uuid"
    pub config_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct EnableAuthProxyIntent {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct DisableAuthProxyIntent {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapConfigIntent {
    #[serde(default)]
    pub fee_receiver_wallet_address: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    #[serde(default)]
    pub fee_bps: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub stable_fee_bps: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct ClaimSwapFeesIntent {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOrganizationIntent {
    /// @inject_tag: validate:"required,tk_label_length"
    pub organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,email,tk_email"
    pub root_email: ::prost::alloc::string::String,
    #[serde(default)]
    pub root_authenticator: ::core::option::Option<AuthenticatorParams>,
    /// @inject_tag: validate:"uuid"
    #[serde(default)]
    pub root_user_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOrganizationIntentV2 {
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,email,tk_email"
    pub root_email: ::prost::alloc::string::String,
    #[serde(default)]
    pub root_authenticator: ::core::option::Option<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"uuid"
    #[serde(default)]
    pub root_user_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateAuthenticatorsIntent {
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParams>,
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateAuthenticatorsIntentV2 {
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateApiKeysIntent {
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::api::ApiKeyParams>,
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateApiKeysIntentV2 {
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<ApiKeyParamsV2>,
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsersIntent {
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub users: ::prost::alloc::vec::Vec<UserParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsersIntentV2 {
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub users: ::prost::alloc::vec::Vec<UserParamsV2>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsersIntentV3 {
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub users: ::prost::alloc::vec::Vec<UserParamsV3>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsersIntentV4 {
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub users: ::prost::alloc::vec::Vec<UserParamsV4>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserIntent {
    /// @inject_tag: validate:"uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    #[serde(default)]
    pub user_name: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,dive,uuid"
    #[serde(default)]
    pub user_tag_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,e164"
    #[serde(default)]
    pub user_phone_number: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserNameIntent {
    /// @inject_tag: validate:"uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub user_name: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserEmailIntent {
    /// @inject_tag: validate:"uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    pub user_email: ::prost::alloc::string::String,
    #[serde(default)]
    pub verification_token: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserPhoneNumberIntent {
    /// @inject_tag: validate:"uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,e164"
    pub user_phone_number: ::prost::alloc::string::String,
    #[serde(default)]
    pub verification_token: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWalletIntent {
    /// @inject_tag: validate:"uuid"
    pub wallet_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub wallet_name: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWalletAccountNameIntent {
    /// @inject_tag: validate:"required,uuid"
    pub wallet_account_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub name: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateOrganizationNameIntent {
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub organization_name: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateInvitationsIntent {
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub invitations: ::prost::alloc::vec::Vec<InvitationParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AcceptInvitationIntent {
    /// @inject_tag: validate:"required,uuid"
    pub invitation_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub authenticator: ::core::option::Option<AuthenticatorParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AcceptInvitationIntentV2 {
    /// @inject_tag: validate:"required,uuid"
    pub invitation_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub authenticator: ::core::option::Option<AuthenticatorParamsV2>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateApiOnlyUsersIntent {
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub api_only_users: ::prost::alloc::vec::Vec<ApiOnlyUserParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletIntent {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub wallet_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub accounts: ::prost::alloc::vec::Vec<WalletAccountParams>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub mnemonic_length: ::core::option::Option<i32>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletAccountsIntent {
    /// @inject_tag: validate:"required,uuid"
    pub wallet_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub accounts: ::prost::alloc::vec::Vec<WalletAccountParams>,
    #[serde(default)]
    pub persist: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePrivateKeysIntent {
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub private_keys: ::prost::alloc::vec::Vec<PrivateKeyParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePrivateKeysIntentV2 {
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub private_keys: ::prost::alloc::vec::Vec<PrivateKeyParams>,
    #[serde(default)]
    pub external_signer_pubkey: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub external_signer_wrapping_key_id: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignRawPayloadIntent {
    /// @inject_tag: validate:"required,uuid"
    pub private_key_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub payload: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encoding: super::super::common::v1::PayloadEncoding,
    pub hash_function: super::super::common::v1::HashFunction,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignRawPayloadIntentV2 {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub payload: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encoding: super::super::common::v1::PayloadEncoding,
    pub hash_function: super::super::common::v1::HashFunction,
    #[serde(default)]
    pub external_signer_pubkey: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignRawPayloadsIntent {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub payloads: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    pub encoding: super::super::common::v1::PayloadEncoding,
    pub hash_function: super::super::common::v1::HashFunction,
    #[serde(default)]
    pub external_signer_pubkey: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePolicyIntent {
    /// @inject_tag: validate:"required,tk_label_length"
    pub policy_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub selectors: ::prost::alloc::vec::Vec<Selector>,
    pub effect: super::super::common::v1::Effect,
    pub notes: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePolicyIntentV2 {
    /// @inject_tag: validate:"required,tk_label_length"
    pub policy_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub selectors: ::prost::alloc::vec::Vec<SelectorV2>,
    pub effect: super::super::common::v1::Effect,
    pub notes: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePolicyIntentV3 {
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub policy_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub effect: super::super::common::v1::Effect,
    #[serde(default)]
    pub condition: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub consensus: ::core::option::Option<::prost::alloc::string::String>,
    pub notes: ::prost::alloc::string::String,
    #[serde(default)]
    pub time: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePoliciesIntent {
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub policies: ::prost::alloc::vec::Vec<CreatePolicyIntentV3>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct CreateReadOnlySessionIntent {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateReadWriteSessionIntent {
    pub target_public_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"email,tk_email"
    pub email: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub api_key_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateReadWriteSessionIntentV2 {
    pub target_public_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,uuid"
    #[serde(default)]
    pub user_id: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub api_key_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Selector {
    pub subject: ::prost::alloc::string::String,
    pub operator: super::super::common::v1::Operator,
    pub target: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SelectorV2 {
    pub subject: ::prost::alloc::string::String,
    pub operator: super::super::common::v1::Operator,
    #[serde(default)]
    pub targets: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DisablePrivateKeyIntent {
    /// @inject_tag: validate:"required,uuid"
    pub private_key_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUsersIntent {
    /// @inject_tag: validate:"required,dive,required,uuid"
    #[serde(default)]
    pub user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteInvitationIntent {
    /// @inject_tag: validate:"required,uuid"
    pub invitation_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteApiKeysIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive,required,uuid"
    #[serde(default)]
    pub api_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteAuthenticatorsIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive,required,uuid"
    #[serde(default)]
    pub authenticator_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOrganizationIntent {
    /// @inject_tag: validate:"required,uuid"
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePolicyIntent {
    /// @inject_tag: validate:"required,uuid"
    pub policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUserTagIntent {
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub user_tag_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserTagIntent {
    /// @inject_tag: validate:"uuid"
    pub user_tag_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    #[serde(default)]
    pub new_user_tag_name: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub add_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub remove_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUserTagsIntent {
    /// @inject_tag: validate:"required,dive,required,uuid"
    #[serde(default)]
    pub user_tag_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePrivateKeyTagIntent {
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub private_key_tag_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePrivateKeyTagIntent {
    /// @inject_tag: validate:"uuid"
    pub private_key_tag_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    #[serde(default)]
    pub new_private_key_tag_name: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub add_private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub remove_private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePrivateKeyTagsIntent {
    /// @inject_tag: validate:"required,dive,required,uuid"
    #[serde(default)]
    pub private_key_tag_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignTransactionIntent {
    /// @inject_tag: validate:"required,uuid"
    pub private_key_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub unsigned_transaction: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub r#type: super::super::common::v1::TransactionType,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignTransactionIntentV2 {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub unsigned_transaction: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub r#type: super::super::common::v1::TransactionType,
    #[serde(default)]
    pub external_signer_pubkey: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolSendTransactionIntent {
    /// @inject_tag: validate:"required"
    pub unsigned_transaction: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// If true, Turnkey acts as fee payer and may inject a fresh blockhash
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    #[serde(default)]
    pub recent_blockhash: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// TronSendTransactionIntent describes one Tron transaction for Turnkey to build, sign and send.
/// Without data it is a TRX transfer (TransferContract); with data it is a contract call
/// (TriggerSmartContract), such as a TRC20 transfer. An unset timestamp defaults to the activity's
/// timestamp, and an unset expiration to 5 minutes after the newest approval, so both follow from what
/// the approvers sign. Turnkey picks an unset reference block when it sends. Set ref_block_id as well
/// to fix every byte of the transaction in what the approvers sign.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TronSendTransactionIntent {
    /// @inject_tag: validate:"required"
    pub from: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub to: ::prost::alloc::string::String,
    #[serde(default)]
    pub value: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub data: ::core::option::Option<::prost::alloc::string::String>,
    /// fee_limit is the most TRX, in SUN, the sender lets a contract call burn to pay for Energy, the
    /// resource Tron meters contract execution in (as EVM chains meter it in gas). Energy is paid
    /// first from the sender's staked or delegated Energy, and only the shortfall is burned as TRX at
    /// the network's Energy price, so the fee limit is a cap, not a price: the sender is charged for
    /// the Energy actually used and the rest stays in the account. Tron has no fee market, so a higher
    /// limit does not make a transaction land sooner. A call that would need more than the limit fails
    /// on chain with OUT_OF_ENERGY and still pays for the Energy it used. The limit is part of the
    /// signed transaction, so policies can check it (tron.tx.fee_limit). It does not cover Bandwidth
    /// (the transaction's size), and a TRX transfer has none. The network caps it (getmaxfeelimit,
    /// 15,000 TRX on mainnet). When omitted, Turnkey estimates the call's Energy and adds a margin.
    #[serde(default)]
    pub fee_limit: ::core::option::Option<::prost::alloc::string::String>,
    /// sponsor is reserved for sponsored sends, which are not supported yet; true is rejected. Policies
    /// can already check it (activity.params.sponsor).
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    /// ref_block_id is the reference block (TaPoS). Tron transactions carry no chain ID: a node accepts
    /// one only if its recent blocks include the referenced block, so the reference block is what ties
    /// the transaction to one network. Bytes 6..8 of the ID become ref_block_bytes and bytes 8..16
    /// ref_block_hash. A node keeps the last 65,536 blocks (about two days) for this check.
    #[serde(default)]
    pub ref_block_id: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub expiration: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub timestamp: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolSendTransactionIntentV2 {
    /// @inject_tag: validate:"required"
    pub unsigned_transaction: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,min=1,max=16,dive,required"
    #[serde(default)]
    pub sign_withs: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// If true, Turnkey acts as fee payer and may inject a fresh blockhash
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    #[serde(default)]
    pub recent_blockhash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub external_signer_pubkey: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendTransactionIntent {
    /// @inject_tag: validate:"required"
    pub from: ::prost::alloc::string::String,
    /// If false or unset, constructs a standard EIP-1559 transaction. If true, constructs an EIP-712 meta-transaction for Gas Station.
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub to: ::prost::alloc::string::String,
    #[serde(default)]
    pub value: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub data: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub nonce: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub gas_limit: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub max_fee_per_gas: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub max_priority_fee_per_gas: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub deadline: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub gas_station_nonce: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthCallParams {
    /// @inject_tag: validate:"required"
    pub to: ::prost::alloc::string::String,
    #[serde(default)]
    pub value: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub data: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendTransactionIntentV2 {
    /// @inject_tag: validate:"required"
    pub from: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    /// If false or unset, the EOA pays gas (EIP-1559 for single call, EIP-7702 self-delegation for batch). If true, Gas Station pays gas via EIP-7702.
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    #[serde(default)]
    pub nonce: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub gas_limit: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub max_fee_per_gas: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub max_priority_fee_per_gas: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub deadline: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub gas_station_nonce: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required,min=1,max=50,dive"
    #[serde(default)]
    pub calls: ::prost::alloc::vec::Vec<EthCallParams>,
    #[serde(default)]
    pub external_signer_pubkey: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExecuteSwapIntent {
    /// @inject_tag: validate:"required"
    pub input_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub output_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_amount: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub wallet_account: ::prost::alloc::string::String,
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    #[serde(default)]
    pub slippage: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub provider: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    pub min_output_amount: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ApproveActivityIntent {
    /// @inject_tag: validate:"required"
    pub fingerprint: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RejectActivityIntent {
    /// @inject_tag: validate:"required"
    pub fingerprint: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateRootQuorumIntent {
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub threshold: i32,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateAllowedOriginsIntent {
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub allowed_origins: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSmartContractInterfaceIntent {
    /// @inject_tag: validate:"required"
    pub smart_contract_address: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,tk_max_length=400000"
    pub smart_contract_interface: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub r#type: super::super::common::v1::SmartContractInterfaceType,
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub label: ::prost::alloc::string::String,
    pub notes: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteSmartContractInterfaceIntent {
    /// @inject_tag: validate:"required"
    pub smart_contract_interface_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntent {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub name: ::prost::alloc::string::String,
    #[serde(default)]
    pub root_authenticator: ::core::option::Option<AuthenticatorParamsV2>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntentV2 {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub sub_organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub root_users: ::prost::alloc::vec::Vec<RootUserParams>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub root_quorum_threshold: i32,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntentV3 {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub sub_organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub root_users: ::prost::alloc::vec::Vec<RootUserParams>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub root_quorum_threshold: i32,
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub private_keys: ::prost::alloc::vec::Vec<PrivateKeyParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntentV4 {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub sub_organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub root_users: ::prost::alloc::vec::Vec<RootUserParams>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub root_quorum_threshold: i32,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletParams>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_recovery: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_auth: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntentV5 {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub sub_organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub root_users: ::prost::alloc::vec::Vec<RootUserParamsV2>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub root_quorum_threshold: i32,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletParams>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_recovery: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_auth: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntentV6 {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub sub_organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub root_users: ::prost::alloc::vec::Vec<RootUserParamsV3>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub root_quorum_threshold: i32,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletParams>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_recovery: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_auth: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntentV7 {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub sub_organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub root_users: ::prost::alloc::vec::Vec<RootUserParamsV4>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub root_quorum_threshold: i32,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletParams>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_recovery: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_auth: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_sms_auth: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_otp_email_auth: ::core::option::Option<bool>,
    #[serde(default)]
    pub verification_token: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub client_signature: ::core::option::Option<ClientSignature>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntentV8 {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub sub_organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub root_users: ::prost::alloc::vec::Vec<RootUserParamsV5>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub root_quorum_threshold: i32,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletParams>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_recovery: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_auth: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_sms_auth: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_otp_email_auth: ::core::option::Option<bool>,
    #[serde(default)]
    pub verification_token: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub client_signature: ::core::option::Option<ClientSignature>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationIntentV9 {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    pub sub_organization_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub root_users: ::prost::alloc::vec::Vec<RootUserParamsV6>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub root_quorum_threshold: i32,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletParams>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_recovery: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_email_auth: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_sms_auth: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub disable_otp_email_auth: ::core::option::Option<bool>,
    #[serde(default)]
    pub verification_token: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub client_signature: ::core::option::Option<ClientSignature>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePolicyIntent {
    /// @inject_tag: validate:"uuid"
    pub policy_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    #[serde(default)]
    pub policy_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub policy_effect: Option<super::super::common::v1::Effect>,
    #[serde(default)]
    pub policy_condition: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub policy_consensus: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub policy_notes: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePolicyIntentV2 {
    /// @inject_tag: validate:"uuid"
    pub policy_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    #[serde(default)]
    pub policy_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub policy_effect: Option<super::super::common::v1::Effect>,
    #[serde(default)]
    pub policy_condition: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub policy_consensus: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub policy_notes: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub time: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RecoverUserIntent {
    #[serde(default)]
    pub authenticator: ::core::option::Option<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SetOrganizationFeatureIntent {
    pub name: super::super::common::v1::FeatureName,
    #[serde(default)]
    pub value: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct RemoveOrganizationFeatureIntent {
    pub name: super::super::common::v1::FeatureName,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportPrivateKeyIntent {
    /// @inject_tag: validate:"required,uuid"
    pub private_key_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportWalletIntent {
    /// @inject_tag: validate:"required,uuid"
    pub wallet_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub language: Option<super::super::common::v1::MnemonicLanguage>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportWalletAccountIntent {
    /// @inject_tag: validate:"required"
    pub address: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitImportWalletIntent {
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitImportPrivateKeyIntent {
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateMfaPolicyIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub mfa_policy_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub condition: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub required_authentication_methods: ::prost::alloc::vec::Vec<
        RequiredAuthenticationMethodParams,
    >,
    #[serde(default)]
    pub order: u32,
    #[serde(default)]
    pub notes: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateMfaPolicyIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,uuid"
    pub mfa_policy_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    #[serde(default)]
    pub mfa_policy_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub condition: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub required_authentication_methods: ::prost::alloc::vec::Vec<
        RequiredAuthenticationMethodParams,
    >,
    #[serde(default)]
    pub order: ::core::option::Option<u32>,
    #[serde(default)]
    pub notes: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteMfaPolicyIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,uuid"
    pub mfa_policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSessionProfileIntent {
    pub session_profile_name: ::prost::alloc::string::String,
    pub scope: ::prost::alloc::string::String,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub notes: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnDeployWrapperIntent {
    /// @inject_tag: validate:"required"
    pub vault_address: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub client_fee_bps: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub client_fee_wallet: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnDepositIntent {
    /// @inject_tag: validate:"required"
    pub wrapper_address: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub assets: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    /// If true, Turnkey acts as fee payer via Gas Station.
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    #[serde(default)]
    pub evm_data_suffix: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnWithdrawIntent {
    /// @inject_tag: validate:"required"
    pub wrapper_address: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    /// If true, Turnkey acts as fee payer via Gas Station.
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    /// @inject_tag: validate:"required"
    pub amount_value: ::prost::alloc::string::String,
    #[serde(default)]
    pub evm_data_suffix: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnSetWrapperStateIntent {
    /// @inject_tag: validate:"required"
    pub wrapper_address: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub deposits_disabled: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ClaimEarnFeesIntent {
    /// @inject_tag: validate:"required"
    pub wrapper_address: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnClaimRewardsIntent {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    /// If true, Turnkey acts as fee payer via Gas Station.
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    #[serde(default)]
    pub evm_data_suffix: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RootUserParams {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::api::ApiKeyParams>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RootUserParamsV2 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::api::ApiKeyParams>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RootUserParamsV3 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<ApiKeyParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RootUserParamsV4 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,e164"
    #[serde(default)]
    pub user_phone_number: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<ApiKeyParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RootUserParamsV5 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,e164"
    #[serde(default)]
    pub user_phone_number: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<ApiKeyParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParamsV2>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RootUserParamsV6 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,e164"
    #[serde(default)]
    pub user_phone_number: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<ApiKeyParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub wallet_authenticators: ::prost::alloc::vec::Vec<WalletAuthenticatorParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct WalletAuthenticatorParams {
    /// @inject_tag: validate:"required"
    pub r#type: super::super::common::v1::WalletAuthenticatorType,
    /// @inject_tag: validate:"required"
    pub address: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub domain: ::prost::alloc::string::String,
    #[serde(default)]
    pub verification_token: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletAuthenticatorsIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub wallet_authenticators: ::prost::alloc::vec::Vec<WalletAuthenticatorParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletAuthenticatorsIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive,required,uuid"
    #[serde(default)]
    pub wallet_authenticator_ids: ::prost::alloc::vec::Vec<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
/// Each of these customization parameters are optional; resort to defaults if any are not provided.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailCustomizationParams {
    #[serde(default)]
    pub app_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub logo_url: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub magic_link_template: ::core::option::Option<::prost::alloc::string::String>,
    ///
    /// We're electing to support user-provided dynamic template variables via JSON string.
    /// This is for a subset of customers who want to have custom email templates with Turnkey
    /// and the ability to update them on the fly.
    /// The procedure: provide a Turnkey eng the new template, and pass their desired variables through this field.
    /// These variables will get injected into their template. Since we have no control over the defined variables,
    /// we'll opt use a key-value map (JSON string) to set them. Note that we can't use protobuf maps due to serialization issues,
    /// which may produce issues with user request signature verification.
    #[serde(default)]
    pub template_variables: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub template_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// This proto message is to be used for newer email-related activities (OTP).
/// Note that app_name is no longer a parameter here, as it is required in the top-level intent for these activities.
/// All other fields remain optional and will fall back to defaults.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailCustomizationParamsV2 {
    #[serde(default)]
    pub logo_url: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub magic_link_template: ::core::option::Option<::prost::alloc::string::String>,
    ///
    /// We're electing to support user-provided dynamic template variables via JSON string.
    /// This is for a subset of customers who want to have custom email templates with Turnkey
    /// and the ability to update them on the fly.
    /// The procedure: provide a Turnkey eng the new template, and pass their desired variables through this field.
    /// These variables will get injected into their template. Since we have no control over the defined variables,
    /// we'll opt use a key-value map (JSON string) to set them. Note that we can't use protobuf maps due to serialization issues,
    /// which may produce issues with user request signature verification.
    #[serde(default)]
    pub template_variables: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub template_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// A new proto message specifically for "legacy" endpoints: Email Auth and Email Recovery.
/// Note that app_name is now a required parameter for newer versions of these activities.
/// All other fields remain optional and will fall back to defaults.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailAuthCustomizationParams {
    /// @inject_tag: validate:"tk_label_length,tk_label"
    pub app_name: ::prost::alloc::string::String,
    #[serde(default)]
    pub logo_url: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub magic_link_template: ::core::option::Option<::prost::alloc::string::String>,
    ///
    /// We're electing to support user-provided dynamic template variables via JSON string.
    /// This is for a subset of customers who want to have custom email templates with Turnkey
    /// and the ability to update them on the fly.
    /// The procedure: provide a Turnkey eng the new template, and pass their desired variables through this field.
    /// These variables will get injected into their template. Since we have no control over the defined variables,
    /// we'll opt use a key-value map (JSON string) to set them. Note that we can't use protobuf maps due to serialization issues,
    /// which may produce issues with user request signature verification.
    #[serde(default)]
    pub template_variables: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub template_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// Each of these customization parameters are optional; resort to defaults if any are not provided.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SmsCustomizationParams {
    #[serde(default)]
    pub template: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// The Wallet Kit pulls from these settings automatically. They can be overwritten locally by passing them into the TurnkeyProvider
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct WalletKitSettingsParams {
    #[serde(default)]
    pub enabled_social_providers: ::prost::alloc::vec::Vec<
        ::prost::alloc::string::String,
    >,
    /// Map of social login providers to their OAuth client IDs.
    /// Example: { "google": "123.apps.googleusercontent.com", "apple": "com.example.app" }
    #[serde(default)]
    pub oauth_client_ids: ::std::collections::HashMap<
        ::prost::alloc::string::String,
        ::prost::alloc::string::String,
    >,
    /// Global OAuth redirect URL used for social logins.
    pub oauth_redirect_url: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitUserEmailRecoveryIntent {
    /// @inject_tag: validate:"email,tk_email"
    pub email: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParams>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitUserEmailRecoveryIntentV2 {
    /// @inject_tag: validate:"email,tk_email"
    pub email: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailAuthCustomizationParams>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OauthLoginIntent {
    /// @inject_tag: validate:"required"
    pub oidc_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,hexadecimal"
    pub public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
    #[serde(default)]
    pub session_profile_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct StampLoginIntent {
    /// @inject_tag: validate:"omitempty,hexadecimal"
    pub public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
    #[serde(default)]
    pub session_profile_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OtpLoginIntent {
    pub verification_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,hexadecimal"
    pub public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
    #[serde(default)]
    pub client_signature: ::core::option::Option<ClientSignature>,
    #[serde(default)]
    pub session_profile_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OtpLoginIntentV2 {
    pub verification_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,hexadecimal"
    pub public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub client_signature: ::core::option::Option<ClientSignature>,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
    #[serde(default)]
    pub session_profile_id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpAuthIntent {
    /// @inject_tag: validate:"required,oneof=OTP_TYPE_SMS OTP_TYPE_EMAIL OTP_TYPE_WHATSAPP"
    pub otp_type: ::prost::alloc::string::String,
    pub contact: ::prost::alloc::string::String,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParams>,
    #[serde(default)]
    pub sms_customization: ::core::option::Option<SmsCustomizationParams>,
    #[serde(default)]
    pub user_identifier: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpIntent {
    /// @inject_tag: validate:"required,oneof=OTP_TYPE_SMS OTP_TYPE_EMAIL OTP_TYPE_WHATSAPP"
    pub otp_type: ::prost::alloc::string::String,
    pub contact: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,min=6,max=9"
    #[serde(default)]
    pub otp_length: ::core::option::Option<i32>,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParams>,
    #[serde(default)]
    pub sms_customization: ::core::option::Option<SmsCustomizationParams>,
    #[serde(default)]
    pub user_identifier: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub alphanumeric: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,numeric,max=600"
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpIntentV2 {
    /// @inject_tag: validate:"required,oneof=OTP_TYPE_SMS OTP_TYPE_EMAIL OTP_TYPE_WHATSAPP"
    pub otp_type: ::prost::alloc::string::String,
    pub contact: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,min=6,max=9"
    #[serde(default)]
    pub otp_length: ::core::option::Option<i32>,
    /// @inject_tag: validate:"tk_label_length,tk_label"
    pub app_name: ::prost::alloc::string::String,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParamsV2>,
    #[serde(default)]
    pub sms_customization: ::core::option::Option<SmsCustomizationParams>,
    #[serde(default)]
    pub user_identifier: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub alphanumeric: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,numeric,max=600"
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpIntentV3 {
    /// @inject_tag: validate:"required,oneof=OTP_TYPE_SMS OTP_TYPE_EMAIL OTP_TYPE_WHATSAPP"
    pub otp_type: ::prost::alloc::string::String,
    pub contact: ::prost::alloc::string::String,
    /// @inject_tag: validate:"tk_label_length,tk_label"
    pub app_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,min=6,max=9"
    #[serde(default)]
    pub otp_length: ::core::option::Option<i32>,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParamsV2>,
    #[serde(default)]
    pub sms_customization: ::core::option::Option<SmsCustomizationParams>,
    #[serde(default)]
    pub user_identifier: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub alphanumeric: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,numeric,max=600"
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpAuthIntentV2 {
    /// @inject_tag: validate:"required,oneof=OTP_TYPE_SMS OTP_TYPE_EMAIL OTP_TYPE_WHATSAPP"
    pub otp_type: ::prost::alloc::string::String,
    pub contact: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,min=6,max=9"
    #[serde(default)]
    pub otp_length: ::core::option::Option<i32>,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParams>,
    #[serde(default)]
    pub sms_customization: ::core::option::Option<SmsCustomizationParams>,
    #[serde(default)]
    pub user_identifier: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub alphanumeric: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpAuthIntentV3 {
    /// @inject_tag: validate:"required,oneof=OTP_TYPE_SMS OTP_TYPE_EMAIL OTP_TYPE_WHATSAPP"
    pub otp_type: ::prost::alloc::string::String,
    pub contact: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,min=6,max=9"
    #[serde(default)]
    pub otp_length: ::core::option::Option<i32>,
    /// @inject_tag: validate:"tk_label_length,tk_label"
    pub app_name: ::prost::alloc::string::String,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParamsV2>,
    #[serde(default)]
    pub sms_customization: ::core::option::Option<SmsCustomizationParams>,
    #[serde(default)]
    pub user_identifier: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub alphanumeric: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,numeric,max=600"
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct SolanaConfig {
    #[serde(default)]
    pub rent_prefund_enabled: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapFeeSponsorshipLimitConfigIntent {
    /// @inject_tag: validate:"required"
    pub org_window_limit_usd: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub sub_org_window_limit_usd: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,numeric"
    pub window_duration_minutes: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub enabled: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapFeeSponsorshipLimitConfigResult {
    /// @inject_tag: validate:"required,uuid4"
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapFixedRateLimitConfigIntent {
    /// @inject_tag: validate:"required"
    pub org_window_limit_usd: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub sub_org_window_limit_usd: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,numeric"
    pub window_duration_minutes: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub enabled: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapFixedRateLimitConfigResult {
    /// @inject_tag: validate:"required,uuid4"
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertGasUsageConfigIntent {
    /// @inject_tag: validate:"required,numeric"
    pub org_window_limit_usd: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,numeric"
    pub sub_org_window_limit_usd: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,numeric"
    pub window_duration_minutes: ::prost::alloc::string::String,
    #[serde(default)]
    pub enabled: ::core::option::Option<bool>,
    #[serde(default)]
    pub solana_config: ::core::option::Option<SolanaConfig>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerifyOtpIntent {
    /// @inject_tag: validate:"required"
    pub otp_id: ::prost::alloc::string::String,
    pub otp_code: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,numeric,max=86400"
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,hexadecimal"
    #[serde(default)]
    pub public_key: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerifyOtpIntentV3 {
    /// @inject_tag: validate:"required"
    pub otp_id: ::prost::alloc::string::String,
    pub encrypted_otp_bundle: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,numeric,max=86400"
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerifyOtpIntentV2 {
    /// @inject_tag: validate:"required"
    pub otp_id: ::prost::alloc::string::String,
    pub encrypted_otp_bundle: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,numeric,max=86400"
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OtpAuthIntent {
    /// @inject_tag: validate:"required"
    pub otp_id: ::prost::alloc::string::String,
    pub otp_code: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub api_key_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OauthIntent {
    /// @inject_tag: validate:"required"
    pub oidc_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub api_key_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailAuthIntent {
    /// @inject_tag: validate:"email,tk_email"
    pub email: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub api_key_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParams>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailAuthIntentV2 {
    /// @inject_tag: validate:"email,tk_email"
    pub email: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub api_key_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailCustomizationParams>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailAuthIntentV3 {
    /// @inject_tag: validate:"email,tk_email"
    pub email: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub api_key_name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub email_customization: ::core::option::Option<EmailAuthCustomizationParams>,
    #[serde(default)]
    pub invalidate_existing: ::core::option::Option<bool>,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub send_from_email_address: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub send_from_email_sender_name: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub reply_to_email_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// Deprecated: use CreateFiatOnRampSessionIntent with a quote from GetFiatOnRampQuotes.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitFiatOnRampIntent {
    /// @inject_tag: validate:"required"
    pub onramp_provider: super::super::common::v1::FiatOnRampProvider,
    /// @inject_tag: validate:"required"
    pub wallet_address: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub network: super::super::common::v1::FiatOnRampBlockchainNetwork,
    /// @inject_tag: validate:"required"
    pub crypto_currency_code: super::super::common::v1::FiatOnRampCryptoCurrency,
    #[serde(default)]
    pub fiat_currency_code: Option<super::super::common::v1::FiatOnRampCurrency>,
    #[serde(default)]
    pub fiat_currency_amount: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub payment_method: Option<super::super::common::v1::FiatOnRampPaymentMethod>,
    #[serde(default)]
    pub country_code: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub country_subdivision_code: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub sandbox_mode: ::core::option::Option<bool>,
    #[serde(default)]
    pub url_for_signature: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOnRampSessionIntent {
    /// @inject_tag: validate:"required,uuid4"
    pub quote_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub wallet_address: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportWalletIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub wallet_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_bundle: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub accounts: ::prost::alloc::vec::Vec<WalletAccountParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportPrivateKeyIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub private_key_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_bundle: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub curve: super::super::common::v1::Curve,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub address_formats: Vec<super::super::common::v1::AddressFormat>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOauthProvidersIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOauthProvidersIntentV2 {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive,required"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParamsV2>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOauthProvidersIntent {
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive,required,uuid"
    #[serde(default)]
    pub provider_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePrivateKeysIntent {
    /// @inject_tag: validate:"required,dive,uuid"
    #[serde(default)]
    pub private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub delete_without_export: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletsIntent {
    /// @inject_tag: validate:"required,dive,uuid"
    #[serde(default)]
    pub wallet_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub delete_without_export: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct DeleteSubOrganizationIntent {
    #[serde(default)]
    pub delete_without_export: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOauth2CredentialIntent {
    /// @inject_tag: validate:"required"
    pub provider: super::super::common::v1::Oauth2Provider,
    /// @inject_tag: validate:"required"
    pub client_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_client_secret: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateOauth2CredentialIntent {
    /// @inject_tag: validate:"required"
    pub oauth2_credential_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub provider: super::super::common::v1::Oauth2Provider,
    /// @inject_tag: validate:"required"
    pub client_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_client_secret: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOauth2CredentialIntent {
    /// @inject_tag: validate:"required"
    pub oauth2_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOauth2AuthenticateIntent {
    /// @inject_tag: validate:"required,uuid"
    pub oauth2_credential_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encryption_suite: super::super::models::v1::TransportEncryptionSuite,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Oauth2AuthenticateIntentV2 {
    /// @inject_tag: validate:"required,uuid"
    pub oauth2_credential_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_message: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub target_public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Deprecated: use InitOauth2AuthenticateIntent and Oauth2AuthenticateIntentV2.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Oauth2AuthenticateIntent {
    /// @inject_tag: validate:"required"
    pub oauth2_credential_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub auth_code: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub redirect_uri: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub code_verifier: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub nonce: ::prost::alloc::string::String,
    #[serde(default)]
    pub bearer_token_target_public_key: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletAccountsIntent {
    /// @inject_tag: validate:"required,dive,uuid"
    #[serde(default)]
    pub wallet_account_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub delete_without_export: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePoliciesIntent {
    /// @inject_tag: validate:"required,dive,uuid"
    #[serde(default)]
    pub policy_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendRawTransactionIntent {
    /// @inject_tag: validate:"required"
    pub signed_transaction: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Deprecated: use CreateFiatRampCredentialIntent.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOnRampCredentialIntent {
    /// @inject_tag: validate:"required"
    pub onramp_provider: super::super::common::v1::FiatOnRampProvider,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub project_id: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    pub publishable_api_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_secret_api_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub encrypted_private_api_key: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub sandbox_mode: bool,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatRampCredentialIntent {
    /// @inject_tag: validate:"required"
    pub provider: super::super::common::v1::FiatRampProvider,
    /// @inject_tag: validate:"required"
    pub api_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_secret: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub sandbox_mode: bool,
}
#[derive(Debug)]
/// Deprecated: use UpdateFiatRampCredentialIntent.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateFiatOnRampCredentialIntent {
    /// @inject_tag: validate:"required"
    pub fiat_onramp_credential_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub onramp_provider: super::super::common::v1::FiatOnRampProvider,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub project_id: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    pub publishable_api_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_secret_api_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub encrypted_private_api_key: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateFiatRampCredentialIntent {
    /// @inject_tag: validate:"required"
    pub credential_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub provider: super::super::common::v1::FiatRampProvider,
    /// @inject_tag: validate:"required"
    pub api_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encrypted_secret: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteFiatOnRampCredentialIntent {
    /// @inject_tag: validate:"required"
    pub fiat_onramp_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcAppIntent {
    /// @inject_tag: validate:"required"
    pub name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub quorum_public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub manifest_set_id: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub manifest_set_params: ::core::option::Option<TvcOperatorSetParams>,
    #[serde(default)]
    pub share_set_id: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub share_set_params: ::core::option::Option<TvcOperatorSetParams>,
    #[serde(default)]
    pub enable_egress: ::core::option::Option<bool>,
    #[serde(default)]
    pub enable_debug_mode_deployments: ::core::option::Option<bool>,
    #[serde(default)]
    pub region: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub enable_static_egress_ips: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcOperatorIntent {
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub wallet_name: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,uuid"
    #[serde(default)]
    pub wallet_id: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    pub path: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub operator_name: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TvcOperatorSetParams {
    /// @inject_tag: validate:"required"
    pub name: ::prost::alloc::string::String,
    #[serde(default)]
    pub new_operators: ::prost::alloc::vec::Vec<TvcOperatorParams>,
    #[serde(default)]
    pub existing_operator_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub threshold: u32,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TvcOperatorParams {
    /// @inject_tag: validate:"required"
    pub name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcDeploymentIntent {
    /// @inject_tag: validate:"required"
    pub app_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub qos_version: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub pivot_container_image_url: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub pivot_path: ::prost::alloc::string::String,
    #[serde(default)]
    pub pivot_args: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    pub expected_pivot_digest: ::prost::alloc::string::String,
    #[serde(default)]
    pub nonce: ::core::option::Option<u32>,
    #[serde(default)]
    pub pivot_container_encrypted_pull_secret: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    #[serde(default)]
    pub debug_mode: ::core::option::Option<bool>,
    pub health_check_type: super::super::common::v1::TvcHealthCheckType,
    #[serde(default)]
    pub health_check_port: u32,
    #[serde(default)]
    pub public_ingress_port: u32,
    #[serde(default)]
    pub replicas: ::core::option::Option<u32>,
    #[serde(default)]
    pub instance_size_cpus: ::core::option::Option<u32>,
    #[serde(default)]
    pub instance_size_ram: ::core::option::Option<u32>,
    #[serde(default)]
    pub qos_manifest: ::core::option::Option<::prost::alloc::vec::Vec<u8>>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcManifestApprovalsIntent {
    /// @inject_tag: validate:"required,uuid"
    pub manifest_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub approvals: ::prost::alloc::vec::Vec<TvcManifestApproval>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TvcManifestApproval {
    /// @inject_tag: validate:"required,uuid"
    pub operator_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub signature: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct PostTvcQuorumKeyShareIntent {
    /// @inject_tag: validate:"required,uuid"
    pub deployment_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub ephemeral_public_key_hex: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub share_approval_bundle: ::core::option::Option<QuorumKeyShareApprovalBundle>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct QuorumKeyShareApprovalBundle {
    /// @inject_tag: validate:"required,uuid"
    pub operator_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub re_encrypted_share_hex: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub signature: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcQuorumKeyIntent {
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub threshold: u32,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub operator_encrypt_keys: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ReEncryptTvcQuorumKeyShareIntent {
    /// @inject_tag: validate:"required"
    pub attestation_doc_b64: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub manifest_b64: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub operator_encrypt_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub operator_sign_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,uuid"
    pub deployment_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub app_quorum_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWebhookEndpointIntent {
    /// @inject_tag: validate:"required"
    pub url: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,tk_label,tk_label_length"
    pub name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,dive"
    #[serde(default)]
    pub subscriptions: ::prost::alloc::vec::Vec<WebhookSubscriptionParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWebhookEndpointIntent {
    /// @inject_tag: validate:"required,uuid"
    pub endpoint_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub url: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    #[serde(default)]
    pub name: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub is_active: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWebhookEndpointIntent {
    /// @inject_tag: validate:"required,uuid"
    pub endpoint_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Result of the intended action.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Result {
    #[serde(default)]
    #[serde(flatten)]
    pub inner: ::core::option::Option<result::Inner>,
}
/// Nested message and enum types in `Result`.
pub mod result {
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[serde(rename_all = "camelCase")]
    #[derive(Debug)]
    pub enum Inner {
        CreateOrganizationResult(super::CreateOrganizationResult),
        CreateAuthenticatorsResult(super::CreateAuthenticatorsResult),
        CreateUsersResult(super::CreateUsersResult),
        CreatePrivateKeysResult(super::CreatePrivateKeysResult),
        CreateInvitationsResult(super::CreateInvitationsResult),
        AcceptInvitationResult(super::AcceptInvitationResult),
        SignRawPayloadResult(super::SignRawPayloadResult),
        CreatePolicyResult(super::CreatePolicyResult),
        DisablePrivateKeyResult(super::DisablePrivateKeyResult),
        DeleteUsersResult(super::DeleteUsersResult),
        DeleteAuthenticatorsResult(super::DeleteAuthenticatorsResult),
        DeleteInvitationResult(super::DeleteInvitationResult),
        DeleteOrganizationResult(super::DeleteOrganizationResult),
        DeletePolicyResult(super::DeletePolicyResult),
        CreateUserTagResult(super::CreateUserTagResult),
        DeleteUserTagsResult(super::DeleteUserTagsResult),
        SignTransactionResult(super::SignTransactionResult),
        DeleteApiKeysResult(super::DeleteApiKeysResult),
        CreateApiKeysResult(super::CreateApiKeysResult),
        CreatePrivateKeyTagResult(super::CreatePrivateKeyTagResult),
        DeletePrivateKeyTagsResult(super::DeletePrivateKeyTagsResult),
        SetPaymentMethodResult(super::super::billing::SetPaymentMethodResult),
        ActivateBillingTierResult(super::super::billing::ActivateBillingTierResult),
        DeletePaymentMethodResult(super::super::billing::DeletePaymentMethodResult),
        CreateApiOnlyUsersResult(super::CreateApiOnlyUsersResult),
        UpdateRootQuorumResult(super::UpdateRootQuorumResult),
        UpdateUserTagResult(super::UpdateUserTagResult),
        UpdatePrivateKeyTagResult(super::UpdatePrivateKeyTagResult),
        CreateSubOrganizationResult(super::CreateSubOrganizationResult),
        UpdateAllowedOriginsResult(super::UpdateAllowedOriginsResult),
        CreatePrivateKeysResultV2(super::CreatePrivateKeysResultV2),
        UpdateUserResult(super::UpdateUserResult),
        UpdatePolicyResult(super::UpdatePolicyResult),
        CreateSubOrganizationResultV3(super::CreateSubOrganizationResultV3),
        CreateWalletResult(super::CreateWalletResult),
        CreateWalletAccountsResult(super::CreateWalletAccountsResult),
        InitUserEmailRecoveryResult(super::InitUserEmailRecoveryResult),
        RecoverUserResult(super::RecoverUserResult),
        SetOrganizationFeatureResult(super::SetOrganizationFeatureResult),
        RemoveOrganizationFeatureResult(super::RemoveOrganizationFeatureResult),
        ExportPrivateKeyResult(super::ExportPrivateKeyResult),
        ExportWalletResult(super::ExportWalletResult),
        CreateSubOrganizationResultV4(super::CreateSubOrganizationResultV4),
        EmailAuthResult(super::EmailAuthResult),
        ExportWalletAccountResult(super::ExportWalletAccountResult),
        InitImportWalletResult(super::InitImportWalletResult),
        ImportWalletResult(super::ImportWalletResult),
        InitImportPrivateKeyResult(super::InitImportPrivateKeyResult),
        ImportPrivateKeyResult(super::ImportPrivateKeyResult),
        CreatePoliciesResult(super::CreatePoliciesResult),
        SignRawPayloadsResult(super::SignRawPayloadsResult),
        CreateReadOnlySessionResult(super::CreateReadOnlySessionResult),
        CreateOauthProvidersResult(super::CreateOauthProvidersResult),
        DeleteOauthProvidersResult(super::DeleteOauthProvidersResult),
        CreateSubOrganizationResultV5(super::CreateSubOrganizationResultV5),
        OauthResult(super::OauthResult),
        CreateReadWriteSessionResult(super::CreateReadWriteSessionResult),
        CreateSubOrganizationResultV6(super::CreateSubOrganizationResultV6),
        DeletePrivateKeysResult(super::DeletePrivateKeysResult),
        DeleteWalletsResult(super::DeleteWalletsResult),
        CreateReadWriteSessionResultV2(super::CreateReadWriteSessionResultV2),
        DeleteSubOrganizationResult(super::DeleteSubOrganizationResult),
        InitOtpAuthResult(super::InitOtpAuthResult),
        OtpAuthResult(super::OtpAuthResult),
        CreateSubOrganizationResultV7(super::CreateSubOrganizationResultV7),
        UpdateWalletResult(super::UpdateWalletResult),
        UpdatePolicyResultV2(super::UpdatePolicyResultV2),
        InitOtpAuthResultV2(super::InitOtpAuthResultV2),
        InitOtpResult(super::InitOtpResult),
        VerifyOtpResult(super::VerifyOtpResult),
        OtpLoginResult(super::OtpLoginResult),
        StampLoginResult(super::StampLoginResult),
        OauthLoginResult(super::OauthLoginResult),
        UpdateUserNameResult(super::UpdateUserNameResult),
        UpdateUserEmailResult(super::UpdateUserEmailResult),
        UpdateUserPhoneNumberResult(super::UpdateUserPhoneNumberResult),
        InitFiatOnRampResult(super::InitFiatOnRampResult),
        CreateSmartContractInterfaceResult(super::CreateSmartContractInterfaceResult),
        DeleteSmartContractInterfaceResult(super::DeleteSmartContractInterfaceResult),
        EnableAuthProxyResult(super::EnableAuthProxyResult),
        DisableAuthProxyResult(super::DisableAuthProxyResult),
        UpdateAuthProxyConfigResult(super::UpdateAuthProxyConfigResult),
        CreateOauth2CredentialResult(super::CreateOauth2CredentialResult),
        UpdateOauth2CredentialResult(super::UpdateOauth2CredentialResult),
        DeleteOauth2CredentialResult(super::DeleteOauth2CredentialResult),
        Oauth2AuthenticateResult(super::Oauth2AuthenticateResult),
        DeleteWalletAccountsResult(super::DeleteWalletAccountsResult),
        DeletePoliciesResult(super::DeletePoliciesResult),
        EthSendRawTransactionResult(super::EthSendRawTransactionResult),
        CreateFiatOnRampCredentialResult(super::CreateFiatOnRampCredentialResult),
        UpdateFiatOnRampCredentialResult(super::UpdateFiatOnRampCredentialResult),
        DeleteFiatOnRampCredentialResult(super::DeleteFiatOnRampCredentialResult),
        EthSendTransactionResult(super::EthSendTransactionResult),
        UpsertGasUsageConfigResult(super::UpsertGasUsageConfigResult),
        CreateTvcAppResult(super::CreateTvcAppResult),
        CreateTvcDeploymentResult(super::CreateTvcDeploymentResult),
        CreateTvcManifestApprovalsResult(super::CreateTvcManifestApprovalsResult),
        SolSendTransactionResult(super::SolSendTransactionResult),
        InitOtpResultV2(super::InitOtpResultV2),
        UpdateOrganizationNameResult(super::UpdateOrganizationNameResult),
        CreateSubOrganizationResultV8(super::CreateSubOrganizationResultV8),
        CreateOauthProvidersResultV2(super::CreateOauthProvidersResultV2),
        CreateWebhookEndpointResult(super::CreateWebhookEndpointResult),
        UpdateWebhookEndpointResult(super::UpdateWebhookEndpointResult),
        DeleteWebhookEndpointResult(super::DeleteWebhookEndpointResult),
        SetIpAllowlistResult(super::SetIpAllowlistResult),
        RemoveIpAllowlistResult(super::RemoveIpAllowlistResult),
        UpdateTvcAppLiveDeploymentResult(super::UpdateTvcAppLiveDeploymentResult),
        DeleteTvcDeploymentResult(super::DeleteTvcDeploymentResult),
        DeleteTvcAppAndDeploymentsResult(super::DeleteTvcAppAndDeploymentsResult),
        RestoreTvcDeploymentResult(super::RestoreTvcDeploymentResult),
        SparkSignFrostResult(super::SparkSignFrostResult),
        SparkPrepareTransferResult(super::SparkPrepareTransferResult),
        SparkClaimTransferResult(super::SparkClaimTransferResult),
        SparkPrepareLightningReceiveResult(super::SparkPrepareLightningReceiveResult),
        PostTvcQuorumKeyShareResult(super::PostTvcQuorumKeyShareResult),
        EthSendTransactionResultV2(super::EthSendTransactionResultV2),
        CreateMfaPolicyResult(super::CreateMfaPolicyResult),
        UpdateMfaPolicyResult(super::UpdateMfaPolicyResult),
        DeleteMfaPolicyResult(super::DeleteMfaPolicyResult),
        CreateSessionProfileResult(super::CreateSessionProfileResult),
        EarnDeployWrapperResult(super::EarnDeployWrapperResult),
        EarnDepositResult(super::EarnDepositResult),
        EarnWithdrawResult(super::EarnWithdrawResult),
        /// 127 reserved; was UpsertEarnClientFeeConfigResult upsert_earn_client_fee_config_result
        ExecuteSwapResult(super::ExecuteSwapResult),
        UpsertSwapConfigResult(super::UpsertSwapConfigResult),
        CreateTvcOperatorResult(super::CreateTvcOperatorResult),
        CreateTvcQuorumKeyResult(super::CreateTvcQuorumKeyResult),
        ReEncryptTvcQuorumKeyShareResult(super::ReEncryptTvcQuorumKeyShareResult),
        InitImportSecretsResult(super::InitImportSecretsResult),
        SolSendTransactionResultV2(super::SolSendTransactionResultV2),
        ClaimSwapFeesResult(super::ClaimSwapFeesResult),
        EarnSetWrapperStateResult(super::EarnSetWrapperStateResult),
        ClaimEarnFeesResult(super::ClaimEarnFeesResult),
        UpdateWalletAccountNameResult(super::UpdateWalletAccountNameResult),
        EthUndelegate7702Result(super::EthUndelegate7702Result),
        CreateSwapQuoteResult(super::CreateSwapQuoteResult),
        ImportSecretsResult(super::ImportSecretsResult),
        ExportSecretsResult(super::ExportSecretsResult),
        CreateUsageControlResult(super::CreateUsageControlResult),
        DeleteUsageControlsResult(super::DeleteUsageControlsResult),
        UpdatePaymentMethodResult(super::super::billing::UpdatePaymentMethodResult),
        DeleteSecretsResult(super::DeleteSecretsResult),
        EarnClaimRewardsResult(super::EarnClaimRewardsResult),
        CreateSwapQuoteResultV2(super::CreateSwapQuoteResultV2),
        CreateSubOrganizationResultV9(super::CreateSubOrganizationResultV9),
        VerifyWalletAuthenticatorResult(super::VerifyWalletAuthenticatorResult),
        UpsertSwapFeeSponsorshipLimitConfigResult(
            super::UpsertSwapFeeSponsorshipLimitConfigResult,
        ),
        UpsertSwapFixedRateLimitConfigResult(
            super::UpsertSwapFixedRateLimitConfigResult,
        ),
        CreateFiatOnRampSessionResult(super::CreateFiatOnRampSessionResult),
        CreateFiatOffRampSessionResult(super::CreateFiatOffRampSessionResult),
        CreateWalletAuthenticatorsResult(super::CreateWalletAuthenticatorsResult),
        DeleteWalletAuthenticatorsResult(super::DeleteWalletAuthenticatorsResult),
        EnableSmsForCountriesResult(super::EnableSmsForCountriesResult),
        DisableSmsForCountriesResult(super::DisableSmsForCountriesResult),
        CreateFiatRampCredentialResult(super::CreateFiatRampCredentialResult),
        UpdateFiatRampCredentialResult(super::UpdateFiatRampCredentialResult),
        CreateExternalSignerResultV1(super::CreateExternalSignerResultV1),
        DeleteExternalSignerResultV1(super::DeleteExternalSignerResultV1),
        MintJwtResult(super::MintJwtResult),
        AddNotificationDomainsResult(super::AddNotificationDomainsResult),
        DeleteNotificationDomainsResult(super::DeleteNotificationDomainsResult),
        InitOauth2AuthenticateResult(super::InitOauth2AuthenticateResult),
        CreateIpAllowlistsResult(super::CreateIpAllowlistsResult),
        UpdateIpAllowlistRulesResult(super::UpdateIpAllowlistRulesResult),
        SetIpAllowlistEnforcementResult(super::SetIpAllowlistEnforcementResult),
        DeleteIpAllowlistsResult(super::DeleteIpAllowlistsResult),
        TronSendTransactionResult(super::TronSendTransactionResult),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertGasUsageConfigResult {
    /// @inject_tag: validate:"required,uuid4"
    pub gas_usage_config_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EnableAuthProxyResult {
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct DisableAuthProxyResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpsertSwapConfigResult {
    #[serde(default)]
    pub fee_receiver_wallet_address: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
    #[serde(default)]
    pub fee_bps: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub stable_fee_bps: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ClaimSwapFeesResult {
    pub request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOrganizationResult {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletAuthenticatorsResult {
    #[serde(default)]
    pub wallet_authenticator_ids: ::prost::alloc::vec::Vec<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletAuthenticatorsResult {
    #[serde(default)]
    pub wallet_authenticator_ids: ::prost::alloc::vec::Vec<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateAuthenticatorsResult {
    #[serde(default)]
    pub authenticator_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateApiKeysResult {
    #[serde(default)]
    pub api_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsersResult {
    #[serde(default)]
    pub user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserResult {
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserNameResult {
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserEmailResult {
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserPhoneNumberResult {
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWalletResult {
    pub wallet_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWalletAccountNameResult {
    pub wallet_account_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateApiOnlyUsersResult {
    #[serde(default)]
    pub user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateInvitationsResult {
    #[serde(default)]
    pub invitation_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AcceptInvitationResult {
    pub invitation_id: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePrivateKeysResult {
    #[serde(default)]
    pub private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePrivateKeysResultV2 {
    #[serde(default)]
    pub private_keys: ::prost::alloc::vec::Vec<PrivateKeyResult>,
    #[serde(default)]
    pub external_signer_encrypted_private_keys: ::prost::alloc::vec::Vec<
        ExternalSignerEncryptedPrivateKey,
    >,
}
#[derive(Debug)]
/// A private key an external signer generated and wrapped, as the signer returned it.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExternalSignerEncryptedPrivateKey {
    pub private_key_id: ::prost::alloc::string::String,
    pub wrapping_key_id: ::prost::alloc::string::String,
    pub wrapped_private_key: ::prost::alloc::string::String,
    /// SIGNATURE_SCHEME_TK_SIGNED_BLOB_P256 by the external signer, with the domain prefix
    /// "TURNKEY_EXTERNAL_SIGNER_KEY_RECORD_V1\n". signature.message is hex of the exact
    /// ExternalSignerKeyRecord bytes the signer produced; it holds wrapping_key_id and
    /// wrapped_private_key. Verifiers decode these bytes, never re-encode.
    #[serde(default)]
    pub signed_key_record: ::core::option::Option<super::super::models::v1::Signature>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct PrivateKeyResult {
    pub private_key_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub addresses: ::prost::alloc::vec::Vec<Address>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Address {
    pub format: super::super::common::v1::AddressFormat,
    pub address: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignRawPayloadResult {
    pub r: ::prost::alloc::string::String,
    pub s: ::prost::alloc::string::String,
    pub v: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignRawPayloadsResult {
    #[serde(default)]
    pub signatures: ::prost::alloc::vec::Vec<SignRawPayloadResult>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletResult {
    pub wallet_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub addresses: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWalletAccountsResult {
    #[serde(default)]
    pub addresses: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitUserEmailRecoveryResult {
    pub user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OauthLoginResult {
    pub session: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOffRampSessionIntent {
    /// @inject_tag: validate:"required,uuid4"
    pub quote_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub wallet_address: ::prost::alloc::string::String,
    #[serde(default)]
    pub redirect_url: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOffRampSessionResult {
    pub off_ramp_url: ::prost::alloc::string::String,
    pub off_ramp_transaction_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct MintJwtIntent {
    /// @inject_tag: validate:"required"
    pub profile: super::super::common::v1::JwtProfile,
    /// @inject_tag: validate:"required,max=256,startswith=<https://">
    pub audience: ::prost::alloc::string::String,
    #[serde(default)]
    pub profile_inputs: ::core::option::Option<mint_jwt_intent::ProfileInputs>,
}
/// Nested message and enum types in `MintJwtIntent`.
pub mod mint_jwt_intent {
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[derive(Debug)]
    pub enum ProfileInputs {
        #[serde(rename = "PROFILE_INPUTS_HTTP_AUTHZ_V1")]
        HttpAuthzV1(super::HttpAuthzV1Inputs),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct HttpAuthzV1Inputs {
    /// @inject_tag: validate:"required,oneof=GET HEAD POST PUT PATCH DELETE"
    pub method: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,max=2048,startswith=/"
    pub path: ::prost::alloc::string::String,
    /// @inject_tag: validate:"max=2048"
    pub query: ::prost::alloc::string::String,
    /// @inject_tag: validate:"max=32,unique,dive,required,max=64,lowercase"
    #[serde(default)]
    pub header_names: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"max=32,dive,len=54,startswith=sha-256=:,endswith=:"
    #[serde(default)]
    pub header_digest: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required,len=54,startswith=sha-256=:,endswith=:"
    pub body_digest: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,uuid"
    pub subject: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,number,max=3"
    pub time_to_live_seconds: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,number,max=20"
    pub issued_at: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct MintJwtResult {
    pub jwt: ::prost::alloc::string::String,
    pub signing_key_jwk: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Deprecated: use CreateFiatOnRampSessionResult.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitFiatOnRampResult {
    pub on_ramp_url: ::prost::alloc::string::String,
    pub on_ramp_transaction_id: ::prost::alloc::string::String,
    pub on_ramp_url_signature: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOnRampSessionResult {
    pub on_ramp_url: ::prost::alloc::string::String,
    pub on_ramp_transaction_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct StampLoginResult {
    pub session: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OtpLoginResult {
    pub session: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpResult {
    pub otp_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpResultV2 {
    pub otp_id: ::prost::alloc::string::String,
    pub otp_encryption_target_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpAuthResult {
    pub otp_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOtpAuthResultV2 {
    pub otp_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OtpAuthResult {
    pub user_id: ::prost::alloc::string::String,
    pub api_key_id: ::prost::alloc::string::String,
    pub credential_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerifyWalletAuthenticatorIntent {
    /// @inject_tag: validate:"required,max=8192"
    pub message: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub signature: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerifyWalletAuthenticatorResult {
    pub verification_token: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerifyOtpResult {
    pub verification_token: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OauthResult {
    pub user_id: ::prost::alloc::string::String,
    pub api_key_id: ::prost::alloc::string::String,
    pub credential_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EmailAuthResult {
    pub user_id: ::prost::alloc::string::String,
    pub api_key_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePolicyResult {
    pub policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePoliciesResult {
    #[serde(default)]
    pub policy_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePolicyResult {
    pub policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePolicyResultV2 {
    pub policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[serde_with::serde_as]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateReadOnlySessionResult {
    pub organization_id: ::prost::alloc::string::String,
    pub organization_name: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
    pub username: ::prost::alloc::string::String,
    pub session: ::prost::alloc::string::String,
    #[serde(default)]
    #[serde_as(as = "serde_with::DisplayFromStr")]
    pub session_expiry: u64,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateReadWriteSessionResult {
    pub organization_id: ::prost::alloc::string::String,
    pub organization_name: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
    pub username: ::prost::alloc::string::String,
    pub api_key_id: ::prost::alloc::string::String,
    pub credential_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateReadWriteSessionResultV2 {
    pub organization_id: ::prost::alloc::string::String,
    pub organization_name: ::prost::alloc::string::String,
    pub user_id: ::prost::alloc::string::String,
    pub username: ::prost::alloc::string::String,
    pub api_key_id: ::prost::alloc::string::String,
    pub credential_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DisablePrivateKeyResult {
    pub private_key_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUsersResult {
    #[serde(default)]
    pub user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteInvitationResult {
    pub invitation_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteAuthenticatorsResult {
    #[serde(default)]
    pub authenticator_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteApiKeysResult {
    #[serde(default)]
    pub api_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOrganizationResult {
    pub organization_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePolicyResult {
    pub policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUserTagResult {
    pub user_tag_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateUserTagResult {
    pub user_tag_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUserTagsResult {
    #[serde(default)]
    pub user_tag_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreatePrivateKeyTagResult {
    pub private_key_tag_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdatePrivateKeyTagResult {
    pub private_key_tag_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePrivateKeyTagsResult {
    #[serde(default)]
    pub private_key_tag_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateOrganizationNameResult {
    pub organization_id: ::prost::alloc::string::String,
    pub organization_name: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignTransactionResult {
    pub signed_transaction: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSmartContractInterfaceResult {
    pub smart_contract_interface_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteSmartContractInterfaceResult {
    pub smart_contract_interface_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// TODO: this should include the new root quorum
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct UpdateRootQuorumResult {}
#[derive(Debug)]
/// TODO: this should include the new origins
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct UpdateAllowedOriginsResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationResult {
    pub sub_organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub root_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// Going directly to V3 to have it in parity with intent versioning
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationResultV3 {
    pub sub_organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub private_keys: ::prost::alloc::vec::Vec<PrivateKeyResult>,
    #[serde(default)]
    pub root_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct WalletResult {
    pub wallet_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub addresses: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// Going directly to V4 to have it in parity with intent versioning
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationResultV4 {
    pub sub_organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletResult>,
    #[serde(default)]
    pub root_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationResultV5 {
    pub sub_organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletResult>,
    #[serde(default)]
    pub root_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationResultV6 {
    pub sub_organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletResult>,
    #[serde(default)]
    pub root_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationResultV7 {
    pub sub_organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletResult>,
    #[serde(default)]
    pub root_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationResultV8 {
    pub sub_organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletResult>,
    #[serde(default)]
    pub root_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSubOrganizationResultV9 {
    pub sub_organization_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub wallet: ::core::option::Option<WalletResult>,
    #[serde(default)]
    pub root_user_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RecoverUserResult {
    #[serde(default)]
    pub authenticator_id: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SetOrganizationFeatureResult {
    #[serde(default)]
    pub features: ::prost::alloc::vec::Vec<super::super::data::v1::Feature>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RemoveOrganizationFeatureResult {
    #[serde(default)]
    pub features: ::prost::alloc::vec::Vec<super::super::data::v1::Feature>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportPrivateKeyResult {
    pub private_key_id: ::prost::alloc::string::String,
    pub export_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportWalletResult {
    pub wallet_id: ::prost::alloc::string::String,
    pub export_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportWalletAccountResult {
    pub address: ::prost::alloc::string::String,
    pub export_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitImportWalletResult {
    pub import_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportWalletResult {
    pub wallet_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub addresses: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitImportPrivateKeyResult {
    pub import_bundle: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportPrivateKeyResult {
    pub private_key_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub addresses: ::prost::alloc::vec::Vec<Address>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOauthProvidersResult {
    #[serde(default)]
    pub provider_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOauthProvidersResultV2 {
    #[serde(default)]
    pub provider_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOauthProvidersResult {
    #[serde(default)]
    pub provider_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePrivateKeysResult {
    #[serde(default)]
    pub private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletsResult {
    #[serde(default)]
    pub wallet_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteSubOrganizationResult {
    pub sub_organization_uuid: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateOauth2CredentialResult {
    pub oauth2_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateOauth2CredentialResult {
    pub oauth2_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteOauth2CredentialResult {
    pub oauth2_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitOauth2AuthenticateResult {
    /// @inject_tag: validate:"required"
    pub enclave_target_message: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Oauth2AuthenticateResult {
    /// @inject_tag: validate:"required"
    pub oidc_token: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletAccountsResult {
    #[serde(default)]
    pub wallet_account_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePoliciesResult {
    #[serde(default)]
    pub policy_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcAppResult {
    pub app_id: ::prost::alloc::string::String,
    pub manifest_set_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub manifest_set_operator_ids: ::prost::alloc::vec::Vec<
        ::prost::alloc::string::String,
    >,
    #[serde(default)]
    pub manifest_set_threshold: u32,
    pub share_set_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub share_set_operator_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub share_set_threshold: u32,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcDeploymentResult {
    pub deployment_id: ::prost::alloc::string::String,
    pub manifest_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcManifestApprovalsResult {
    #[serde(default)]
    pub approval_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct PostTvcQuorumKeyShareResult {
    pub provisioning_share_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcOperatorResult {
    pub wallet_id: ::prost::alloc::string::String,
    pub operator_id: ::prost::alloc::string::String,
    pub encrypt_public_key: ::prost::alloc::string::String,
    pub sign_public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateTvcQuorumKeyResult {
    pub quorum_key_id: ::prost::alloc::string::String,
    pub quorum_public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub share_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ReEncryptTvcQuorumKeyShareResult {
    pub provisioning_share_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendRawTransactionResult {
    pub transaction_hash: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Deprecated: use CreateFiatRampCredentialResult.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatOnRampCredentialResult {
    pub fiat_on_ramp_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateFiatRampCredentialResult {
    pub credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Deprecated: use UpdateFiatRampCredentialResult.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateFiatOnRampCredentialResult {
    pub fiat_on_ramp_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateFiatRampCredentialResult {
    pub credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteFiatOnRampCredentialResult {
    pub fiat_on_ramp_credential_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendTransactionResult {
    pub send_transaction_status_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthSendTransactionResultV2 {
    pub send_transaction_status_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolSendTransactionResult {
    pub send_transaction_status_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SolSendTransactionResultV2 {
    pub send_transaction_status_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TronSendTransactionResult {
    pub send_transaction_status_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExecuteSwapResult {
    pub swap_request_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub provider: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub quote_id: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub output_amount: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub min_output_amount: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fee_sponsorship: ::core::option::Option<bool>,
    #[serde(default)]
    pub fixed_rate: ::core::option::Option<bool>,
    #[serde(default)]
    pub estimated_charges: ::core::option::Option<SwapCharges>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SwapQuote {
    pub quote_id: ::prost::alloc::string::String,
    pub provider: ::prost::alloc::string::String,
    pub output_amount: ::prost::alloc::string::String,
    pub min_output_amount: ::prost::alloc::string::String,
    pub expires_at: ::prost::alloc::string::String,
    #[serde(default)]
    pub slippage_bps: ::core::option::Option<::prost::alloc::string::String>,
    pub client_fee_bps: ::prost::alloc::string::String,
    #[serde(default)]
    pub estimated_time_seconds: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSwapQuoteResult {
    /// @inject_tag: validate:"required,min=1,dive"
    #[serde(default)]
    pub quotes: ::prost::alloc::vec::Vec<SwapQuote>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct WebhookEndpointData {
    pub endpoint_id: ::prost::alloc::string::String,
    pub organization_id: ::prost::alloc::string::String,
    pub url: ::prost::alloc::string::String,
    pub name: ::prost::alloc::string::String,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub subscriptions: ::prost::alloc::vec::Vec<WebhookSubscriptionParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateWebhookEndpointResult {
    pub endpoint_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub webhook_endpoint: ::core::option::Option<WebhookEndpointData>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateWebhookEndpointResult {
    pub endpoint_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub webhook_endpoint: ::core::option::Option<WebhookEndpointData>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWebhookEndpointResult {
    pub endpoint_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct WebhookSubscriptionParams {
    /// @inject_tag: validate:"required"
    pub event_type: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub filters_json: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub is_active: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateMfaPolicyResult {
    pub mfa_policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateMfaPolicyResult {
    pub mfa_policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteMfaPolicyResult {
    pub mfa_policy_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSessionProfileResult {
    pub session_profile_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnDeployWrapperResult {
    pub wrapper_address: ::prost::alloc::string::String,
    pub splitter_address: ::prost::alloc::string::String,
    pub deploy_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnDepositResult {
    pub deposit_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnWithdrawResult {
    pub withdraw_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnSetWrapperStateResult {
    pub wrapper_address: ::prost::alloc::string::String,
    #[serde(default)]
    pub deposits_disabled: bool,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ClaimEarnFeesResult {
    pub claim_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EarnClaimRewardsResult {
    pub claim_request_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OauthProviderParams {
    pub provider_name: ::prost::alloc::string::String,
    pub oidc_token: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OauthProviderParamsV2 {
    pub provider_name: ::prost::alloc::string::String,
    #[serde(default)]
    #[serde(flatten)]
    pub token_or_claims: ::core::option::Option<oauth_provider_params_v2::TokenOrClaims>,
}
/// Nested message and enum types in `OauthProviderParamsV2`.
pub mod oauth_provider_params_v2 {
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[serde(rename_all = "camelCase")]
    #[derive(Debug)]
    pub enum TokenOrClaims {
        OidcToken(::prost::alloc::string::String),
        OidcClaims(super::OidcClaims),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct OidcClaims {
    /// @inject_tag: validate:"required"
    pub iss: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub sub: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub aud: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ApiKeyParamsV2 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub api_key_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"hexadecimal,tk_api_key"
    pub public_key: ::prost::alloc::string::String,
    pub curve_type: super::super::common::v1::ApiKeyCurve,
    #[serde(default)]
    pub expiration_seconds: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UserParams {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    pub access_type: super::super::common::v1::AccessType,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::api::ApiKeyParams>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParams>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub user_tags: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UserParamsV2 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::api::ApiKeyParams>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub user_tags: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UserParamsV3 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,e164"
    #[serde(default)]
    pub user_phone_number: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<ApiKeyParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParams>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub user_tags: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UserParamsV4 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty,e164"
    #[serde(default)]
    pub user_phone_number: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<ApiKeyParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<AuthenticatorParamsV2>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<OauthProviderParamsV2>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub user_tags: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AuthenticatorParams {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub authenticator_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,uuid"
    pub user_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub attestation: ::core::option::Option<
        super::super::webauthn::v1::PublicKeyCredentialWithAttestation,
    >,
    /// @inject_tag: validate:"required,max=256"
    pub challenge: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AuthenticatorParamsV2 {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub authenticator_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,max=256"
    pub challenge: ::prost::alloc::string::String,
    #[serde(default)]
    pub attestation: ::core::option::Option<Attestation>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Attestation {
    /// @inject_tag: validate:"required,max=256"
    pub credential_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub client_data_json: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub attestation_object: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub transports: Vec<super::super::webauthn::v1::AuthenticatorTransport>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InvitationParams {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub receiver_user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,email,tk_email"
    pub receiver_user_email: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub receiver_user_tags: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"required"
    pub access_type: super::super::common::v1::AccessType,
    /// @inject_tag: validate:"required,uuid"
    pub sender_user_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ApiOnlyUserParams {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub user_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,email,tk_email"
    #[serde(default)]
    pub user_email: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub user_tags: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::api::ApiKeyParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct PrivateKeyParams {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub private_key_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub curve: super::super::common::v1::Curve,
    /// @inject_tag: validate:"dive,uuid"
    #[serde(default)]
    pub private_key_tags: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    /// @inject_tag: validate:"dive"
    #[serde(default)]
    pub address_formats: Vec<super::super::common::v1::AddressFormat>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct WalletParams {
    /// @inject_tag: validate:"required,tk_label_length,tk_label"
    pub wallet_name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub accounts: ::prost::alloc::vec::Vec<WalletAccountParams>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub mnemonic_length: ::core::option::Option<i32>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct WalletAccountParams {
    /// @inject_tag: validate:"required"
    pub curve: super::super::common::v1::Curve,
    /// @inject_tag: validate:"required"
    pub path_format: super::super::common::v1::PathFormat,
    /// @inject_tag: validate:"required"
    pub path: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub address_format: super::super::common::v1::AddressFormat,
    /// @inject_tag: validate:"omitempty,tk_label_length,tk_label"
    #[serde(default)]
    pub name: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePrivateKeysParams {
    /// @inject_tag: validate:"required,dive,uuid"
    #[serde(default)]
    pub private_key_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub delete_without_export: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletsParams {
    /// @inject_tag: validate:"required,dive,uuid"
    #[serde(default)]
    pub wallet_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub delete_without_export: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteWalletAccountsParams {
    /// @inject_tag: validate:"required,dive,uuid"
    #[serde(default)]
    pub wallet_account_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
    #[serde(default)]
    pub delete_without_export: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeletePoliciesParams {
    /// @inject_tag: validate:"required,dive,uuid"
    #[serde(default)]
    pub policy_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct IpAllowlistIntentRule {
    /// @inject_tag: validate:"required,tk_cidr"
    pub cidr: ::prost::alloc::string::String,
    #[serde(default)]
    pub label: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SetIpAllowlistIntent {
    /// NULL = org-level, non-NULL = API key level
    #[serde(default)]
    pub public_key: ::core::option::Option<::prost::alloc::string::String>,
    /// Only meaningful for org-level allowlist; omit for API key-level allowlist.
    #[serde(default)]
    pub enabled: ::core::option::Option<bool>,
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub rules: ::prost::alloc::vec::Vec<IpAllowlistIntentRule>,
    /// Behavior when an error occurs during IP allowlist evaluation. Valid values: "ALLOW", "DENY". Defaults to "DENY".
    #[serde(default)]
    pub on_evaluation_error: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RemoveIpAllowlistIntent {
    /// NULL = org-level, non-NULL = API key level
    #[serde(default)]
    pub public_key: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct SetIpAllowlistResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct RemoveIpAllowlistResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EnableSmsForCountriesIntent {
    /// @inject_tag: validate:"required,min=1,max=300,dive,required,len=2"
    #[serde(default)]
    pub iso_codes: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DisableSmsForCountriesIntent {
    /// @inject_tag: validate:"required,min=1,max=300,dive,required,len=2"
    #[serde(default)]
    pub iso_codes: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct EnableSmsForCountriesResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct DisableSmsForCountriesResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AddNotificationDomainsIntent {
    /// @inject_tag: validate:"required,min=1,max=50,dive,required,max=253"
    #[serde(default)]
    pub domains: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteNotificationDomainsIntent {
    /// @inject_tag: validate:"required,min=1,max=50,dive,required,max=253"
    #[serde(default)]
    pub domains: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct AddNotificationDomainsResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct DeleteNotificationDomainsResult {}
#[derive(Debug)]
/// A FROST commitment pair contributed by one participant in a signing session.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkFrostCommitment {
    /// @inject_tag: validate:"required"
    pub id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub hiding: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub binding: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// A Spark operator's identity and ECIES encryption pubkey.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkOperatorRecipient {
    /// @inject_tag: validate:"required"
    pub operator_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub encryption_public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// One leaf participating in a transfer.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkTransferLeaf {
    /// @inject_tag: validate:"required"
    pub leaf_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub old_leaf_derivation: ::core::option::Option<SparkKeyDerivation>,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub new_leaf_derivation: ::core::option::Option<SparkKeyDerivation>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub refund_signature: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub direct_refund_signature: ::core::option::Option<::prost::alloc::string::String>,
    /// @inject_tag: validate:"omitempty"
    #[serde(default)]
    pub direct_from_cpfp_refund_signature: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
/// One leaf being claimed (inbound transfer that delivered an ECIES ciphertext).
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkClaimLeaf {
    /// @inject_tag: validate:"required"
    pub leaf_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub ciphertext: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub sender_signature: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Build a transfer: for each leaf, derive the new leaf private key via HD
/// (SigningLeaf on new_leaf_derivation), compute the claim tweak scalar
/// = old_priv - new_priv (mod n), Feldman-split the tweak across operators,
/// and ECIES-encrypt the new leaf private key to receiver_public_key as
/// the per-leaf secret_cipher carried inside each per-operator package.
/// The enclave also computes the outer TransferPackage user_signature
/// (ECDSA-DER over GetTransferPackageSigningPayload), returned as
/// transfer_user_signature in the response - the client cannot see the
/// encrypted operator payloads so it cannot hash them itself.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkTransferPackage {
    /// @inject_tag: validate:"required"
    pub transfer_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub leaves: ::prost::alloc::vec::Vec<SparkTransferLeaf>,
    /// @inject_tag: validate:"required,gt=0"
    #[serde(default)]
    pub threshold: u32,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub operator_recipients: ::prost::alloc::vec::Vec<SparkOperatorRecipient>,
    /// @inject_tag: validate:"required"
    pub receiver_public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Claim an inbound transfer by verifying the sender's per-leaf signatures,
/// ECIES-decrypting each leaf ciphertext using the wallet's Identity key,
/// computing the claim tweak, and building Shamir shares for the operators.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkClaimPackage {
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub leaves: ::prost::alloc::vec::Vec<SparkClaimLeaf>,
    /// @inject_tag: validate:"required,gt=0"
    #[serde(default)]
    pub threshold: u32,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub operator_recipients: ::prost::alloc::vec::Vec<SparkOperatorRecipient>,
    /// @inject_tag: validate:"required"
    pub transfer_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub sender_identity_public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Prepare a Lightning receive: generate a 32-byte preimage, publish
/// payment_hash = sha256(preimage), and Feldman-split the preimage to operators.
/// Does not generate FROST nonces; the eventual claim flow calls
/// SPARK_SIGN_FROST with signatures.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkLightningReceivePackage {
    /// @inject_tag: validate:"required,gt=0"
    #[serde(default)]
    pub threshold: u32,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub operator_recipients: ::prost::alloc::vec::Vec<SparkOperatorRecipient>,
}
#[derive(Debug)]
/// An ECIES-encrypted package destined for one operator.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkEncryptedOperatorPackage {
    pub operator_id: ::prost::alloc::string::String,
    pub encrypted_package: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Per-signature input for SPARK_SIGN_FROST. Specifies the key,
/// message, and operator commitments for one FROST partial signature.
/// The enclave generates a fresh nonce internally and signs in a single
/// invocation — the nonce never leaves the enclave boundary.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkSignatureRequest {
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub derivation: ::core::option::Option<SparkKeyDerivation>,
    /// @inject_tag: validate:"required"
    pub message: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub verifying_key: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub operator_commitments: ::prost::alloc::vec::Vec<SparkFrostCommitment>,
    #[serde(default)]
    pub adaptor_public_key: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
/// Per-signature output from SPARK_SIGN_FROST: Turnkey's FROST partial
/// signature plus the public nonce commitments the client must forward to the
/// Spark Operator so it can produce its own partial signature.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkPartialSignature {
    pub signature_share: ::prost::alloc::string::String,
    pub hiding: ::prost::alloc::string::String,
    pub binding: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Pairs a Spark leaf_id with its derived SigningLeaf public key.
/// Returned by transfer and claim flows so callers can avoid a follow-up
/// per-leaf SigningLeaf pubkey-derivation round-trip.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkLeafPublicKey {
    pub leaf_id: ::prost::alloc::string::String,
    pub public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// Pure FROST partial signing — nonce generation and partial signature in one
/// enclave invocation, without any operator package construction.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkSignFrostIntent {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,dive"
    #[serde(default)]
    pub signatures: ::prost::alloc::vec::Vec<SparkSignatureRequest>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkSignFrostResult {
    #[serde(default)]
    pub signatures: ::prost::alloc::vec::Vec<SparkPartialSignature>,
}
#[derive(Debug)]
/// Sender-side Spark package construction (transfer or lightning_receive).
/// Does not include FROST signing — use SIGN_FROST_SPARK for that.
/// Sender-side BTC transfer package construction.
/// Does not include FROST signing — use SIGN_FROST_SPARK for that.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkPrepareTransferIntent {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub transfer: ::core::option::Option<SparkTransferPackage>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkPrepareTransferResult {
    #[serde(default)]
    pub operator_packages: ::prost::alloc::vec::Vec<SparkEncryptedOperatorPackage>,
    pub transfer_user_signature: ::prost::alloc::string::String,
    #[serde(default)]
    pub new_leaf_public_keys: ::prost::alloc::vec::Vec<SparkLeafPublicKey>,
}
#[derive(Debug)]
/// Receiver-side Spark claim package construction.
/// Does not include FROST signing — use SIGN_FROST_SPARK for that.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkClaimTransferIntent {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub claim: ::core::option::Option<SparkClaimPackage>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkClaimTransferResult {
    #[serde(default)]
    pub operator_packages: ::prost::alloc::vec::Vec<SparkEncryptedOperatorPackage>,
    #[serde(default)]
    pub new_leaf_public_keys: ::prost::alloc::vec::Vec<SparkLeafPublicKey>,
}
#[derive(Debug)]
/// Lightning receive preimage splitting — generates a random preimage, hashes
/// it to produce a payment_hash, and distributes Feldman shares to operators.
/// Does not include FROST signing — use SIGN_FROST_SPARK for that.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkPrepareLightningReceiveIntent {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub lightning_receive: ::core::option::Option<SparkLightningReceivePackage>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkPrepareLightningReceiveResult {
    #[serde(default)]
    pub operator_packages: ::prost::alloc::vec::Vec<SparkEncryptedOperatorPackage>,
    pub payment_hash: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct InitImportSecretsIntent {
    pub encryption_suite: super::super::models::v1::TransportEncryptionSuite,
    #[serde(default)]
    pub num_secrets: i32,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct InitImportSecretsResult {
    #[serde(default)]
    pub enclave_target_messages: ::prost::alloc::vec::Vec<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportSecretsIntent {
    #[serde(default)]
    pub secrets: ::prost::alloc::vec::Vec<ImportSecretParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportSecretParams {
    /// @inject_tag: validate:"omitempty,tk_label,tk_label_length"
    #[serde(default)]
    pub name: ::core::option::Option<::prost::alloc::string::String>,
    /// Payload containing the secret ciphertext - the shape of this is dictated by the
    /// encryption suite. For TRANSPORT_ENCRYPTION_SUITE_ENCLAVE_ENCRYPT_V1 this is a
    /// JSON-encoded enclave_encrypt ClientSendMsg.
    pub secret_payload: ::prost::alloc::string::String,
    pub target_public_key: ::prost::alloc::string::String,
    pub encryption_suite: super::super::models::v1::TransportEncryptionSuite,
    #[serde(default)]
    pub static_properties: ::prost::alloc::vec::Vec<super::super::models::v1::KeyValue>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ImportSecretsResult {
    #[serde(default)]
    pub secret_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteSecretsIntent {
    /// @inject_tag: validate:"required,min=1,max=32,unique,dive,uuid"
    #[serde(default)]
    pub secret_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteSecretsResult {
    #[serde(default)]
    pub secret_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportSecretsIntent {
    #[serde(default)]
    pub secrets: ::prost::alloc::vec::Vec<ExportSecretParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportSecretParams {
    /// @inject_tag: validate:"required,uuid"
    pub secret_id: ::prost::alloc::string::String,
    /// Must be a fresh ephemeral key used for exactly one exported secret. Turnkey
    /// does not reject reused target keys, so clients are responsible for uniqueness.
    /// @inject_tag: validate:"hexadecimal"
    pub target_public_key: ::prost::alloc::string::String,
    pub encryption_suite: super::super::models::v1::TransportEncryptionSuite,
    #[serde(default)]
    pub request_context: ::prost::alloc::vec::Vec<super::super::models::v1::KeyValue>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExportSecretsResult {
    #[serde(default)]
    pub secret_payloads: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsageControlIntent {
    /// Human-readable name for the Usage Control.
    pub name: ::prost::alloc::string::String,
    /// Data source for the Usage Control.
    #[serde(default)]
    pub data_source: ::core::option::Option<
        super::super::super::external::data::v1::UsageControlDataSource,
    >,
    /// Aggregation expression that the Usage Control evaluates.
    #[serde(default)]
    pub budget: ::core::option::Option<
        super::super::super::external::data::v1::UsageControlBudget,
    >,
    /// Identifier for the Usage Control. Policies reference it as `controls.<identifier>`. It must be unique within the Organization.
    pub identifier: ::prost::alloc::string::String,
    /// Scope of the Usage Control. Defines the boundaries within which the Usage Control operates.
    #[serde(default)]
    pub applies_to: ::core::option::Option<
        super::super::super::external::data::v1::UsageControlScope,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateUsageControlResult {
    pub usage_control_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUsageControlsIntent {
    /// @inject_tag: validate:"required,min=1,max=32,unique,dive,uuid"
    #[serde(default)]
    pub usage_control_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteUsageControlsResult {
    #[serde(default)]
    pub usage_control_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ClientSignature {
    pub public_key: ::prost::alloc::string::String,
    pub scheme: super::super::common::v1::ClientSignatureScheme,
    pub message: ::prost::alloc::string::String,
    pub signature: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// UpdateTvcAppLiveDeploymentIntent updates the app's live_deployment field to this deployment_id.
/// Deployments must be delete=false in order to be set as the live deployment of an app.
/// This action is also gated on deployment health.
/// Under the hood, the transducer will update the enclave-set accordingly, and the enclave-controller
/// will shift traffic immediately. This will not be gated on any preconditions around the health of the
/// deployment - these gates are enforced by the activity.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateTvcAppLiveDeploymentIntent {
    /// @inject_tag: validate:"required,uuid"
    pub deployment_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct UpdateTvcAppLiveDeploymentResult {}
#[derive(Debug)]
/// DeleteTvcDeploymentIntent deletes a TVC deployment by setting the deployment's delete field to true. This can be undone via RestoreTvcDeployment.
/// Under the hood, the transducer will remove it from the enclave-set's spec and the enclave-controller will clean up all its k8s resources.
/// A deployment that is the app's live deployment cannot be deleted. In order to delete the live deployment, must either:
/// 1) Set a different deployment as the live deployment for the app first.
/// 2) Delete the app itself, which will delete all deployments under it.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteTvcDeploymentIntent {
    /// @inject_tag: validate:"required,uuid"
    pub deployment_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteTvcDeploymentResult {
    pub deployment_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteTvcAppAndDeploymentsIntent {
    /// @inject_tag: validate:"required,uuid"
    pub app_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteTvcAppAndDeploymentsResult {
    pub app_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// This restores a previously deleted TVC deployment by setting the deployment's delete field back to false from true.
/// Could also be named UndeleteTvcDeploymentIntent, but RestoreTvcDeploymentIntent sounded better to me. Very down to bikeshed this.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RestoreTvcDeploymentIntent {
    /// @inject_tag: validate:"required,uuid"
    pub deployment_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RestoreTvcDeploymentResult {
    pub deployment_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct RequiredAuthenticationMethodParams {
    #[serde(default)]
    pub any: ::prost::alloc::vec::Vec<AuthenticationMethodParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct AuthenticationMethodParams {
    pub r#type: super::super::common::v1::AuthenticationType,
    #[serde(default)]
    pub id: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkKeyDerivation {
    #[serde(default)]
    pub key: ::core::option::Option<spark_key_derivation::Key>,
}
/// Nested message and enum types in `SparkKeyDerivation`.
pub mod spark_key_derivation {
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[derive(Debug)]
    pub enum Key {
        #[serde(rename = "KEY_IDENTITY")]
        Identity(super::SparkIdentityDerivation),
        #[serde(rename = "KEY_SIGNING_LEAF")]
        SigningLeaf(super::SparkSigningLeafDerivation),
        #[serde(rename = "KEY_DEPOSIT")]
        Deposit(super::SparkDepositDerivation),
        #[serde(rename = "KEY_STATIC_DEPOSIT")]
        StaticDeposit(super::SparkStaticDepositDerivation),
        #[serde(rename = "KEY_HTLC_PREIMAGE")]
        HtlcPreimage(super::SparkHtlcPreimageDerivation),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct SparkIdentityDerivation {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SparkSigningLeafDerivation {
    /// @inject_tag: validate:"required"
    pub leaf_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct SparkDepositDerivation {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct SparkStaticDepositDerivation {
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub index: u32,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct SparkHtlcPreimageDerivation {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthUndelegate7702Intent {
    /// @inject_tag: validate:"required"
    pub from: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub caip2: ::prost::alloc::string::String,
    #[serde(default)]
    pub nonce: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub gas_limit: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub max_fee_per_gas: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub max_priority_fee_per_gas: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct EthUndelegate7702Result {
    pub send_transaction_status_id: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExecuteSwapIntentV2 {
    /// @inject_tag: validate:"required"
    pub quote_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_amount: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub output_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub quoted_output_amount: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub min_output_amount: ::prost::alloc::string::String,
    /// proto3 optional tracks presence; REQUIRED is the API contract and Go rejects unset.
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    #[serde(default)]
    pub evm_nonce: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub recent_blockhash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub gas_station_nonce: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExecuteSwapIntentV3 {
    /// @inject_tag: validate:"required"
    pub quote_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_amount: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub output_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub quoted_output_amount: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub min_output_amount: ::prost::alloc::string::String,
    /// proto3 optional tracks presence; REQUIRED is the API contract and Go rejects unset.
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    #[serde(default)]
    pub evm_nonce: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub recent_blockhash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub gas_station_nonce: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub destination_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSwapQuoteIntent {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub output_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_amount: ::prost::alloc::string::String,
    #[serde(default)]
    pub slippage_bps: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSwapQuoteIntentV2 {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub output_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_amount: ::prost::alloc::string::String,
    #[serde(default)]
    pub slippage_bps: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub destination_address: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSwapQuoteIntentV3 {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub output_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_amount: ::prost::alloc::string::String,
    #[serde(default)]
    pub slippage_bps: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub destination_address: ::core::option::Option<::prost::alloc::string::String>,
    /// Provider fees are paid from Turnkey's Relay balance and invoiced to the parent.
    #[serde(default)]
    pub fee_sponsorship: ::core::option::Option<bool>,
    /// Request a 1:1 conversion before fees for eligible stablecoins.
    #[serde(default)]
    pub fixed_rate: ::core::option::Option<bool>,
    #[serde(default)]
    pub evm_data_suffix: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SwapQuoteV2 {
    pub quote_id: ::prost::alloc::string::String,
    pub provider: ::prost::alloc::string::String,
    pub output_amount: ::prost::alloc::string::String,
    pub min_output_amount: ::prost::alloc::string::String,
    pub expires_at: ::prost::alloc::string::String,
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
    pub estimated_charges: ::core::option::Option<SwapCharges>,
    #[serde(default)]
    pub transactions: ::prost::alloc::vec::Vec<SwapExecutionCall>,
}
#[derive(Debug)]
/// One call a swap executes, in order. This is not the final signed transaction.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SwapExecutionCall {
    pub to: ::prost::alloc::string::String,
    pub value: ::prost::alloc::string::String,
    pub data: ::prost::alloc::string::String,
}
#[derive(Debug)]
/// USD charges a swap adds to the billing organization's invoice, one field per swap line item.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SwapCharges {
    #[serde(default)]
    pub execution_usd: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub turnkey_fee_usd: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fixed_rate_adjustment_usd: ::core::option::Option<
        ::prost::alloc::string::String,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateSwapQuoteResultV2 {
    /// @inject_tag: validate:"required,min=1,dive"
    #[serde(default)]
    pub quotes: ::prost::alloc::vec::Vec<SwapQuoteV2>,
}
#[derive(Debug)]
/// Executes a swap either at a bound quote's exact terms or at the provider's price when the activity is approved.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExecuteSwapIntentV4 {
    /// @inject_tag: validate:"required"
    pub input_token: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub input_amount: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub output_token: ::prost::alloc::string::String,
    /// proto3 optional tracks presence; REQUIRED is the API contract and Go rejects unset.
    /// @inject_tag: validate:"required"
    #[serde(default)]
    pub sponsor: ::core::option::Option<bool>,
    #[serde(default)]
    pub destination_address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub evm_nonce: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub recent_blockhash: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub gas_station_nonce: ::core::option::Option<::prost::alloc::string::String>,
    /// Exactly one is required.
    #[serde(default)]
    pub price: ::core::option::Option<execute_swap_intent_v4::Price>,
}
/// Nested message and enum types in `ExecuteSwapIntentV4`.
pub mod execute_swap_intent_v4 {
    /// Exactly one is required.
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[derive(Debug)]
    pub enum Price {
        #[serde(rename = "PRICE_BOUND_QUOTE")]
        BoundQuote(super::ExecuteSwapBoundQuote),
        #[serde(rename = "PRICE_MARKET")]
        Market(super::ExecuteSwapMarketTerms),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExecuteSwapBoundQuote {
    /// @inject_tag: validate:"required"
    pub quote_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub quoted_output_amount: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required"
    pub min_output_amount: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct ExecuteSwapMarketTerms {
    /// @inject_tag: validate:"required"
    pub sign_with: ::prost::alloc::string::String,
    #[serde(default)]
    pub slippage_bps: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub min_output_amount: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub fee_sponsorship: ::core::option::Option<bool>,
    #[serde(default)]
    pub fixed_rate: ::core::option::Option<bool>,
    #[serde(default)]
    pub evm_data_suffix: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateExternalSignerIntentV1 {
    /// @inject_tag: validate:"required,min=1,max=256"
    pub name: ::prost::alloc::string::String,
    /// @inject_tag: validate:"required,hexadecimal"
    pub public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateExternalSignerResultV1 {
    pub public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteExternalSignerIntentV1 {
    /// @inject_tag: validate:"required,hexadecimal"
    pub public_key: ::prost::alloc::string::String,
    #[serde(default)]
    pub delete_without_export: ::core::option::Option<bool>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteExternalSignerResultV1 {
    pub public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct IpAllowlistParams {
    /// @inject_tag: validate:"required,oneof=IP_ALLOWLIST_TYPE_ORGANIZATION IP_ALLOWLIST_TYPE_API_KEY"
    pub allowlist_type: ::prost::alloc::string::String,
    /// @inject_tag: validate:"omitempty,max=1024"
    #[serde(default)]
    pub public_key: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub enforced: bool,
    /// @inject_tag: validate:"required,min=1,max=20,dive,required"
    #[serde(default)]
    pub rules: ::prost::alloc::vec::Vec<IpAllowlistIntentRule>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateIpAllowlistsIntent {
    /// @inject_tag: validate:"required,min=1,max=20,dive,required"
    #[serde(default)]
    pub allowlists: ::prost::alloc::vec::Vec<IpAllowlistParams>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct CreateIpAllowlistsResult {
    /// @inject_tag: validate:"required,min=1,dive,uuid"
    #[serde(default)]
    pub allowlist_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct UpdateIpAllowlistRulesIntent {
    /// @inject_tag: validate:"required,uuid"
    pub allowlist_id: ::prost::alloc::string::String,
    /// @inject_tag: validate:"max=20,dive,required"
    #[serde(default)]
    pub add_rules: ::prost::alloc::vec::Vec<IpAllowlistIntentRule>,
    /// @inject_tag: validate:"dive,required"
    #[serde(default)]
    pub remove_rules: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct UpdateIpAllowlistRulesResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SetIpAllowlistEnforcementIntent {
    /// @inject_tag: validate:"required,uuid"
    pub allowlist_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub enforced: bool,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct SetIpAllowlistEnforcementResult {}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct DeleteIpAllowlistsIntent {
    /// @inject_tag: validate:"required,min=1,max=20,unique,dive,required,uuid"
    #[serde(default)]
    pub allowlist_ids: ::prost::alloc::vec::Vec<::prost::alloc::string::String>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, Copy, PartialEq)]
pub struct DeleteIpAllowlistsResult {}
/// Type of Activity, such as Add User, or Sign Transaction.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ActivityType {
    #[serde(rename = "ACTIVITY_TYPE_UNSPECIFIED")]
    Unspecified = 0,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_API_KEYS")]
    CreateApiKeys = 1,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_USERS")]
    CreateUsers = 2,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_PRIVATE_KEYS")]
    CreatePrivateKeys = 3,
    #[serde(rename = "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD")]
    SignRawPayload = 4,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_INVITATIONS")]
    CreateInvitations = 5,
    #[serde(rename = "ACTIVITY_TYPE_ACCEPT_INVITATION")]
    AcceptInvitation = 6,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_POLICY")]
    CreatePolicy = 7,
    #[serde(rename = "ACTIVITY_TYPE_DISABLE_PRIVATE_KEY")]
    DisablePrivateKey = 8,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_USERS")]
    DeleteUsers = 9,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_API_KEYS")]
    DeleteApiKeys = 10,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_INVITATION")]
    DeleteInvitation = 11,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_ORGANIZATION")]
    DeleteOrganization = 12,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_POLICY")]
    DeletePolicy = 13,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_USER_TAG")]
    CreateUserTag = 14,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_USER_TAGS")]
    DeleteUserTags = 15,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_ORGANIZATION")]
    CreateOrganization = 16,
    #[serde(rename = "ACTIVITY_TYPE_SIGN_TRANSACTION")]
    SignTransaction = 17,
    #[serde(rename = "ACTIVITY_TYPE_APPROVE_ACTIVITY")]
    ApproveActivity = 18,
    #[serde(rename = "ACTIVITY_TYPE_REJECT_ACTIVITY")]
    RejectActivity = 19,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_AUTHENTICATORS")]
    DeleteAuthenticators = 20,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_AUTHENTICATORS")]
    CreateAuthenticators = 21,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_PRIVATE_KEY_TAG")]
    CreatePrivateKeyTag = 22,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_PRIVATE_KEY_TAGS")]
    DeletePrivateKeyTags = 23,
    #[serde(rename = "ACTIVITY_TYPE_SET_PAYMENT_METHOD")]
    SetPaymentMethod = 24,
    #[serde(rename = "ACTIVITY_TYPE_ACTIVATE_BILLING_TIER")]
    ActivateBillingTier = 25,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_PAYMENT_METHOD")]
    DeletePaymentMethod = 26,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_POLICY_V2")]
    CreatePolicyV2 = 27,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_POLICY_V3")]
    CreatePolicyV3 = 28,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_API_ONLY_USERS")]
    CreateApiOnlyUsers = 29,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_ROOT_QUORUM")]
    UpdateRootQuorum = 30,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_USER_TAG")]
    UpdateUserTag = 31,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_PRIVATE_KEY_TAG")]
    UpdatePrivateKeyTag = 32,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_AUTHENTICATORS_V2")]
    CreateAuthenticatorsV2 = 33,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_ORGANIZATION_V2")]
    CreateOrganizationV2 = 34,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_USERS_V2")]
    CreateUsersV2 = 35,
    #[serde(rename = "ACTIVITY_TYPE_ACCEPT_INVITATION_V2")]
    AcceptInvitationV2 = 36,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION")]
    CreateSubOrganization = 37,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V2")]
    CreateSubOrganizationV2 = 38,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_ALLOWED_ORIGINS")]
    UpdateAllowedOrigins = 39,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_PRIVATE_KEYS_V2")]
    CreatePrivateKeysV2 = 40,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_USER")]
    UpdateUser = 41,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_POLICY")]
    UpdatePolicy = 42,
    #[serde(rename = "ACTIVITY_TYPE_SET_PAYMENT_METHOD_V2")]
    SetPaymentMethodV2 = 43,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V3")]
    CreateSubOrganizationV3 = 44,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_WALLET")]
    CreateWallet = 45,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_WALLET_ACCOUNTS")]
    CreateWalletAccounts = 46,
    #[serde(rename = "ACTIVITY_TYPE_INIT_USER_EMAIL_RECOVERY")]
    InitUserEmailRecovery = 47,
    #[serde(rename = "ACTIVITY_TYPE_RECOVER_USER")]
    RecoverUser = 48,
    #[serde(rename = "ACTIVITY_TYPE_SET_ORGANIZATION_FEATURE")]
    SetOrganizationFeature = 49,
    #[serde(rename = "ACTIVITY_TYPE_REMOVE_ORGANIZATION_FEATURE")]
    RemoveOrganizationFeature = 50,
    #[serde(rename = "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD_V2")]
    SignRawPayloadV2 = 51,
    #[serde(rename = "ACTIVITY_TYPE_SIGN_TRANSACTION_V2")]
    SignTransactionV2 = 52,
    #[serde(rename = "ACTIVITY_TYPE_EXPORT_PRIVATE_KEY")]
    ExportPrivateKey = 53,
    #[serde(rename = "ACTIVITY_TYPE_EXPORT_WALLET")]
    ExportWallet = 54,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V4")]
    CreateSubOrganizationV4 = 55,
    #[serde(rename = "ACTIVITY_TYPE_EMAIL_AUTH")]
    EmailAuth = 56,
    #[serde(rename = "ACTIVITY_TYPE_EXPORT_WALLET_ACCOUNT")]
    ExportWalletAccount = 57,
    #[serde(rename = "ACTIVITY_TYPE_INIT_IMPORT_WALLET")]
    InitImportWallet = 58,
    #[serde(rename = "ACTIVITY_TYPE_IMPORT_WALLET")]
    ImportWallet = 59,
    #[serde(rename = "ACTIVITY_TYPE_INIT_IMPORT_PRIVATE_KEY")]
    InitImportPrivateKey = 60,
    #[serde(rename = "ACTIVITY_TYPE_IMPORT_PRIVATE_KEY")]
    ImportPrivateKey = 61,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_POLICIES")]
    CreatePolicies = 62,
    #[serde(rename = "ACTIVITY_TYPE_SIGN_RAW_PAYLOADS")]
    SignRawPayloads = 63,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_READ_ONLY_SESSION")]
    CreateReadOnlySession = 64,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_OAUTH_PROVIDERS")]
    CreateOauthProviders = 65,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_OAUTH_PROVIDERS")]
    DeleteOauthProviders = 66,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V5")]
    CreateSubOrganizationV5 = 67,
    #[serde(rename = "ACTIVITY_TYPE_OAUTH")]
    Oauth = 68,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_API_KEYS_V2")]
    CreateApiKeysV2 = 69,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_READ_WRITE_SESSION")]
    CreateReadWriteSession = 70,
    #[serde(rename = "ACTIVITY_TYPE_EMAIL_AUTH_V2")]
    EmailAuthV2 = 71,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V6")]
    CreateSubOrganizationV6 = 72,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_PRIVATE_KEYS")]
    DeletePrivateKeys = 73,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_WALLETS")]
    DeleteWallets = 74,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_READ_WRITE_SESSION_V2")]
    CreateReadWriteSessionV2 = 75,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_SUB_ORGANIZATION")]
    DeleteSubOrganization = 76,
    #[serde(rename = "ACTIVITY_TYPE_INIT_OTP_AUTH")]
    InitOtpAuth = 77,
    #[serde(rename = "ACTIVITY_TYPE_OTP_AUTH")]
    OtpAuth = 78,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V7")]
    CreateSubOrganizationV7 = 79,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_WALLET")]
    UpdateWallet = 80,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_POLICY_V2")]
    UpdatePolicyV2 = 81,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_USERS_V3")]
    CreateUsersV3 = 82,
    #[serde(rename = "ACTIVITY_TYPE_INIT_OTP_AUTH_V2")]
    InitOtpAuthV2 = 83,
    #[serde(rename = "ACTIVITY_TYPE_INIT_OTP")]
    InitOtp = 84,
    #[serde(rename = "ACTIVITY_TYPE_VERIFY_OTP")]
    VerifyOtp = 85,
    #[serde(rename = "ACTIVITY_TYPE_OTP_LOGIN")]
    OtpLogin = 86,
    #[serde(rename = "ACTIVITY_TYPE_STAMP_LOGIN")]
    StampLogin = 87,
    #[serde(rename = "ACTIVITY_TYPE_OAUTH_LOGIN")]
    OauthLogin = 88,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_USER_NAME")]
    UpdateUserName = 89,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_USER_EMAIL")]
    UpdateUserEmail = 90,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_USER_PHONE_NUMBER")]
    UpdateUserPhoneNumber = 91,
    #[serde(rename = "ACTIVITY_TYPE_INIT_FIAT_ON_RAMP")]
    InitFiatOnRamp = 92,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SMART_CONTRACT_INTERFACE")]
    CreateSmartContractInterface = 93,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_SMART_CONTRACT_INTERFACE")]
    DeleteSmartContractInterface = 94,
    #[serde(rename = "ACTIVITY_TYPE_ENABLE_AUTH_PROXY")]
    EnableAuthProxy = 95,
    #[serde(rename = "ACTIVITY_TYPE_DISABLE_AUTH_PROXY")]
    DisableAuthProxy = 96,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_AUTH_PROXY_CONFIG")]
    UpdateAuthProxyConfig = 97,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_OAUTH2_CREDENTIAL")]
    CreateOauth2Credential = 98,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_OAUTH2_CREDENTIAL")]
    UpdateOauth2Credential = 99,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_OAUTH2_CREDENTIAL")]
    DeleteOauth2Credential = 100,
    #[serde(rename = "ACTIVITY_TYPE_OAUTH2_AUTHENTICATE")]
    Oauth2Authenticate = 101,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_WALLET_ACCOUNTS")]
    DeleteWalletAccounts = 102,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_POLICIES")]
    DeletePolicies = 103,
    #[serde(rename = "ACTIVITY_TYPE_ETH_SEND_RAW_TRANSACTION")]
    EthSendRawTransaction = 104,
    #[serde(rename = "ACTIVITY_TYPE_ETH_SEND_TRANSACTION")]
    EthSendTransaction = 105,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_FIAT_ON_RAMP_CREDENTIAL")]
    CreateFiatOnRampCredential = 106,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_FIAT_ON_RAMP_CREDENTIAL")]
    UpdateFiatOnRampCredential = 107,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_FIAT_ON_RAMP_CREDENTIAL")]
    DeleteFiatOnRampCredential = 108,
    #[serde(rename = "ACTIVITY_TYPE_EMAIL_AUTH_V3")]
    EmailAuthV3 = 109,
    #[serde(rename = "ACTIVITY_TYPE_INIT_USER_EMAIL_RECOVERY_V2")]
    InitUserEmailRecoveryV2 = 110,
    #[serde(rename = "ACTIVITY_TYPE_INIT_OTP_AUTH_V3")]
    InitOtpAuthV3 = 111,
    #[serde(rename = "ACTIVITY_TYPE_INIT_OTP_V2")]
    InitOtpV2 = 112,
    #[serde(rename = "ACTIVITY_TYPE_UPSERT_GAS_USAGE_CONFIG")]
    UpsertGasUsageConfig = 113,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_TVC_APP")]
    CreateTvcApp = 114,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_TVC_DEPLOYMENT")]
    CreateTvcDeployment = 115,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_TVC_MANIFEST_APPROVALS")]
    CreateTvcManifestApprovals = 116,
    #[serde(rename = "ACTIVITY_TYPE_SOL_SEND_TRANSACTION")]
    SolSendTransaction = 117,
    #[serde(rename = "ACTIVITY_TYPE_INIT_OTP_V3")]
    InitOtpV3 = 118,
    #[serde(rename = "ACTIVITY_TYPE_VERIFY_OTP_V2")]
    VerifyOtpV2 = 119,
    #[serde(rename = "ACTIVITY_TYPE_OTP_LOGIN_V2")]
    OtpLoginV2 = 120,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_ORGANIZATION_NAME")]
    UpdateOrganizationName = 121,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V8")]
    CreateSubOrganizationV8 = 122,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_OAUTH_PROVIDERS_V2")]
    CreateOauthProvidersV2 = 123,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_USERS_V4")]
    CreateUsersV4 = 124,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_WEBHOOK_ENDPOINT")]
    CreateWebhookEndpoint = 125,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_WEBHOOK_ENDPOINT")]
    UpdateWebhookEndpoint = 126,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_WEBHOOK_ENDPOINT")]
    DeleteWebhookEndpoint = 127,
    #[serde(rename = "ACTIVITY_TYPE_SET_IP_ALLOWLIST")]
    SetIpAllowlist = 128,
    #[serde(rename = "ACTIVITY_TYPE_REMOVE_IP_ALLOWLIST")]
    RemoveIpAllowlist = 129,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_TVC_APP_LIVE_DEPLOYMENT")]
    UpdateTvcAppLiveDeployment = 130,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_TVC_DEPLOYMENT")]
    DeleteTvcDeployment = 131,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_TVC_APP_AND_DEPLOYMENTS")]
    DeleteTvcAppAndDeployments = 132,
    #[serde(rename = "ACTIVITY_TYPE_RESTORE_TVC_DEPLOYMENT")]
    RestoreTvcDeployment = 133,
    #[serde(rename = "ACTIVITY_TYPE_SPARK_SIGN_FROST")]
    SparkSignFrost = 134,
    #[serde(rename = "ACTIVITY_TYPE_SPARK_PREPARE_TRANSFER")]
    SparkPrepareTransfer = 135,
    #[serde(rename = "ACTIVITY_TYPE_SPARK_CLAIM_TRANSFER")]
    SparkClaimTransfer = 136,
    #[serde(rename = "ACTIVITY_TYPE_SPARK_PREPARE_LIGHTNING_RECEIVE")]
    SparkPrepareLightningReceive = 137,
    #[serde(rename = "ACTIVITY_TYPE_POST_TVC_QUORUM_KEY_SHARE")]
    PostTvcQuorumKeyShare = 138,
    #[serde(rename = "ACTIVITY_TYPE_ETH_SEND_TRANSACTION_V2")]
    EthSendTransactionV2 = 139,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_MFA_POLICY")]
    CreateMfaPolicy = 140,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_MFA_POLICY")]
    UpdateMfaPolicy = 141,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_MFA_POLICY")]
    DeleteMfaPolicy = 142,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SESSION_PROFILE")]
    CreateSessionProfile = 143,
    #[serde(rename = "ACTIVITY_TYPE_EARN_DEPLOY_WRAPPER")]
    EarnDeployWrapper = 144,
    #[serde(rename = "ACTIVITY_TYPE_EARN_DEPOSIT")]
    EarnDeposit = 145,
    #[serde(rename = "ACTIVITY_TYPE_EARN_WITHDRAW")]
    EarnWithdraw = 146,
    #[serde(rename = "ACTIVITY_TYPE_EXECUTE_SWAP")]
    ExecuteSwap = 148,
    #[serde(rename = "ACTIVITY_TYPE_UPSERT_SWAP_CONFIG")]
    UpsertSwapConfig = 149,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_TVC_OPERATOR")]
    CreateTvcOperator = 150,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_TVC_QUORUM_KEY")]
    CreateTvcQuorumKey = 151,
    #[serde(rename = "ACTIVITY_TYPE_RE_ENCRYPT_TVC_QUORUM_KEY_SHARE")]
    ReEncryptTvcQuorumKeyShare = 152,
    #[serde(rename = "ACTIVITY_TYPE_INIT_IMPORT_SECRETS")]
    InitImportSecrets = 153,
    #[serde(rename = "ACTIVITY_TYPE_SOL_SEND_TRANSACTION_V2")]
    SolSendTransactionV2 = 154,
    #[serde(rename = "ACTIVITY_TYPE_CLAIM_SWAP_FEES")]
    ClaimSwapFees = 155,
    #[serde(rename = "ACTIVITY_TYPE_EARN_SET_WRAPPER_STATE")]
    EarnSetWrapperState = 156,
    #[serde(rename = "ACTIVITY_TYPE_CLAIM_EARN_FEES")]
    ClaimEarnFees = 157,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_WALLET_ACCOUNT_NAME")]
    UpdateWalletAccountName = 158,
    #[serde(rename = "ACTIVITY_TYPE_ETH_UNDELEGATE7702")]
    EthUndelegate7702 = 159,
    #[serde(rename = "ACTIVITY_TYPE_EXECUTE_SWAP_V2")]
    ExecuteSwapV2 = 160,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SWAP_QUOTE")]
    CreateSwapQuote = 161,
    #[serde(rename = "ACTIVITY_TYPE_IMPORT_SECRETS")]
    ImportSecrets = 162,
    #[serde(rename = "ACTIVITY_TYPE_EXPORT_SECRETS")]
    ExportSecrets = 163,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_USAGE_CONTROL")]
    CreateUsageControl = 164,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_USAGE_CONTROLS")]
    DeleteUsageControls = 165,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_PAYMENT_METHOD")]
    UpdatePaymentMethod = 166,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SWAP_QUOTE_V2")]
    CreateSwapQuoteV2 = 167,
    #[serde(rename = "ACTIVITY_TYPE_EXECUTE_SWAP_V3")]
    ExecuteSwapV3 = 168,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_SECRETS")]
    DeleteSecrets = 169,
    #[serde(rename = "ACTIVITY_TYPE_EARN_CLAIM_REWARDS")]
    EarnClaimRewards = 170,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SWAP_QUOTE_V3")]
    CreateSwapQuoteV3 = 171,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V9")]
    CreateSubOrganizationV9 = 173,
    #[serde(rename = "ACTIVITY_TYPE_VERIFY_WALLET_AUTHENTICATOR")]
    VerifyWalletAuthenticator = 174,
    #[serde(rename = "ACTIVITY_TYPE_UPSERT_SWAP_FEE_SPONSORSHIP_LIMIT_CONFIG")]
    UpsertSwapFeeSponsorshipLimitConfig = 175,
    #[serde(rename = "ACTIVITY_TYPE_UPSERT_SWAP_FIXED_RATE_LIMIT_CONFIG")]
    UpsertSwapFixedRateLimitConfig = 176,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_FIAT_ON_RAMP_SESSION")]
    CreateFiatOnRampSession = 177,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_FIAT_OFF_RAMP_SESSION")]
    CreateFiatOffRampSession = 178,
    #[serde(rename = "ACTIVITY_TYPE_ENABLE_SMS_FOR_COUNTRIES")]
    EnableSmsForCountries = 179,
    #[serde(rename = "ACTIVITY_TYPE_DISABLE_SMS_FOR_COUNTRIES")]
    DisableSmsForCountries = 180,
    #[serde(rename = "ACTIVITY_TYPE_EXECUTE_SWAP_V4")]
    ExecuteSwapV4 = 181,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_WALLET_AUTHENTICATORS")]
    CreateWalletAuthenticators = 182,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_WALLET_AUTHENTICATORS")]
    DeleteWalletAuthenticators = 183,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_FIAT_RAMP_CREDENTIAL")]
    CreateFiatRampCredential = 184,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_FIAT_RAMP_CREDENTIAL")]
    UpdateFiatRampCredential = 185,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_EXTERNAL_SIGNER_V1")]
    CreateExternalSignerV1 = 186,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_EXTERNAL_SIGNER_V1")]
    DeleteExternalSignerV1 = 187,
    #[serde(rename = "ACTIVITY_TYPE_MINT_JWT")]
    MintJwt = 188,
    #[serde(rename = "ACTIVITY_TYPE_ADD_NOTIFICATION_DOMAINS")]
    AddNotificationDomains = 189,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_NOTIFICATION_DOMAINS")]
    DeleteNotificationDomains = 190,
    #[serde(rename = "ACTIVITY_TYPE_INIT_OAUTH2_AUTHENTICATE")]
    InitOauth2Authenticate = 191,
    #[serde(rename = "ACTIVITY_TYPE_OAUTH2_AUTHENTICATE_V2")]
    Oauth2AuthenticateV2 = 192,
    #[serde(rename = "ACTIVITY_TYPE_CREATE_IP_ALLOWLISTS")]
    CreateIpAllowlists = 193,
    #[serde(rename = "ACTIVITY_TYPE_UPDATE_IP_ALLOWLIST_RULES")]
    UpdateIpAllowlistRules = 194,
    #[serde(rename = "ACTIVITY_TYPE_SET_IP_ALLOWLIST_ENFORCEMENT")]
    SetIpAllowlistEnforcement = 195,
    #[serde(rename = "ACTIVITY_TYPE_DELETE_IP_ALLOWLISTS")]
    DeleteIpAllowlists = 196,
    #[serde(rename = "ACTIVITY_TYPE_VERIFY_OTP_V3")]
    VerifyOtpV3 = 197,
    #[serde(rename = "ACTIVITY_TYPE_TRON_SEND_TRANSACTION")]
    TronSendTransaction = 198,
}
impl ActivityType {
    /// String value of the enum field names used in the ProtoBuf definition.
    ///
    /// The values are not transformed in any way and thus are considered stable
    /// (if the ProtoBuf definition does not change) and safe for programmatic use.
    pub fn as_str_name(&self) -> &'static str {
        match self {
            Self::Unspecified => "ACTIVITY_TYPE_UNSPECIFIED",
            Self::CreateApiKeys => "ACTIVITY_TYPE_CREATE_API_KEYS",
            Self::CreateUsers => "ACTIVITY_TYPE_CREATE_USERS",
            Self::CreatePrivateKeys => "ACTIVITY_TYPE_CREATE_PRIVATE_KEYS",
            Self::SignRawPayload => "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD",
            Self::CreateInvitations => "ACTIVITY_TYPE_CREATE_INVITATIONS",
            Self::AcceptInvitation => "ACTIVITY_TYPE_ACCEPT_INVITATION",
            Self::CreatePolicy => "ACTIVITY_TYPE_CREATE_POLICY",
            Self::DisablePrivateKey => "ACTIVITY_TYPE_DISABLE_PRIVATE_KEY",
            Self::DeleteUsers => "ACTIVITY_TYPE_DELETE_USERS",
            Self::DeleteApiKeys => "ACTIVITY_TYPE_DELETE_API_KEYS",
            Self::DeleteInvitation => "ACTIVITY_TYPE_DELETE_INVITATION",
            Self::DeleteOrganization => "ACTIVITY_TYPE_DELETE_ORGANIZATION",
            Self::DeletePolicy => "ACTIVITY_TYPE_DELETE_POLICY",
            Self::CreateUserTag => "ACTIVITY_TYPE_CREATE_USER_TAG",
            Self::DeleteUserTags => "ACTIVITY_TYPE_DELETE_USER_TAGS",
            Self::CreateOrganization => "ACTIVITY_TYPE_CREATE_ORGANIZATION",
            Self::SignTransaction => "ACTIVITY_TYPE_SIGN_TRANSACTION",
            Self::ApproveActivity => "ACTIVITY_TYPE_APPROVE_ACTIVITY",
            Self::RejectActivity => "ACTIVITY_TYPE_REJECT_ACTIVITY",
            Self::DeleteAuthenticators => "ACTIVITY_TYPE_DELETE_AUTHENTICATORS",
            Self::CreateAuthenticators => "ACTIVITY_TYPE_CREATE_AUTHENTICATORS",
            Self::CreatePrivateKeyTag => "ACTIVITY_TYPE_CREATE_PRIVATE_KEY_TAG",
            Self::DeletePrivateKeyTags => "ACTIVITY_TYPE_DELETE_PRIVATE_KEY_TAGS",
            Self::SetPaymentMethod => "ACTIVITY_TYPE_SET_PAYMENT_METHOD",
            Self::ActivateBillingTier => "ACTIVITY_TYPE_ACTIVATE_BILLING_TIER",
            Self::DeletePaymentMethod => "ACTIVITY_TYPE_DELETE_PAYMENT_METHOD",
            Self::CreatePolicyV2 => "ACTIVITY_TYPE_CREATE_POLICY_V2",
            Self::CreatePolicyV3 => "ACTIVITY_TYPE_CREATE_POLICY_V3",
            Self::CreateApiOnlyUsers => "ACTIVITY_TYPE_CREATE_API_ONLY_USERS",
            Self::UpdateRootQuorum => "ACTIVITY_TYPE_UPDATE_ROOT_QUORUM",
            Self::UpdateUserTag => "ACTIVITY_TYPE_UPDATE_USER_TAG",
            Self::UpdatePrivateKeyTag => "ACTIVITY_TYPE_UPDATE_PRIVATE_KEY_TAG",
            Self::CreateAuthenticatorsV2 => "ACTIVITY_TYPE_CREATE_AUTHENTICATORS_V2",
            Self::CreateOrganizationV2 => "ACTIVITY_TYPE_CREATE_ORGANIZATION_V2",
            Self::CreateUsersV2 => "ACTIVITY_TYPE_CREATE_USERS_V2",
            Self::AcceptInvitationV2 => "ACTIVITY_TYPE_ACCEPT_INVITATION_V2",
            Self::CreateSubOrganization => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION",
            Self::CreateSubOrganizationV2 => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V2",
            Self::UpdateAllowedOrigins => "ACTIVITY_TYPE_UPDATE_ALLOWED_ORIGINS",
            Self::CreatePrivateKeysV2 => "ACTIVITY_TYPE_CREATE_PRIVATE_KEYS_V2",
            Self::UpdateUser => "ACTIVITY_TYPE_UPDATE_USER",
            Self::UpdatePolicy => "ACTIVITY_TYPE_UPDATE_POLICY",
            Self::SetPaymentMethodV2 => "ACTIVITY_TYPE_SET_PAYMENT_METHOD_V2",
            Self::CreateSubOrganizationV3 => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V3",
            Self::CreateWallet => "ACTIVITY_TYPE_CREATE_WALLET",
            Self::CreateWalletAccounts => "ACTIVITY_TYPE_CREATE_WALLET_ACCOUNTS",
            Self::InitUserEmailRecovery => "ACTIVITY_TYPE_INIT_USER_EMAIL_RECOVERY",
            Self::RecoverUser => "ACTIVITY_TYPE_RECOVER_USER",
            Self::SetOrganizationFeature => "ACTIVITY_TYPE_SET_ORGANIZATION_FEATURE",
            Self::RemoveOrganizationFeature => {
                "ACTIVITY_TYPE_REMOVE_ORGANIZATION_FEATURE"
            }
            Self::SignRawPayloadV2 => "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD_V2",
            Self::SignTransactionV2 => "ACTIVITY_TYPE_SIGN_TRANSACTION_V2",
            Self::ExportPrivateKey => "ACTIVITY_TYPE_EXPORT_PRIVATE_KEY",
            Self::ExportWallet => "ACTIVITY_TYPE_EXPORT_WALLET",
            Self::CreateSubOrganizationV4 => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V4",
            Self::EmailAuth => "ACTIVITY_TYPE_EMAIL_AUTH",
            Self::ExportWalletAccount => "ACTIVITY_TYPE_EXPORT_WALLET_ACCOUNT",
            Self::InitImportWallet => "ACTIVITY_TYPE_INIT_IMPORT_WALLET",
            Self::ImportWallet => "ACTIVITY_TYPE_IMPORT_WALLET",
            Self::InitImportPrivateKey => "ACTIVITY_TYPE_INIT_IMPORT_PRIVATE_KEY",
            Self::ImportPrivateKey => "ACTIVITY_TYPE_IMPORT_PRIVATE_KEY",
            Self::CreatePolicies => "ACTIVITY_TYPE_CREATE_POLICIES",
            Self::SignRawPayloads => "ACTIVITY_TYPE_SIGN_RAW_PAYLOADS",
            Self::CreateReadOnlySession => "ACTIVITY_TYPE_CREATE_READ_ONLY_SESSION",
            Self::CreateOauthProviders => "ACTIVITY_TYPE_CREATE_OAUTH_PROVIDERS",
            Self::DeleteOauthProviders => "ACTIVITY_TYPE_DELETE_OAUTH_PROVIDERS",
            Self::CreateSubOrganizationV5 => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V5",
            Self::Oauth => "ACTIVITY_TYPE_OAUTH",
            Self::CreateApiKeysV2 => "ACTIVITY_TYPE_CREATE_API_KEYS_V2",
            Self::CreateReadWriteSession => "ACTIVITY_TYPE_CREATE_READ_WRITE_SESSION",
            Self::EmailAuthV2 => "ACTIVITY_TYPE_EMAIL_AUTH_V2",
            Self::CreateSubOrganizationV6 => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V6",
            Self::DeletePrivateKeys => "ACTIVITY_TYPE_DELETE_PRIVATE_KEYS",
            Self::DeleteWallets => "ACTIVITY_TYPE_DELETE_WALLETS",
            Self::CreateReadWriteSessionV2 => {
                "ACTIVITY_TYPE_CREATE_READ_WRITE_SESSION_V2"
            }
            Self::DeleteSubOrganization => "ACTIVITY_TYPE_DELETE_SUB_ORGANIZATION",
            Self::InitOtpAuth => "ACTIVITY_TYPE_INIT_OTP_AUTH",
            Self::OtpAuth => "ACTIVITY_TYPE_OTP_AUTH",
            Self::CreateSubOrganizationV7 => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V7",
            Self::UpdateWallet => "ACTIVITY_TYPE_UPDATE_WALLET",
            Self::UpdatePolicyV2 => "ACTIVITY_TYPE_UPDATE_POLICY_V2",
            Self::CreateUsersV3 => "ACTIVITY_TYPE_CREATE_USERS_V3",
            Self::InitOtpAuthV2 => "ACTIVITY_TYPE_INIT_OTP_AUTH_V2",
            Self::InitOtp => "ACTIVITY_TYPE_INIT_OTP",
            Self::VerifyOtp => "ACTIVITY_TYPE_VERIFY_OTP",
            Self::OtpLogin => "ACTIVITY_TYPE_OTP_LOGIN",
            Self::StampLogin => "ACTIVITY_TYPE_STAMP_LOGIN",
            Self::OauthLogin => "ACTIVITY_TYPE_OAUTH_LOGIN",
            Self::UpdateUserName => "ACTIVITY_TYPE_UPDATE_USER_NAME",
            Self::UpdateUserEmail => "ACTIVITY_TYPE_UPDATE_USER_EMAIL",
            Self::UpdateUserPhoneNumber => "ACTIVITY_TYPE_UPDATE_USER_PHONE_NUMBER",
            Self::InitFiatOnRamp => "ACTIVITY_TYPE_INIT_FIAT_ON_RAMP",
            Self::CreateSmartContractInterface => {
                "ACTIVITY_TYPE_CREATE_SMART_CONTRACT_INTERFACE"
            }
            Self::DeleteSmartContractInterface => {
                "ACTIVITY_TYPE_DELETE_SMART_CONTRACT_INTERFACE"
            }
            Self::EnableAuthProxy => "ACTIVITY_TYPE_ENABLE_AUTH_PROXY",
            Self::DisableAuthProxy => "ACTIVITY_TYPE_DISABLE_AUTH_PROXY",
            Self::UpdateAuthProxyConfig => "ACTIVITY_TYPE_UPDATE_AUTH_PROXY_CONFIG",
            Self::CreateOauth2Credential => "ACTIVITY_TYPE_CREATE_OAUTH2_CREDENTIAL",
            Self::UpdateOauth2Credential => "ACTIVITY_TYPE_UPDATE_OAUTH2_CREDENTIAL",
            Self::DeleteOauth2Credential => "ACTIVITY_TYPE_DELETE_OAUTH2_CREDENTIAL",
            Self::Oauth2Authenticate => "ACTIVITY_TYPE_OAUTH2_AUTHENTICATE",
            Self::DeleteWalletAccounts => "ACTIVITY_TYPE_DELETE_WALLET_ACCOUNTS",
            Self::DeletePolicies => "ACTIVITY_TYPE_DELETE_POLICIES",
            Self::EthSendRawTransaction => "ACTIVITY_TYPE_ETH_SEND_RAW_TRANSACTION",
            Self::EthSendTransaction => "ACTIVITY_TYPE_ETH_SEND_TRANSACTION",
            Self::CreateFiatOnRampCredential => {
                "ACTIVITY_TYPE_CREATE_FIAT_ON_RAMP_CREDENTIAL"
            }
            Self::UpdateFiatOnRampCredential => {
                "ACTIVITY_TYPE_UPDATE_FIAT_ON_RAMP_CREDENTIAL"
            }
            Self::DeleteFiatOnRampCredential => {
                "ACTIVITY_TYPE_DELETE_FIAT_ON_RAMP_CREDENTIAL"
            }
            Self::EmailAuthV3 => "ACTIVITY_TYPE_EMAIL_AUTH_V3",
            Self::InitUserEmailRecoveryV2 => "ACTIVITY_TYPE_INIT_USER_EMAIL_RECOVERY_V2",
            Self::InitOtpAuthV3 => "ACTIVITY_TYPE_INIT_OTP_AUTH_V3",
            Self::InitOtpV2 => "ACTIVITY_TYPE_INIT_OTP_V2",
            Self::UpsertGasUsageConfig => "ACTIVITY_TYPE_UPSERT_GAS_USAGE_CONFIG",
            Self::CreateTvcApp => "ACTIVITY_TYPE_CREATE_TVC_APP",
            Self::CreateTvcDeployment => "ACTIVITY_TYPE_CREATE_TVC_DEPLOYMENT",
            Self::CreateTvcManifestApprovals => {
                "ACTIVITY_TYPE_CREATE_TVC_MANIFEST_APPROVALS"
            }
            Self::SolSendTransaction => "ACTIVITY_TYPE_SOL_SEND_TRANSACTION",
            Self::InitOtpV3 => "ACTIVITY_TYPE_INIT_OTP_V3",
            Self::VerifyOtpV2 => "ACTIVITY_TYPE_VERIFY_OTP_V2",
            Self::OtpLoginV2 => "ACTIVITY_TYPE_OTP_LOGIN_V2",
            Self::UpdateOrganizationName => "ACTIVITY_TYPE_UPDATE_ORGANIZATION_NAME",
            Self::CreateSubOrganizationV8 => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V8",
            Self::CreateOauthProvidersV2 => "ACTIVITY_TYPE_CREATE_OAUTH_PROVIDERS_V2",
            Self::CreateUsersV4 => "ACTIVITY_TYPE_CREATE_USERS_V4",
            Self::CreateWebhookEndpoint => "ACTIVITY_TYPE_CREATE_WEBHOOK_ENDPOINT",
            Self::UpdateWebhookEndpoint => "ACTIVITY_TYPE_UPDATE_WEBHOOK_ENDPOINT",
            Self::DeleteWebhookEndpoint => "ACTIVITY_TYPE_DELETE_WEBHOOK_ENDPOINT",
            Self::SetIpAllowlist => "ACTIVITY_TYPE_SET_IP_ALLOWLIST",
            Self::RemoveIpAllowlist => "ACTIVITY_TYPE_REMOVE_IP_ALLOWLIST",
            Self::UpdateTvcAppLiveDeployment => {
                "ACTIVITY_TYPE_UPDATE_TVC_APP_LIVE_DEPLOYMENT"
            }
            Self::DeleteTvcDeployment => "ACTIVITY_TYPE_DELETE_TVC_DEPLOYMENT",
            Self::DeleteTvcAppAndDeployments => {
                "ACTIVITY_TYPE_DELETE_TVC_APP_AND_DEPLOYMENTS"
            }
            Self::RestoreTvcDeployment => "ACTIVITY_TYPE_RESTORE_TVC_DEPLOYMENT",
            Self::SparkSignFrost => "ACTIVITY_TYPE_SPARK_SIGN_FROST",
            Self::SparkPrepareTransfer => "ACTIVITY_TYPE_SPARK_PREPARE_TRANSFER",
            Self::SparkClaimTransfer => "ACTIVITY_TYPE_SPARK_CLAIM_TRANSFER",
            Self::SparkPrepareLightningReceive => {
                "ACTIVITY_TYPE_SPARK_PREPARE_LIGHTNING_RECEIVE"
            }
            Self::PostTvcQuorumKeyShare => "ACTIVITY_TYPE_POST_TVC_QUORUM_KEY_SHARE",
            Self::EthSendTransactionV2 => "ACTIVITY_TYPE_ETH_SEND_TRANSACTION_V2",
            Self::CreateMfaPolicy => "ACTIVITY_TYPE_CREATE_MFA_POLICY",
            Self::UpdateMfaPolicy => "ACTIVITY_TYPE_UPDATE_MFA_POLICY",
            Self::DeleteMfaPolicy => "ACTIVITY_TYPE_DELETE_MFA_POLICY",
            Self::CreateSessionProfile => "ACTIVITY_TYPE_CREATE_SESSION_PROFILE",
            Self::EarnDeployWrapper => "ACTIVITY_TYPE_EARN_DEPLOY_WRAPPER",
            Self::EarnDeposit => "ACTIVITY_TYPE_EARN_DEPOSIT",
            Self::EarnWithdraw => "ACTIVITY_TYPE_EARN_WITHDRAW",
            Self::ExecuteSwap => "ACTIVITY_TYPE_EXECUTE_SWAP",
            Self::UpsertSwapConfig => "ACTIVITY_TYPE_UPSERT_SWAP_CONFIG",
            Self::CreateTvcOperator => "ACTIVITY_TYPE_CREATE_TVC_OPERATOR",
            Self::CreateTvcQuorumKey => "ACTIVITY_TYPE_CREATE_TVC_QUORUM_KEY",
            Self::ReEncryptTvcQuorumKeyShare => {
                "ACTIVITY_TYPE_RE_ENCRYPT_TVC_QUORUM_KEY_SHARE"
            }
            Self::InitImportSecrets => "ACTIVITY_TYPE_INIT_IMPORT_SECRETS",
            Self::SolSendTransactionV2 => "ACTIVITY_TYPE_SOL_SEND_TRANSACTION_V2",
            Self::ClaimSwapFees => "ACTIVITY_TYPE_CLAIM_SWAP_FEES",
            Self::EarnSetWrapperState => "ACTIVITY_TYPE_EARN_SET_WRAPPER_STATE",
            Self::ClaimEarnFees => "ACTIVITY_TYPE_CLAIM_EARN_FEES",
            Self::UpdateWalletAccountName => "ACTIVITY_TYPE_UPDATE_WALLET_ACCOUNT_NAME",
            Self::EthUndelegate7702 => "ACTIVITY_TYPE_ETH_UNDELEGATE_7702",
            Self::ExecuteSwapV2 => "ACTIVITY_TYPE_EXECUTE_SWAP_V2",
            Self::CreateSwapQuote => "ACTIVITY_TYPE_CREATE_SWAP_QUOTE",
            Self::ImportSecrets => "ACTIVITY_TYPE_IMPORT_SECRETS",
            Self::ExportSecrets => "ACTIVITY_TYPE_EXPORT_SECRETS",
            Self::CreateUsageControl => "ACTIVITY_TYPE_CREATE_USAGE_CONTROL",
            Self::DeleteUsageControls => "ACTIVITY_TYPE_DELETE_USAGE_CONTROLS",
            Self::UpdatePaymentMethod => "ACTIVITY_TYPE_UPDATE_PAYMENT_METHOD",
            Self::CreateSwapQuoteV2 => "ACTIVITY_TYPE_CREATE_SWAP_QUOTE_V2",
            Self::ExecuteSwapV3 => "ACTIVITY_TYPE_EXECUTE_SWAP_V3",
            Self::DeleteSecrets => "ACTIVITY_TYPE_DELETE_SECRETS",
            Self::EarnClaimRewards => "ACTIVITY_TYPE_EARN_CLAIM_REWARDS",
            Self::CreateSwapQuoteV3 => "ACTIVITY_TYPE_CREATE_SWAP_QUOTE_V3",
            Self::CreateSubOrganizationV9 => "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V9",
            Self::VerifyWalletAuthenticator => {
                "ACTIVITY_TYPE_VERIFY_WALLET_AUTHENTICATOR"
            }
            Self::UpsertSwapFeeSponsorshipLimitConfig => {
                "ACTIVITY_TYPE_UPSERT_SWAP_FEE_SPONSORSHIP_LIMIT_CONFIG"
            }
            Self::UpsertSwapFixedRateLimitConfig => {
                "ACTIVITY_TYPE_UPSERT_SWAP_FIXED_RATE_LIMIT_CONFIG"
            }
            Self::CreateFiatOnRampSession => "ACTIVITY_TYPE_CREATE_FIAT_ON_RAMP_SESSION",
            Self::CreateFiatOffRampSession => {
                "ACTIVITY_TYPE_CREATE_FIAT_OFF_RAMP_SESSION"
            }
            Self::EnableSmsForCountries => "ACTIVITY_TYPE_ENABLE_SMS_FOR_COUNTRIES",
            Self::DisableSmsForCountries => "ACTIVITY_TYPE_DISABLE_SMS_FOR_COUNTRIES",
            Self::ExecuteSwapV4 => "ACTIVITY_TYPE_EXECUTE_SWAP_V4",
            Self::CreateWalletAuthenticators => {
                "ACTIVITY_TYPE_CREATE_WALLET_AUTHENTICATORS"
            }
            Self::DeleteWalletAuthenticators => {
                "ACTIVITY_TYPE_DELETE_WALLET_AUTHENTICATORS"
            }
            Self::CreateFiatRampCredential => "ACTIVITY_TYPE_CREATE_FIAT_RAMP_CREDENTIAL",
            Self::UpdateFiatRampCredential => "ACTIVITY_TYPE_UPDATE_FIAT_RAMP_CREDENTIAL",
            Self::CreateExternalSignerV1 => "ACTIVITY_TYPE_CREATE_EXTERNAL_SIGNER_V1",
            Self::DeleteExternalSignerV1 => "ACTIVITY_TYPE_DELETE_EXTERNAL_SIGNER_V1",
            Self::MintJwt => "ACTIVITY_TYPE_MINT_JWT",
            Self::AddNotificationDomains => "ACTIVITY_TYPE_ADD_NOTIFICATION_DOMAINS",
            Self::DeleteNotificationDomains => {
                "ACTIVITY_TYPE_DELETE_NOTIFICATION_DOMAINS"
            }
            Self::InitOauth2Authenticate => "ACTIVITY_TYPE_INIT_OAUTH2_AUTHENTICATE",
            Self::Oauth2AuthenticateV2 => "ACTIVITY_TYPE_OAUTH2_AUTHENTICATE_V2",
            Self::CreateIpAllowlists => "ACTIVITY_TYPE_CREATE_IP_ALLOWLISTS",
            Self::UpdateIpAllowlistRules => "ACTIVITY_TYPE_UPDATE_IP_ALLOWLIST_RULES",
            Self::SetIpAllowlistEnforcement => {
                "ACTIVITY_TYPE_SET_IP_ALLOWLIST_ENFORCEMENT"
            }
            Self::DeleteIpAllowlists => "ACTIVITY_TYPE_DELETE_IP_ALLOWLISTS",
            Self::VerifyOtpV3 => "ACTIVITY_TYPE_VERIFY_OTP_V3",
            Self::TronSendTransaction => "ACTIVITY_TYPE_TRON_SEND_TRANSACTION",
        }
    }
    /// Creates an enum from field names used in the ProtoBuf definition.
    pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
        match value {
            "ACTIVITY_TYPE_UNSPECIFIED" => Some(Self::Unspecified),
            "ACTIVITY_TYPE_CREATE_API_KEYS" => Some(Self::CreateApiKeys),
            "ACTIVITY_TYPE_CREATE_USERS" => Some(Self::CreateUsers),
            "ACTIVITY_TYPE_CREATE_PRIVATE_KEYS" => Some(Self::CreatePrivateKeys),
            "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD" => Some(Self::SignRawPayload),
            "ACTIVITY_TYPE_CREATE_INVITATIONS" => Some(Self::CreateInvitations),
            "ACTIVITY_TYPE_ACCEPT_INVITATION" => Some(Self::AcceptInvitation),
            "ACTIVITY_TYPE_CREATE_POLICY" => Some(Self::CreatePolicy),
            "ACTIVITY_TYPE_DISABLE_PRIVATE_KEY" => Some(Self::DisablePrivateKey),
            "ACTIVITY_TYPE_DELETE_USERS" => Some(Self::DeleteUsers),
            "ACTIVITY_TYPE_DELETE_API_KEYS" => Some(Self::DeleteApiKeys),
            "ACTIVITY_TYPE_DELETE_INVITATION" => Some(Self::DeleteInvitation),
            "ACTIVITY_TYPE_DELETE_ORGANIZATION" => Some(Self::DeleteOrganization),
            "ACTIVITY_TYPE_DELETE_POLICY" => Some(Self::DeletePolicy),
            "ACTIVITY_TYPE_CREATE_USER_TAG" => Some(Self::CreateUserTag),
            "ACTIVITY_TYPE_DELETE_USER_TAGS" => Some(Self::DeleteUserTags),
            "ACTIVITY_TYPE_CREATE_ORGANIZATION" => Some(Self::CreateOrganization),
            "ACTIVITY_TYPE_SIGN_TRANSACTION" => Some(Self::SignTransaction),
            "ACTIVITY_TYPE_APPROVE_ACTIVITY" => Some(Self::ApproveActivity),
            "ACTIVITY_TYPE_REJECT_ACTIVITY" => Some(Self::RejectActivity),
            "ACTIVITY_TYPE_DELETE_AUTHENTICATORS" => Some(Self::DeleteAuthenticators),
            "ACTIVITY_TYPE_CREATE_AUTHENTICATORS" => Some(Self::CreateAuthenticators),
            "ACTIVITY_TYPE_CREATE_PRIVATE_KEY_TAG" => Some(Self::CreatePrivateKeyTag),
            "ACTIVITY_TYPE_DELETE_PRIVATE_KEY_TAGS" => Some(Self::DeletePrivateKeyTags),
            "ACTIVITY_TYPE_SET_PAYMENT_METHOD" => Some(Self::SetPaymentMethod),
            "ACTIVITY_TYPE_ACTIVATE_BILLING_TIER" => Some(Self::ActivateBillingTier),
            "ACTIVITY_TYPE_DELETE_PAYMENT_METHOD" => Some(Self::DeletePaymentMethod),
            "ACTIVITY_TYPE_CREATE_POLICY_V2" => Some(Self::CreatePolicyV2),
            "ACTIVITY_TYPE_CREATE_POLICY_V3" => Some(Self::CreatePolicyV3),
            "ACTIVITY_TYPE_CREATE_API_ONLY_USERS" => Some(Self::CreateApiOnlyUsers),
            "ACTIVITY_TYPE_UPDATE_ROOT_QUORUM" => Some(Self::UpdateRootQuorum),
            "ACTIVITY_TYPE_UPDATE_USER_TAG" => Some(Self::UpdateUserTag),
            "ACTIVITY_TYPE_UPDATE_PRIVATE_KEY_TAG" => Some(Self::UpdatePrivateKeyTag),
            "ACTIVITY_TYPE_CREATE_AUTHENTICATORS_V2" => {
                Some(Self::CreateAuthenticatorsV2)
            }
            "ACTIVITY_TYPE_CREATE_ORGANIZATION_V2" => Some(Self::CreateOrganizationV2),
            "ACTIVITY_TYPE_CREATE_USERS_V2" => Some(Self::CreateUsersV2),
            "ACTIVITY_TYPE_ACCEPT_INVITATION_V2" => Some(Self::AcceptInvitationV2),
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION" => Some(Self::CreateSubOrganization),
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V2" => {
                Some(Self::CreateSubOrganizationV2)
            }
            "ACTIVITY_TYPE_UPDATE_ALLOWED_ORIGINS" => Some(Self::UpdateAllowedOrigins),
            "ACTIVITY_TYPE_CREATE_PRIVATE_KEYS_V2" => Some(Self::CreatePrivateKeysV2),
            "ACTIVITY_TYPE_UPDATE_USER" => Some(Self::UpdateUser),
            "ACTIVITY_TYPE_UPDATE_POLICY" => Some(Self::UpdatePolicy),
            "ACTIVITY_TYPE_SET_PAYMENT_METHOD_V2" => Some(Self::SetPaymentMethodV2),
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V3" => {
                Some(Self::CreateSubOrganizationV3)
            }
            "ACTIVITY_TYPE_CREATE_WALLET" => Some(Self::CreateWallet),
            "ACTIVITY_TYPE_CREATE_WALLET_ACCOUNTS" => Some(Self::CreateWalletAccounts),
            "ACTIVITY_TYPE_INIT_USER_EMAIL_RECOVERY" => Some(Self::InitUserEmailRecovery),
            "ACTIVITY_TYPE_RECOVER_USER" => Some(Self::RecoverUser),
            "ACTIVITY_TYPE_SET_ORGANIZATION_FEATURE" => {
                Some(Self::SetOrganizationFeature)
            }
            "ACTIVITY_TYPE_REMOVE_ORGANIZATION_FEATURE" => {
                Some(Self::RemoveOrganizationFeature)
            }
            "ACTIVITY_TYPE_SIGN_RAW_PAYLOAD_V2" => Some(Self::SignRawPayloadV2),
            "ACTIVITY_TYPE_SIGN_TRANSACTION_V2" => Some(Self::SignTransactionV2),
            "ACTIVITY_TYPE_EXPORT_PRIVATE_KEY" => Some(Self::ExportPrivateKey),
            "ACTIVITY_TYPE_EXPORT_WALLET" => Some(Self::ExportWallet),
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V4" => {
                Some(Self::CreateSubOrganizationV4)
            }
            "ACTIVITY_TYPE_EMAIL_AUTH" => Some(Self::EmailAuth),
            "ACTIVITY_TYPE_EXPORT_WALLET_ACCOUNT" => Some(Self::ExportWalletAccount),
            "ACTIVITY_TYPE_INIT_IMPORT_WALLET" => Some(Self::InitImportWallet),
            "ACTIVITY_TYPE_IMPORT_WALLET" => Some(Self::ImportWallet),
            "ACTIVITY_TYPE_INIT_IMPORT_PRIVATE_KEY" => Some(Self::InitImportPrivateKey),
            "ACTIVITY_TYPE_IMPORT_PRIVATE_KEY" => Some(Self::ImportPrivateKey),
            "ACTIVITY_TYPE_CREATE_POLICIES" => Some(Self::CreatePolicies),
            "ACTIVITY_TYPE_SIGN_RAW_PAYLOADS" => Some(Self::SignRawPayloads),
            "ACTIVITY_TYPE_CREATE_READ_ONLY_SESSION" => Some(Self::CreateReadOnlySession),
            "ACTIVITY_TYPE_CREATE_OAUTH_PROVIDERS" => Some(Self::CreateOauthProviders),
            "ACTIVITY_TYPE_DELETE_OAUTH_PROVIDERS" => Some(Self::DeleteOauthProviders),
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V5" => {
                Some(Self::CreateSubOrganizationV5)
            }
            "ACTIVITY_TYPE_OAUTH" => Some(Self::Oauth),
            "ACTIVITY_TYPE_CREATE_API_KEYS_V2" => Some(Self::CreateApiKeysV2),
            "ACTIVITY_TYPE_CREATE_READ_WRITE_SESSION" => {
                Some(Self::CreateReadWriteSession)
            }
            "ACTIVITY_TYPE_EMAIL_AUTH_V2" => Some(Self::EmailAuthV2),
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V6" => {
                Some(Self::CreateSubOrganizationV6)
            }
            "ACTIVITY_TYPE_DELETE_PRIVATE_KEYS" => Some(Self::DeletePrivateKeys),
            "ACTIVITY_TYPE_DELETE_WALLETS" => Some(Self::DeleteWallets),
            "ACTIVITY_TYPE_CREATE_READ_WRITE_SESSION_V2" => {
                Some(Self::CreateReadWriteSessionV2)
            }
            "ACTIVITY_TYPE_DELETE_SUB_ORGANIZATION" => Some(Self::DeleteSubOrganization),
            "ACTIVITY_TYPE_INIT_OTP_AUTH" => Some(Self::InitOtpAuth),
            "ACTIVITY_TYPE_OTP_AUTH" => Some(Self::OtpAuth),
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V7" => {
                Some(Self::CreateSubOrganizationV7)
            }
            "ACTIVITY_TYPE_UPDATE_WALLET" => Some(Self::UpdateWallet),
            "ACTIVITY_TYPE_UPDATE_POLICY_V2" => Some(Self::UpdatePolicyV2),
            "ACTIVITY_TYPE_CREATE_USERS_V3" => Some(Self::CreateUsersV3),
            "ACTIVITY_TYPE_INIT_OTP_AUTH_V2" => Some(Self::InitOtpAuthV2),
            "ACTIVITY_TYPE_INIT_OTP" => Some(Self::InitOtp),
            "ACTIVITY_TYPE_VERIFY_OTP" => Some(Self::VerifyOtp),
            "ACTIVITY_TYPE_OTP_LOGIN" => Some(Self::OtpLogin),
            "ACTIVITY_TYPE_STAMP_LOGIN" => Some(Self::StampLogin),
            "ACTIVITY_TYPE_OAUTH_LOGIN" => Some(Self::OauthLogin),
            "ACTIVITY_TYPE_UPDATE_USER_NAME" => Some(Self::UpdateUserName),
            "ACTIVITY_TYPE_UPDATE_USER_EMAIL" => Some(Self::UpdateUserEmail),
            "ACTIVITY_TYPE_UPDATE_USER_PHONE_NUMBER" => Some(Self::UpdateUserPhoneNumber),
            "ACTIVITY_TYPE_INIT_FIAT_ON_RAMP" => Some(Self::InitFiatOnRamp),
            "ACTIVITY_TYPE_CREATE_SMART_CONTRACT_INTERFACE" => {
                Some(Self::CreateSmartContractInterface)
            }
            "ACTIVITY_TYPE_DELETE_SMART_CONTRACT_INTERFACE" => {
                Some(Self::DeleteSmartContractInterface)
            }
            "ACTIVITY_TYPE_ENABLE_AUTH_PROXY" => Some(Self::EnableAuthProxy),
            "ACTIVITY_TYPE_DISABLE_AUTH_PROXY" => Some(Self::DisableAuthProxy),
            "ACTIVITY_TYPE_UPDATE_AUTH_PROXY_CONFIG" => Some(Self::UpdateAuthProxyConfig),
            "ACTIVITY_TYPE_CREATE_OAUTH2_CREDENTIAL" => {
                Some(Self::CreateOauth2Credential)
            }
            "ACTIVITY_TYPE_UPDATE_OAUTH2_CREDENTIAL" => {
                Some(Self::UpdateOauth2Credential)
            }
            "ACTIVITY_TYPE_DELETE_OAUTH2_CREDENTIAL" => {
                Some(Self::DeleteOauth2Credential)
            }
            "ACTIVITY_TYPE_OAUTH2_AUTHENTICATE" => Some(Self::Oauth2Authenticate),
            "ACTIVITY_TYPE_DELETE_WALLET_ACCOUNTS" => Some(Self::DeleteWalletAccounts),
            "ACTIVITY_TYPE_DELETE_POLICIES" => Some(Self::DeletePolicies),
            "ACTIVITY_TYPE_ETH_SEND_RAW_TRANSACTION" => Some(Self::EthSendRawTransaction),
            "ACTIVITY_TYPE_ETH_SEND_TRANSACTION" => Some(Self::EthSendTransaction),
            "ACTIVITY_TYPE_CREATE_FIAT_ON_RAMP_CREDENTIAL" => {
                Some(Self::CreateFiatOnRampCredential)
            }
            "ACTIVITY_TYPE_UPDATE_FIAT_ON_RAMP_CREDENTIAL" => {
                Some(Self::UpdateFiatOnRampCredential)
            }
            "ACTIVITY_TYPE_DELETE_FIAT_ON_RAMP_CREDENTIAL" => {
                Some(Self::DeleteFiatOnRampCredential)
            }
            "ACTIVITY_TYPE_EMAIL_AUTH_V3" => Some(Self::EmailAuthV3),
            "ACTIVITY_TYPE_INIT_USER_EMAIL_RECOVERY_V2" => {
                Some(Self::InitUserEmailRecoveryV2)
            }
            "ACTIVITY_TYPE_INIT_OTP_AUTH_V3" => Some(Self::InitOtpAuthV3),
            "ACTIVITY_TYPE_INIT_OTP_V2" => Some(Self::InitOtpV2),
            "ACTIVITY_TYPE_UPSERT_GAS_USAGE_CONFIG" => Some(Self::UpsertGasUsageConfig),
            "ACTIVITY_TYPE_CREATE_TVC_APP" => Some(Self::CreateTvcApp),
            "ACTIVITY_TYPE_CREATE_TVC_DEPLOYMENT" => Some(Self::CreateTvcDeployment),
            "ACTIVITY_TYPE_CREATE_TVC_MANIFEST_APPROVALS" => {
                Some(Self::CreateTvcManifestApprovals)
            }
            "ACTIVITY_TYPE_SOL_SEND_TRANSACTION" => Some(Self::SolSendTransaction),
            "ACTIVITY_TYPE_INIT_OTP_V3" => Some(Self::InitOtpV3),
            "ACTIVITY_TYPE_VERIFY_OTP_V2" => Some(Self::VerifyOtpV2),
            "ACTIVITY_TYPE_OTP_LOGIN_V2" => Some(Self::OtpLoginV2),
            "ACTIVITY_TYPE_UPDATE_ORGANIZATION_NAME" => {
                Some(Self::UpdateOrganizationName)
            }
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V8" => {
                Some(Self::CreateSubOrganizationV8)
            }
            "ACTIVITY_TYPE_CREATE_OAUTH_PROVIDERS_V2" => {
                Some(Self::CreateOauthProvidersV2)
            }
            "ACTIVITY_TYPE_CREATE_USERS_V4" => Some(Self::CreateUsersV4),
            "ACTIVITY_TYPE_CREATE_WEBHOOK_ENDPOINT" => Some(Self::CreateWebhookEndpoint),
            "ACTIVITY_TYPE_UPDATE_WEBHOOK_ENDPOINT" => Some(Self::UpdateWebhookEndpoint),
            "ACTIVITY_TYPE_DELETE_WEBHOOK_ENDPOINT" => Some(Self::DeleteWebhookEndpoint),
            "ACTIVITY_TYPE_SET_IP_ALLOWLIST" => Some(Self::SetIpAllowlist),
            "ACTIVITY_TYPE_REMOVE_IP_ALLOWLIST" => Some(Self::RemoveIpAllowlist),
            "ACTIVITY_TYPE_UPDATE_TVC_APP_LIVE_DEPLOYMENT" => {
                Some(Self::UpdateTvcAppLiveDeployment)
            }
            "ACTIVITY_TYPE_DELETE_TVC_DEPLOYMENT" => Some(Self::DeleteTvcDeployment),
            "ACTIVITY_TYPE_DELETE_TVC_APP_AND_DEPLOYMENTS" => {
                Some(Self::DeleteTvcAppAndDeployments)
            }
            "ACTIVITY_TYPE_RESTORE_TVC_DEPLOYMENT" => Some(Self::RestoreTvcDeployment),
            "ACTIVITY_TYPE_SPARK_SIGN_FROST" => Some(Self::SparkSignFrost),
            "ACTIVITY_TYPE_SPARK_PREPARE_TRANSFER" => Some(Self::SparkPrepareTransfer),
            "ACTIVITY_TYPE_SPARK_CLAIM_TRANSFER" => Some(Self::SparkClaimTransfer),
            "ACTIVITY_TYPE_SPARK_PREPARE_LIGHTNING_RECEIVE" => {
                Some(Self::SparkPrepareLightningReceive)
            }
            "ACTIVITY_TYPE_POST_TVC_QUORUM_KEY_SHARE" => {
                Some(Self::PostTvcQuorumKeyShare)
            }
            "ACTIVITY_TYPE_ETH_SEND_TRANSACTION_V2" => Some(Self::EthSendTransactionV2),
            "ACTIVITY_TYPE_CREATE_MFA_POLICY" => Some(Self::CreateMfaPolicy),
            "ACTIVITY_TYPE_UPDATE_MFA_POLICY" => Some(Self::UpdateMfaPolicy),
            "ACTIVITY_TYPE_DELETE_MFA_POLICY" => Some(Self::DeleteMfaPolicy),
            "ACTIVITY_TYPE_CREATE_SESSION_PROFILE" => Some(Self::CreateSessionProfile),
            "ACTIVITY_TYPE_EARN_DEPLOY_WRAPPER" => Some(Self::EarnDeployWrapper),
            "ACTIVITY_TYPE_EARN_DEPOSIT" => Some(Self::EarnDeposit),
            "ACTIVITY_TYPE_EARN_WITHDRAW" => Some(Self::EarnWithdraw),
            "ACTIVITY_TYPE_EXECUTE_SWAP" => Some(Self::ExecuteSwap),
            "ACTIVITY_TYPE_UPSERT_SWAP_CONFIG" => Some(Self::UpsertSwapConfig),
            "ACTIVITY_TYPE_CREATE_TVC_OPERATOR" => Some(Self::CreateTvcOperator),
            "ACTIVITY_TYPE_CREATE_TVC_QUORUM_KEY" => Some(Self::CreateTvcQuorumKey),
            "ACTIVITY_TYPE_RE_ENCRYPT_TVC_QUORUM_KEY_SHARE" => {
                Some(Self::ReEncryptTvcQuorumKeyShare)
            }
            "ACTIVITY_TYPE_INIT_IMPORT_SECRETS" => Some(Self::InitImportSecrets),
            "ACTIVITY_TYPE_SOL_SEND_TRANSACTION_V2" => Some(Self::SolSendTransactionV2),
            "ACTIVITY_TYPE_CLAIM_SWAP_FEES" => Some(Self::ClaimSwapFees),
            "ACTIVITY_TYPE_EARN_SET_WRAPPER_STATE" => Some(Self::EarnSetWrapperState),
            "ACTIVITY_TYPE_CLAIM_EARN_FEES" => Some(Self::ClaimEarnFees),
            "ACTIVITY_TYPE_UPDATE_WALLET_ACCOUNT_NAME" => {
                Some(Self::UpdateWalletAccountName)
            }
            "ACTIVITY_TYPE_ETH_UNDELEGATE_7702" => Some(Self::EthUndelegate7702),
            "ACTIVITY_TYPE_EXECUTE_SWAP_V2" => Some(Self::ExecuteSwapV2),
            "ACTIVITY_TYPE_CREATE_SWAP_QUOTE" => Some(Self::CreateSwapQuote),
            "ACTIVITY_TYPE_IMPORT_SECRETS" => Some(Self::ImportSecrets),
            "ACTIVITY_TYPE_EXPORT_SECRETS" => Some(Self::ExportSecrets),
            "ACTIVITY_TYPE_CREATE_USAGE_CONTROL" => Some(Self::CreateUsageControl),
            "ACTIVITY_TYPE_DELETE_USAGE_CONTROLS" => Some(Self::DeleteUsageControls),
            "ACTIVITY_TYPE_UPDATE_PAYMENT_METHOD" => Some(Self::UpdatePaymentMethod),
            "ACTIVITY_TYPE_CREATE_SWAP_QUOTE_V2" => Some(Self::CreateSwapQuoteV2),
            "ACTIVITY_TYPE_EXECUTE_SWAP_V3" => Some(Self::ExecuteSwapV3),
            "ACTIVITY_TYPE_DELETE_SECRETS" => Some(Self::DeleteSecrets),
            "ACTIVITY_TYPE_EARN_CLAIM_REWARDS" => Some(Self::EarnClaimRewards),
            "ACTIVITY_TYPE_CREATE_SWAP_QUOTE_V3" => Some(Self::CreateSwapQuoteV3),
            "ACTIVITY_TYPE_CREATE_SUB_ORGANIZATION_V9" => {
                Some(Self::CreateSubOrganizationV9)
            }
            "ACTIVITY_TYPE_VERIFY_WALLET_AUTHENTICATOR" => {
                Some(Self::VerifyWalletAuthenticator)
            }
            "ACTIVITY_TYPE_UPSERT_SWAP_FEE_SPONSORSHIP_LIMIT_CONFIG" => {
                Some(Self::UpsertSwapFeeSponsorshipLimitConfig)
            }
            "ACTIVITY_TYPE_UPSERT_SWAP_FIXED_RATE_LIMIT_CONFIG" => {
                Some(Self::UpsertSwapFixedRateLimitConfig)
            }
            "ACTIVITY_TYPE_CREATE_FIAT_ON_RAMP_SESSION" => {
                Some(Self::CreateFiatOnRampSession)
            }
            "ACTIVITY_TYPE_CREATE_FIAT_OFF_RAMP_SESSION" => {
                Some(Self::CreateFiatOffRampSession)
            }
            "ACTIVITY_TYPE_ENABLE_SMS_FOR_COUNTRIES" => Some(Self::EnableSmsForCountries),
            "ACTIVITY_TYPE_DISABLE_SMS_FOR_COUNTRIES" => {
                Some(Self::DisableSmsForCountries)
            }
            "ACTIVITY_TYPE_EXECUTE_SWAP_V4" => Some(Self::ExecuteSwapV4),
            "ACTIVITY_TYPE_CREATE_WALLET_AUTHENTICATORS" => {
                Some(Self::CreateWalletAuthenticators)
            }
            "ACTIVITY_TYPE_DELETE_WALLET_AUTHENTICATORS" => {
                Some(Self::DeleteWalletAuthenticators)
            }
            "ACTIVITY_TYPE_CREATE_FIAT_RAMP_CREDENTIAL" => {
                Some(Self::CreateFiatRampCredential)
            }
            "ACTIVITY_TYPE_UPDATE_FIAT_RAMP_CREDENTIAL" => {
                Some(Self::UpdateFiatRampCredential)
            }
            "ACTIVITY_TYPE_CREATE_EXTERNAL_SIGNER_V1" => {
                Some(Self::CreateExternalSignerV1)
            }
            "ACTIVITY_TYPE_DELETE_EXTERNAL_SIGNER_V1" => {
                Some(Self::DeleteExternalSignerV1)
            }
            "ACTIVITY_TYPE_MINT_JWT" => Some(Self::MintJwt),
            "ACTIVITY_TYPE_ADD_NOTIFICATION_DOMAINS" => {
                Some(Self::AddNotificationDomains)
            }
            "ACTIVITY_TYPE_DELETE_NOTIFICATION_DOMAINS" => {
                Some(Self::DeleteNotificationDomains)
            }
            "ACTIVITY_TYPE_INIT_OAUTH2_AUTHENTICATE" => {
                Some(Self::InitOauth2Authenticate)
            }
            "ACTIVITY_TYPE_OAUTH2_AUTHENTICATE_V2" => Some(Self::Oauth2AuthenticateV2),
            "ACTIVITY_TYPE_CREATE_IP_ALLOWLISTS" => Some(Self::CreateIpAllowlists),
            "ACTIVITY_TYPE_UPDATE_IP_ALLOWLIST_RULES" => {
                Some(Self::UpdateIpAllowlistRules)
            }
            "ACTIVITY_TYPE_SET_IP_ALLOWLIST_ENFORCEMENT" => {
                Some(Self::SetIpAllowlistEnforcement)
            }
            "ACTIVITY_TYPE_DELETE_IP_ALLOWLISTS" => Some(Self::DeleteIpAllowlists),
            "ACTIVITY_TYPE_VERIFY_OTP_V3" => Some(Self::VerifyOtpV3),
            "ACTIVITY_TYPE_TRON_SEND_TRANSACTION" => Some(Self::TronSendTransaction),
            _ => None,
        }
    }
}
/// The current processing status of an Activity.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ActivityStatus {
    #[serde(rename = "ACTIVITY_STATUS_UNSPECIFIED")]
    Unspecified = 0,
    #[serde(rename = "ACTIVITY_STATUS_CREATED")]
    Created = 1,
    #[serde(rename = "ACTIVITY_STATUS_PENDING")]
    Pending = 2,
    #[serde(rename = "ACTIVITY_STATUS_COMPLETED")]
    Completed = 3,
    #[serde(rename = "ACTIVITY_STATUS_FAILED")]
    Failed = 4,
    #[serde(rename = "ACTIVITY_STATUS_CONSENSUS_NEEDED")]
    ConsensusNeeded = 5,
    #[serde(rename = "ACTIVITY_STATUS_REJECTED")]
    Rejected = 6,
    #[serde(rename = "ACTIVITY_STATUS_AUTHENTICATORS_NEEDED")]
    AuthenticatorsNeeded = 7,
}
impl ActivityStatus {
    /// String value of the enum field names used in the ProtoBuf definition.
    ///
    /// The values are not transformed in any way and thus are considered stable
    /// (if the ProtoBuf definition does not change) and safe for programmatic use.
    pub fn as_str_name(&self) -> &'static str {
        match self {
            Self::Unspecified => "ACTIVITY_STATUS_UNSPECIFIED",
            Self::Created => "ACTIVITY_STATUS_CREATED",
            Self::Pending => "ACTIVITY_STATUS_PENDING",
            Self::Completed => "ACTIVITY_STATUS_COMPLETED",
            Self::Failed => "ACTIVITY_STATUS_FAILED",
            Self::ConsensusNeeded => "ACTIVITY_STATUS_CONSENSUS_NEEDED",
            Self::Rejected => "ACTIVITY_STATUS_REJECTED",
            Self::AuthenticatorsNeeded => "ACTIVITY_STATUS_AUTHENTICATORS_NEEDED",
        }
    }
    /// Creates an enum from field names used in the ProtoBuf definition.
    pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
        match value {
            "ACTIVITY_STATUS_UNSPECIFIED" => Some(Self::Unspecified),
            "ACTIVITY_STATUS_CREATED" => Some(Self::Created),
            "ACTIVITY_STATUS_PENDING" => Some(Self::Pending),
            "ACTIVITY_STATUS_COMPLETED" => Some(Self::Completed),
            "ACTIVITY_STATUS_FAILED" => Some(Self::Failed),
            "ACTIVITY_STATUS_CONSENSUS_NEEDED" => Some(Self::ConsensusNeeded),
            "ACTIVITY_STATUS_REJECTED" => Some(Self::Rejected),
            "ACTIVITY_STATUS_AUTHENTICATORS_NEEDED" => Some(Self::AuthenticatorsNeeded),
            _ => None,
        }
    }
}
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum UsageVariant {
    #[serde(rename = "USAGE_VARIANT_UNSPECIFIED")]
    Unspecified = 0,
    #[serde(rename = "USAGE_VARIANT_ON_RAMP_COINBASE")]
    OnRampCoinbase = 1,
    #[serde(rename = "USAGE_VARIANT_ON_RAMP_MOONPAY")]
    OnRampMoonpay = 2,
    #[serde(rename = "USAGE_VARIANT_PAYMASTER")]
    Paymaster = 3,
}
impl UsageVariant {
    /// String value of the enum field names used in the ProtoBuf definition.
    ///
    /// The values are not transformed in any way and thus are considered stable
    /// (if the ProtoBuf definition does not change) and safe for programmatic use.
    pub fn as_str_name(&self) -> &'static str {
        match self {
            Self::Unspecified => "USAGE_VARIANT_UNSPECIFIED",
            Self::OnRampCoinbase => "USAGE_VARIANT_ON_RAMP_COINBASE",
            Self::OnRampMoonpay => "USAGE_VARIANT_ON_RAMP_MOONPAY",
            Self::Paymaster => "USAGE_VARIANT_PAYMASTER",
        }
    }
    /// Creates an enum from field names used in the ProtoBuf definition.
    pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
        match value {
            "USAGE_VARIANT_UNSPECIFIED" => Some(Self::Unspecified),
            "USAGE_VARIANT_ON_RAMP_COINBASE" => Some(Self::OnRampCoinbase),
            "USAGE_VARIANT_ON_RAMP_MOONPAY" => Some(Self::OnRampMoonpay),
            "USAGE_VARIANT_PAYMASTER" => Some(Self::Paymaster),
            _ => None,
        }
    }
}
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ActivityProtectedCategory {
    #[serde(rename = "ACTIVITY_PROTECTED_CATEGORY_UNSPECIFIED")]
    Unspecified = 0,
    #[serde(rename = "ACTIVITY_PROTECTED_CATEGORY_SIGN")]
    Sign = 2,
    #[serde(rename = "ACTIVITY_PROTECTED_CATEGORY_SMS")]
    Sms = 3,
    #[serde(rename = "ACTIVITY_PROTECTED_CATEGORY_FIAT_ON_RAMP")]
    FiatOnRamp = 4,
}
impl ActivityProtectedCategory {
    /// String value of the enum field names used in the ProtoBuf definition.
    ///
    /// The values are not transformed in any way and thus are considered stable
    /// (if the ProtoBuf definition does not change) and safe for programmatic use.
    pub fn as_str_name(&self) -> &'static str {
        match self {
            Self::Unspecified => "ACTIVITY_PROTECTED_CATEGORY_UNSPECIFIED",
            Self::Sign => "ACTIVITY_PROTECTED_CATEGORY_SIGN",
            Self::Sms => "ACTIVITY_PROTECTED_CATEGORY_SMS",
            Self::FiatOnRamp => "ACTIVITY_PROTECTED_CATEGORY_FIAT_ON_RAMP",
        }
    }
    /// Creates an enum from field names used in the ProtoBuf definition.
    pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
        match value {
            "ACTIVITY_PROTECTED_CATEGORY_UNSPECIFIED" => Some(Self::Unspecified),
            "ACTIVITY_PROTECTED_CATEGORY_SIGN" => Some(Self::Sign),
            "ACTIVITY_PROTECTED_CATEGORY_SMS" => Some(Self::Sms),
            "ACTIVITY_PROTECTED_CATEGORY_FIAT_ON_RAMP" => Some(Self::FiatOnRamp),
            _ => None,
        }
    }
}
