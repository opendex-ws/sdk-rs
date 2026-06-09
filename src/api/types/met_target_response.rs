pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MetTargetResponse {
    #[serde(default)]
    pub id: String,
    /// USD price at time target was met (4 dp).
    #[serde(rename = "metPegPriceUsd")]
    #[serde(default)]
    pub met_peg_price_usd: StringEncodedDecimal,
    /// Price in chain peg token at time target was met.
    #[serde(rename = "metPrice")]
    #[serde(default)]
    pub met_price: StringEncodedDecimal,
    #[serde(rename = "metTime")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub met_time: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiple: Option<StringEncodedDecimal>,
    /// Percentage: portion sold. `50.0` = 50%, `100.0` = 100%.
    #[serde(rename = "percentToSell")]
    #[serde(default)]
    pub percent_to_sell: StringEncodedDecimal,
    #[serde(rename = "sellTargetType")]
    pub sell_target_type: PgSellTargetType,
    pub status: SellTargetStatus,
    /// Token amount sold, formatted with token decimals.
    #[serde(rename = "tokenAmountFormatted")]
    #[serde(default)]
    pub token_amount_formatted: StringEncodedDecimal,
    #[serde(rename = "transactionHash")]
    #[serde(default)]
    pub transaction_hash: String,
}

impl MetTargetResponse {
    pub fn builder() -> MetTargetResponseBuilder {
        <MetTargetResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MetTargetResponseBuilder {
    id: Option<String>,
    met_peg_price_usd: Option<StringEncodedDecimal>,
    met_price: Option<StringEncodedDecimal>,
    met_time: Option<DateTime<FixedOffset>>,
    multiple: Option<StringEncodedDecimal>,
    percent_to_sell: Option<StringEncodedDecimal>,
    sell_target_type: Option<PgSellTargetType>,
    status: Option<SellTargetStatus>,
    token_amount_formatted: Option<StringEncodedDecimal>,
    transaction_hash: Option<String>,
}

impl MetTargetResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn met_peg_price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.met_peg_price_usd = Some(value);
        self
    }

    pub fn met_price(mut self, value: StringEncodedDecimal) -> Self {
        self.met_price = Some(value);
        self
    }

    pub fn met_time(mut self, value: DateTime<FixedOffset>) -> Self {
        self.met_time = Some(value);
        self
    }

    pub fn multiple(mut self, value: StringEncodedDecimal) -> Self {
        self.multiple = Some(value);
        self
    }

    pub fn percent_to_sell(mut self, value: StringEncodedDecimal) -> Self {
        self.percent_to_sell = Some(value);
        self
    }

    pub fn sell_target_type(mut self, value: PgSellTargetType) -> Self {
        self.sell_target_type = Some(value);
        self
    }

    pub fn status(mut self, value: SellTargetStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn token_amount_formatted(mut self, value: StringEncodedDecimal) -> Self {
        self.token_amount_formatted = Some(value);
        self
    }

    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MetTargetResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](MetTargetResponseBuilder::id)
    /// - [`met_peg_price_usd`](MetTargetResponseBuilder::met_peg_price_usd)
    /// - [`met_price`](MetTargetResponseBuilder::met_price)
    /// - [`met_time`](MetTargetResponseBuilder::met_time)
    /// - [`percent_to_sell`](MetTargetResponseBuilder::percent_to_sell)
    /// - [`sell_target_type`](MetTargetResponseBuilder::sell_target_type)
    /// - [`status`](MetTargetResponseBuilder::status)
    /// - [`token_amount_formatted`](MetTargetResponseBuilder::token_amount_formatted)
    /// - [`transaction_hash`](MetTargetResponseBuilder::transaction_hash)
    pub fn build(self) -> Result<MetTargetResponse, BuildError> {
        Ok(MetTargetResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            met_peg_price_usd: self
                .met_peg_price_usd
                .ok_or_else(|| BuildError::missing_field("met_peg_price_usd"))?,
            met_price: self
                .met_price
                .ok_or_else(|| BuildError::missing_field("met_price"))?,
            met_time: self
                .met_time
                .ok_or_else(|| BuildError::missing_field("met_time"))?,
            multiple: self.multiple,
            percent_to_sell: self
                .percent_to_sell
                .ok_or_else(|| BuildError::missing_field("percent_to_sell"))?,
            sell_target_type: self
                .sell_target_type
                .ok_or_else(|| BuildError::missing_field("sell_target_type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            token_amount_formatted: self
                .token_amount_formatted
                .ok_or_else(|| BuildError::missing_field("token_amount_formatted"))?,
            transaction_hash: self
                .transaction_hash
                .ok_or_else(|| BuildError::missing_field("transaction_hash"))?,
        })
    }
}
