pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WalletTokensResponse {
    #[serde(default)]
    pub data: Vec<WalletTokenPnl>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
    #[serde(rename = "walletBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_balance: Option<StringEncodedDecimal>,
}

impl WalletTokensResponse {
    pub fn builder() -> WalletTokensResponseBuilder {
        <WalletTokensResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletTokensResponseBuilder {
    data: Option<Vec<WalletTokenPnl>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
    wallet_balance: Option<StringEncodedDecimal>,
}

impl WalletTokensResponseBuilder {
    pub fn data(mut self, value: Vec<WalletTokenPnl>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn wallet_balance(mut self, value: StringEncodedDecimal) -> Self {
        self.wallet_balance = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletTokensResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WalletTokensResponseBuilder::data)
    /// - [`has_more`](WalletTokensResponseBuilder::has_more)
    /// - [`limit`](WalletTokensResponseBuilder::limit)
    /// - [`page`](WalletTokensResponseBuilder::page)
    pub fn build(self) -> Result<WalletTokensResponse, BuildError> {
        Ok(WalletTokensResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
            wallet_balance: self.wallet_balance,
        })
    }
}
