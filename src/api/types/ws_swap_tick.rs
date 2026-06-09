pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSwapTick {
    #[serde(rename = "amountBase")]
    #[serde(default)]
    pub amount_base: String,
    #[serde(rename = "amountUsd")]
    #[serde(default)]
    pub amount_usd: String,
    #[serde(rename = "cashbackUsd")]
    #[serde(default)]
    pub cashback_usd: String,
    pub chain: SupportedChainName,
    #[serde(rename = "creatorFeeUsd")]
    #[serde(default)]
    pub creator_fee_usd: String,
    #[serde(rename = "gasFeeUsd")]
    #[serde(default)]
    pub gas_fee_usd: String,
    #[serde(rename = "isOutlier")]
    #[serde(default)]
    pub is_outlier: bool,
    #[serde(default)]
    pub maker: String,
    #[serde(rename = "mevFeeUsd")]
    #[serde(default)]
    pub mev_fee_usd: String,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: String,
    #[serde(rename = "platformFeeUsd")]
    #[serde(default)]
    pub platform_fee_usd: String,
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: String,
    #[serde(default)]
    pub router: String,
    #[serde(default)]
    pub timestamp: i64,
    #[serde(rename = "tokenAmount")]
    #[serde(default)]
    pub token_amount: String,
    #[serde(rename = "txHash")]
    #[serde(default)]
    pub tx_hash: String,
    pub r#type: SwapType,
}

impl WsSwapTick {
    pub fn builder() -> WsSwapTickBuilder {
        <WsSwapTickBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSwapTickBuilder {
    amount_base: Option<String>,
    amount_usd: Option<String>,
    cashback_usd: Option<String>,
    chain: Option<SupportedChainName>,
    creator_fee_usd: Option<String>,
    gas_fee_usd: Option<String>,
    is_outlier: Option<bool>,
    maker: Option<String>,
    mev_fee_usd: Option<String>,
    pair_address: Option<String>,
    platform_fee_usd: Option<String>,
    price_usd: Option<String>,
    router: Option<String>,
    timestamp: Option<i64>,
    token_amount: Option<String>,
    tx_hash: Option<String>,
    r#type: Option<SwapType>,
}

impl WsSwapTickBuilder {
    pub fn amount_base(mut self, value: impl Into<String>) -> Self {
        self.amount_base = Some(value.into());
        self
    }

    pub fn amount_usd(mut self, value: impl Into<String>) -> Self {
        self.amount_usd = Some(value.into());
        self
    }

    pub fn cashback_usd(mut self, value: impl Into<String>) -> Self {
        self.cashback_usd = Some(value.into());
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn creator_fee_usd(mut self, value: impl Into<String>) -> Self {
        self.creator_fee_usd = Some(value.into());
        self
    }

    pub fn gas_fee_usd(mut self, value: impl Into<String>) -> Self {
        self.gas_fee_usd = Some(value.into());
        self
    }

    pub fn is_outlier(mut self, value: bool) -> Self {
        self.is_outlier = Some(value);
        self
    }

    pub fn maker(mut self, value: impl Into<String>) -> Self {
        self.maker = Some(value.into());
        self
    }

    pub fn mev_fee_usd(mut self, value: impl Into<String>) -> Self {
        self.mev_fee_usd = Some(value.into());
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn platform_fee_usd(mut self, value: impl Into<String>) -> Self {
        self.platform_fee_usd = Some(value.into());
        self
    }

    pub fn price_usd(mut self, value: impl Into<String>) -> Self {
        self.price_usd = Some(value.into());
        self
    }

    pub fn router(mut self, value: impl Into<String>) -> Self {
        self.router = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn token_amount(mut self, value: impl Into<String>) -> Self {
        self.token_amount = Some(value.into());
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: SwapType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSwapTick`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_base`](WsSwapTickBuilder::amount_base)
    /// - [`amount_usd`](WsSwapTickBuilder::amount_usd)
    /// - [`cashback_usd`](WsSwapTickBuilder::cashback_usd)
    /// - [`chain`](WsSwapTickBuilder::chain)
    /// - [`creator_fee_usd`](WsSwapTickBuilder::creator_fee_usd)
    /// - [`gas_fee_usd`](WsSwapTickBuilder::gas_fee_usd)
    /// - [`is_outlier`](WsSwapTickBuilder::is_outlier)
    /// - [`maker`](WsSwapTickBuilder::maker)
    /// - [`mev_fee_usd`](WsSwapTickBuilder::mev_fee_usd)
    /// - [`pair_address`](WsSwapTickBuilder::pair_address)
    /// - [`platform_fee_usd`](WsSwapTickBuilder::platform_fee_usd)
    /// - [`price_usd`](WsSwapTickBuilder::price_usd)
    /// - [`router`](WsSwapTickBuilder::router)
    /// - [`timestamp`](WsSwapTickBuilder::timestamp)
    /// - [`token_amount`](WsSwapTickBuilder::token_amount)
    /// - [`tx_hash`](WsSwapTickBuilder::tx_hash)
    /// - [`r#type`](WsSwapTickBuilder::r#type)
    pub fn build(self) -> Result<WsSwapTick, BuildError> {
        Ok(WsSwapTick {
            amount_base: self
                .amount_base
                .ok_or_else(|| BuildError::missing_field("amount_base"))?,
            amount_usd: self
                .amount_usd
                .ok_or_else(|| BuildError::missing_field("amount_usd"))?,
            cashback_usd: self
                .cashback_usd
                .ok_or_else(|| BuildError::missing_field("cashback_usd"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            creator_fee_usd: self
                .creator_fee_usd
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            is_outlier: self
                .is_outlier
                .ok_or_else(|| BuildError::missing_field("is_outlier"))?,
            maker: self
                .maker
                .ok_or_else(|| BuildError::missing_field("maker"))?,
            mev_fee_usd: self
                .mev_fee_usd
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            platform_fee_usd: self
                .platform_fee_usd
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            router: self
                .router
                .ok_or_else(|| BuildError::missing_field("router"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            token_amount: self
                .token_amount
                .ok_or_else(|| BuildError::missing_field("token_amount"))?,
            tx_hash: self
                .tx_hash
                .ok_or_else(|| BuildError::missing_field("tx_hash"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
