#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct TokenUsage {
    pub r#type: UsageType,
    pub token_id: ::prost::alloc::string::String,
    #[serde(default)]
    pub usage: ::core::option::Option<token_usage::Usage>,
}
/// Nested message and enum types in `TokenUsage`.
pub mod token_usage {
    #[derive(::serde::Serialize, ::serde::Deserialize)]
    #[derive(Clone, PartialEq)]
    #[derive(Debug)]
    pub enum Usage {
        #[serde(rename = "USAGE_SIGNUP")]
        Signup(super::SignupUsage),
        #[serde(rename = "USAGE_LOGIN")]
        Login(super::LoginUsage),
        #[serde(rename = "USAGE_SIGNUP_V2")]
        SignupV2(super::SignupUsageV2),
        #[serde(rename = "USAGE_SIGNUP_V3")]
        SignupV3(super::SignupUsageV3),
    }
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignupUsage {
    #[serde(default)]
    pub email: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub phone_number: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::super::activity::v1::ApiKeyParamsV2>,
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<
        super::super::activity::v1::AuthenticatorParamsV2,
    >,
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<
        super::super::activity::v1::OauthProviderParams,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignupUsageV2 {
    #[serde(default)]
    pub email: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub phone_number: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::super::activity::v1::ApiKeyParamsV2>,
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<
        super::super::activity::v1::AuthenticatorParamsV2,
    >,
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<
        super::super::activity::v1::OauthProviderParamsV2,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SignupUsageV3 {
    #[serde(default)]
    pub email: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub phone_number: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub api_keys: ::prost::alloc::vec::Vec<super::super::activity::v1::ApiKeyParamsV2>,
    #[serde(default)]
    pub authenticators: ::prost::alloc::vec::Vec<
        super::super::activity::v1::AuthenticatorParamsV2,
    >,
    #[serde(default)]
    pub oauth_providers: ::prost::alloc::vec::Vec<
        super::super::activity::v1::OauthProviderParamsV2,
    >,
    #[serde(default)]
    pub wallet_authenticators: ::prost::alloc::vec::Vec<
        super::super::activity::v1::WalletAuthenticatorParams,
    >,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct LoginUsage {
    pub public_key: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[serde_with::serde_as]
/// VerificationClaims is the payload of an enclave-signed verification JWT.
/// json_name is the claim name in that payload.
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct VerificationClaims {
    pub jti: ::prost::alloc::string::String,
    pub iss: ::prost::alloc::string::String,
    pub aud: ::prost::alloc::string::String,
    #[serde(default)]
    pub cnf: ::core::option::Option<Confirmation>,
    pub nonce: ::prost::alloc::string::String,
    pub auth_method: ::prost::alloc::string::String,
    #[serde(default)]
    pub sub_id: ::core::option::Option<SubjectIdentifier>,
    pub scope: ::prost::alloc::string::String,
    #[serde(default)]
    #[serde_as(as = "serde_with::DisplayFromStr")]
    pub iat: i64,
    #[serde(default)]
    #[serde_as(as = "serde_with::DisplayFromStr")]
    pub exp: i64,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct Confirmation {
    #[serde(default)]
    pub jwk: ::core::option::Option<JsonWebKey>,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct JsonWebKey {
    pub kty: ::prost::alloc::string::String,
    pub crv: ::prost::alloc::string::String,
    pub x: ::prost::alloc::string::String,
    pub y: ::prost::alloc::string::String,
}
#[derive(Debug)]
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Clone, PartialEq)]
pub struct SubjectIdentifier {
    pub format: ::prost::alloc::string::String,
    #[serde(default)]
    pub email: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub phone_number: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub credential_id: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub rp_id: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub jwk: ::core::option::Option<JsonWebKey>,
    #[serde(default)]
    pub iss: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub sub: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub aud: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub r#type: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub address: ::core::option::Option<::prost::alloc::string::String>,
    #[serde(default)]
    pub domain: ::core::option::Option<::prost::alloc::string::String>,
}
#[derive(::serde::Serialize, ::serde::Deserialize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum UsageType {
    #[serde(rename = "USAGE_TYPE_UNSPECIFIED")]
    Unspecified = 0,
    #[serde(rename = "USAGE_TYPE_SIGNUP")]
    Signup = 1,
    #[serde(rename = "USAGE_TYPE_LOGIN")]
    Login = 2,
}
impl UsageType {
    /// String value of the enum field names used in the ProtoBuf definition.
    ///
    /// The values are not transformed in any way and thus are considered stable
    /// (if the ProtoBuf definition does not change) and safe for programmatic use.
    pub fn as_str_name(&self) -> &'static str {
        match self {
            Self::Unspecified => "USAGE_TYPE_UNSPECIFIED",
            Self::Signup => "USAGE_TYPE_SIGNUP",
            Self::Login => "USAGE_TYPE_LOGIN",
        }
    }
    /// Creates an enum from field names used in the ProtoBuf definition.
    pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
        match value {
            "USAGE_TYPE_UNSPECIFIED" => Some(Self::Unspecified),
            "USAGE_TYPE_SIGNUP" => Some(Self::Signup),
            "USAGE_TYPE_LOGIN" => Some(Self::Login),
            _ => None,
        }
    }
}
