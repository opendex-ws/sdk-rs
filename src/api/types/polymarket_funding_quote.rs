pub use crate::prelude::*;

/// A funding quote. It creates a funding operation; follow it with
/// `GET /v2/venue/funding/operations/{id}` or the funding status push.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PolymarketFundingQuote {
    /// Relay address that receives the payment.
    #[serde(rename = "depositAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_address: Option<String>,
    /// Same as `sourceAmountAtomic`.
    #[serde(rename = "destinationAmountAtomic")]
    pub destination_amount_atomic: String,
    /// Expected pUSD credit, atomic units.
    #[serde(rename = "expectedCreditAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_credit_atomic: Option<String>,
    /// Quote expiry, Unix seconds.
    #[serde(rename = "expiresAt")]
    pub expires_at: i64,
    pub fees: Vec<PolymarketFundingFee>,
    /// Largest total spend including fees, atomic units of the source asset.
    #[serde(rename = "maximumSpendAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_spend_atomic: Option<String>,
    /// Smallest pUSD credit that Relay guarantees, atomic units.
    #[serde(rename = "minimumCreditAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_credit_atomic: Option<String>,
    #[serde(rename = "operationId")]
    pub operation_id: String,
    /// Relay quote as sent.
    pub quote: HashMap<String, serde_json::Value>,
    #[serde(rename = "sourceAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_address: Option<String>,
    /// Amount sent, atomic units of the source asset.
    #[serde(rename = "sourceAmountAtomic")]
    pub source_amount_atomic: String,
}

impl PolymarketFundingQuote {
    pub fn builder() -> PolymarketFundingQuoteBuilder {
        <PolymarketFundingQuoteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketFundingQuoteBuilder {
    deposit_address: Option<String>,
    destination_amount_atomic: Option<String>,
    expected_credit_atomic: Option<String>,
    expires_at: Option<i64>,
    fees: Option<Vec<PolymarketFundingFee>>,
    maximum_spend_atomic: Option<String>,
    minimum_credit_atomic: Option<String>,
    operation_id: Option<String>,
    quote: Option<HashMap<String, serde_json::Value>>,
    source_address: Option<String>,
    source_amount_atomic: Option<String>,
}

impl PolymarketFundingQuoteBuilder {
    pub fn deposit_address(mut self, value: impl Into<String>) -> Self {
        self.deposit_address = Some(value.into());
        self
    }

    pub fn destination_amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.destination_amount_atomic = Some(value.into());
        self
    }

    pub fn expected_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.expected_credit_atomic = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: i64) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn fees(mut self, value: Vec<PolymarketFundingFee>) -> Self {
        self.fees = Some(value);
        self
    }

    pub fn maximum_spend_atomic(mut self, value: impl Into<String>) -> Self {
        self.maximum_spend_atomic = Some(value.into());
        self
    }

    pub fn minimum_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.minimum_credit_atomic = Some(value.into());
        self
    }

    pub fn operation_id(mut self, value: impl Into<String>) -> Self {
        self.operation_id = Some(value.into());
        self
    }

    pub fn quote(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.quote = Some(value);
        self
    }

    pub fn source_address(mut self, value: impl Into<String>) -> Self {
        self.source_address = Some(value.into());
        self
    }

    pub fn source_amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.source_amount_atomic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketFundingQuote`].
    /// This method will fail if any of the following fields are not set:
    /// - [`destination_amount_atomic`](PolymarketFundingQuoteBuilder::destination_amount_atomic)
    /// - [`expires_at`](PolymarketFundingQuoteBuilder::expires_at)
    /// - [`fees`](PolymarketFundingQuoteBuilder::fees)
    /// - [`operation_id`](PolymarketFundingQuoteBuilder::operation_id)
    /// - [`quote`](PolymarketFundingQuoteBuilder::quote)
    /// - [`source_amount_atomic`](PolymarketFundingQuoteBuilder::source_amount_atomic)
    pub fn build(self) -> Result<PolymarketFundingQuote, BuildError> {
        Ok(PolymarketFundingQuote {
            deposit_address: self.deposit_address,
            destination_amount_atomic: self
                .destination_amount_atomic
                .ok_or_else(|| BuildError::missing_field("destination_amount_atomic"))?,
            expected_credit_atomic: self.expected_credit_atomic,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            maximum_spend_atomic: self.maximum_spend_atomic,
            minimum_credit_atomic: self.minimum_credit_atomic,
            operation_id: self
                .operation_id
                .ok_or_else(|| BuildError::missing_field("operation_id"))?,
            quote: self
                .quote
                .ok_or_else(|| BuildError::missing_field("quote"))?,
            source_address: self.source_address,
            source_amount_atomic: self
                .source_amount_atomic
                .ok_or_else(|| BuildError::missing_field("source_amount_atomic"))?,
        })
    }
}
