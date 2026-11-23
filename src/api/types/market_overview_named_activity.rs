pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketOverviewNamedActivity {
    pub activity: MarketOverviewActivity,
    pub id: String,
}

impl MarketOverviewNamedActivity {
    pub fn builder() -> MarketOverviewNamedActivityBuilder {
        <MarketOverviewNamedActivityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewNamedActivityBuilder {
    activity: Option<MarketOverviewActivity>,
    id: Option<String>,
}

impl MarketOverviewNamedActivityBuilder {
    pub fn activity(mut self, value: MarketOverviewActivity) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewNamedActivity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`activity`](MarketOverviewNamedActivityBuilder::activity)
    /// - [`id`](MarketOverviewNamedActivityBuilder::id)
    pub fn build(self) -> Result<MarketOverviewNamedActivity, BuildError> {
        Ok(MarketOverviewNamedActivity {
            activity: self
                .activity
                .ok_or_else(|| BuildError::missing_field("activity"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
