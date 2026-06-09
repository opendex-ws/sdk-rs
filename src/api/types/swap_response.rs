pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SwapResponse {
    #[serde(rename = "amountPeg")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_peg: Option<StringEncodedDecimal>,
    #[serde(rename = "amountUsd")]
    #[serde(default)]
    pub amount_usd: StringEncodedDecimal,
    pub chain: SupportedChainName,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(rename = "enterPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enter_price: Option<StringEncodedDecimal>,
    #[serde(rename = "firstPrice")]
    #[serde(default)]
    pub first_price: StringEncodedDecimal,
    pub origin: SwapOrigin,
    #[serde(rename = "pegUsdRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peg_usd_rate: Option<StringEncodedDecimal>,
    pub status: SwapStatus,
    #[serde(rename = "swapType")]
    pub swap_type: SwapType,
    #[serde(rename = "tokenAmountFormatted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_amount_formatted: Option<StringEncodedDecimal>,
    #[serde(rename = "transactionFeePeg")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_fee_peg: Option<StringEncodedDecimal>,
    #[serde(rename = "transactionHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_hash: Option<String>,
}

impl SwapResponse {
    pub fn builder() -> SwapResponseBuilder {
        <SwapResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SwapResponseBuilder {
    amount_peg: Option<StringEncodedDecimal>,
    amount_usd: Option<StringEncodedDecimal>,
    chain: Option<SupportedChainName>,
    created_at: Option<DateTime<FixedOffset>>,
    enter_price: Option<StringEncodedDecimal>,
    first_price: Option<StringEncodedDecimal>,
    origin: Option<SwapOrigin>,
    peg_usd_rate: Option<StringEncodedDecimal>,
    status: Option<SwapStatus>,
    swap_type: Option<SwapType>,
    token_amount_formatted: Option<StringEncodedDecimal>,
    transaction_fee_peg: Option<StringEncodedDecimal>,
    transaction_hash: Option<String>,
}

impl SwapResponseBuilder {
    pub fn amount_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_peg = Some(value);
        self
    }

    pub fn amount_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_usd = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn enter_price(mut self, value: StringEncodedDecimal) -> Self {
        self.enter_price = Some(value);
        self
    }

    pub fn first_price(mut self, value: StringEncodedDecimal) -> Self {
        self.first_price = Some(value);
        self
    }

    pub fn origin(mut self, value: SwapOrigin) -> Self {
        self.origin = Some(value);
        self
    }

    pub fn peg_usd_rate(mut self, value: StringEncodedDecimal) -> Self {
        self.peg_usd_rate = Some(value);
        self
    }

    pub fn status(mut self, value: SwapStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn swap_type(mut self, value: SwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    pub fn token_amount_formatted(mut self, value: StringEncodedDecimal) -> Self {
        self.token_amount_formatted = Some(value);
        self
    }

    pub fn transaction_fee_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.transaction_fee_peg = Some(value);
        self
    }

    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SwapResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_usd`](SwapResponseBuilder::amount_usd)
    /// - [`chain`](SwapResponseBuilder::chain)
    /// - [`created_at`](SwapResponseBuilder::created_at)
    /// - [`first_price`](SwapResponseBuilder::first_price)
    /// - [`origin`](SwapResponseBuilder::origin)
    /// - [`status`](SwapResponseBuilder::status)
    /// - [`swap_type`](SwapResponseBuilder::swap_type)
    pub fn build(self) -> Result<SwapResponse, BuildError> {
        Ok(SwapResponse {
            amount_peg: self.amount_peg,
            amount_usd: self
                .amount_usd
                .ok_or_else(|| BuildError::missing_field("amount_usd"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            enter_price: self.enter_price,
            first_price: self
                .first_price
                .ok_or_else(|| BuildError::missing_field("first_price"))?,
            origin: self
                .origin
                .ok_or_else(|| BuildError::missing_field("origin"))?,
            peg_usd_rate: self.peg_usd_rate,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            swap_type: self
                .swap_type
                .ok_or_else(|| BuildError::missing_field("swap_type"))?,
            token_amount_formatted: self.token_amount_formatted,
            transaction_fee_peg: self.transaction_fee_peg,
            transaction_hash: self.transaction_hash,
        })
    }
}
