pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum WatchlistListTrigger {
        #[serde(rename = "TOKEN_CALL")]
        #[non_exhaustive]
        TokenCall {
            source: WatchlistListTriggerSource,
            #[serde(rename = "triggerId")]
            trigger_id: String,
        },

        #[serde(rename = "PAIR_UPDATE")]
        #[non_exhaustive]
        PairUpdate {
            #[serde(rename = "triggerId")]
            #[serde(skip_serializing_if = "Option::is_none")]
            trigger_id: Option<String>,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl WatchlistListTrigger {
    pub fn token_call(source: WatchlistListTriggerSource, trigger_id: String) -> Self {
        Self::TokenCall { source, trigger_id }
    }

    pub fn pair_update() -> Self {
        Self::PairUpdate { trigger_id: None }
    }

    pub fn pair_update_with_trigger_id(trigger_id: String) -> Self {
        Self::PairUpdate { trigger_id: Some(trigger_id) }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
