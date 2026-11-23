pub use crate::prelude::*;

/// A labeled or dev wallet's swap, rendered as a chart marker.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChartMarkerSwap {
    #[serde(flatten)]
    pub token_swap_record_fields: TokenSwapRecord,
    /// Identifier of the swap this marker came from.
    pub id: String,
    /// Labels on this swap's wallet (empty when unlabeled).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<WalletLabelInfo>>,
    /// Address of the wallet that made the swap.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl ChartMarkerSwap {
    pub fn builder() -> ChartMarkerSwapBuilder {
        <ChartMarkerSwapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerSwapBuilder {
    token_swap_record_fields: Option<TokenSwapRecord>,
    id: Option<String>,
    labels: Option<Vec<WalletLabelInfo>>,
    wallet_address: Option<Address>,
}

impl ChartMarkerSwapBuilder {
    pub fn token_swap_record_fields(mut self, value: TokenSwapRecord) -> Self {
        self.token_swap_record_fields = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelInfo>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerSwap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_swap_record_fields`](ChartMarkerSwapBuilder::token_swap_record_fields)
    /// - [`id`](ChartMarkerSwapBuilder::id)
    /// - [`wallet_address`](ChartMarkerSwapBuilder::wallet_address)
    pub fn build(self) -> Result<ChartMarkerSwap, BuildError> {
        Ok(ChartMarkerSwap {
            token_swap_record_fields: self
                .token_swap_record_fields
                .ok_or_else(|| BuildError::missing_field("token_swap_record_fields"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            labels: self.labels,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
