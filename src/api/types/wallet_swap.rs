pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletSwap {
    #[serde(rename = "amountReceived")]
    #[serde(default)]
    pub amount_received: StringEncodedDecimal,
    #[serde(rename = "amountSpent")]
    #[serde(default)]
    pub amount_spent: StringEncodedDecimal,
    #[serde(rename = "amountUsd")]
    #[serde(default)]
    pub amount_usd: StringEncodedDecimal,
    #[serde(rename = "cashbackUsd")]
    #[serde(default)]
    pub cashback_usd: StringEncodedDecimal,
    #[serde(rename = "creatorFeeUsd")]
    #[serde(default)]
    pub creator_fee_usd: StringEncodedDecimal,
    #[serde(rename = "currentPrice")]
    #[serde(default)]
    pub current_price: StringEncodedDecimal,
    #[serde(rename = "gasFeeUsd")]
    #[serde(default)]
    pub gas_fee_usd: StringEncodedDecimal,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: StringEncodedDecimal,
    #[serde(rename = "mevFeeUsd")]
    #[serde(default)]
    pub mev_fee_usd: StringEncodedDecimal,
    #[serde(rename = "platformFeeUsd")]
    #[serde(default)]
    pub platform_fee_usd: StringEncodedDecimal,
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: StringEncodedDecimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profit: Option<StringEncodedDecimal>,
    #[serde(rename = "swapType")]
    pub swap_type: SwapType,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub timestamp: DateTime<FixedOffset>,
    #[serde(default)]
    pub token: String,
    #[serde(rename = "tokenName")]
    #[serde(default)]
    pub token_name: String,
    #[serde(rename = "tokenSymbol")]
    #[serde(default)]
    pub token_symbol: String,
    #[serde(rename = "transactionHash")]
    #[serde(default)]
    pub transaction_hash: String,
}

impl WalletSwap {
    pub fn builder() -> WalletSwapBuilder {
        <WalletSwapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletSwapBuilder {
    amount_received: Option<StringEncodedDecimal>,
    amount_spent: Option<StringEncodedDecimal>,
    amount_usd: Option<StringEncodedDecimal>,
    cashback_usd: Option<StringEncodedDecimal>,
    creator_fee_usd: Option<StringEncodedDecimal>,
    current_price: Option<StringEncodedDecimal>,
    gas_fee_usd: Option<StringEncodedDecimal>,
    market_cap: Option<StringEncodedDecimal>,
    mev_fee_usd: Option<StringEncodedDecimal>,
    platform_fee_usd: Option<StringEncodedDecimal>,
    price_usd: Option<StringEncodedDecimal>,
    profit: Option<StringEncodedDecimal>,
    swap_type: Option<SwapType>,
    timestamp: Option<DateTime<FixedOffset>>,
    token: Option<String>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    transaction_hash: Option<String>,
}

impl WalletSwapBuilder {
    pub fn amount_received(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_received = Some(value);
        self
    }

    pub fn amount_spent(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_spent = Some(value);
        self
    }

    pub fn amount_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_usd = Some(value);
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

    pub fn current_price(mut self, value: StringEncodedDecimal) -> Self {
        self.current_price = Some(value);
        self
    }

    pub fn gas_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.gas_fee_usd = Some(value);
        self
    }

    pub fn market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.market_cap = Some(value);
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

    pub fn profit(mut self, value: StringEncodedDecimal) -> Self {
        self.profit = Some(value);
        self
    }

    pub fn swap_type(mut self, value: SwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    pub fn timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn token_name(mut self, value: impl Into<String>) -> Self {
        self.token_name = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletSwap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_received`](WalletSwapBuilder::amount_received)
    /// - [`amount_spent`](WalletSwapBuilder::amount_spent)
    /// - [`amount_usd`](WalletSwapBuilder::amount_usd)
    /// - [`cashback_usd`](WalletSwapBuilder::cashback_usd)
    /// - [`creator_fee_usd`](WalletSwapBuilder::creator_fee_usd)
    /// - [`current_price`](WalletSwapBuilder::current_price)
    /// - [`gas_fee_usd`](WalletSwapBuilder::gas_fee_usd)
    /// - [`market_cap`](WalletSwapBuilder::market_cap)
    /// - [`mev_fee_usd`](WalletSwapBuilder::mev_fee_usd)
    /// - [`platform_fee_usd`](WalletSwapBuilder::platform_fee_usd)
    /// - [`price_usd`](WalletSwapBuilder::price_usd)
    /// - [`swap_type`](WalletSwapBuilder::swap_type)
    /// - [`timestamp`](WalletSwapBuilder::timestamp)
    /// - [`token`](WalletSwapBuilder::token)
    /// - [`token_name`](WalletSwapBuilder::token_name)
    /// - [`token_symbol`](WalletSwapBuilder::token_symbol)
    /// - [`transaction_hash`](WalletSwapBuilder::transaction_hash)
    pub fn build(self) -> Result<WalletSwap, BuildError> {
        Ok(WalletSwap {
            amount_received: self
                .amount_received
                .ok_or_else(|| BuildError::missing_field("amount_received"))?,
            amount_spent: self
                .amount_spent
                .ok_or_else(|| BuildError::missing_field("amount_spent"))?,
            amount_usd: self
                .amount_usd
                .ok_or_else(|| BuildError::missing_field("amount_usd"))?,
            cashback_usd: self
                .cashback_usd
                .ok_or_else(|| BuildError::missing_field("cashback_usd"))?,
            creator_fee_usd: self
                .creator_fee_usd
                .ok_or_else(|| BuildError::missing_field("creator_fee_usd"))?,
            current_price: self
                .current_price
                .ok_or_else(|| BuildError::missing_field("current_price"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            mev_fee_usd: self
                .mev_fee_usd
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd"))?,
            platform_fee_usd: self
                .platform_fee_usd
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            profit: self.profit,
            swap_type: self
                .swap_type
                .ok_or_else(|| BuildError::missing_field("swap_type"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            token_name: self
                .token_name
                .ok_or_else(|| BuildError::missing_field("token_name"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
            transaction_hash: self
                .transaction_hash
                .ok_or_else(|| BuildError::missing_field("transaction_hash"))?,
        })
    }
}
