pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum BotBuyCoreRequestAmount {
        #[serde(rename = "NATIVE")]
        #[non_exhaustive]
        Native {
            value: PositiveDecimalNumber,
        },

        #[serde(rename = "USD")]
        #[non_exhaustive]
        Usd {
            value: PositiveDecimalNumber,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl BotBuyCoreRequestAmount {
    pub fn native(value: PositiveDecimalNumber) -> Self {
        Self::Native { value }
    }

    pub fn usd(value: PositiveDecimalNumber) -> Self {
        Self::Usd { value }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
