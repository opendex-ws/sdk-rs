pub use crate::prelude::*;

/// The route the router would take now for this size. An estimate from a
/// snapshot of pool state, not a commitment: the executed trade can differ.
/// Token amounts are decimal-adjusted (whole tokens, e.g. `1.5` SOL), not raw
/// base units.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeQuoteResponse {
    /// What the user spends, in whole input-token units (decimal-adjusted, not raw base units), rounded to 12 fractional digits.
    #[serde(rename = "amountIn")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_in: f64,
    /// Exact decimal string for `amountIn`.
    #[serde(rename = "amountInStr")]
    pub amount_in_str: String,
    /// What the user receives before slippage, in whole output-token units (decimal-adjusted, not raw base units), net of the platform fee when the fee comes out of the output. Rounded to 12 fractional digits.
    #[serde(rename = "expectedOut")]
    #[serde(with = "crate::core::number_serializers")]
    pub expected_out: f64,
    /// Exact decimal string for `expectedOut`.
    #[serde(rename = "expectedOutStr")]
    pub expected_out_str: String,
    /// The token the user spends.
    #[serde(rename = "inputToken")]
    pub input_token: String,
    /// The route's legs in execution order.
    pub legs: Vec<TradeQuoteLeg>,
    /// `expectedOut` less `slippagePct`, in whole output-token units. Absent when no `slippagePct` was given.
    #[serde(rename = "minAmountOut")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_amount_out: Option<f64>,
    /// Exact decimal string for `minAmountOut`. Absent when no `slippagePct` was given.
    #[serde(rename = "minAmountOutStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount_out_str: Option<String>,
    /// The token the user receives.
    #[serde(rename = "outputToken")]
    pub output_token: String,
    /// The pool of the quoted token that the route trades.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// The platform fee. When the input is the native token it is paid on top
    /// of `amountIn`.
    #[serde(rename = "platformFee")]
    pub platform_fee: TradeQuoteResponsePlatformFee,
    /// Price impact of the route against the pools' spot prices, in percentage points (`0.45` means 0.45%), rounded to 2 fractional digits. Pool fees are not included.
    #[serde(rename = "priceImpactPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_impact_pct: f64,
    pub side: TradeQuoteResponseSide,
}

impl TradeQuoteResponse {
    pub fn builder() -> TradeQuoteResponseBuilder {
        <TradeQuoteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeQuoteResponseBuilder {
    amount_in: Option<f64>,
    amount_in_str: Option<String>,
    expected_out: Option<f64>,
    expected_out_str: Option<String>,
    input_token: Option<String>,
    legs: Option<Vec<TradeQuoteLeg>>,
    min_amount_out: Option<f64>,
    min_amount_out_str: Option<String>,
    output_token: Option<String>,
    pair_address: Option<String>,
    platform_fee: Option<TradeQuoteResponsePlatformFee>,
    price_impact_pct: Option<f64>,
    side: Option<TradeQuoteResponseSide>,
}

impl TradeQuoteResponseBuilder {
    pub fn amount_in(mut self, value: f64) -> Self {
        self.amount_in = Some(value);
        self
    }

    pub fn amount_in_str(mut self, value: impl Into<String>) -> Self {
        self.amount_in_str = Some(value.into());
        self
    }

    pub fn expected_out(mut self, value: f64) -> Self {
        self.expected_out = Some(value);
        self
    }

    pub fn expected_out_str(mut self, value: impl Into<String>) -> Self {
        self.expected_out_str = Some(value.into());
        self
    }

    pub fn input_token(mut self, value: impl Into<String>) -> Self {
        self.input_token = Some(value.into());
        self
    }

    pub fn legs(mut self, value: Vec<TradeQuoteLeg>) -> Self {
        self.legs = Some(value);
        self
    }

    pub fn min_amount_out(mut self, value: f64) -> Self {
        self.min_amount_out = Some(value);
        self
    }

    pub fn min_amount_out_str(mut self, value: impl Into<String>) -> Self {
        self.min_amount_out_str = Some(value.into());
        self
    }

    pub fn output_token(mut self, value: impl Into<String>) -> Self {
        self.output_token = Some(value.into());
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn platform_fee(mut self, value: TradeQuoteResponsePlatformFee) -> Self {
        self.platform_fee = Some(value);
        self
    }

    pub fn price_impact_pct(mut self, value: f64) -> Self {
        self.price_impact_pct = Some(value);
        self
    }

    pub fn side(mut self, value: TradeQuoteResponseSide) -> Self {
        self.side = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeQuoteResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_in`](TradeQuoteResponseBuilder::amount_in)
    /// - [`amount_in_str`](TradeQuoteResponseBuilder::amount_in_str)
    /// - [`expected_out`](TradeQuoteResponseBuilder::expected_out)
    /// - [`expected_out_str`](TradeQuoteResponseBuilder::expected_out_str)
    /// - [`input_token`](TradeQuoteResponseBuilder::input_token)
    /// - [`legs`](TradeQuoteResponseBuilder::legs)
    /// - [`output_token`](TradeQuoteResponseBuilder::output_token)
    /// - [`pair_address`](TradeQuoteResponseBuilder::pair_address)
    /// - [`platform_fee`](TradeQuoteResponseBuilder::platform_fee)
    /// - [`price_impact_pct`](TradeQuoteResponseBuilder::price_impact_pct)
    /// - [`side`](TradeQuoteResponseBuilder::side)
    pub fn build(self) -> Result<TradeQuoteResponse, BuildError> {
        Ok(TradeQuoteResponse {
            amount_in: self
                .amount_in
                .ok_or_else(|| BuildError::missing_field("amount_in"))?,
            amount_in_str: self
                .amount_in_str
                .ok_or_else(|| BuildError::missing_field("amount_in_str"))?,
            expected_out: self
                .expected_out
                .ok_or_else(|| BuildError::missing_field("expected_out"))?,
            expected_out_str: self
                .expected_out_str
                .ok_or_else(|| BuildError::missing_field("expected_out_str"))?,
            input_token: self
                .input_token
                .ok_or_else(|| BuildError::missing_field("input_token"))?,
            legs: self.legs.ok_or_else(|| BuildError::missing_field("legs"))?,
            min_amount_out: self.min_amount_out,
            min_amount_out_str: self.min_amount_out_str,
            output_token: self
                .output_token
                .ok_or_else(|| BuildError::missing_field("output_token"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            platform_fee: self
                .platform_fee
                .ok_or_else(|| BuildError::missing_field("platform_fee"))?,
            price_impact_pct: self
                .price_impact_pct
                .ok_or_else(|| BuildError::missing_field("price_impact_pct"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
        })
    }
}
