pub use crate::prelude::*;

/// Response of `GET /v2/wallets/subscriptions`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LabeledWalletSubscriptionsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Total curated wallets across every page.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    pub wallets: Vec<LabeledWallet>,
}

impl LabeledWalletSubscriptionsResponse {
    pub fn builder() -> LabeledWalletSubscriptionsResponseBuilder {
        <LabeledWalletSubscriptionsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LabeledWalletSubscriptionsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    total_count: Option<i64>,
    wallets: Option<Vec<LabeledWallet>>,
}

impl LabeledWalletSubscriptionsResponseBuilder {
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

    /// Consumes the builder and constructs a [`LabeledWalletSubscriptionsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](LabeledWalletSubscriptionsResponseBuilder::cursor_pagination_fields)
    /// - [`wallets`](LabeledWalletSubscriptionsResponseBuilder::wallets)
    pub fn build(self) -> Result<LabeledWalletSubscriptionsResponse, BuildError> {
        Ok(LabeledWalletSubscriptionsResponse {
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
