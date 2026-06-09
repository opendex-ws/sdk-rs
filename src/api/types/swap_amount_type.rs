pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "amountType")]
#[non_exhaustive]
pub enum SwapAmountType {
    #[serde(rename = "NATIVE")]
    #[non_exhaustive]
    Native {
        #[serde(default)]
        amount: U256,
    },

    #[serde(rename = "FIAT")]
    #[non_exhaustive]
    Fiat {
        #[serde(default)]
        amount: StringEncodedDecimal,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl SwapAmountType {
    pub fn native(amount: U256) -> Self {
        Self::Native { amount }
    }

    pub fn fiat(amount: StringEncodedDecimal) -> Self {
        Self::Fiat { amount }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
