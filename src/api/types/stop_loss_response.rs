pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct StopLossResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<StringEncodedDecimal>,
    #[serde(rename = "sellAtMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_at_marketcap: Option<StringEncodedDecimal>,
    #[serde(rename = "sellAtPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_at_percent: Option<StringEncodedDecimal>,
    #[serde(rename = "sellAtUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_at_usd: Option<StringEncodedDecimal>,
    #[serde(rename = "targetType")]
    pub target_type: PgSellTargetType,
    #[serde(rename = "trailingAth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trailing_ath: Option<StringEncodedDecimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<StringEncodedDecimal>,
    pub r#type: StopLossTypeResult,
}

impl StopLossResponse {
    pub fn builder() -> StopLossResponseBuilder {
        <StopLossResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StopLossResponseBuilder {
    percent: Option<StringEncodedDecimal>,
    sell_at_marketcap: Option<StringEncodedDecimal>,
    sell_at_percent: Option<StringEncodedDecimal>,
    sell_at_usd: Option<StringEncodedDecimal>,
    target_type: Option<PgSellTargetType>,
    trailing_ath: Option<StringEncodedDecimal>,
    trigger: Option<StringEncodedDecimal>,
    r#type: Option<StopLossTypeResult>,
}

impl StopLossResponseBuilder {
    pub fn percent(mut self, value: StringEncodedDecimal) -> Self {
        self.percent = Some(value);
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

    pub fn target_type(mut self, value: PgSellTargetType) -> Self {
        self.target_type = Some(value);
        self
    }

    pub fn trailing_ath(mut self, value: StringEncodedDecimal) -> Self {
        self.trailing_ath = Some(value);
        self
    }

    pub fn trigger(mut self, value: StringEncodedDecimal) -> Self {
        self.trigger = Some(value);
        self
    }

    pub fn r#type(mut self, value: StopLossTypeResult) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StopLossResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`target_type`](StopLossResponseBuilder::target_type)
    /// - [`r#type`](StopLossResponseBuilder::r#type)
    pub fn build(self) -> Result<StopLossResponse, BuildError> {
        Ok(StopLossResponse {
            percent: self.percent,
            sell_at_marketcap: self.sell_at_marketcap,
            sell_at_percent: self.sell_at_percent,
            sell_at_usd: self.sell_at_usd,
            target_type: self
                .target_type
                .ok_or_else(|| BuildError::missing_field("target_type"))?,
            trailing_ath: self.trailing_ath,
            trigger: self.trigger,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
