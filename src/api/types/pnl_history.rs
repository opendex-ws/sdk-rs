pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PnlHistory {
    #[serde(rename = "bucketSeconds")]
    pub bucket_seconds: i64,
    #[serde(rename = "byAddress")]
    pub by_address: Vec<AddressPnlSeries>,
    #[serde(rename = "byChain")]
    pub by_chain: Vec<ChainPnlSeries>,
    #[serde(rename = "byDexProtocol")]
    pub by_dex_protocol: Vec<DexProtocolPnlSeries>,
    #[serde(rename = "byLaunchpad")]
    pub by_launchpad: Vec<LaunchpadPnlSeries>,
    pub gaps: Vec<PnlHistoryGap>,
    pub timestamps: Vec<String>,
    pub totals: PnlSeries,
    pub unattributed: PnlUnattributedSeries,
}

impl PnlHistory {
    pub fn builder() -> PnlHistoryBuilder {
        <PnlHistoryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PnlHistoryBuilder {
    bucket_seconds: Option<i64>,
    by_address: Option<Vec<AddressPnlSeries>>,
    by_chain: Option<Vec<ChainPnlSeries>>,
    by_dex_protocol: Option<Vec<DexProtocolPnlSeries>>,
    by_launchpad: Option<Vec<LaunchpadPnlSeries>>,
    gaps: Option<Vec<PnlHistoryGap>>,
    timestamps: Option<Vec<String>>,
    totals: Option<PnlSeries>,
    unattributed: Option<PnlUnattributedSeries>,
}

impl PnlHistoryBuilder {
    pub fn bucket_seconds(mut self, value: i64) -> Self {
        self.bucket_seconds = Some(value);
        self
    }

    pub fn by_address(mut self, value: Vec<AddressPnlSeries>) -> Self {
        self.by_address = Some(value);
        self
    }

    pub fn by_chain(mut self, value: Vec<ChainPnlSeries>) -> Self {
        self.by_chain = Some(value);
        self
    }

    pub fn by_dex_protocol(mut self, value: Vec<DexProtocolPnlSeries>) -> Self {
        self.by_dex_protocol = Some(value);
        self
    }

    pub fn by_launchpad(mut self, value: Vec<LaunchpadPnlSeries>) -> Self {
        self.by_launchpad = Some(value);
        self
    }

    pub fn gaps(mut self, value: Vec<PnlHistoryGap>) -> Self {
        self.gaps = Some(value);
        self
    }

    pub fn timestamps(mut self, value: Vec<String>) -> Self {
        self.timestamps = Some(value);
        self
    }

    pub fn totals(mut self, value: PnlSeries) -> Self {
        self.totals = Some(value);
        self
    }

    pub fn unattributed(mut self, value: PnlUnattributedSeries) -> Self {
        self.unattributed = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PnlHistory`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bucket_seconds`](PnlHistoryBuilder::bucket_seconds)
    /// - [`by_address`](PnlHistoryBuilder::by_address)
    /// - [`by_chain`](PnlHistoryBuilder::by_chain)
    /// - [`by_dex_protocol`](PnlHistoryBuilder::by_dex_protocol)
    /// - [`by_launchpad`](PnlHistoryBuilder::by_launchpad)
    /// - [`gaps`](PnlHistoryBuilder::gaps)
    /// - [`timestamps`](PnlHistoryBuilder::timestamps)
    /// - [`totals`](PnlHistoryBuilder::totals)
    /// - [`unattributed`](PnlHistoryBuilder::unattributed)
    pub fn build(self) -> Result<PnlHistory, BuildError> {
        Ok(PnlHistory {
            bucket_seconds: self
                .bucket_seconds
                .ok_or_else(|| BuildError::missing_field("bucket_seconds"))?,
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
            gaps: self.gaps.ok_or_else(|| BuildError::missing_field("gaps"))?,
            timestamps: self
                .timestamps
                .ok_or_else(|| BuildError::missing_field("timestamps"))?,
            totals: self
                .totals
                .ok_or_else(|| BuildError::missing_field("totals"))?,
            unattributed: self
                .unattributed
                .ok_or_else(|| BuildError::missing_field("unattributed"))?,
        })
    }
}
