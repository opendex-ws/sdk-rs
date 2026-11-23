pub use crate::prelude::*;

/// A record of a failed swap or automated-buy attempt, including when and where it failed, the token and trade context, and the reported error.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TransactionErrorResponse {
    /// Name of the caller behind an auto-buy attempt. Copy-trade failures leave it out.
    #[serde(rename = "callerName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_name: Option<String>,
    /// Chain the failure happened on.
    pub chain: Chain,
    /// Name of the wallet behind a copy-trade attempt.
    #[serde(rename = "copyWalletName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_wallet_name: Option<String>,
    /// When the failure happened.
    #[serde(rename = "createdAt")]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// Message explaining why the swap failed.
    pub error: String,
    /// Direction of the failed swap.
    pub side: SwapType,
    /// What triggered the failed attempt, such as `AUTOBUY` or `COPYTRADE`.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<String>,
    /// Identifier of the failed swap. `0` when the failure happened before a swap existed.
    #[serde(rename = "swapId")]
    pub swap_id: i64,
    /// Address of the token involved.
    #[serde(rename = "tokenAddress")]
    pub token_address: Address,
    /// Name of the token involved.
    #[serde(rename = "tokenName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_name: Option<String>,
    /// Ticker symbol of the token involved.
    #[serde(rename = "tokenSymbol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_symbol: Option<String>,
    /// Identifier of the parent trade. `0` when the failure happened before a trade existed.
    #[serde(rename = "tradeId")]
    pub trade_id: i64,
    /// On-chain transaction hash, once the swap was submitted. Auto-buy failures never have one.
    #[serde(rename = "transactionHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_hash: Option<String>,
}

impl TransactionErrorResponse {
    pub fn builder() -> TransactionErrorResponseBuilder {
        <TransactionErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransactionErrorResponseBuilder {
    caller_name: Option<String>,
    chain: Option<Chain>,
    copy_wallet_name: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    error: Option<String>,
    side: Option<SwapType>,
    source_type: Option<String>,
    swap_id: Option<i64>,
    token_address: Option<Address>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    trade_id: Option<i64>,
    transaction_hash: Option<String>,
}

impl TransactionErrorResponseBuilder {
    pub fn caller_name(mut self, value: impl Into<String>) -> Self {
        self.caller_name = Some(value.into());
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn copy_wallet_name(mut self, value: impl Into<String>) -> Self {
        self.copy_wallet_name = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn side(mut self, value: SwapType) -> Self {
        self.side = Some(value);
        self
    }

    pub fn source_type(mut self, value: impl Into<String>) -> Self {
        self.source_type = Some(value.into());
        self
    }

    pub fn swap_id(mut self, value: i64) -> Self {
        self.swap_id = Some(value);
        self
    }

    pub fn token_address(mut self, value: Address) -> Self {
        self.token_address = Some(value);
        self
    }

    pub fn token_name(mut self, value: impl Into<String>) -> Self {
        self.token_name = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    pub fn trade_id(mut self, value: i64) -> Self {
        self.trade_id = Some(value);
        self
    }

    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TransactionErrorResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](TransactionErrorResponseBuilder::chain)
    /// - [`created_at`](TransactionErrorResponseBuilder::created_at)
    /// - [`error`](TransactionErrorResponseBuilder::error)
    /// - [`side`](TransactionErrorResponseBuilder::side)
    /// - [`swap_id`](TransactionErrorResponseBuilder::swap_id)
    /// - [`token_address`](TransactionErrorResponseBuilder::token_address)
    /// - [`trade_id`](TransactionErrorResponseBuilder::trade_id)
    pub fn build(self) -> Result<TransactionErrorResponse, BuildError> {
        Ok(TransactionErrorResponse {
            caller_name: self.caller_name,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            copy_wallet_name: self.copy_wallet_name,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            source_type: self.source_type,
            swap_id: self
                .swap_id
                .ok_or_else(|| BuildError::missing_field("swap_id"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_name: self.token_name,
            token_symbol: self.token_symbol,
            trade_id: self
                .trade_id
                .ok_or_else(|| BuildError::missing_field("trade_id"))?,
            transaction_hash: self.transaction_hash,
        })
    }
}
