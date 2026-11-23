pub use crate::prelude::*;

/// Complete token snapshot with shared identity, market, status, statistics, holder, social, audit, favourite-state, automatic-slippage, and all-time-high data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenSnapshot {
    #[serde(flatten)]
    pub token_snapshot_base_fields: TokenSnapshotBase,
    #[serde(flatten)]
    pub token_market_ath_fields: TokenMarketAth,
    /// Suggested slippage for the token's main pair. It is `50` when the pair has no usable liquidity.
    #[serde(rename = "autoSlippage")]
    #[serde(with = "crate::core::number_serializers")]
    pub auto_slippage: f64,
}

impl TokenSnapshot {
    pub fn builder() -> TokenSnapshotBuilder {
        <TokenSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSnapshotBuilder {
    token_snapshot_base_fields: Option<TokenSnapshotBase>,
    token_market_ath_fields: Option<TokenMarketAth>,
    auto_slippage: Option<f64>,
}

impl TokenSnapshotBuilder {
    pub fn token_snapshot_base_fields(mut self, value: TokenSnapshotBase) -> Self {
        self.token_snapshot_base_fields = Some(value);
        self
    }

    pub fn token_market_ath_fields(mut self, value: TokenMarketAth) -> Self {
        self.token_market_ath_fields = Some(value);
        self
    }

    pub fn auto_slippage(mut self, value: f64) -> Self {
        self.auto_slippage = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSnapshot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_snapshot_base_fields`](TokenSnapshotBuilder::token_snapshot_base_fields)
    /// - [`token_market_ath_fields`](TokenSnapshotBuilder::token_market_ath_fields)
    /// - [`auto_slippage`](TokenSnapshotBuilder::auto_slippage)
    pub fn build(self) -> Result<TokenSnapshot, BuildError> {
        Ok(TokenSnapshot {
            token_snapshot_base_fields: self
                .token_snapshot_base_fields
                .ok_or_else(|| BuildError::missing_field("token_snapshot_base_fields"))?,
            token_market_ath_fields: self
                .token_market_ath_fields
                .ok_or_else(|| BuildError::missing_field("token_market_ath_fields"))?,
            auto_slippage: self
                .auto_slippage
                .ok_or_else(|| BuildError::missing_field("auto_slippage"))?,
        })
    }
}
