pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WalletTokenPnl {
    #[serde(flatten)]
    pub token_pnl_base_fields: TokenPnlBase,
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
    #[serde(rename = "tokenName")]
    #[serde(default)]
    pub token_name: String,
    #[serde(rename = "tokenSymbol")]
    #[serde(default)]
    pub token_symbol: String,
}

impl WalletTokenPnl {
    pub fn builder() -> WalletTokenPnlBuilder {
        <WalletTokenPnlBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletTokenPnlBuilder {
    token_pnl_base_fields: Option<TokenPnlBase>,
    is_active: Option<bool>,
    token_name: Option<String>,
    token_symbol: Option<String>,
}

impl WalletTokenPnlBuilder {
    pub fn token_pnl_base_fields(mut self, value: TokenPnlBase) -> Self {
        self.token_pnl_base_fields = Some(value);
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    pub fn token_name(mut self, value: impl Into<String>) -> Self {
        self.token_name = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletTokenPnl`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_pnl_base_fields`](WalletTokenPnlBuilder::token_pnl_base_fields)
    /// - [`is_active`](WalletTokenPnlBuilder::is_active)
    /// - [`token_name`](WalletTokenPnlBuilder::token_name)
    /// - [`token_symbol`](WalletTokenPnlBuilder::token_symbol)
    pub fn build(self) -> Result<WalletTokenPnl, BuildError> {
        Ok(WalletTokenPnl {
            token_pnl_base_fields: self
                .token_pnl_base_fields
                .ok_or_else(|| BuildError::missing_field("token_pnl_base_fields"))?,
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
            token_name: self
                .token_name
                .ok_or_else(|| BuildError::missing_field("token_name"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
        })
    }
}
