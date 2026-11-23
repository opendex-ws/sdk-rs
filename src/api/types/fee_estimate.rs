pub use crate::prelude::*;

/// Per-chain priority-fee estimate, streamed over the `fee-estimate:{chain}` WS
/// topic. Each tier is the combined swap fee (RPC prioritization fee + validator
/// tip) denominated in the chain-native token and USD (via the current peg).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FeeEstimate {
    /// Native/quote-token value.
    #[serde(rename = "automaticNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub automatic_native: f64,
    /// Exact source or precomputed native/quote-token string. Division-derived values are precision-limited.
    #[serde(rename = "automaticNativeStr")]
    pub automatic_native_str: String,
    /// USD value.
    #[serde(rename = "automaticUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub automatic_usd: f64,
    /// Exact string representation of the USD value.
    #[serde(rename = "automaticUsdStr")]
    pub automatic_usd_str: String,
    /// Native/quote-token value.
    #[serde(rename = "highNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub high_native: f64,
    /// Exact source or precomputed native/quote-token string. Division-derived values are precision-limited.
    #[serde(rename = "highNativeStr")]
    pub high_native_str: String,
    /// USD value.
    #[serde(rename = "highUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub high_usd: f64,
    /// Exact string representation of the USD value.
    #[serde(rename = "highUsdStr")]
    pub high_usd_str: String,
    /// Native/quote-token value.
    #[serde(rename = "lowNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub low_native: f64,
    /// Exact source or precomputed native/quote-token string. Division-derived values are precision-limited.
    #[serde(rename = "lowNativeStr")]
    pub low_native_str: String,
    /// USD value.
    #[serde(rename = "lowUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub low_usd: f64,
    /// Exact string representation of the USD value.
    #[serde(rename = "lowUsdStr")]
    pub low_usd_str: String,
    /// Native/quote-token value.
    #[serde(rename = "mediumNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub medium_native: f64,
    /// Exact source or precomputed native/quote-token string. Division-derived values are precision-limited.
    #[serde(rename = "mediumNativeStr")]
    pub medium_native_str: String,
    /// USD value.
    #[serde(rename = "mediumUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub medium_usd: f64,
    /// Exact string representation of the USD value.
    #[serde(rename = "mediumUsdStr")]
    pub medium_usd_str: String,
    /// Epoch seconds of the freshest of the two source samples (tip / gas) that
    /// produced this estimate.
    #[serde(rename = "updatedAtUnix")]
    pub updated_at_unix: i64,
}

impl FeeEstimate {
    pub fn builder() -> FeeEstimateBuilder {
        <FeeEstimateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FeeEstimateBuilder {
    automatic_native: Option<f64>,
    automatic_native_str: Option<String>,
    automatic_usd: Option<f64>,
    automatic_usd_str: Option<String>,
    high_native: Option<f64>,
    high_native_str: Option<String>,
    high_usd: Option<f64>,
    high_usd_str: Option<String>,
    low_native: Option<f64>,
    low_native_str: Option<String>,
    low_usd: Option<f64>,
    low_usd_str: Option<String>,
    medium_native: Option<f64>,
    medium_native_str: Option<String>,
    medium_usd: Option<f64>,
    medium_usd_str: Option<String>,
    updated_at_unix: Option<i64>,
}

impl FeeEstimateBuilder {
    pub fn automatic_native(mut self, value: f64) -> Self {
        self.automatic_native = Some(value);
        self
    }

    pub fn automatic_native_str(mut self, value: impl Into<String>) -> Self {
        self.automatic_native_str = Some(value.into());
        self
    }

    pub fn automatic_usd(mut self, value: f64) -> Self {
        self.automatic_usd = Some(value);
        self
    }

    pub fn automatic_usd_str(mut self, value: impl Into<String>) -> Self {
        self.automatic_usd_str = Some(value.into());
        self
    }

    pub fn high_native(mut self, value: f64) -> Self {
        self.high_native = Some(value);
        self
    }

    pub fn high_native_str(mut self, value: impl Into<String>) -> Self {
        self.high_native_str = Some(value.into());
        self
    }

    pub fn high_usd(mut self, value: f64) -> Self {
        self.high_usd = Some(value);
        self
    }

    pub fn high_usd_str(mut self, value: impl Into<String>) -> Self {
        self.high_usd_str = Some(value.into());
        self
    }

    pub fn low_native(mut self, value: f64) -> Self {
        self.low_native = Some(value);
        self
    }

    pub fn low_native_str(mut self, value: impl Into<String>) -> Self {
        self.low_native_str = Some(value.into());
        self
    }

    pub fn low_usd(mut self, value: f64) -> Self {
        self.low_usd = Some(value);
        self
    }

    pub fn low_usd_str(mut self, value: impl Into<String>) -> Self {
        self.low_usd_str = Some(value.into());
        self
    }

    pub fn medium_native(mut self, value: f64) -> Self {
        self.medium_native = Some(value);
        self
    }

    pub fn medium_native_str(mut self, value: impl Into<String>) -> Self {
        self.medium_native_str = Some(value.into());
        self
    }

    pub fn medium_usd(mut self, value: f64) -> Self {
        self.medium_usd = Some(value);
        self
    }

    pub fn medium_usd_str(mut self, value: impl Into<String>) -> Self {
        self.medium_usd_str = Some(value.into());
        self
    }

    pub fn updated_at_unix(mut self, value: i64) -> Self {
        self.updated_at_unix = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FeeEstimate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`automatic_native`](FeeEstimateBuilder::automatic_native)
    /// - [`automatic_native_str`](FeeEstimateBuilder::automatic_native_str)
    /// - [`automatic_usd`](FeeEstimateBuilder::automatic_usd)
    /// - [`automatic_usd_str`](FeeEstimateBuilder::automatic_usd_str)
    /// - [`high_native`](FeeEstimateBuilder::high_native)
    /// - [`high_native_str`](FeeEstimateBuilder::high_native_str)
    /// - [`high_usd`](FeeEstimateBuilder::high_usd)
    /// - [`high_usd_str`](FeeEstimateBuilder::high_usd_str)
    /// - [`low_native`](FeeEstimateBuilder::low_native)
    /// - [`low_native_str`](FeeEstimateBuilder::low_native_str)
    /// - [`low_usd`](FeeEstimateBuilder::low_usd)
    /// - [`low_usd_str`](FeeEstimateBuilder::low_usd_str)
    /// - [`medium_native`](FeeEstimateBuilder::medium_native)
    /// - [`medium_native_str`](FeeEstimateBuilder::medium_native_str)
    /// - [`medium_usd`](FeeEstimateBuilder::medium_usd)
    /// - [`medium_usd_str`](FeeEstimateBuilder::medium_usd_str)
    /// - [`updated_at_unix`](FeeEstimateBuilder::updated_at_unix)
    pub fn build(self) -> Result<FeeEstimate, BuildError> {
        Ok(FeeEstimate {
            automatic_native: self
                .automatic_native
                .ok_or_else(|| BuildError::missing_field("automatic_native"))?,
            automatic_native_str: self
                .automatic_native_str
                .ok_or_else(|| BuildError::missing_field("automatic_native_str"))?,
            automatic_usd: self
                .automatic_usd
                .ok_or_else(|| BuildError::missing_field("automatic_usd"))?,
            automatic_usd_str: self
                .automatic_usd_str
                .ok_or_else(|| BuildError::missing_field("automatic_usd_str"))?,
            high_native: self
                .high_native
                .ok_or_else(|| BuildError::missing_field("high_native"))?,
            high_native_str: self
                .high_native_str
                .ok_or_else(|| BuildError::missing_field("high_native_str"))?,
            high_usd: self
                .high_usd
                .ok_or_else(|| BuildError::missing_field("high_usd"))?,
            high_usd_str: self
                .high_usd_str
                .ok_or_else(|| BuildError::missing_field("high_usd_str"))?,
            low_native: self
                .low_native
                .ok_or_else(|| BuildError::missing_field("low_native"))?,
            low_native_str: self
                .low_native_str
                .ok_or_else(|| BuildError::missing_field("low_native_str"))?,
            low_usd: self
                .low_usd
                .ok_or_else(|| BuildError::missing_field("low_usd"))?,
            low_usd_str: self
                .low_usd_str
                .ok_or_else(|| BuildError::missing_field("low_usd_str"))?,
            medium_native: self
                .medium_native
                .ok_or_else(|| BuildError::missing_field("medium_native"))?,
            medium_native_str: self
                .medium_native_str
                .ok_or_else(|| BuildError::missing_field("medium_native_str"))?,
            medium_usd: self
                .medium_usd
                .ok_or_else(|| BuildError::missing_field("medium_usd"))?,
            medium_usd_str: self
                .medium_usd_str
                .ok_or_else(|| BuildError::missing_field("medium_usd_str"))?,
            updated_at_unix: self
                .updated_at_unix
                .ok_or_else(|| BuildError::missing_field("updated_at_unix"))?,
        })
    }
}
