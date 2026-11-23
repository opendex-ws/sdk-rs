pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketplaceSavedRequest {
    /// Required desired bookmark state. False removes the bookmark.
    pub saved: bool,
}

impl MarketplaceSavedRequest {
    pub fn builder() -> MarketplaceSavedRequestBuilder {
        <MarketplaceSavedRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceSavedRequestBuilder {
    saved: Option<bool>,
}

impl MarketplaceSavedRequestBuilder {
    pub fn saved(mut self, value: bool) -> Self {
        self.saved = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceSavedRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`saved`](MarketplaceSavedRequestBuilder::saved)
    pub fn build(self) -> Result<MarketplaceSavedRequest, BuildError> {
        Ok(MarketplaceSavedRequest {
            saved: self
                .saved
                .ok_or_else(|| BuildError::missing_field("saved"))?,
        })
    }
}
