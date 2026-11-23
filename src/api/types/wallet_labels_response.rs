pub use crate::prelude::*;

/// Response of `GET /v2/wallets/labels`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletLabelsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    pub labels: Vec<WalletLabelSummary>,
    /// Total matching labels across every page.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl WalletLabelsResponse {
    pub fn builder() -> WalletLabelsResponseBuilder {
        <WalletLabelsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletLabelsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    labels: Option<Vec<WalletLabelSummary>>,
    total_count: Option<i64>,
}

impl WalletLabelsResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<WalletLabelSummary>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletLabelsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](WalletLabelsResponseBuilder::cursor_pagination_fields)
    /// - [`labels`](WalletLabelsResponseBuilder::labels)
    pub fn build(self) -> Result<WalletLabelsResponse, BuildError> {
        Ok(WalletLabelsResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            labels: self
                .labels
                .ok_or_else(|| BuildError::missing_field("labels"))?,
            total_count: self.total_count,
        })
    }
}
