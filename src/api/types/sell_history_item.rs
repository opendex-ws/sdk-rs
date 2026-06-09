pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SellHistoryItem {
    /// Market cap at time of sell in USD.
    #[serde(rename = "mcapAtSell")]
    #[serde(default)]
    pub mcap_at_sell: StringEncodedDecimal,
    /// Per-token price at time of sell in USD (12 dp).
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: StringEncodedDecimal,
    /// Amount received in chain peg token.
    #[serde(rename = "soldPeg")]
    #[serde(default)]
    pub sold_peg: StringEncodedDecimal,
    /// Amount received in USD (4 dp).
    #[serde(rename = "soldUsd")]
    #[serde(default)]
    pub sold_usd: StringEncodedDecimal,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub timestamp: DateTime<FixedOffset>,
    /// Token amount sold, formatted with token decimals.
    #[serde(rename = "tokenAmount")]
    #[serde(default)]
    pub token_amount: StringEncodedDecimal,
    #[serde(rename = "txHash")]
    #[serde(default)]
    pub tx_hash: String,
}

impl SellHistoryItem {
    pub fn builder() -> SellHistoryItemBuilder {
        <SellHistoryItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellHistoryItemBuilder {
    mcap_at_sell: Option<StringEncodedDecimal>,
    price_usd: Option<StringEncodedDecimal>,
    sold_peg: Option<StringEncodedDecimal>,
    sold_usd: Option<StringEncodedDecimal>,
    timestamp: Option<DateTime<FixedOffset>>,
    token_amount: Option<StringEncodedDecimal>,
    tx_hash: Option<String>,
}

impl SellHistoryItemBuilder {
    pub fn mcap_at_sell(mut self, value: StringEncodedDecimal) -> Self {
        self.mcap_at_sell = Some(value);
        self
    }

    pub fn price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn sold_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.sold_peg = Some(value);
        self
    }

    pub fn sold_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.sold_usd = Some(value);
        self
    }

    pub fn timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn token_amount(mut self, value: StringEncodedDecimal) -> Self {
        self.token_amount = Some(value);
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SellHistoryItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`mcap_at_sell`](SellHistoryItemBuilder::mcap_at_sell)
    /// - [`price_usd`](SellHistoryItemBuilder::price_usd)
    /// - [`sold_peg`](SellHistoryItemBuilder::sold_peg)
    /// - [`sold_usd`](SellHistoryItemBuilder::sold_usd)
    /// - [`timestamp`](SellHistoryItemBuilder::timestamp)
    /// - [`token_amount`](SellHistoryItemBuilder::token_amount)
    /// - [`tx_hash`](SellHistoryItemBuilder::tx_hash)
    pub fn build(self) -> Result<SellHistoryItem, BuildError> {
        Ok(SellHistoryItem {
            mcap_at_sell: self
                .mcap_at_sell
                .ok_or_else(|| BuildError::missing_field("mcap_at_sell"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            sold_peg: self
                .sold_peg
                .ok_or_else(|| BuildError::missing_field("sold_peg"))?,
            sold_usd: self
                .sold_usd
                .ok_or_else(|| BuildError::missing_field("sold_usd"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            token_amount: self
                .token_amount
                .ok_or_else(|| BuildError::missing_field("token_amount"))?,
            tx_hash: self
                .tx_hash
                .ok_or_else(|| BuildError::missing_field("tx_hash"))?,
        })
    }
}
