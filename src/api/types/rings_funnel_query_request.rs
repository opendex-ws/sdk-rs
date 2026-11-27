pub use crate::prelude::*;

/// Query parameters for rings_funnel
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsFunnelQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(rename = "hideBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bots: Option<bool>,
}

impl RingsFunnelQueryRequest {
    pub fn builder() -> RingsFunnelQueryRequestBuilder {
        <RingsFunnelQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsFunnelQueryRequestBuilder {
    from: Option<String>,
    to: Option<String>,
    hide_bots: Option<bool>,
}

impl RingsFunnelQueryRequestBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn hide_bots(mut self, value: bool) -> Self {
        self.hide_bots = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsFunnelQueryRequest`].
    pub fn build(self) -> Result<RingsFunnelQueryRequest, BuildError> {
        Ok(RingsFunnelQueryRequest {
            from: self.from,
            to: self.to,
            hide_bots: self.hide_bots,
        })
    }
}

