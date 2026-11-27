pub use crate::prelude::*;

/// Query parameters for rings_senders
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsSendersQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(rename = "hideBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bots: Option<bool>,
}

impl RingsSendersQueryRequest {
    pub fn builder() -> RingsSendersQueryRequestBuilder {
        <RingsSendersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSendersQueryRequestBuilder {
    from: Option<String>,
    to: Option<String>,
    limit: Option<i64>,
    hide_bots: Option<bool>,
}

impl RingsSendersQueryRequestBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn hide_bots(mut self, value: bool) -> Self {
        self.hide_bots = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsSendersQueryRequest`].
    pub fn build(self) -> Result<RingsSendersQueryRequest, BuildError> {
        Ok(RingsSendersQueryRequest {
            from: self.from,
            to: self.to,
            limit: self.limit,
            hide_bots: self.hide_bots,
        })
    }
}

