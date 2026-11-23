pub use crate::prelude::*;

/// A wallet’s current token balance, USD value, and percentage share of the token’s total supply.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHolder {
    /// Token balance in token units.
    #[serde(rename = "balanceToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub balance_token: f64,
    /// Exact decimal string for `balanceToken`.
    #[serde(rename = "balanceTokenStr")]
    pub balance_token_str: String,
    /// Current USD value of the holder's token balance.
    #[serde(rename = "balanceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub balance_usd: f64,
    /// Exact decimal string for `balanceUsd`.
    #[serde(rename = "balanceUsdStr")]
    pub balance_usd_str: String,
    /// Compact retained-ledger funding evidence; OpenAPI nullable: `true` preserves old payloads.
    #[serde(rename = "fundingSource")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_source: Option<FundingSourcePreview>,
    /// Human labels attached to this wallet; empty when unlabeled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<WalletLabelInfo>>,
    /// Share of total supply this holder owns.
    #[serde(with = "crate::core::number_serializers")]
    pub pct: f64,
    /// Address of the wallet holding the token.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl TokenHolder {
    pub fn builder() -> TokenHolderBuilder {
        <TokenHolderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderBuilder {
    balance_token: Option<f64>,
    balance_token_str: Option<String>,
    balance_usd: Option<f64>,
    balance_usd_str: Option<String>,
    funding_source: Option<FundingSourcePreview>,
    labels: Option<Vec<WalletLabelInfo>>,
    pct: Option<f64>,
    wallet_address: Option<Address>,
}

impl TokenHolderBuilder {
    pub fn balance_token(mut self, value: f64) -> Self {
        self.balance_token = Some(value);
        self
    }

    pub fn balance_token_str(mut self, value: impl Into<String>) -> Self {
        self.balance_token_str = Some(value.into());
        self
    }

    pub fn balance_usd(mut self, value: f64) -> Self {
        self.balance_usd = Some(value);
        self
    }

    pub fn balance_usd_str(mut self, value: impl Into<String>) -> Self {
        self.balance_usd_str = Some(value.into());
        self
    }

    pub fn funding_source(mut self, value: FundingSourcePreview) -> Self {
        self.funding_source = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn pct(mut self, value: f64) -> Self {
        self.pct = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balance_token`](TokenHolderBuilder::balance_token)
    /// - [`balance_token_str`](TokenHolderBuilder::balance_token_str)
    /// - [`balance_usd`](TokenHolderBuilder::balance_usd)
    /// - [`balance_usd_str`](TokenHolderBuilder::balance_usd_str)
    /// - [`pct`](TokenHolderBuilder::pct)
    /// - [`wallet_address`](TokenHolderBuilder::wallet_address)
    pub fn build(self) -> Result<TokenHolder, BuildError> {
        Ok(TokenHolder {
            balance_token: self
                .balance_token
                .ok_or_else(|| BuildError::missing_field("balance_token"))?,
            balance_token_str: self
                .balance_token_str
                .ok_or_else(|| BuildError::missing_field("balance_token_str"))?,
            balance_usd: self
                .balance_usd
                .ok_or_else(|| BuildError::missing_field("balance_usd"))?,
            balance_usd_str: self
                .balance_usd_str
                .ok_or_else(|| BuildError::missing_field("balance_usd_str"))?,
            funding_source: self.funding_source,
            labels: self.labels,
            pct: self.pct.ok_or_else(|| BuildError::missing_field("pct"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
