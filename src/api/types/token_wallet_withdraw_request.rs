pub use crate::prelude::*;

/// Prepare a token withdrawal from the managed wallet on SOL or RH.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenWalletWithdrawRequest {
    /// Requested token amount before any fee deduction. Use the token decimal precision.
    #[serde(with = "crate::core::number_serializers")]
    pub amount: f64,
    /// The chain for the token and destination address. Use `SOL` or `RH`.
    pub chain: Chain,
    /// Destination address on the selected chain.
    #[serde(rename = "destinationAddress")]
    pub destination_address: String,
    #[serde(rename = "fundingOperationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_operation_id: Option<String>,
    /// SPL token mint on SOL or ERC-20 contract address on RH.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
}

impl TokenWalletWithdrawRequest {
    pub fn builder() -> TokenWalletWithdrawRequestBuilder {
        <TokenWalletWithdrawRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenWalletWithdrawRequestBuilder {
    amount: Option<f64>,
    chain: Option<Chain>,
    destination_address: Option<String>,
    funding_operation_id: Option<String>,
    token_address: Option<String>,
}

impl TokenWalletWithdrawRequestBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn destination_address(mut self, value: impl Into<String>) -> Self {
        self.destination_address = Some(value.into());
        self
    }

    pub fn funding_operation_id(mut self, value: impl Into<String>) -> Self {
        self.funding_operation_id = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenWalletWithdrawRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](TokenWalletWithdrawRequestBuilder::amount)
    /// - [`chain`](TokenWalletWithdrawRequestBuilder::chain)
    /// - [`destination_address`](TokenWalletWithdrawRequestBuilder::destination_address)
    /// - [`token_address`](TokenWalletWithdrawRequestBuilder::token_address)
    pub fn build(self) -> Result<TokenWalletWithdrawRequest, BuildError> {
        Ok(TokenWalletWithdrawRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            destination_address: self
                .destination_address
                .ok_or_else(|| BuildError::missing_field("destination_address"))?,
            funding_operation_id: self.funding_operation_id,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
