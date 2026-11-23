pub use crate::prelude::*;

/// A watchlist call record identified by `id`, with its originating source in `caller` and associated token, market, status, timing, and performance data in `callDetails`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchlistCallItem {
    #[serde(flatten)]
    pub watchlist_call_item_base_fields: WatchlistCallItemBase,
    /// Source that made the call. Use `type` to tell the source family.
    pub caller: WatchlistCallSource,
    /// Present for an INTEGRATION call. Contains `integrationId` plus the dynamic custom fields stored when the call was accepted. Values are strings, numeric values, booleans, or lists of strings or numbers. Optional keys can be absent. Active schema changes do not rewrite historical call metadata.
    #[serde(rename = "callerMeta")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_meta: Option<WatchlistCallItemCallerMeta>,
    /// Stable call identifier. INTEGRATION calls use the accepted call UUID. Other watchlist calls use `{sourceSegment}:{sourceId}:{chain}:{tokenAddress}:{callTimestampMicros}`.
    pub id: String,
}

impl WatchlistCallItem {
    pub fn builder() -> WatchlistCallItemBuilder {
        <WatchlistCallItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallItemBuilder {
    watchlist_call_item_base_fields: Option<WatchlistCallItemBase>,
    caller: Option<WatchlistCallSource>,
    caller_meta: Option<WatchlistCallItemCallerMeta>,
    id: Option<String>,
}

impl WatchlistCallItemBuilder {
    pub fn watchlist_call_item_base_fields(mut self, value: WatchlistCallItemBase) -> Self {
        self.watchlist_call_item_base_fields = Some(value);
        self
    }

    pub fn caller(mut self, value: WatchlistCallSource) -> Self {
        self.caller = Some(value);
        self
    }

    pub fn caller_meta(mut self, value: WatchlistCallItemCallerMeta) -> Self {
        self.caller_meta = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watchlist_call_item_base_fields`](WatchlistCallItemBuilder::watchlist_call_item_base_fields)
    /// - [`caller`](WatchlistCallItemBuilder::caller)
    /// - [`id`](WatchlistCallItemBuilder::id)
    pub fn build(self) -> Result<WatchlistCallItem, BuildError> {
        Ok(WatchlistCallItem {
            watchlist_call_item_base_fields: self
                .watchlist_call_item_base_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_call_item_base_fields"))?,
            caller: self
                .caller
                .ok_or_else(|| BuildError::missing_field("caller"))?,
            caller_meta: self.caller_meta,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
