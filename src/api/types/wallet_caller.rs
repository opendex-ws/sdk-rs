pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletCaller {
    #[serde(default)]
    pub address: Address,
    pub chain: SupportedChainName,
    /// The wallet list identifier. Use this value in `sources.wallets` when creating a user list via `POST /v2/user-list`,
    /// or as the `copyWalletId` when creating a copytrade bot via `POST /v2/copytrade`.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl WalletCaller {
    pub fn builder() -> WalletCallerBuilder {
        <WalletCallerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletCallerBuilder {
    address: Option<Address>,
    chain: Option<SupportedChainName>,
    id: Option<String>,
    name: Option<String>,
}

impl WalletCallerBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletCaller`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WalletCallerBuilder::address)
    /// - [`chain`](WalletCallerBuilder::chain)
    /// - [`id`](WalletCallerBuilder::id)
    /// - [`name`](WalletCallerBuilder::name)
    pub fn build(self) -> Result<WalletCaller, BuildError> {
        Ok(WalletCaller {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
