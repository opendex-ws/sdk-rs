pub use crate::prelude::*;

/// Query parameters for rings_feed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsFeedQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<RingFeedKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<RingAssetFilter>,
    #[serde(rename = "minAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount: Option<String>,
    #[serde(rename = "maxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
    #[serde(rename = "hideBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bots: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl RingsFeedQueryRequest {
    pub fn builder() -> RingsFeedQueryRequestBuilder {
        <RingsFeedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsFeedQueryRequestBuilder {
    kind: Option<RingFeedKind>,
    asset: Option<RingAssetFilter>,
    min_amount: Option<String>,
    max_amount: Option<String>,
    wallet: Option<String>,
    hide_bots: Option<bool>,
    from: Option<String>,
    to: Option<String>,
    cursor: Option<String>,
    limit: Option<i64>,
}

impl RingsFeedQueryRequestBuilder {
    pub fn kind(mut self, value: RingFeedKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn asset(mut self, value: RingAssetFilter) -> Self {
        self.asset = Some(value);
        self
    }

    pub fn min_amount(mut self, value: impl Into<String>) -> Self {
        self.min_amount = Some(value.into());
        self
    }

    pub fn max_amount(mut self, value: impl Into<String>) -> Self {
        self.max_amount = Some(value.into());
        self
    }

    pub fn wallet(mut self, value: impl Into<String>) -> Self {
        self.wallet = Some(value.into());
        self
    }

    pub fn hide_bots(mut self, value: bool) -> Self {
        self.hide_bots = Some(value);
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsFeedQueryRequest`].
    pub fn build(self) -> Result<RingsFeedQueryRequest, BuildError> {
        Ok(RingsFeedQueryRequest {
            kind: self.kind,
            asset: self.asset,
            min_amount: self.min_amount,
            max_amount: self.max_amount,
            wallet: self.wallet,
            hide_bots: self.hide_bots,
            from: self.from,
            to: self.to,
            cursor: self.cursor,
            limit: self.limit,
        })
    }
}

