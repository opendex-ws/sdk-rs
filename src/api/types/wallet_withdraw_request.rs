pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WalletWithdrawRequest {
    NativeWalletWithdrawRequest(NativeWalletWithdrawRequest),

    TokenWalletWithdrawRequest(TokenWalletWithdrawRequest),
}

impl WalletWithdrawRequest {
    pub fn is_native_wallet_withdraw_request(&self) -> bool {
        matches!(self, Self::NativeWalletWithdrawRequest(_))
    }

    pub fn is_token_wallet_withdraw_request(&self) -> bool {
        matches!(self, Self::TokenWalletWithdrawRequest(_))
    }

    pub fn as_native_wallet_withdraw_request(&self) -> Option<&NativeWalletWithdrawRequest> {
        match self {
            Self::NativeWalletWithdrawRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_native_wallet_withdraw_request(self) -> Option<NativeWalletWithdrawRequest> {
        match self {
            Self::NativeWalletWithdrawRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_token_wallet_withdraw_request(&self) -> Option<&TokenWalletWithdrawRequest> {
        match self {
            Self::TokenWalletWithdrawRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_token_wallet_withdraw_request(self) -> Option<TokenWalletWithdrawRequest> {
        match self {
            Self::TokenWalletWithdrawRequest(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WalletWithdrawRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NativeWalletWithdrawRequest(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TokenWalletWithdrawRequest(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
