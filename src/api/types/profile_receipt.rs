pub use crate::prelude::*;

/// One thesis checked against the author's own swaps on that token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProfileReceipt {
    /// The author bought this token at least once (in the 30 day window).
    pub bought: bool,
    /// The author's first buy came before the post.
    #[serde(rename = "boughtBeforePost")]
    pub bought_before_post: bool,
    /// Share of supply held by bundler wallets. Absent when unknown.
    ///
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "bundlerPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub bundler_percent: Option<f64>,
    /// Sign of a token position's realized PnL.
    pub outcome: ProfileReceiptOutcome,
    /// Realized PnL over cost on this token, rounded to whole percent.
    ///
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "pnlPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub pnl_percent: Option<f64>,
    /// Market cap the token had when the thesis was posted. Absent on rows
    /// stored before the platform recorded it.
    ///
    /// rounded plain number token for this decimal field.
    #[serde(rename = "postedAtMarketCapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub posted_at_market_cap_usd: Option<f64>,
    /// Market cap the token had when the thesis was posted. Absent on rows
    /// stored before the platform recorded it.
    ///
    /// Exact unrounded plain decimal string for this decimal field.
    #[serde(rename = "postedAtMarketCapUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_at_market_cap_usd_str: Option<String>,
    /// Day the thesis was posted, `YYYY-MM-DD` in UTC. Day granularity only.
    #[serde(rename = "postedOn")]
    pub posted_on: String,
    /// When the author first sold after posting. `NEVER` when still holding or
    /// never bought.
    #[serde(rename = "soldAfterPost")]
    pub sold_after_post: ProfileReceiptSoldAfterPost,
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    #[serde(rename = "tokenSymbol")]
    pub token_symbol: String,
    /// What the receipt says about this thesis. `STAGED_HOLD` is a never-sold bag
    /// on a bundled coin (`bundlerPercent >= 40`, buy volume at least $100).
    /// Missing bundler data is never staged.
    pub verdict: ProfileReceiptVerdict,
}

impl ProfileReceipt {
    pub fn builder() -> ProfileReceiptBuilder {
        <ProfileReceiptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileReceiptBuilder {
    bought: Option<bool>,
    bought_before_post: Option<bool>,
    bundler_percent: Option<f64>,
    outcome: Option<ProfileReceiptOutcome>,
    pnl_percent: Option<f64>,
    posted_at_market_cap_usd: Option<f64>,
    posted_at_market_cap_usd_str: Option<String>,
    posted_on: Option<String>,
    sold_after_post: Option<ProfileReceiptSoldAfterPost>,
    token_address: Option<String>,
    token_symbol: Option<String>,
    verdict: Option<ProfileReceiptVerdict>,
}

impl ProfileReceiptBuilder {
    pub fn bought(mut self, value: bool) -> Self {
        self.bought = Some(value);
        self
    }

    pub fn bought_before_post(mut self, value: bool) -> Self {
        self.bought_before_post = Some(value);
        self
    }

    pub fn bundler_percent(mut self, value: f64) -> Self {
        self.bundler_percent = Some(value);
        self
    }

    pub fn outcome(mut self, value: ProfileReceiptOutcome) -> Self {
        self.outcome = Some(value);
        self
    }

    pub fn pnl_percent(mut self, value: f64) -> Self {
        self.pnl_percent = Some(value);
        self
    }

    pub fn posted_at_market_cap_usd(mut self, value: f64) -> Self {
        self.posted_at_market_cap_usd = Some(value);
        self
    }

    pub fn posted_at_market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.posted_at_market_cap_usd_str = Some(value.into());
        self
    }

    pub fn posted_on(mut self, value: impl Into<String>) -> Self {
        self.posted_on = Some(value.into());
        self
    }

    pub fn sold_after_post(mut self, value: ProfileReceiptSoldAfterPost) -> Self {
        self.sold_after_post = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    pub fn verdict(mut self, value: ProfileReceiptVerdict) -> Self {
        self.verdict = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileReceipt`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bought`](ProfileReceiptBuilder::bought)
    /// - [`bought_before_post`](ProfileReceiptBuilder::bought_before_post)
    /// - [`outcome`](ProfileReceiptBuilder::outcome)
    /// - [`posted_on`](ProfileReceiptBuilder::posted_on)
    /// - [`sold_after_post`](ProfileReceiptBuilder::sold_after_post)
    /// - [`token_address`](ProfileReceiptBuilder::token_address)
    /// - [`token_symbol`](ProfileReceiptBuilder::token_symbol)
    /// - [`verdict`](ProfileReceiptBuilder::verdict)
    pub fn build(self) -> Result<ProfileReceipt, BuildError> {
        Ok(ProfileReceipt {
            bought: self
                .bought
                .ok_or_else(|| BuildError::missing_field("bought"))?,
            bought_before_post: self
                .bought_before_post
                .ok_or_else(|| BuildError::missing_field("bought_before_post"))?,
            bundler_percent: self.bundler_percent,
            outcome: self
                .outcome
                .ok_or_else(|| BuildError::missing_field("outcome"))?,
            pnl_percent: self.pnl_percent,
            posted_at_market_cap_usd: self.posted_at_market_cap_usd,
            posted_at_market_cap_usd_str: self.posted_at_market_cap_usd_str,
            posted_on: self
                .posted_on
                .ok_or_else(|| BuildError::missing_field("posted_on"))?,
            sold_after_post: self
                .sold_after_post
                .ok_or_else(|| BuildError::missing_field("sold_after_post"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
            verdict: self
                .verdict
                .ok_or_else(|| BuildError::missing_field("verdict"))?,
        })
    }
}
