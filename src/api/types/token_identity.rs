pub use crate::prelude::*;

/// Identifies a token on a supported chain by its address and chain, with its display name, symbol, and smallest-unit precision.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenIdentity {
    /// Contract or mint address of the token. Native assets use the sentinel `0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE`; check `isNative` to spot them.
    pub address: String,
    /// Chain on which the token exists.
    pub chain: TokenIdentityChain,
    /// Decimals the token uses on chain.
    pub decimals: i64,
    /// Human-readable name of the token.
    pub name: String,
    /// Ticker symbol of the token. Identify the token by `address` and `chain`, not by symbol.
    pub symbol: String,
}

impl TokenIdentity {
    pub fn builder() -> TokenIdentityBuilder {
        <TokenIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenIdentityBuilder {
    address: Option<String>,
    chain: Option<TokenIdentityChain>,
    decimals: Option<i64>,
    name: Option<String>,
    symbol: Option<String>,
}

impl TokenIdentityBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: TokenIdentityChain) -> Self {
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

    /// Consumes the builder and constructs a [`TokenIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenIdentityBuilder::address)
    /// - [`chain`](TokenIdentityBuilder::chain)
    /// - [`decimals`](TokenIdentityBuilder::decimals)
    /// - [`name`](TokenIdentityBuilder::name)
    /// - [`symbol`](TokenIdentityBuilder::symbol)
    pub fn build(self) -> Result<TokenIdentity, BuildError> {
        Ok(TokenIdentity {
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
