pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsScannerPartialUpdate {
    #[serde(default)]
    pub activity: WsScannerActivity,
    #[serde(rename = "ageSeconds")]
    #[serde(default)]
    pub age_seconds: i64,
    pub chain: SupportedChainName,
    #[serde(default)]
    pub fdv: String,
    #[serde(default)]
    pub holders: ScannerHolderInfo,
    #[serde(default)]
    pub liquidity: String,
    #[serde(rename = "liquidityChangePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquidity_change_pct: Option<String>,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: String,
    #[serde(rename = "mcapChangePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcap_change_pct: Option<String>,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: String,
    #[serde(default)]
    pub price: String,
}

impl WsScannerPartialUpdate {
    pub fn builder() -> WsScannerPartialUpdateBuilder {
        <WsScannerPartialUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsScannerPartialUpdateBuilder {
    activity: Option<WsScannerActivity>,
    age_seconds: Option<i64>,
    chain: Option<SupportedChainName>,
    fdv: Option<String>,
    holders: Option<ScannerHolderInfo>,
    liquidity: Option<String>,
    liquidity_change_pct: Option<String>,
    market_cap: Option<String>,
    mcap_change_pct: Option<String>,
    pair_address: Option<String>,
    price: Option<String>,
}

impl WsScannerPartialUpdateBuilder {
    pub fn activity(mut self, value: WsScannerActivity) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn fdv(mut self, value: impl Into<String>) -> Self {
        self.fdv = Some(value.into());
        self
    }

    pub fn holders(mut self, value: ScannerHolderInfo) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn liquidity(mut self, value: impl Into<String>) -> Self {
        self.liquidity = Some(value.into());
        self
    }

    pub fn liquidity_change_pct(mut self, value: impl Into<String>) -> Self {
        self.liquidity_change_pct = Some(value.into());
        self
    }

    pub fn market_cap(mut self, value: impl Into<String>) -> Self {
        self.market_cap = Some(value.into());
        self
    }

    pub fn mcap_change_pct(mut self, value: impl Into<String>) -> Self {
        self.mcap_change_pct = Some(value.into());
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn price(mut self, value: impl Into<String>) -> Self {
        self.price = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsScannerPartialUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`activity`](WsScannerPartialUpdateBuilder::activity)
    /// - [`age_seconds`](WsScannerPartialUpdateBuilder::age_seconds)
    /// - [`chain`](WsScannerPartialUpdateBuilder::chain)
    /// - [`fdv`](WsScannerPartialUpdateBuilder::fdv)
    /// - [`holders`](WsScannerPartialUpdateBuilder::holders)
    /// - [`liquidity`](WsScannerPartialUpdateBuilder::liquidity)
    /// - [`market_cap`](WsScannerPartialUpdateBuilder::market_cap)
    /// - [`pair_address`](WsScannerPartialUpdateBuilder::pair_address)
    /// - [`price`](WsScannerPartialUpdateBuilder::price)
    pub fn build(self) -> Result<WsScannerPartialUpdate, BuildError> {
        Ok(WsScannerPartialUpdate {
            activity: self
                .activity
                .ok_or_else(|| BuildError::missing_field("activity"))?,
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            fdv: self.fdv.ok_or_else(|| BuildError::missing_field("fdv"))?,
            holders: self
                .holders
                .ok_or_else(|| BuildError::missing_field("holders"))?,
            liquidity: self
                .liquidity
                .ok_or_else(|| BuildError::missing_field("liquidity"))?,
            liquidity_change_pct: self.liquidity_change_pct,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            mcap_change_pct: self.mcap_change_pct,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
        })
    }
}
