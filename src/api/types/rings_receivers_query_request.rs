pub use crate::prelude::*;

/// Query parameters for rings_receivers
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsReceiversQueryRequest {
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

impl RingsReceiversQueryRequest {
    pub fn builder() -> RingsReceiversQueryRequestBuilder {
        <RingsReceiversQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsReceiversQueryRequestBuilder {
    from: Option<String>,
    to: Option<String>,
    limit: Option<i64>,
    hide_bots: Option<bool>,
}

impl RingsReceiversQueryRequestBuilder {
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

    /// Consumes the builder and constructs a [`RingsReceiversQueryRequest`].
    pub fn build(self) -> Result<RingsReceiversQueryRequest, BuildError> {
        Ok(RingsReceiversQueryRequest {
            from: self.from,
            to: self.to,
            limit: self.limit,
            hide_bots: self.hide_bots,
        })
    }
}

