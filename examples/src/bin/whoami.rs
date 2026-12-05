//! Print the organization and user associated with the configured API key.

use std::env;
use std::error::Error;
use turnkey_client::generated::GetWhoamiRequest;
use turnkey_examples::{load_api_key_from_env, load_base_url_from_env};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let api_key = load_api_key_from_env()?;
    let client = turnkey_client::TurnkeyClient::builder()
        .api_key(api_key)
        .base_url(load_base_url_from_env())
        .build()?;

    let req = GetWhoamiRequest {
        organization_id: env::var("TURNKEY_ORGANIZATION_ID").unwrap(),
    };

    let res = client.get_whoami(req).await?;
    println!(
        "Organization: \"{}\" ({})",
        res.organization_name, res.organization_id
    );
    println!("User: \"{}\" ({})", res.username, res.user_id);

    Ok(())
}
