pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenSwap {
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
    #[serde(rename = "gasFeeUsd")]
    #[serde(default)]
    pub gas_fee_usd: StringEncodedDecimal,
    #[serde(rename = "mevFeeUsd")]
    #[serde(default)]
    pub mev_fee_usd: StringEncodedDecimal,
    #[serde(rename = "platformFeeUsd")]
    #[serde(default)]
    pub platform_fee_usd: StringEncodedDecimal,
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: StringEncodedDecimal,
    #[serde(rename = "swapType")]
    pub swap_type: SwapType,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub timestamp: DateTime<FixedOffset>,
    #[serde(rename = "transactionHash")]
    #[serde(default)]
    pub transaction_hash: String,
}

impl TokenSwap {
    pub fn builder() -> TokenSwapBuilder {
        <TokenSwapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapBuilder {
    amount_received: Option<StringEncodedDecimal>,
    amount_spent: Option<StringEncodedDecimal>,
    amount_usd: Option<StringEncodedDecimal>,
    cashback_usd: Option<StringEncodedDecimal>,
    creator_fee_usd: Option<StringEncodedDecimal>,
    gas_fee_usd: Option<StringEncodedDecimal>,
    mev_fee_usd: Option<StringEncodedDecimal>,
    platform_fee_usd: Option<StringEncodedDecimal>,
    price_usd: Option<StringEncodedDecimal>,
    swap_type: Option<SwapType>,
    timestamp: Option<DateTime<FixedOffset>>,
    transaction_hash: Option<String>,
}

impl TokenSwapBuilder {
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

    pub fn gas_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.gas_fee_usd = Some(value);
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

    pub fn swap_type(mut self, value: SwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    pub fn timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenSwap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_received`](TokenSwapBuilder::amount_received)
    /// - [`amount_spent`](TokenSwapBuilder::amount_spent)
    /// - [`amount_usd`](TokenSwapBuilder::amount_usd)
    /// - [`cashback_usd`](TokenSwapBuilder::cashback_usd)
    /// - [`creator_fee_usd`](TokenSwapBuilder::creator_fee_usd)
    /// - [`gas_fee_usd`](TokenSwapBuilder::gas_fee_usd)
    /// - [`mev_fee_usd`](TokenSwapBuilder::mev_fee_usd)
    /// - [`platform_fee_usd`](TokenSwapBuilder::platform_fee_usd)
    /// - [`price_usd`](TokenSwapBuilder::price_usd)
    /// - [`swap_type`](TokenSwapBuilder::swap_type)
    /// - [`timestamp`](TokenSwapBuilder::timestamp)
    /// - [`transaction_hash`](TokenSwapBuilder::transaction_hash)
    pub fn build(self) -> Result<TokenSwap, BuildError> {
        Ok(TokenSwap {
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
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            mev_fee_usd: self
                .mev_fee_usd
                .ok_or_else(|| BuildError::missing_field("mev_fee_usd"))?,
            platform_fee_usd: self
                .platform_fee_usd
                .ok_or_else(|| BuildError::missing_field("platform_fee_usd"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            swap_type: self
                .swap_type
                .ok_or_else(|| BuildError::missing_field("swap_type"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            transaction_hash: self
                .transaction_hash
                .ok_or_else(|| BuildError::missing_field("transaction_hash"))?,
        })
    }
}
