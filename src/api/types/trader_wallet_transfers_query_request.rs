pub use crate::prelude::*;

/// Query parameters for trader_wallet_transfers
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TraderWalletTransfersQueryRequest {
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum transfers in the page, from 1 through 100. Defaults to 25; 0 and values above 100 are rejected with 400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Only return transfers in this direction: `incoming`, `outgoing`, or `self` (`selfTransfer` is accepted as an alias). Responses always emit the direction as `selfTransfer`. Omit it to include every direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Only return transfers of this class, such as `direct_transfer` or
    /// `swap_leg`. Omit it to include every class.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    /// Only return transfers of this asset kind: `sol` or `token`. Omit it to
    /// include both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    /// Only return transfers of the token with this mint. Omit it to include
    /// every token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// Inclusive lower event-time bound as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Exclusive upper event-time bound as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl TraderWalletTransfersQueryRequest {
    pub fn builder() -> TraderWalletTransfersQueryRequestBuilder {
        <TraderWalletTransfersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderWalletTransfersQueryRequestBuilder {
    cursor: Option<String>,
    limit: Option<i64>,
    direction: Option<String>,
    class: Option<String>,
    asset: Option<String>,
    mint: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

impl TraderWalletTransfersQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn direction(mut self, value: impl Into<String>) -> Self {
        self.direction = Some(value.into());
        self
    }

    pub fn class(mut self, value: impl Into<String>) -> Self {
        self.class = Some(value.into());
        self
    }

    pub fn asset(mut self, value: impl Into<String>) -> Self {
        self.asset = Some(value.into());
        self
    }

    pub fn mint(mut self, value: impl Into<String>) -> Self {
        self.mint = Some(value.into());
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TraderWalletTransfersQueryRequest`].
    pub fn build(self) -> Result<TraderWalletTransfersQueryRequest, BuildError> {
        Ok(TraderWalletTransfersQueryRequest {
            cursor: self.cursor,
            limit: self.limit,
            direction: self.direction,
            class: self.class,
            asset: self.asset,
            mint: self.mint,
            from: self.from,
            to: self.to,
        })
    }
}

