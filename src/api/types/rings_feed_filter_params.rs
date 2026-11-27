pub use crate::prelude::*;

/// Subscribe params for the public `rings:feed` WebSocket topic.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsFeedFilterParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<RingAssetFilter>,
    #[serde(rename = "hideBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_bots: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<RingFeedKind>,
    #[serde(rename = "maxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_amount: Option<String>,
    #[serde(rename = "minAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
}

impl RingsFeedFilterParams {
    pub fn builder() -> RingsFeedFilterParamsBuilder {
        <RingsFeedFilterParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsFeedFilterParamsBuilder {
    asset: Option<RingAssetFilter>,
    hide_bots: Option<bool>,
    kind: Option<RingFeedKind>,
    max_amount: Option<String>,
    min_amount: Option<String>,
    wallet: Option<String>,
}

impl RingsFeedFilterParamsBuilder {
    pub fn asset(mut self, value: RingAssetFilter) -> Self {
        self.asset = Some(value);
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

    pub fn max_amount(mut self, value: impl Into<String>) -> Self {
        self.max_amount = Some(value.into());
        self
    }

    pub fn min_amount(mut self, value: impl Into<String>) -> Self {
        self.min_amount = Some(value.into());
        self
    }

    pub fn wallet(mut self, value: impl Into<String>) -> Self {
        self.wallet = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsFeedFilterParams`].
    pub fn build(self) -> Result<RingsFeedFilterParams, BuildError> {
        Ok(RingsFeedFilterParams {
            asset: self.asset,
            hide_bots: self.hide_bots,
            kind: self.kind,
            max_amount: self.max_amount,
            min_amount: self.min_amount,
            wallet: self.wallet,
        })
    }
}
