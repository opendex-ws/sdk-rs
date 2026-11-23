pub use crate::prelude::*;

/// Identifies the wallet address and chain associated with a successful wallet sign-in.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SigninWalletResponse {
    /// Chain identifier for the sign-in wallet. Web3 sign-ins return a validated supported chain ID as a canonical decimal string (`900` or `4663`); partner-JWT sign-ins return the selected partner wallet's chain ID, or the first partner wallet's chain ID when none is selected, preserving the supplied string. For legacy partner-JWT sign-ins, `signinWallet` is `null`.
    #[serde(rename = "chainId")]
    pub chain_id: String,
    /// address of the wallet used for sign-in.
    #[serde(rename = "walletAddress")]
    pub wallet_address: String,
}

impl SigninWalletResponse {
    pub fn builder() -> SigninWalletResponseBuilder {
        <SigninWalletResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SigninWalletResponseBuilder {
    chain_id: Option<String>,
    wallet_address: Option<String>,
}

impl SigninWalletResponseBuilder {
    pub fn chain_id(mut self, value: impl Into<String>) -> Self {
        self.chain_id = Some(value.into());
        self
    }

    pub fn wallet_address(mut self, value: impl Into<String>) -> Self {
        self.wallet_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SigninWalletResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain_id`](SigninWalletResponseBuilder::chain_id)
    /// - [`wallet_address`](SigninWalletResponseBuilder::wallet_address)
    pub fn build(self) -> Result<SigninWalletResponse, BuildError> {
        Ok(SigninWalletResponse {
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
