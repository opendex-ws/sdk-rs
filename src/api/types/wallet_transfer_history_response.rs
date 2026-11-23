pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletTransferHistoryResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Chain the wallet is on.
    pub chain: WalletTransferHistoryResponseChain,
    #[serde(rename = "committedThrough")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub committed_through: Option<ReadableTimestamp>,
    /// How far back the history reaches. Transfers before this are not
    /// retained.
    #[serde(rename = "coverageStart")]
    pub coverage_start: ReadableTimestamp,
    /// Transfers for this page, newest first.
    pub items: Vec<WalletTransferEvent>,
    /// How many days of history are retained.
    #[serde(rename = "retentionDays")]
    pub retention_days: i64,
    /// Address of the wallet the history is for.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl WalletTransferHistoryResponse {
    pub fn builder() -> WalletTransferHistoryResponseBuilder {
        <WalletTransferHistoryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletTransferHistoryResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    chain: Option<WalletTransferHistoryResponseChain>,
    committed_through: Option<ReadableTimestamp>,
    coverage_start: Option<ReadableTimestamp>,
    items: Option<Vec<WalletTransferEvent>>,
    retention_days: Option<i64>,
    wallet_address: Option<Address>,
}

impl WalletTransferHistoryResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: WalletTransferHistoryResponseChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn committed_through(mut self, value: ReadableTimestamp) -> Self {
        self.committed_through = Some(value);
        self
    }

    pub fn coverage_start(mut self, value: ReadableTimestamp) -> Self {
        self.coverage_start = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<WalletTransferEvent>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn retention_days(mut self, value: i64) -> Self {
        self.retention_days = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletTransferHistoryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](WalletTransferHistoryResponseBuilder::cursor_pagination_fields)
    /// - [`chain`](WalletTransferHistoryResponseBuilder::chain)
    /// - [`coverage_start`](WalletTransferHistoryResponseBuilder::coverage_start)
    /// - [`items`](WalletTransferHistoryResponseBuilder::items)
    /// - [`retention_days`](WalletTransferHistoryResponseBuilder::retention_days)
    /// - [`wallet_address`](WalletTransferHistoryResponseBuilder::wallet_address)
    pub fn build(self) -> Result<WalletTransferHistoryResponse, BuildError> {
        Ok(WalletTransferHistoryResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            committed_through: self.committed_through,
            coverage_start: self
                .coverage_start
                .ok_or_else(|| BuildError::missing_field("coverage_start"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
            retention_days: self
                .retention_days
                .ok_or_else(|| BuildError::missing_field("retention_days"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
