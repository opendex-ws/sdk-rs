pub use crate::prelude::*;

/// One of the profile's best or worst token positions. No swap detail.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProfileTopToken {
    /// Sign of a token position's realized PnL.
    pub outcome: ProfileTopTokenOutcome,
    /// Realized PnL over cost, rounded to whole percent. Absent when there was
    /// no buy volume to divide by.
    ///
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "pnlPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub pnl_percent: Option<f64>,
    pub symbol: String,
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
}

impl ProfileTopToken {
    pub fn builder() -> ProfileTopTokenBuilder {
        <ProfileTopTokenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileTopTokenBuilder {
    outcome: Option<ProfileTopTokenOutcome>,
    pnl_percent: Option<f64>,
    symbol: Option<String>,
    token_address: Option<String>,
}

impl ProfileTopTokenBuilder {
    pub fn outcome(mut self, value: ProfileTopTokenOutcome) -> Self {
        self.outcome = Some(value);
        self
    }

    pub fn pnl_percent(mut self, value: f64) -> Self {
        self.pnl_percent = Some(value);
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProfileTopToken`].
    /// This method will fail if any of the following fields are not set:
    /// - [`outcome`](ProfileTopTokenBuilder::outcome)
    /// - [`symbol`](ProfileTopTokenBuilder::symbol)
    /// - [`token_address`](ProfileTopTokenBuilder::token_address)
    pub fn build(self) -> Result<ProfileTopToken, BuildError> {
        Ok(ProfileTopToken {
            outcome: self
                .outcome
                .ok_or_else(|| BuildError::missing_field("outcome"))?,
            pnl_percent: self.pnl_percent,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
