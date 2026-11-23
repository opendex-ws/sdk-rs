pub use crate::prelude::*;

/// Response of `GET /v2/wallets/labeled`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LabeledWalletsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Total matching wallets across every page.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    pub wallets: Vec<LabeledWallet>,
}

impl LabeledWalletsResponse {
    pub fn builder() -> LabeledWalletsResponseBuilder {
        <LabeledWalletsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LabeledWalletsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    total_count: Option<i64>,
    wallets: Option<Vec<LabeledWallet>>,
}

impl LabeledWalletsResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<LabeledWallet>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LabeledWalletsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](LabeledWalletsResponseBuilder::cursor_pagination_fields)
    /// - [`wallets`](LabeledWalletsResponseBuilder::wallets)
    pub fn build(self) -> Result<LabeledWalletsResponse, BuildError> {
        Ok(LabeledWalletsResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            total_count: self.total_count,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
