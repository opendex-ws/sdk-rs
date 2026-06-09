pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TraderItem {
    #[serde(default)]
    pub address: Address,
    #[serde(rename = "balancePct")]
    #[serde(default)]
    pub balance_pct: StringEncodedDecimal,
    #[serde(default)]
    pub buys: i64,
    #[serde(rename = "holderSince")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_since: Option<i64>,
    #[serde(rename = "investedTokens")]
    #[serde(default)]
    pub invested_tokens: StringEncodedDecimal,
    #[serde(rename = "investedUsd")]
    #[serde(default)]
    pub invested_usd: StringEncodedDecimal,
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
    #[serde(rename = "pnlUsd")]
    #[serde(default)]
    pub pnl_usd: StringEncodedDecimal,
    #[serde(default)]
    pub rank: i64,
    #[serde(rename = "remainingTokens")]
    #[serde(default)]
    pub remaining_tokens: StringEncodedDecimal,
    #[serde(rename = "remainingUsd")]
    #[serde(default)]
    pub remaining_usd: StringEncodedDecimal,
    #[serde(default)]
    pub sells: i64,
    #[serde(rename = "soldTokens")]
    #[serde(default)]
    pub sold_tokens: StringEncodedDecimal,
    #[serde(rename = "soldUsd")]
    #[serde(default)]
    pub sold_usd: StringEncodedDecimal,
    #[serde(rename = "totalTokens")]
    #[serde(default)]
    pub total_tokens: StringEncodedDecimal,
}

impl TraderItem {
    pub fn builder() -> TraderItemBuilder {
        <TraderItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderItemBuilder {
    address: Option<Address>,
    balance_pct: Option<StringEncodedDecimal>,
    buys: Option<i64>,
    holder_since: Option<i64>,
    invested_tokens: Option<StringEncodedDecimal>,
    invested_usd: Option<StringEncodedDecimal>,
    is_active: Option<bool>,
    pnl_usd: Option<StringEncodedDecimal>,
    rank: Option<i64>,
    remaining_tokens: Option<StringEncodedDecimal>,
    remaining_usd: Option<StringEncodedDecimal>,
    sells: Option<i64>,
    sold_tokens: Option<StringEncodedDecimal>,
    sold_usd: Option<StringEncodedDecimal>,
    total_tokens: Option<StringEncodedDecimal>,
}

impl TraderItemBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn balance_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.balance_pct = Some(value);
        self
    }

    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn holder_since(mut self, value: i64) -> Self {
        self.holder_since = Some(value);
        self
    }

    pub fn invested_tokens(mut self, value: StringEncodedDecimal) -> Self {
        self.invested_tokens = Some(value);
        self
    }

    pub fn invested_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.invested_usd = Some(value);
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    pub fn pnl_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.pnl_usd = Some(value);
        self
    }

    pub fn rank(mut self, value: i64) -> Self {
        self.rank = Some(value);
        self
    }

    pub fn remaining_tokens(mut self, value: StringEncodedDecimal) -> Self {
        self.remaining_tokens = Some(value);
        self
    }

    pub fn remaining_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.remaining_usd = Some(value);
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn sold_tokens(mut self, value: StringEncodedDecimal) -> Self {
        self.sold_tokens = Some(value);
        self
    }

    pub fn sold_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.sold_usd = Some(value);
        self
    }

    pub fn total_tokens(mut self, value: StringEncodedDecimal) -> Self {
        self.total_tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TraderItemBuilder::address)
    /// - [`balance_pct`](TraderItemBuilder::balance_pct)
    /// - [`buys`](TraderItemBuilder::buys)
    /// - [`invested_tokens`](TraderItemBuilder::invested_tokens)
    /// - [`invested_usd`](TraderItemBuilder::invested_usd)
    /// - [`is_active`](TraderItemBuilder::is_active)
    /// - [`pnl_usd`](TraderItemBuilder::pnl_usd)
    /// - [`rank`](TraderItemBuilder::rank)
    /// - [`remaining_tokens`](TraderItemBuilder::remaining_tokens)
    /// - [`remaining_usd`](TraderItemBuilder::remaining_usd)
    /// - [`sells`](TraderItemBuilder::sells)
    /// - [`sold_tokens`](TraderItemBuilder::sold_tokens)
    /// - [`sold_usd`](TraderItemBuilder::sold_usd)
    /// - [`total_tokens`](TraderItemBuilder::total_tokens)
    pub fn build(self) -> Result<TraderItem, BuildError> {
        Ok(TraderItem {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            balance_pct: self
                .balance_pct
                .ok_or_else(|| BuildError::missing_field("balance_pct"))?,
            buys: self.buys.ok_or_else(|| BuildError::missing_field("buys"))?,
            holder_since: self.holder_since,
            invested_tokens: self
                .invested_tokens
                .ok_or_else(|| BuildError::missing_field("invested_tokens"))?,
            invested_usd: self
                .invested_usd
                .ok_or_else(|| BuildError::missing_field("invested_usd"))?,
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
            pnl_usd: self
                .pnl_usd
                .ok_or_else(|| BuildError::missing_field("pnl_usd"))?,
            rank: self.rank.ok_or_else(|| BuildError::missing_field("rank"))?,
            remaining_tokens: self
                .remaining_tokens
                .ok_or_else(|| BuildError::missing_field("remaining_tokens"))?,
            remaining_usd: self
                .remaining_usd
                .ok_or_else(|| BuildError::missing_field("remaining_usd"))?,
            sells: self
                .sells
                .ok_or_else(|| BuildError::missing_field("sells"))?,
            sold_tokens: self
                .sold_tokens
                .ok_or_else(|| BuildError::missing_field("sold_tokens"))?,
            sold_usd: self
                .sold_usd
                .ok_or_else(|| BuildError::missing_field("sold_usd"))?,
            total_tokens: self
                .total_tokens
                .ok_or_else(|| BuildError::missing_field("total_tokens"))?,
        })
    }
}
