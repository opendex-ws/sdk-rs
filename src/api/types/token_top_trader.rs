pub use crate::prelude::*;

/// A wallet ranked among a token’s top traders, including trading totals, current holdings and value, PNL, balance share, transaction counts, earliest activity time, and optional PNL history.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenTopTrader {
    /// Share of the tokens the trader bought that they still hold.
    #[serde(rename = "balancePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub balance_pct: f64,
    /// Total amount of tokens acquired by the trader, expressed in human-readable token units and displayed to eight decimal places.
    #[serde(rename = "boughtToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub bought_token: f64,
    /// Exact decimal string for `boughtToken`.
    #[serde(rename = "boughtTokenStr")]
    pub bought_token_str: String,
    /// Total USD purchase value for the trader in the reported top-trader range.
    #[serde(rename = "boughtUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub bought_usd: f64,
    /// Exact decimal string for `boughtUsd`.
    #[serde(rename = "boughtUsdStr")]
    pub bought_usd_str: String,
    /// Nonnegative count of token-buy transactions attributed to this trader.
    pub buys: i64,
    /// Compact retained-ledger funding evidence. Not sent on the WebSocket.
    #[serde(rename = "fundingSource")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_source: Option<FundingSourcePreview>,
    /// How long the trader has held the token.
    #[serde(rename = "holderSinceAgeSeconds")]
    pub holder_since_age_seconds: i64,
    /// When the trader first became a holder.
    #[serde(rename = "holderSinceTimestamp")]
    pub holder_since_timestamp: i64,
    /// ISO 8601 timestamp for the same instant as `holderSinceTimestamp`.
    #[serde(rename = "holderSinceTimestampStr")]
    pub holder_since_timestamp_str: String,
    /// Human labels attached to this wallet (empty when unlabeled).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<WalletLabelInfo>>,
    /// Daily cumulative PnL over the last 90 days, for this token and for the trader overall. Not sent on the WebSocket.
    #[serde(rename = "pnlSparkline")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pnl_sparkline: Option<TokenTopTraderPnlSparkline>,
    /// The trader’s profit or loss for this token over the reported top-trader range, in USD.
    #[serde(rename = "pnlUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub pnl_usd: f64,
    /// Exact decimal string for `pnlUsd`.
    #[serde(rename = "pnlUsdStr")]
    pub pnl_usd_str: String,
    /// Rank among the token's top traders, best PnL first, starting at 1.
    pub rank: i64,
    /// Current token balance remaining after attributed sells, expressed in the token’s public units. The number is rounded to eight decimal places.
    #[serde(rename = "remainingToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub remaining_token: f64,
    /// Exact decimal string for `remainingToken`.
    #[serde(rename = "remainingTokenStr")]
    pub remaining_token_str: String,
    /// Current USD value of the trader’s remaining token balance. The number is rounded to four decimal places.
    #[serde(rename = "remainingUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub remaining_usd: f64,
    /// Exact unrounded plain-decimal string representing the current USD value of the trader’s remaining token balance.
    #[serde(rename = "remainingUsdStr")]
    pub remaining_usd_str: String,
    /// Non-negative number of sell transactions attributed to this trader for the token.
    pub sells: i64,
    /// Total token amount attributed as sold by this trader, expressed in public token units. The number is rounded to eight decimal places.
    #[serde(rename = "soldToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub sold_token: f64,
    /// Exact decimal string for `soldToken`.
    #[serde(rename = "soldTokenStr")]
    pub sold_token_str: String,
    /// Total USD value attributed to tokens sold by this trader. The number is rounded to four decimal places.
    #[serde(rename = "soldUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub sold_usd: f64,
    /// Exact decimal string for `soldUsd`.
    #[serde(rename = "soldUsdStr")]
    pub sold_usd_str: String,
    /// Total token amount bought by this trader before attributed sells, expressed in public token units. The number is rounded to eight decimal places.
    #[serde(rename = "totalTokens")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_tokens: f64,
    /// Exact decimal string for `totalTokens`.
    #[serde(rename = "totalTokensStr")]
    pub total_tokens_str: String,
    /// Address of the trader's wallet.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl TokenTopTrader {
    pub fn builder() -> TokenTopTraderBuilder {
        <TokenTopTraderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenTopTraderBuilder {
    balance_pct: Option<f64>,
    bought_token: Option<f64>,
    bought_token_str: Option<String>,
    bought_usd: Option<f64>,
    bought_usd_str: Option<String>,
    buys: Option<i64>,
    funding_source: Option<FundingSourcePreview>,
    holder_since_age_seconds: Option<i64>,
    holder_since_timestamp: Option<i64>,
    holder_since_timestamp_str: Option<String>,
    labels: Option<Vec<WalletLabelInfo>>,
    pnl_sparkline: Option<TokenTopTraderPnlSparkline>,
    pnl_usd: Option<f64>,
    pnl_usd_str: Option<String>,
    rank: Option<i64>,
    remaining_token: Option<f64>,
    remaining_token_str: Option<String>,
    remaining_usd: Option<f64>,
    remaining_usd_str: Option<String>,
    sells: Option<i64>,
    sold_token: Option<f64>,
    sold_token_str: Option<String>,
    sold_usd: Option<f64>,
    sold_usd_str: Option<String>,
    total_tokens: Option<f64>,
    total_tokens_str: Option<String>,
    wallet_address: Option<Address>,
}

impl TokenTopTraderBuilder {
    pub fn balance_pct(mut self, value: f64) -> Self {
        self.balance_pct = Some(value);
        self
    }

    pub fn bought_token(mut self, value: f64) -> Self {
        self.bought_token = Some(value);
        self
    }

    pub fn bought_token_str(mut self, value: impl Into<String>) -> Self {
        self.bought_token_str = Some(value.into());
        self
    }

    pub fn bought_usd(mut self, value: f64) -> Self {
        self.bought_usd = Some(value);
        self
    }

    pub fn bought_usd_str(mut self, value: impl Into<String>) -> Self {
        self.bought_usd_str = Some(value.into());
        self
    }

    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn funding_source(mut self, value: FundingSourcePreview) -> Self {
        self.funding_source = Some(value);
        self
    }

    pub fn holder_since_age_seconds(mut self, value: i64) -> Self {
        self.holder_since_age_seconds = Some(value);
        self
    }

    pub fn holder_since_timestamp(mut self, value: i64) -> Self {
        self.holder_since_timestamp = Some(value);
        self
    }

    pub fn holder_since_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.holder_since_timestamp_str = Some(value.into());
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn pnl_sparkline(mut self, value: TokenTopTraderPnlSparkline) -> Self {
        self.pnl_sparkline = Some(value);
        self
    }

    pub fn pnl_usd(mut self, value: f64) -> Self {
        self.pnl_usd = Some(value);
        self
    }

    pub fn pnl_usd_str(mut self, value: impl Into<String>) -> Self {
        self.pnl_usd_str = Some(value.into());
        self
    }

    pub fn rank(mut self, value: i64) -> Self {
        self.rank = Some(value);
        self
    }

    pub fn remaining_token(mut self, value: f64) -> Self {
        self.remaining_token = Some(value);
        self
    }

    pub fn remaining_token_str(mut self, value: impl Into<String>) -> Self {
        self.remaining_token_str = Some(value.into());
        self
    }

    pub fn remaining_usd(mut self, value: f64) -> Self {
        self.remaining_usd = Some(value);
        self
    }

    pub fn remaining_usd_str(mut self, value: impl Into<String>) -> Self {
        self.remaining_usd_str = Some(value.into());
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn sold_token(mut self, value: f64) -> Self {
        self.sold_token = Some(value);
        self
    }

    pub fn sold_token_str(mut self, value: impl Into<String>) -> Self {
        self.sold_token_str = Some(value.into());
        self
    }

    pub fn sold_usd(mut self, value: f64) -> Self {
        self.sold_usd = Some(value);
        self
    }

    pub fn sold_usd_str(mut self, value: impl Into<String>) -> Self {
        self.sold_usd_str = Some(value.into());
        self
    }

    pub fn total_tokens(mut self, value: f64) -> Self {
        self.total_tokens = Some(value);
        self
    }

    pub fn total_tokens_str(mut self, value: impl Into<String>) -> Self {
        self.total_tokens_str = Some(value.into());
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenTopTrader`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balance_pct`](TokenTopTraderBuilder::balance_pct)
    /// - [`bought_token`](TokenTopTraderBuilder::bought_token)
    /// - [`bought_token_str`](TokenTopTraderBuilder::bought_token_str)
    /// - [`bought_usd`](TokenTopTraderBuilder::bought_usd)
    /// - [`bought_usd_str`](TokenTopTraderBuilder::bought_usd_str)
    /// - [`buys`](TokenTopTraderBuilder::buys)
    /// - [`holder_since_age_seconds`](TokenTopTraderBuilder::holder_since_age_seconds)
    /// - [`holder_since_timestamp`](TokenTopTraderBuilder::holder_since_timestamp)
    /// - [`holder_since_timestamp_str`](TokenTopTraderBuilder::holder_since_timestamp_str)
    /// - [`pnl_usd`](TokenTopTraderBuilder::pnl_usd)
    /// - [`pnl_usd_str`](TokenTopTraderBuilder::pnl_usd_str)
    /// - [`rank`](TokenTopTraderBuilder::rank)
    /// - [`remaining_token`](TokenTopTraderBuilder::remaining_token)
    /// - [`remaining_token_str`](TokenTopTraderBuilder::remaining_token_str)
    /// - [`remaining_usd`](TokenTopTraderBuilder::remaining_usd)
    /// - [`remaining_usd_str`](TokenTopTraderBuilder::remaining_usd_str)
    /// - [`sells`](TokenTopTraderBuilder::sells)
    /// - [`sold_token`](TokenTopTraderBuilder::sold_token)
    /// - [`sold_token_str`](TokenTopTraderBuilder::sold_token_str)
    /// - [`sold_usd`](TokenTopTraderBuilder::sold_usd)
    /// - [`sold_usd_str`](TokenTopTraderBuilder::sold_usd_str)
    /// - [`total_tokens`](TokenTopTraderBuilder::total_tokens)
    /// - [`total_tokens_str`](TokenTopTraderBuilder::total_tokens_str)
    /// - [`wallet_address`](TokenTopTraderBuilder::wallet_address)
    pub fn build(self) -> Result<TokenTopTrader, BuildError> {
        Ok(TokenTopTrader {
            balance_pct: self
                .balance_pct
                .ok_or_else(|| BuildError::missing_field("balance_pct"))?,
            bought_token: self
                .bought_token
                .ok_or_else(|| BuildError::missing_field("bought_token"))?,
            bought_token_str: self
                .bought_token_str
                .ok_or_else(|| BuildError::missing_field("bought_token_str"))?,
            bought_usd: self
                .bought_usd
                .ok_or_else(|| BuildError::missing_field("bought_usd"))?,
            bought_usd_str: self
                .bought_usd_str
                .ok_or_else(|| BuildError::missing_field("bought_usd_str"))?,
            buys: self.buys.ok_or_else(|| BuildError::missing_field("buys"))?,
            funding_source: self.funding_source,
            holder_since_age_seconds: self
                .holder_since_age_seconds
                .ok_or_else(|| BuildError::missing_field("holder_since_age_seconds"))?,
            holder_since_timestamp: self
                .holder_since_timestamp
                .ok_or_else(|| BuildError::missing_field("holder_since_timestamp"))?,
            holder_since_timestamp_str: self
                .holder_since_timestamp_str
                .ok_or_else(|| BuildError::missing_field("holder_since_timestamp_str"))?,
            labels: self.labels,
            pnl_sparkline: self.pnl_sparkline,
            pnl_usd: self
                .pnl_usd
                .ok_or_else(|| BuildError::missing_field("pnl_usd"))?,
            pnl_usd_str: self
                .pnl_usd_str
                .ok_or_else(|| BuildError::missing_field("pnl_usd_str"))?,
            rank: self.rank.ok_or_else(|| BuildError::missing_field("rank"))?,
            remaining_token: self
                .remaining_token
                .ok_or_else(|| BuildError::missing_field("remaining_token"))?,
            remaining_token_str: self
                .remaining_token_str
                .ok_or_else(|| BuildError::missing_field("remaining_token_str"))?,
            remaining_usd: self
                .remaining_usd
                .ok_or_else(|| BuildError::missing_field("remaining_usd"))?,
            remaining_usd_str: self
                .remaining_usd_str
                .ok_or_else(|| BuildError::missing_field("remaining_usd_str"))?,
            sells: self
                .sells
                .ok_or_else(|| BuildError::missing_field("sells"))?,
            sold_token: self
                .sold_token
                .ok_or_else(|| BuildError::missing_field("sold_token"))?,
            sold_token_str: self
                .sold_token_str
                .ok_or_else(|| BuildError::missing_field("sold_token_str"))?,
            sold_usd: self
                .sold_usd
                .ok_or_else(|| BuildError::missing_field("sold_usd"))?,
            sold_usd_str: self
                .sold_usd_str
                .ok_or_else(|| BuildError::missing_field("sold_usd_str"))?,
            total_tokens: self
                .total_tokens
                .ok_or_else(|| BuildError::missing_field("total_tokens"))?,
            total_tokens_str: self
                .total_tokens_str
                .ok_or_else(|| BuildError::missing_field("total_tokens_str"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
