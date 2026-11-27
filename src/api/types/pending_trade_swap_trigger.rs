pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status")]
#[non_exhaustive]
pub enum PendingTradeSwapTrigger {
        #[serde(rename = "AVAILABLE")]
        #[non_exhaustive]
        Available {
            value: PendingTradeSwapTriggerValue,
        },

        #[serde(rename = "UNAVAILABLE")]
        #[non_exhaustive]
        Unavailable {},

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl PendingTradeSwapTrigger {
    pub fn available(value: PendingTradeSwapTriggerValue) -> Self {
        Self::Available { value }
    }

    pub fn unavailable() -> Self {
        Self::Unavailable {}
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
