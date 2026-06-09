pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeItem {
    #[serde(rename = "ageSeconds")]
    #[serde(default)]
    pub age_seconds: i64,
    #[serde(rename = "amountBase")]
    #[serde(default)]
    pub amount_base: StringEncodedDecimal,
    #[serde(rename = "amountUsd")]
    #[serde(default)]
    pub amount_usd: StringEncodedDecimal,
    #[serde(rename = "botProgram")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_program: Option<String>,
    #[serde(rename = "cashbackUsd")]
    #[serde(default)]
    pub cashback_usd: StringEncodedDecimal,
    #[serde(rename = "creatorFeeUsd")]
    #[serde(default)]
    pub creator_fee_usd: StringEncodedDecimal,
    #[serde(rename = "gasFeeUsd")]
    #[serde(default)]
    pub gas_fee_usd: StringEncodedDecimal,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub maker: String,
    #[serde(rename = "mevFeeUsd")]
    #[serde(default)]
    pub mev_fee_usd: StringEncodedDecimal,
    #[serde(rename = "platformFeeUsd")]
    #[serde(default)]
    pub platform_fee_usd: StringEncodedDecimal,
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: StringEncodedDecimal,
    #[serde(default)]
    pub router: String,
    #[serde(default)]
    pub timestamp: i64,
    #[serde(rename = "tokenAmount")]
    #[serde(default)]
    pub token_amount: StringEncodedDecimal,
    #[serde(rename = "txHash")]
    #[serde(default)]
    pub tx_hash: String,
    pub r#type: SwapType,
}

impl TradeItem {
    pub fn builder() -> TradeItemBuilder {
        <TradeItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeItemBuilder {
    age_seconds: Option<i64>,
    amount_base: Option<StringEncodedDecimal>,
    amount_usd: Option<StringEncodedDecimal>,
    bot_program: Option<String>,
    cashback_usd: Option<StringEncodedDecimal>,
    creator_fee_usd: Option<StringEncodedDecimal>,
    gas_fee_usd: Option<StringEncodedDecimal>,
    id: Option<String>,
    maker: Option<String>,
    mev_fee_usd: Option<StringEncodedDecimal>,
    platform_fee_usd: Option<StringEncodedDecimal>,
    price_usd: Option<StringEncodedDecimal>,
    router: Option<String>,
    timestamp: Option<i64>,
    token_amount: Option<StringEncodedDecimal>,
    tx_hash: Option<String>,
    r#type: Option<SwapType>,
}

impl TradeItemBuilder {
    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn amount_base(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_base = Some(value);
        self
    }

    pub fn amount_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_usd = Some(value);
        self
    }

    pub fn bot_program(mut self, value: impl Into<String>) -> Self {
        self.bot_program = Some(value.into());
        self
    }

    pub fn cashback_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.cashback_usd = Some(value);
        self
    }

    pub fn creator_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.creator_fee_usd = Some(value);
        self
    }

    pub fn gas_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.gas_fee_usd = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn maker(mut self, value: impl Into<String>) -> Self {
        self.maker = Some(value.into());
        self
    }

    pub fn mev_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.mev_fee_usd = Some(value);
        self
    }

    pub fn platform_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.platform_fee_usd = Some(value);
        self
    }

    pub fn price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.price_usd = Some(value);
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

    pub fn token_amount(mut self, value: StringEncodedDecimal) -> Self {
        self.token_amount = Some(value);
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

    /// Consumes the builder and constructs a [`TradeItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age_seconds`](TradeItemBuilder::age_seconds)
    /// - [`amount_base`](TradeItemBuilder::amount_base)
    /// - [`amount_usd`](TradeItemBuilder::amount_usd)
    /// - [`cashback_usd`](TradeItemBuilder::cashback_usd)
    /// - [`creator_fee_usd`](TradeItemBuilder::creator_fee_usd)
    /// - [`gas_fee_usd`](TradeItemBuilder::gas_fee_usd)
    /// - [`id`](TradeItemBuilder::id)
    /// - [`maker`](TradeItemBuilder::maker)
    /// - [`mev_fee_usd`](TradeItemBuilder::mev_fee_usd)
    /// - [`platform_fee_usd`](TradeItemBuilder::platform_fee_usd)
    /// - [`price_usd`](TradeItemBuilder::price_usd)
    /// - [`router`](TradeItemBuilder::router)
    /// - [`timestamp`](TradeItemBuilder::timestamp)
    /// - [`token_amount`](TradeItemBuilder::token_amount)
    /// - [`tx_hash`](TradeItemBuilder::tx_hash)
    /// - [`r#type`](TradeItemBuilder::r#type)
    pub fn build(self) -> Result<TradeItem, BuildError> {
        Ok(TradeItem {
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            amount_base: self
                .amount_base
                .ok_or_else(|| BuildError::missing_field("amount_base"))?,
            amount_usd: self
                .amount_usd
                .ok_or_else(|| BuildError::missing_field("amount_usd"))?,
            bot_program: self.bot_program,
            cashback_usd: self
                .cashback_usd
                .ok_or_else(|| BuildError::missing_field("cashback_usd"))?,
            creator_fee_usd: self
                .creator_fee_usd
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            maker: self
                .maker
                .ok_or_else(|| BuildError::missing_field("maker"))?,
            mev_fee_usd: self
                .mev_fee_usd
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd"))?,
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
