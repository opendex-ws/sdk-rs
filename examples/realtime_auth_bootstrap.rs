//! Wallet auth bootstrap: start with no JWT.
//!
//! Flow:
//!
//! 1. create a REST client with only the API key
//! 2. POST /v2/auth/challenge
//! 3. sign the exact challenge message with an external wallet command
//! 4. POST /v2/auth/signin and receive the JWT
//! 5. create the combined SDK with the returned token
//! 6. refresh the JWT and rebuild the combined SDK
//!
//! Required environment:
//!
//! ```text
//! OPENDEX_BASE_URL
//! OPENDEX_API_KEY
//! OPENDEX_WALLET_ADDRESS
//! OPENDEX_SIGN_COMMAND   executable that accepts the message as argv[1]
//!                        and prints the signature on stdout
//! ```
//!
//! Optional:
//!
//! ```text
//! OPENDEX_CHAIN=SOL|RH (default SOL)
//! OPENDEX_SIGNATURE_PROTOCOL=solana_legacy|evm_personal_sign
//! ```
//!
//! Run:
//!
//! ```sh
//! cargo run --example realtime_auth_bootstrap
//! ```

use opendex::api::types::{
    AuthChallengeMethod, AuthChallengeWeb3OnlyRequest, AuthChallengeWeb3Request, AuthSigninRequest,
    Chain, SignatureProtocol, SigninMethod, Web3SigninRequest, Web3SigninRequestOne,
    Web3SigninRequestOneSignatureProtocol,
};
use opendex::sdk::OpenDexSdk;
use opendex::ApiClientBuilder;
use std::env;
use std::process::Command;

fn require_env(name: &str) -> Result<String, Box<dyn std::error::Error>> {
    env::var(name).map_err(|_| format!("set {name} before running the auth example").into())
}

fn sign_message(message: &str) -> Result<String, Box<dyn std::error::Error>> {
    let command = require_env("OPENDEX_SIGN_COMMAND")?;
    let output = Command::new(command).arg(message).output()?;
    if !output.status.success() {
        return Err(format!(
            "signer failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    let signature = String::from_utf8(output.stdout)?.trim().to_string();
    if signature.is_empty() {
        return Err("signer returned an empty signature".into());
    }
    Ok(signature)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base_url = require_env("OPENDEX_BASE_URL")?;
    let api_key = require_env("OPENDEX_API_KEY")?;
    let address = require_env("OPENDEX_WALLET_ADDRESS")?;
    let chain_name = if env::var("OPENDEX_CHAIN").as_deref() == Ok("RH") {
        "RH"
    } else {
        "SOL"
    };
    let protocol = env::var("OPENDEX_SIGNATURE_PROTOCOL").unwrap_or_else(|_| {
        if chain_name == "RH" {
            "evm_personal_sign".to_string()
        } else {
            "solana_legacy".to_string()
        }
    });
    if protocol == "solana_siws" {
        return Err(
            "this example covers solana_legacy and evm_personal_sign; SIWS also needs siwsInput/siwsOutput"
                .into(),
        );
    }

    let chain = if chain_name == "RH" {
        Chain::Rh
    } else {
        Chain::Sol
    };
    let challenge_protocol = if protocol == "evm_personal_sign" {
        SignatureProtocol::EvmPersonalSign
    } else {
        SignatureProtocol::SolanaLegacy
    };
    let signin_protocol = if protocol == "evm_personal_sign" {
        Web3SigninRequestOneSignatureProtocol::EvmPersonalSign
    } else {
        Web3SigninRequestOneSignatureProtocol::SolanaLegacy
    };

    let base = ApiClientBuilder::new(base_url.clone())
        .api_key(api_key.clone())
        .build()?;
    let challenge = base
        .auth_v2
        .auth_challenge(
            &AuthChallengeWeb3OnlyRequest {
                method: AuthChallengeMethod::Web3,
                web3: AuthChallengeWeb3Request {
                    address: address.clone(),
                    chain: chain.clone(),
                    chain_id: None,
                    domain: None,
                    signature_protocol: challenge_protocol,
                },
            },
            None,
        )
        .await?;

    println!(
        "challenge for {} domain={}",
        challenge.address, challenge.domain
    );
    println!("sign this exact message with the wallet:");
    println!("{}", challenge.message);

    let signature = sign_message(&challenge.message)?;
    let signin = base
        .auth_v2
        .auth_signin(
            &AuthSigninRequest {
                affiliate_user_id: None,
                client_ephemeral_pubkey: None,
                extension_id: None,
                fingerprint: None,
                method: SigninMethod::Web3,
                partner_jwt: None,
                web3: Some(Web3SigninRequest::Web3SigninRequestOne(
                    Web3SigninRequestOne {
                        address: challenge.address.clone(),
                        chain,
                        chain_id: Some(challenge.chain_id.clone()),
                        challenge_id: challenge.challenge_id.clone().unwrap_or_default(),
                        domain: Some(challenge.domain.clone()),
                        message: challenge.message.clone(),
                        signature,
                        signature_protocol: signin_protocol,
                        siws_input: None,
                        siws_output: None,
                    },
                )),
            },
            None,
        )
        .await?;

    println!(
        "signed in token={}... wallets={}",
        &signin.token[..signin.token.len().min(12)],
        signin.authed_wallets.len()
    );

    let sdk = OpenDexSdk::new(base_url.clone(), signin.token.clone(), api_key.clone())?;
    let profile = sdk.rest.user_v2.user_get_profile(None).await?;
    println!(
        "authenticated profile {} ({})",
        profile.username, profile.id
    );

    let refreshed = sdk.rest.auth_v2.auth_refresh(None).await?;
    println!(
        "refreshed token={}...",
        &refreshed.token[..refreshed.token.len().min(12)]
    );

    // The refreshed token belongs to the same user; rebuild the facade so the
    // snapshot and exact-withdrawal helpers use it too.
    let _sdk = OpenDexSdk::new(base_url, refreshed.token, api_key)?;
    Ok(())
}
