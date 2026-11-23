pub use crate::prelude::*;

/// A custom-signal call and the typed metadata stored when it was accepted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomSignalWatchlistCallItem {
    #[serde(rename = "callDetails")]
    pub call_details: WatchlistCallDetails,
    pub caller: CustomSignalCallSource,
    /// Custom field values stored when this call was accepted, together with `integrationId`. Values retain their original types. Optional fields can be absent. Later schema changes do not rewrite these values.
    #[serde(rename = "callerMeta")]
    pub caller_meta: CustomSignalWatchlistCallItemCallerMeta,
    pub id: String,
}

impl CustomSignalWatchlistCallItem {
    pub fn builder() -> CustomSignalWatchlistCallItemBuilder {
        <CustomSignalWatchlistCallItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistCallItemBuilder {
    call_details: Option<WatchlistCallDetails>,
    caller: Option<CustomSignalCallSource>,
    caller_meta: Option<CustomSignalWatchlistCallItemCallerMeta>,
    id: Option<String>,
}

impl CustomSignalWatchlistCallItemBuilder {
    pub fn call_details(mut self, value: WatchlistCallDetails) -> Self {
        self.call_details = Some(value);
        self
    }

    pub fn caller(mut self, value: CustomSignalCallSource) -> Self {
        self.caller = Some(value);
        self
    }

    pub fn caller_meta(mut self, value: CustomSignalWatchlistCallItemCallerMeta) -> Self {
        self.caller_meta = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWatchlistCallItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`call_details`](CustomSignalWatchlistCallItemBuilder::call_details)
    /// - [`caller`](CustomSignalWatchlistCallItemBuilder::caller)
    /// - [`caller_meta`](CustomSignalWatchlistCallItemBuilder::caller_meta)
    /// - [`id`](CustomSignalWatchlistCallItemBuilder::id)
    pub fn build(self) -> Result<CustomSignalWatchlistCallItem, BuildError> {
        Ok(CustomSignalWatchlistCallItem {
            call_details: self
                .call_details
                .ok_or_else(|| BuildError::missing_field("call_details"))?,
            caller: self
                .caller
                .ok_or_else(|| BuildError::missing_field("caller"))?,
            caller_meta: self
                .caller_meta
                .ok_or_else(|| BuildError::missing_field("caller_meta"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
