pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WalletConnectResponse {
    AuthChallengeResponse(AuthChallengeResponse),

    WalletPageResponse(WalletPageResponse),
}

impl WalletConnectResponse {
    pub fn is_auth_challenge_response(&self) -> bool {
        matches!(self, Self::AuthChallengeResponse(_))
    }

    pub fn is_wallet_page_response(&self) -> bool {
        matches!(self, Self::WalletPageResponse(_))
    }

    pub fn as_auth_challenge_response(&self) -> Option<&AuthChallengeResponse> {
        match self {
            Self::AuthChallengeResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_auth_challenge_response(self) -> Option<AuthChallengeResponse> {
        match self {
            Self::AuthChallengeResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_wallet_page_response(&self) -> Option<&WalletPageResponse> {
        match self {
            Self::WalletPageResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_wallet_page_response(self) -> Option<WalletPageResponse> {
        match self {
            Self::WalletPageResponse(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WalletConnectResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AuthChallengeResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WalletPageResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
