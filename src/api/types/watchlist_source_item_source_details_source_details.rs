pub use crate::prelude::*;

/// Details for a LIST source, including its required `tokenFilter` configuration and an optional read-only enriched view of configured source identities. The sources view is omitted when no configured identities resolve and excludes identities that cannot be resolved.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistSourceItemSourceDetailsSourceDetails {
    /// Read-only identity-enriched entries for caller, Telegram connection, and wallet selectors configured in `tokenFilter.sources`. Telegram sender selectors remain in `tokenFilter.sources.tgSenders` and are not included here; unresolved identities are omitted, and returned entries preserve configured ID order within each source category. This property is omitted when no supported identities are configured or resolvable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<TokenSourceFilterRead>,
    /// Complete editable token-filter configuration for the LIST source. Optional sections cover scope, market, activity, holders, security, socials, tax, and source selectors; source selectors accept caller IDs, Telegram connection IDs, Telegram sender IDs, and wallet IDs, while `callCount` defines a minimum and/or maximum count. Numeric criteria use nested min/max ranges in their public units, such as USD, hours, counts, or percentage points; omitted sections and ranges remain unset. List creation and updates reject security.honeypot=`true` and security.proxy=`true`, and when scope.chain contains multiple values, only the first is persisted.
    #[serde(rename = "tokenFilter")]
    pub token_filter: TokenFilter,
}

impl WatchlistSourceItemSourceDetailsSourceDetails {
    pub fn builder() -> WatchlistSourceItemSourceDetailsSourceDetailsBuilder {
        <WatchlistSourceItemSourceDetailsSourceDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceItemSourceDetailsSourceDetailsBuilder {
    sources: Option<TokenSourceFilterRead>,
    token_filter: Option<TokenFilter>,
}

impl WatchlistSourceItemSourceDetailsSourceDetailsBuilder {
    pub fn sources(mut self, value: TokenSourceFilterRead) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn token_filter(mut self, value: TokenFilter) -> Self {
        self.token_filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceItemSourceDetailsSourceDetails`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_filter`](WatchlistSourceItemSourceDetailsSourceDetailsBuilder::token_filter)
    pub fn build(self) -> Result<WatchlistSourceItemSourceDetailsSourceDetails, BuildError> {
        Ok(WatchlistSourceItemSourceDetailsSourceDetails {
            sources: self.sources,
            token_filter: self
                .token_filter
                .ok_or_else(|| BuildError::missing_field("token_filter"))?,
        })
    }
}
