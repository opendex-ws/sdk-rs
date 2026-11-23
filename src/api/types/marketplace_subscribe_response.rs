pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketplaceSubscribeResponse {
    #[serde(rename = "botId")]
    pub bot_id: String,
    #[serde(rename = "listingId")]
    pub listing_id: String,
    pub viewer: MarketplaceViewer,
}

impl MarketplaceSubscribeResponse {
    pub fn builder() -> MarketplaceSubscribeResponseBuilder {
        <MarketplaceSubscribeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceSubscribeResponseBuilder {
    bot_id: Option<String>,
    listing_id: Option<String>,
    viewer: Option<MarketplaceViewer>,
}

impl MarketplaceSubscribeResponseBuilder {
    pub fn bot_id(mut self, value: impl Into<String>) -> Self {
        self.bot_id = Some(value.into());
        self
    }

    pub fn listing_id(mut self, value: impl Into<String>) -> Self {
        self.listing_id = Some(value.into());
        self
    }

    pub fn viewer(mut self, value: MarketplaceViewer) -> Self {
        self.viewer = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceSubscribeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bot_id`](MarketplaceSubscribeResponseBuilder::bot_id)
    /// - [`listing_id`](MarketplaceSubscribeResponseBuilder::listing_id)
    /// - [`viewer`](MarketplaceSubscribeResponseBuilder::viewer)
    pub fn build(self) -> Result<MarketplaceSubscribeResponse, BuildError> {
        Ok(MarketplaceSubscribeResponse {
            bot_id: self
                .bot_id
                .ok_or_else(|| BuildError::missing_field("bot_id"))?,
            listing_id: self
                .listing_id
                .ok_or_else(|| BuildError::missing_field("listing_id"))?,
            viewer: self
                .viewer
                .ok_or_else(|| BuildError::missing_field("viewer"))?,
        })
    }
}
