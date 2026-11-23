pub use crate::prelude::*;

/// Full private snapshot, shared by REST and USER_PNL WebSocket messages.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserPnlResponse {
    /// True only when the full range has recorded or known-zero active history.
    #[serde(rename = "activeHistoryComplete")]
    pub active_history_complete: bool,
    /// Time at which this immutable response was built, in ISO 8601.
    #[serde(rename = "asOf")]
    pub as_of: String,
    #[serde(rename = "byAddress")]
    pub by_address: Vec<AddressPnl>,
    #[serde(rename = "byChain")]
    pub by_chain: Vec<ChainPnl>,
    #[serde(rename = "byDexProtocol")]
    pub by_dex_protocol: Vec<DexProtocolPnl>,
    #[serde(rename = "byLaunchpad")]
    pub by_launchpad: Vec<LaunchpadPnl>,
    /// Inclusive start of the selected closure range, in ISO 8601.
    pub from: String,
    pub history: PnlHistory,
    /// Start of recorded active valuations, in ISO 8601.
    #[serde(rename = "historyCoverageFrom")]
    pub history_coverage_from: String,
    pub range: PnlRange,
    /// Opaque identity of the accounting, price, and clock cut.
    pub revision: String,
    pub totals: PnlTotals,
    pub unattributed: PnlUnattributed,
}

impl UserPnlResponse {
    pub fn builder() -> UserPnlResponseBuilder {
        <UserPnlResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserPnlResponseBuilder {
    active_history_complete: Option<bool>,
    as_of: Option<String>,
    by_address: Option<Vec<AddressPnl>>,
    by_chain: Option<Vec<ChainPnl>>,
    by_dex_protocol: Option<Vec<DexProtocolPnl>>,
    by_launchpad: Option<Vec<LaunchpadPnl>>,
    from: Option<String>,
    history: Option<PnlHistory>,
    history_coverage_from: Option<String>,
    range: Option<PnlRange>,
    revision: Option<String>,
    totals: Option<PnlTotals>,
    unattributed: Option<PnlUnattributed>,
}

impl UserPnlResponseBuilder {
    pub fn active_history_complete(mut self, value: bool) -> Self {
        self.active_history_complete = Some(value);
        self
    }

    pub fn as_of(mut self, value: impl Into<String>) -> Self {
        self.as_of = Some(value.into());
        self
    }

    pub fn by_address(mut self, value: Vec<AddressPnl>) -> Self {
        self.by_address = Some(value);
        self
    }

    pub fn by_chain(mut self, value: Vec<ChainPnl>) -> Self {
        self.by_chain = Some(value);
        self
    }

    pub fn by_dex_protocol(mut self, value: Vec<DexProtocolPnl>) -> Self {
        self.by_dex_protocol = Some(value);
        self
    }

    pub fn by_launchpad(mut self, value: Vec<LaunchpadPnl>) -> Self {
        self.by_launchpad = Some(value);
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn history(mut self, value: PnlHistory) -> Self {
        self.history = Some(value);
        self
    }

    pub fn history_coverage_from(mut self, value: impl Into<String>) -> Self {
        self.history_coverage_from = Some(value.into());
        self
    }

    pub fn range(mut self, value: PnlRange) -> Self {
        self.range = Some(value);
        self
    }

    pub fn revision(mut self, value: impl Into<String>) -> Self {
        self.revision = Some(value.into());
        self
    }

    pub fn totals(mut self, value: PnlTotals) -> Self {
        self.totals = Some(value);
        self
    }

    pub fn unattributed(mut self, value: PnlUnattributed) -> Self {
        self.unattributed = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserPnlResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`active_history_complete`](UserPnlResponseBuilder::active_history_complete)
    /// - [`as_of`](UserPnlResponseBuilder::as_of)
    /// - [`by_address`](UserPnlResponseBuilder::by_address)
    /// - [`by_chain`](UserPnlResponseBuilder::by_chain)
    /// - [`by_dex_protocol`](UserPnlResponseBuilder::by_dex_protocol)
    /// - [`by_launchpad`](UserPnlResponseBuilder::by_launchpad)
    /// - [`from`](UserPnlResponseBuilder::from)
    /// - [`history`](UserPnlResponseBuilder::history)
    /// - [`history_coverage_from`](UserPnlResponseBuilder::history_coverage_from)
    /// - [`range`](UserPnlResponseBuilder::range)
    /// - [`revision`](UserPnlResponseBuilder::revision)
    /// - [`totals`](UserPnlResponseBuilder::totals)
    /// - [`unattributed`](UserPnlResponseBuilder::unattributed)
    pub fn build(self) -> Result<UserPnlResponse, BuildError> {
        Ok(UserPnlResponse {
            active_history_complete: self
                .active_history_complete
                .ok_or_else(|| BuildError::missing_field("active_history_complete"))?,
            as_of: self
                .as_of
                .ok_or_else(|| BuildError::missing_field("as_of"))?,
            by_address: self
                .by_address
                .ok_or_else(|| BuildError::missing_field("by_address"))?,
            by_chain: self
                .by_chain
                .ok_or_else(|| BuildError::missing_field("by_chain"))?,
            by_dex_protocol: self
                .by_dex_protocol
                .ok_or_else(|| BuildError::missing_field("by_dex_protocol"))?,
            by_launchpad: self
                .by_launchpad
                .ok_or_else(|| BuildError::missing_field("by_launchpad"))?,
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            history: self
                .history
                .ok_or_else(|| BuildError::missing_field("history"))?,
            history_coverage_from: self
                .history_coverage_from
                .ok_or_else(|| BuildError::missing_field("history_coverage_from"))?,
            range: self
                .range
                .ok_or_else(|| BuildError::missing_field("range"))?,
            revision: self
                .revision
                .ok_or_else(|| BuildError::missing_field("revision"))?,
            totals: self
                .totals
                .ok_or_else(|| BuildError::missing_field("totals"))?,
            unattributed: self
                .unattributed
                .ok_or_else(|| BuildError::missing_field("unattributed"))?,
        })
    }
}
