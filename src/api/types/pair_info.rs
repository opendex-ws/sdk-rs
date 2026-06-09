pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PairInfo {
    #[serde(default)]
    pub address: Address,
    pub chain: SupportedChainName,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: i64,
    pub platform: DexFilter,
    #[serde(default)]
    pub router: String,
}

impl PairInfo {
    pub fn builder() -> PairInfoBuilder {
        <PairInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PairInfoBuilder {
    address: Option<Address>,
    chain: Option<SupportedChainName>,
    created_at: Option<i64>,
    platform: Option<DexFilter>,
    router: Option<String>,
}

impl PairInfoBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at(mut self, value: i64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn platform(mut self, value: DexFilter) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn router(mut self, value: impl Into<String>) -> Self {
        self.router = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PairInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](PairInfoBuilder::address)
    /// - [`chain`](PairInfoBuilder::chain)
    /// - [`created_at`](PairInfoBuilder::created_at)
    /// - [`platform`](PairInfoBuilder::platform)
    /// - [`router`](PairInfoBuilder::router)
    pub fn build(self) -> Result<PairInfo, BuildError> {
        Ok(PairInfo {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
            router: self
                .router
                .ok_or_else(|| BuildError::missing_field("router"))?,
        })
    }
}
