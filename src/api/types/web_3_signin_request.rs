pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Web3SigninRequest {
    Web3SigninRequestZero(Web3SigninRequestZero),

    Web3SigninRequestOne(Web3SigninRequestOne),
}

impl Web3SigninRequest {
    pub fn is_web3signin_request_zero(&self) -> bool {
        matches!(self, Self::Web3SigninRequestZero(_))
    }

    pub fn is_web3signin_request_one(&self) -> bool {
        matches!(self, Self::Web3SigninRequestOne(_))
    }

    pub fn as_web3signin_request_zero(&self) -> Option<&Web3SigninRequestZero> {
        match self {
            Self::Web3SigninRequestZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_web3signin_request_zero(self) -> Option<Web3SigninRequestZero> {
        match self {
            Self::Web3SigninRequestZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_web3signin_request_one(&self) -> Option<&Web3SigninRequestOne> {
        match self {
            Self::Web3SigninRequestOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_web3signin_request_one(self) -> Option<Web3SigninRequestOne> {
        match self {
            Self::Web3SigninRequestOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for Web3SigninRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Web3SigninRequestZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::Web3SigninRequestOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
