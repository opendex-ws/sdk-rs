pub use crate::prelude::*;

/// Query parameters for rings_overview
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsOverviewQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(rename = "hideBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bots: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<RingFeedKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<RingAssetFilter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
    #[serde(rename = "minAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount: Option<String>,
    #[serde(rename = "maxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_amount: Option<String>,
}

impl RingsOverviewQueryRequest {
    pub fn builder() -> RingsOverviewQueryRequestBuilder {
        <RingsOverviewQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsOverviewQueryRequestBuilder {
    range: Option<String>,
    from: Option<String>,
    to: Option<String>,
    hide_bots: Option<bool>,
    kind: Option<RingFeedKind>,
    asset: Option<RingAssetFilter>,
    wallet: Option<String>,
    min_amount: Option<String>,
    max_amount: Option<String>,
}

impl RingsOverviewQueryRequestBuilder {
    pub fn range(mut self, value: impl Into<String>) -> Self {
        self.range = Some(value.into());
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

    pub fn hide_bots(mut self, value: bool) -> Self {
        self.hide_bots = Some(value);
        self
    }

    pub fn kind(mut self, value: RingFeedKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn asset(mut self, value: RingAssetFilter) -> Self {
        self.asset = Some(value);
        self
    }

    pub fn wallet(mut self, value: impl Into<String>) -> Self {
        self.wallet = Some(value.into());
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

    /// Consumes the builder and constructs a [`RingsOverviewQueryRequest`].
    pub fn build(self) -> Result<RingsOverviewQueryRequest, BuildError> {
        Ok(RingsOverviewQueryRequest {
            range: self.range,
            from: self.from,
            to: self.to,
            hide_bots: self.hide_bots,
            kind: self.kind,
            asset: self.asset,
            wallet: self.wallet,
            min_amount: self.min_amount,
            max_amount: self.max_amount,
        })
    }
}

