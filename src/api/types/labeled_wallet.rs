pub use crate::prelude::*;

/// A labeled wallet available to curate.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LabeledWallet {
    pub chain: LabeledWalletChain,
    /// Every label on this wallet.
    pub labels: Vec<WalletLabelInfo>,
    /// Whether you curated this wallet. `false` when unauthenticated.
    pub subscribed: bool,
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl LabeledWallet {
    pub fn builder() -> LabeledWalletBuilder {
        <LabeledWalletBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LabeledWalletBuilder {
    chain: Option<LabeledWalletChain>,
    labels: Option<Vec<WalletLabelInfo>>,
    subscribed: Option<bool>,
    wallet_address: Option<Address>,
}

impl LabeledWalletBuilder {
    pub fn chain(mut self, value: LabeledWalletChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LabeledWallet`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](LabeledWalletBuilder::chain)
    /// - [`labels`](LabeledWalletBuilder::labels)
    /// - [`subscribed`](LabeledWalletBuilder::subscribed)
    /// - [`wallet_address`](LabeledWalletBuilder::wallet_address)
    pub fn build(self) -> Result<LabeledWallet, BuildError> {
        Ok(LabeledWallet {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            labels: self
                .labels
                .ok_or_else(|| BuildError::missing_field("labels"))?,
            subscribed: self
                .subscribed
                .ok_or_else(|| BuildError::missing_field("subscribed"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
