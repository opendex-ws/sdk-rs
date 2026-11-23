pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletFundingResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Chain the wallet is on.
    pub chain: WalletFundingResponseChain,
    /// Funding transfers for this page, newest first.
    pub items: Vec<FundingEvent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<FundingSummary>,
    /// Address of the wallet the funding history is for.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl WalletFundingResponse {
    pub fn builder() -> WalletFundingResponseBuilder {
        <WalletFundingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletFundingResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    chain: Option<WalletFundingResponseChain>,
    items: Option<Vec<FundingEvent>>,
    summary: Option<FundingSummary>,
    wallet_address: Option<Address>,
}

impl WalletFundingResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: WalletFundingResponseChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<FundingEvent>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn summary(mut self, value: FundingSummary) -> Self {
        self.summary = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletFundingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](WalletFundingResponseBuilder::cursor_pagination_fields)
    /// - [`chain`](WalletFundingResponseBuilder::chain)
    /// - [`items`](WalletFundingResponseBuilder::items)
    /// - [`wallet_address`](WalletFundingResponseBuilder::wallet_address)
    pub fn build(self) -> Result<WalletFundingResponse, BuildError> {
        Ok(WalletFundingResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
            summary: self.summary,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
