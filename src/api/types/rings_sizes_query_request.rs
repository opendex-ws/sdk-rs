pub use crate::prelude::*;

/// Query parameters for rings_sizes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsSizesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<RingSizeAsset>,
    #[serde(rename = "hideBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bots: Option<bool>,
}

impl RingsSizesQueryRequest {
    pub fn builder() -> RingsSizesQueryRequestBuilder {
        <RingsSizesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSizesQueryRequestBuilder {
    from: Option<String>,
    to: Option<String>,
    asset: Option<RingSizeAsset>,
    hide_bots: Option<bool>,
}

impl RingsSizesQueryRequestBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn asset(mut self, value: RingSizeAsset) -> Self {
        self.asset = Some(value);
        self
    }

    pub fn hide_bots(mut self, value: bool) -> Self {
        self.hide_bots = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsSizesQueryRequest`].
    pub fn build(self) -> Result<RingsSizesQueryRequest, BuildError> {
        Ok(RingsSizesQueryRequest {
            from: self.from,
            to: self.to,
            asset: self.asset,
            hide_bots: self.hide_bots,
        })
    }
}

