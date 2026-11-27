pub use crate::prelude::*;

/// Query parameters for rings_series
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsSeriesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<RingSeriesBucket>,
    #[serde(rename = "hideBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bots: Option<bool>,
}

impl RingsSeriesQueryRequest {
    pub fn builder() -> RingsSeriesQueryRequestBuilder {
        <RingsSeriesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSeriesQueryRequestBuilder {
    from: Option<String>,
    to: Option<String>,
    bucket: Option<RingSeriesBucket>,
    hide_bots: Option<bool>,
}

impl RingsSeriesQueryRequestBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn bucket(mut self, value: RingSeriesBucket) -> Self {
        self.bucket = Some(value);
        self
    }

    pub fn hide_bots(mut self, value: bool) -> Self {
        self.hide_bots = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsSeriesQueryRequest`].
    pub fn build(self) -> Result<RingsSeriesQueryRequest, BuildError> {
        Ok(RingsSeriesQueryRequest {
            from: self.from,
            to: self.to,
            bucket: self.bucket,
            hide_bots: self.hide_bots,
        })
    }
}

