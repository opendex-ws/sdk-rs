pub use crate::prelude::*;

/// Identifies a trading pair by its chain, pair address, base token, and quote token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenPairIdentity {
    /// Token used as the base currency for the pair, including its address, chain, decimals, name, and symbol.
    #[serde(rename = "baseToken")]
    pub base_token: TokenIdentity,
    /// Chain on which the trading pair exists. Allowed values are SOL and RH. Must match the pair and token addresses.
    pub chain: TokenPairIdentityChain,
    /// Address of the trading pair on its chain. For Solana, this is a base58 address of up to 44 characters; for EVM chains, it is a 42-character, 0x-prefixed hexadecimal address.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Token used to quote prices for the pair. Includes its address, chain, decimals, name, and symbol.
    #[serde(rename = "quoteToken")]
    pub quote_token: TokenIdentity,
}

impl TokenPairIdentity {
    pub fn builder() -> TokenPairIdentityBuilder {
        <TokenPairIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenPairIdentityBuilder {
    base_token: Option<TokenIdentity>,
    chain: Option<TokenPairIdentityChain>,
    pair_address: Option<String>,
    quote_token: Option<TokenIdentity>,
}

impl TokenPairIdentityBuilder {
    pub fn base_token(mut self, value: TokenIdentity) -> Self {
        self.base_token = Some(value);
        self
    }

    pub fn chain(mut self, value: TokenPairIdentityChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn quote_token(mut self, value: TokenIdentity) -> Self {
        self.quote_token = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenPairIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`base_token`](TokenPairIdentityBuilder::base_token)
    /// - [`chain`](TokenPairIdentityBuilder::chain)
    /// - [`pair_address`](TokenPairIdentityBuilder::pair_address)
    /// - [`quote_token`](TokenPairIdentityBuilder::quote_token)
    pub fn build(self) -> Result<TokenPairIdentity, BuildError> {
        Ok(TokenPairIdentity {
            base_token: self
                .base_token
                .ok_or_else(|| BuildError::missing_field("base_token"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            quote_token: self
                .quote_token
                .ok_or_else(|| BuildError::missing_field("quote_token"))?,
        })
    }
}
