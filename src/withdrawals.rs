//! Exact-decimal wallet withdrawal preparation.
//!
//! The generated request models type `amount` as `f64`. That cannot represent
//! every 9-decimal SOL or 18-decimal RH amount, and the API parses the raw JSON
//! number with a decimal parser. This module writes the amount as an unquoted
//! JSON number token, matching the wallet UI.

use crate::api::types::{Chain, WalletWithdrawResponse};
use crate::core::HttpClient;
use crate::sdk_error::SdkError;
use reqwest::Method;
use serde_json::{json, Map};

const EXACT_AMOUNT_SENTINEL: &str = "__OPENDEX_EXACT_AMOUNT__";
const WITHDRAW_PATH: &str = "/v2/user/wallets/withdraw";

/// A native or token withdrawal request whose amount is an exact decimal string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactWalletWithdrawRequest {
    Native {
        amount: String,
        chain: Chain,
        destination_address: String,
        funding_operation_id: Option<String>,
    },
    Token {
        amount: String,
        chain: Chain,
        token_address: String,
        destination_address: String,
        funding_operation_id: Option<String>,
    },
}

impl ExactWalletWithdrawRequest {
    /// Prepare a native-coin withdrawal. The API requires `withdrawNative=true`.
    pub fn native(
        amount: impl Into<String>,
        chain: Chain,
        destination_address: impl Into<String>,
    ) -> Self {
        Self::Native {
            amount: amount.into(),
            chain,
            destination_address: destination_address.into(),
            funding_operation_id: None,
        }
    }

    /// Prepare an SPL-token or ERC-20 withdrawal.
    pub fn token(
        amount: impl Into<String>,
        chain: Chain,
        token_address: impl Into<String>,
        destination_address: impl Into<String>,
    ) -> Self {
        Self::Token {
            amount: amount.into(),
            chain,
            token_address: token_address.into(),
            destination_address: destination_address.into(),
            funding_operation_id: None,
        }
    }

    /// Attach the funding operation id returned by an earlier prepare call.
    pub fn with_funding_operation_id(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        match &mut self {
            Self::Native {
                funding_operation_id,
                ..
            }
            | Self::Token {
                funding_operation_id,
                ..
            } => *funding_operation_id = Some(value),
        }
        self
    }

    /// Exact decimal amount as supplied by the caller.
    pub fn amount(&self) -> &str {
        match self {
            Self::Native { amount, .. } | Self::Token { amount, .. } => amount,
        }
    }

    fn body_json(&self) -> Result<String, SdkError> {
        let amount = self.amount();
        validate_amount(amount)
            .map_err(|message| SdkError::validation("INVALID_AMOUNT", message))?;

        let mut payload = Map::new();
        payload.insert("amount".into(), json!(EXACT_AMOUNT_SENTINEL));
        let funding_operation_id = match self {
            Self::Native {
                chain,
                destination_address,
                funding_operation_id,
                ..
            } => {
                payload.insert("chain".into(), json!(chain));
                payload.insert("destinationAddress".into(), json!(destination_address));
                payload.insert("withdrawNative".into(), json!(true));
                funding_operation_id
            }
            Self::Token {
                chain,
                token_address,
                destination_address,
                funding_operation_id,
                ..
            } => {
                payload.insert("chain".into(), json!(chain));
                payload.insert("tokenAddress".into(), json!(token_address));
                payload.insert("destinationAddress".into(), json!(destination_address));
                funding_operation_id
            }
        };
        if let Some(funding_operation_id) = funding_operation_id {
            payload.insert("fundingOperationId".into(), json!(funding_operation_id));
        }

        let encoded = serde_json::to_string(&payload).map_err(|error| {
            SdkError::rest("SERIALIZATION_ERROR", error.to_string()).with_source(error)
        })?;
        Ok(encoded.replace(&format!("\"{EXACT_AMOUNT_SENTINEL}\""), amount))
    }
}

/// Prepare a withdrawal with the generated REST transport.
///
/// The transport owns the base URL, bearer token, API key, custom headers,
/// timeout, retries, and error mapping.
pub async fn prepare_wallet_withdrawal_exact(
    http: &HttpClient,
    request: &ExactWalletWithdrawRequest,
) -> Result<WalletWithdrawResponse, SdkError> {
    let body = request.body_json()?;
    http.execute_request_json_body(Method::POST, "v2/user/wallets/withdraw", body, None)
        .await
        .map_err(SdkError::from)
}

fn validate_amount(amount: &str) -> Result<(), String> {
    let (integer, fraction) = match amount.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (amount, None),
    };
    if integer.is_empty()
        || (integer.len() > 1 && integer.starts_with('0'))
        || !integer.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(format!("invalid withdrawal amount: {amount:?}"));
    }
    if let Some(fraction) = fraction {
        if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(format!("invalid withdrawal amount: {amount:?}"));
        }
    }
    if !amount.bytes().any(|byte| matches!(byte, b'1'..=b'9')) {
        return Err(format!("invalid withdrawal amount: {amount:?}"));
    }
    Ok(())
}
