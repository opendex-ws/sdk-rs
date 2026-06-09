pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SellTargetResponse {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiple: Option<StringEncodedDecimal>,
    /// Percentage: `50.0` = 50%, `100.0` = 100%.
    #[serde(rename = "percentToSell")]
    #[serde(default)]
    pub percent_to_sell: StringEncodedDecimal,
    #[serde(rename = "sellAtMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_at_marketcap: Option<StringEncodedDecimal>,
    #[serde(rename = "sellAtPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_at_percent: Option<StringEncodedDecimal>,
    #[serde(rename = "sellAtUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_at_usd: Option<StringEncodedDecimal>,
    #[serde(rename = "sellTargetType")]
    pub sell_target_type: PgSellTargetType,
    pub status: SellTargetStatus,
}

impl SellTargetResponse {
    pub fn builder() -> SellTargetResponseBuilder {
        <SellTargetResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellTargetResponseBuilder {
    id: Option<String>,
    multiple: Option<StringEncodedDecimal>,
    percent_to_sell: Option<StringEncodedDecimal>,
    sell_at_marketcap: Option<StringEncodedDecimal>,
    sell_at_percent: Option<StringEncodedDecimal>,
    sell_at_usd: Option<StringEncodedDecimal>,
    sell_target_type: Option<PgSellTargetType>,
    status: Option<SellTargetStatus>,
}

impl SellTargetResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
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

    pub fn sell_at_marketcap(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_at_marketcap = Some(value);
        self
    }

    pub fn sell_at_percent(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_at_percent = Some(value);
        self
    }

    pub fn sell_at_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_at_usd = Some(value);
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

    /// Consumes the builder and constructs a [`SellTargetResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SellTargetResponseBuilder::id)
    /// - [`percent_to_sell`](SellTargetResponseBuilder::percent_to_sell)
    /// - [`sell_target_type`](SellTargetResponseBuilder::sell_target_type)
    /// - [`status`](SellTargetResponseBuilder::status)
    pub fn build(self) -> Result<SellTargetResponse, BuildError> {
        Ok(SellTargetResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            multiple: self.multiple,
            percent_to_sell: self
                .percent_to_sell
                .ok_or_else(|| BuildError::missing_field("percent_to_sell"))?,
            sell_at_marketcap: self.sell_at_marketcap,
            sell_at_percent: self.sell_at_percent,
            sell_at_usd: self.sell_at_usd,
            sell_target_type: self
                .sell_target_type
                .ok_or_else(|| BuildError::missing_field("sell_target_type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
