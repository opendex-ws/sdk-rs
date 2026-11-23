pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketplaceFeedItem {
    #[serde(rename = "callDetails")]
    pub call_details: WatchlistCallDetails,
    /// Only the source owner receives trigger identities and private source context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller: Option<WatchlistCallSource>,
    pub id: String,
    #[serde(rename = "listId")]
    pub list_id: String,
    pub redacted: bool,
    pub title: String,
}

impl MarketplaceFeedItem {
    pub fn builder() -> MarketplaceFeedItemBuilder {
        <MarketplaceFeedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceFeedItemBuilder {
    call_details: Option<WatchlistCallDetails>,
    caller: Option<WatchlistCallSource>,
    id: Option<String>,
    list_id: Option<String>,
    redacted: Option<bool>,
    title: Option<String>,
}

impl MarketplaceFeedItemBuilder {
    pub fn call_details(mut self, value: WatchlistCallDetails) -> Self {
        self.call_details = Some(value);
        self
    }

    pub fn caller(mut self, value: WatchlistCallSource) -> Self {
        self.caller = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn redacted(mut self, value: bool) -> Self {
        self.redacted = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceFeedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`call_details`](MarketplaceFeedItemBuilder::call_details)
    /// - [`id`](MarketplaceFeedItemBuilder::id)
    /// - [`list_id`](MarketplaceFeedItemBuilder::list_id)
    /// - [`redacted`](MarketplaceFeedItemBuilder::redacted)
    /// - [`title`](MarketplaceFeedItemBuilder::title)
    pub fn build(self) -> Result<MarketplaceFeedItem, BuildError> {
        Ok(MarketplaceFeedItem {
            call_details: self
                .call_details
                .ok_or_else(|| BuildError::missing_field("call_details"))?,
            caller: self.caller,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            list_id: self
                .list_id
                .ok_or_else(|| BuildError::missing_field("list_id"))?,
            redacted: self
                .redacted
                .ok_or_else(|| BuildError::missing_field("redacted"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
