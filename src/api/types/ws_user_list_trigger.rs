pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum WsUserListTrigger {
    #[serde(rename = "TOKEN_CALL")]
    #[non_exhaustive]
    TokenCall { source: CallerSource },

    #[serde(rename = "PAIR_UPDATE")]
    #[non_exhaustive]
    PairUpdate {},

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl WsUserListTrigger {
    pub fn token_call(source: CallerSource) -> Self {
        Self::TokenCall { source }
    }

    pub fn pair_update() -> Self {
        Self::PairUpdate {}
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
