pub use crate::prelude::*;

/// Aggregate trading statistics for the token, including USD trading volume and buy, sell, and swap-event counts.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketStatsTotal {
    /// Number of buys, counted per swap rather than per on-chain transaction.
    pub buys: i64,
    /// Number of sells, counted per swap rather than per on-chain transaction.
    pub sells: i64,
    /// Buys plus sells, counted per swap rather than per on-chain transaction.
    pub transactions: i64,
    /// Total volume traded in USD over the period this response covers, normally the last 24 hours.
    #[serde(with = "crate::core::number_serializers")]
    pub volume: f64,
    /// Decimal representation of the returned, already-rounded aggregate USD volume for the period represented by the enclosing response.
    #[serde(rename = "volumeStr")]
    pub volume_str: String,
}

impl TokenMarketStatsTotal {
    pub fn builder() -> TokenMarketStatsTotalBuilder {
        <TokenMarketStatsTotalBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketStatsTotalBuilder {
    buys: Option<i64>,
    sells: Option<i64>,
    transactions: Option<i64>,
    volume: Option<f64>,
    volume_str: Option<String>,
}

impl TokenMarketStatsTotalBuilder {
    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn transactions(mut self, value: i64) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn volume(mut self, value: f64) -> Self {
        self.volume = Some(value);
        self
    }

    pub fn volume_str(mut self, value: impl Into<String>) -> Self {
        self.volume_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketStatsTotal`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buys`](TokenMarketStatsTotalBuilder::buys)
    /// - [`sells`](TokenMarketStatsTotalBuilder::sells)
    /// - [`transactions`](TokenMarketStatsTotalBuilder::transactions)
    /// - [`volume`](TokenMarketStatsTotalBuilder::volume)
    /// - [`volume_str`](TokenMarketStatsTotalBuilder::volume_str)
    pub fn build(self) -> Result<TokenMarketStatsTotal, BuildError> {
        Ok(TokenMarketStatsTotal {
            buys: self.buys.ok_or_else(|| BuildError::missing_field("buys"))?,
            sells: self
                .sells
                .ok_or_else(|| BuildError::missing_field("sells"))?,
            transactions: self
                .transactions
                .ok_or_else(|| BuildError::missing_field("transactions"))?,
            volume: self
                .volume
                .ok_or_else(|| BuildError::missing_field("volume"))?,
            volume_str: self
                .volume_str
                .ok_or_else(|| BuildError::missing_field("volume_str"))?,
        })
    }
}
