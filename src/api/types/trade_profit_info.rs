pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeProfitInfo {
    /// Percentage change as a plain decimal. `50.0` = +50%, `-25.0` = -25%.
    #[serde(rename = "percentChange")]
    #[serde(default)]
    pub percent_change: StringEncodedDecimal,
    #[serde(default)]
    pub profitable: bool,
    /// Realised profit in chain peg token.
    #[serde(rename = "realizedProfitPeg")]
    #[serde(default)]
    pub realized_profit_peg: StringEncodedDecimal,
    /// Remaining token balance, formatted with token decimals.
    #[serde(rename = "tokensRemaining")]
    #[serde(default)]
    pub tokens_remaining: StringEncodedDecimal,
    /// Total profit (realised + unrealised) in chain peg token.
    #[serde(rename = "totalProfitPeg")]
    #[serde(default)]
    pub total_profit_peg: StringEncodedDecimal,
    /// Total trading fees in chain peg token.
    #[serde(rename = "tradeFeesPeg")]
    #[serde(default)]
    pub trade_fees_peg: StringEncodedDecimal,
    /// Unrealised profit in chain peg token. Active trades only.
    #[serde(rename = "unrealizedProfitPeg")]
    #[serde(default)]
    pub unrealized_profit_peg: StringEncodedDecimal,
}

impl TradeProfitInfo {
    pub fn builder() -> TradeProfitInfoBuilder {
        <TradeProfitInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeProfitInfoBuilder {
    percent_change: Option<StringEncodedDecimal>,
    profitable: Option<bool>,
    realized_profit_peg: Option<StringEncodedDecimal>,
    tokens_remaining: Option<StringEncodedDecimal>,
    total_profit_peg: Option<StringEncodedDecimal>,
    trade_fees_peg: Option<StringEncodedDecimal>,
    unrealized_profit_peg: Option<StringEncodedDecimal>,
}

impl TradeProfitInfoBuilder {
    pub fn percent_change(mut self, value: StringEncodedDecimal) -> Self {
        self.percent_change = Some(value);
        self
    }

    pub fn profitable(mut self, value: bool) -> Self {
        self.profitable = Some(value);
        self
    }

    pub fn realized_profit_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.realized_profit_peg = Some(value);
        self
    }

    pub fn tokens_remaining(mut self, value: StringEncodedDecimal) -> Self {
        self.tokens_remaining = Some(value);
        self
    }

    pub fn total_profit_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.total_profit_peg = Some(value);
        self
    }

    pub fn trade_fees_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.trade_fees_peg = Some(value);
        self
    }

    pub fn unrealized_profit_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.unrealized_profit_peg = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeProfitInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`percent_change`](TradeProfitInfoBuilder::percent_change)
    /// - [`profitable`](TradeProfitInfoBuilder::profitable)
    /// - [`realized_profit_peg`](TradeProfitInfoBuilder::realized_profit_peg)
    /// - [`tokens_remaining`](TradeProfitInfoBuilder::tokens_remaining)
    /// - [`total_profit_peg`](TradeProfitInfoBuilder::total_profit_peg)
    /// - [`trade_fees_peg`](TradeProfitInfoBuilder::trade_fees_peg)
    /// - [`unrealized_profit_peg`](TradeProfitInfoBuilder::unrealized_profit_peg)
    pub fn build(self) -> Result<TradeProfitInfo, BuildError> {
        Ok(TradeProfitInfo {
            percent_change: self
                .percent_change
                .ok_or_else(|| BuildError::missing_field("percent_change"))?,
            profitable: self
                .profitable
                .ok_or_else(|| BuildError::missing_field("profitable"))?,
            realized_profit_peg: self
                .realized_profit_peg
                .ok_or_else(|| BuildError::missing_field("realized_profit_peg"))?,
            tokens_remaining: self
                .tokens_remaining
                .ok_or_else(|| BuildError::missing_field("tokens_remaining"))?,
            total_profit_peg: self
                .total_profit_peg
                .ok_or_else(|| BuildError::missing_field("total_profit_peg"))?,
            trade_fees_peg: self
                .trade_fees_peg
                .ok_or_else(|| BuildError::missing_field("trade_fees_peg"))?,
            unrealized_profit_peg: self
                .unrealized_profit_peg
                .ok_or_else(|| BuildError::missing_field("unrealized_profit_peg"))?,
        })
    }
}
