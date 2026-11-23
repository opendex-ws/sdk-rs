pub use crate::prelude::*;

/// Fee balances and claim readiness of the managed wallet on one EVM chain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AffiliateChainWithdrawalSummary {
    pub assets: Vec<AffiliateFeeAssetBalance>,
    pub chain: AffiliateClaimChain,
    #[serde(rename = "estimatedGasCost")]
    pub estimated_gas_cost: EstimatedGasCost,
    #[serde(rename = "gasMode")]
    pub gas_mode: AffiliateGasMode,
    /// Managed wallet that receives the claim.
    pub recipient: String,
}

impl AffiliateChainWithdrawalSummary {
    pub fn builder() -> AffiliateChainWithdrawalSummaryBuilder {
        <AffiliateChainWithdrawalSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AffiliateChainWithdrawalSummaryBuilder {
    assets: Option<Vec<AffiliateFeeAssetBalance>>,
    chain: Option<AffiliateClaimChain>,
    estimated_gas_cost: Option<EstimatedGasCost>,
    gas_mode: Option<AffiliateGasMode>,
    recipient: Option<String>,
}

impl AffiliateChainWithdrawalSummaryBuilder {
    pub fn assets(mut self, value: Vec<AffiliateFeeAssetBalance>) -> Self {
        self.assets = Some(value);
        self
    }

    pub fn chain(mut self, value: AffiliateClaimChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn estimated_gas_cost(mut self, value: EstimatedGasCost) -> Self {
        self.estimated_gas_cost = Some(value);
        self
    }

    pub fn gas_mode(mut self, value: AffiliateGasMode) -> Self {
        self.gas_mode = Some(value);
        self
    }

    pub fn recipient(mut self, value: impl Into<String>) -> Self {
        self.recipient = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AffiliateChainWithdrawalSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`assets`](AffiliateChainWithdrawalSummaryBuilder::assets)
    /// - [`chain`](AffiliateChainWithdrawalSummaryBuilder::chain)
    /// - [`estimated_gas_cost`](AffiliateChainWithdrawalSummaryBuilder::estimated_gas_cost)
    /// - [`gas_mode`](AffiliateChainWithdrawalSummaryBuilder::gas_mode)
    /// - [`recipient`](AffiliateChainWithdrawalSummaryBuilder::recipient)
    pub fn build(self) -> Result<AffiliateChainWithdrawalSummary, BuildError> {
        Ok(AffiliateChainWithdrawalSummary {
            assets: self
                .assets
                .ok_or_else(|| BuildError::missing_field("assets"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            estimated_gas_cost: self
                .estimated_gas_cost
                .ok_or_else(|| BuildError::missing_field("estimated_gas_cost"))?,
            gas_mode: self
                .gas_mode
                .ok_or_else(|| BuildError::missing_field("gas_mode"))?,
            recipient: self
                .recipient
                .ok_or_else(|| BuildError::missing_field("recipient"))?,
        })
    }
}
