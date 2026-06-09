pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistTokenInfo {
    #[serde(default)]
    pub address: Address,
    pub chain: SupportedChainName,
    #[serde(default)]
    pub decimals: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub symbol: String,
}

impl WatchlistTokenInfo {
    pub fn builder() -> WatchlistTokenInfoBuilder {
        <WatchlistTokenInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistTokenInfoBuilder {
    address: Option<Address>,
    chain: Option<SupportedChainName>,
    decimals: Option<i64>,
    name: Option<String>,
    symbol: Option<String>,
}

impl WatchlistTokenInfoBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistTokenInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WatchlistTokenInfoBuilder::address)
    /// - [`chain`](WatchlistTokenInfoBuilder::chain)
    /// - [`decimals`](WatchlistTokenInfoBuilder::decimals)
    /// - [`name`](WatchlistTokenInfoBuilder::name)
    /// - [`symbol`](WatchlistTokenInfoBuilder::symbol)
    pub fn build(self) -> Result<WatchlistTokenInfo, BuildError> {
        Ok(WatchlistTokenInfo {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
        })
    }
}
