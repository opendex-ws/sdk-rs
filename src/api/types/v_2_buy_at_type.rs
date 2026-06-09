pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "buyAtType")]
#[non_exhaustive]
pub enum V2BuyAtType {
    #[serde(rename = "DIP")]
    #[non_exhaustive]
    Dip {
        #[serde(default)]
        percentage: HumanPercent,
    },

    #[serde(rename = "USD")]
    #[non_exhaustive]
    Usd {
        #[serde(default)]
        price: StringEncodedDecimal,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl V2BuyAtType {
    pub fn dip(percentage: HumanPercent) -> Self {
        Self::Dip { percentage }
    }

    pub fn usd(price: StringEncodedDecimal) -> Self {
        Self::Usd { price }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
