pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WalletTokenPnlDetailResponse {
    #[serde(flatten)]
    pub token_pnl_base_fields: TokenPnlBase,
    pub chain: SupportedChainName,
    #[serde(rename = "walletAddress")]
    #[serde(default)]
    pub wallet_address: Address,
    #[serde(rename = "walletBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_balance: Option<StringEncodedDecimal>,
}

impl WalletTokenPnlDetailResponse {
    pub fn builder() -> WalletTokenPnlDetailResponseBuilder {
        <WalletTokenPnlDetailResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletTokenPnlDetailResponseBuilder {
    token_pnl_base_fields: Option<TokenPnlBase>,
    chain: Option<SupportedChainName>,
    wallet_address: Option<Address>,
    wallet_balance: Option<StringEncodedDecimal>,
}

impl WalletTokenPnlDetailResponseBuilder {
    pub fn token_pnl_base_fields(mut self, value: TokenPnlBase) -> Self {
        self.token_pnl_base_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    pub fn wallet_balance(mut self, value: StringEncodedDecimal) -> Self {
        self.wallet_balance = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletTokenPnlDetailResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_pnl_base_fields`](WalletTokenPnlDetailResponseBuilder::token_pnl_base_fields)
    /// - [`chain`](WalletTokenPnlDetailResponseBuilder::chain)
    /// - [`wallet_address`](WalletTokenPnlDetailResponseBuilder::wallet_address)
    pub fn build(self) -> Result<WalletTokenPnlDetailResponse, BuildError> {
        Ok(WalletTokenPnlDetailResponse {
            token_pnl_base_fields: self
                .token_pnl_base_fields
                .ok_or_else(|| BuildError::missing_field("token_pnl_base_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
            wallet_balance: self.wallet_balance,
        })
    }
}
