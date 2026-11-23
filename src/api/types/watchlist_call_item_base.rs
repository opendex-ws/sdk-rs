pub use crate::prelude::*;

/// Shared fields of WatchlistCallItem, independent of the source type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchlistCallItemBase {
    /// Details associated with the call, including token and market information, timestamps, status flags, and post-call performance values.
    #[serde(rename = "callDetails")]
    pub call_details: WatchlistCallDetails,
}

impl WatchlistCallItemBase {
    pub fn builder() -> WatchlistCallItemBaseBuilder {
        <WatchlistCallItemBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallItemBaseBuilder {
    call_details: Option<WatchlistCallDetails>,
}

impl WatchlistCallItemBaseBuilder {
    pub fn call_details(mut self, value: WatchlistCallDetails) -> Self {
        self.call_details = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallItemBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`call_details`](WatchlistCallItemBaseBuilder::call_details)
    pub fn build(self) -> Result<WatchlistCallItemBase, BuildError> {
        Ok(WatchlistCallItemBase {
            call_details: self
                .call_details
                .ok_or_else(|| BuildError::missing_field("call_details"))?,
        })
    }
}
