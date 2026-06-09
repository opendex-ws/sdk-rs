pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CandlesResponse {
    #[serde(default)]
    pub candles: Vec<CandleItem>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(rename = "priceFormat")]
    #[serde(default)]
    pub price_format: PriceFormat,
}

impl CandlesResponse {
    pub fn builder() -> CandlesResponseBuilder {
        <CandlesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CandlesResponseBuilder {
    candles: Option<Vec<CandleItem>>,
    has_more: Option<bool>,
    price_format: Option<PriceFormat>,
}

impl CandlesResponseBuilder {
    pub fn candles(mut self, value: Vec<CandleItem>) -> Self {
        self.candles = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn price_format(mut self, value: PriceFormat) -> Self {
        self.price_format = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CandlesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`candles`](CandlesResponseBuilder::candles)
    /// - [`has_more`](CandlesResponseBuilder::has_more)
    /// - [`price_format`](CandlesResponseBuilder::price_format)
    pub fn build(self) -> Result<CandlesResponse, BuildError> {
        Ok(CandlesResponse {
            candles: self
                .candles
                .ok_or_else(|| BuildError::missing_field("candles"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            price_format: self
                .price_format
                .ok_or_else(|| BuildError::missing_field("price_format"))?,
        })
    }
}
