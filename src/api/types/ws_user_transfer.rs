pub use crate::prelude::*;

/// Confirmed deposit or withdraw payload on `user:{userId}` without a nested event name.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUserTransfer {
    #[serde(rename = "blockNumber")]
    pub block_number: i64,
    #[serde(rename = "chainId")]
    pub chain_id: String,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    pub from: TransferAddressDetails,
    #[serde(rename = "idempotencyKey")]
    pub idempotency_key: String,
    #[serde(rename = "logIndex")]
    pub log_index: i64,
    #[serde(rename = "processedAt")]
    pub processed_at: i64,
    pub to: TransferAddressDetails,
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    #[serde(rename = "tokenRawAmount")]
    pub token_raw_amount: String,
    #[serde(rename = "txHash")]
    pub tx_hash: String,
    #[serde(rename = "usdValue")]
    pub usd_value: String,
}

impl WsUserTransfer {
    pub fn builder() -> WsUserTransferBuilder {
        <WsUserTransferBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTransferBuilder {
    block_number: Option<i64>,
    chain_id: Option<String>,
    created_at: Option<i64>,
    from: Option<TransferAddressDetails>,
    idempotency_key: Option<String>,
    log_index: Option<i64>,
    processed_at: Option<i64>,
    to: Option<TransferAddressDetails>,
    token_address: Option<String>,
    token_raw_amount: Option<String>,
    tx_hash: Option<String>,
    usd_value: Option<String>,
}

impl WsUserTransferBuilder {
    pub fn block_number(mut self, value: i64) -> Self {
        self.block_number = Some(value);
        self
    }

    pub fn chain_id(mut self, value: impl Into<String>) -> Self {
        self.chain_id = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: i64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn from(mut self, value: TransferAddressDetails) -> Self {
        self.from = Some(value);
        self
    }

    pub fn idempotency_key(mut self, value: impl Into<String>) -> Self {
        self.idempotency_key = Some(value.into());
        self
    }

    pub fn log_index(mut self, value: i64) -> Self {
        self.log_index = Some(value);
        self
    }

    pub fn processed_at(mut self, value: i64) -> Self {
        self.processed_at = Some(value);
        self
    }

    pub fn to(mut self, value: TransferAddressDetails) -> Self {
        self.to = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_raw_amount(mut self, value: impl Into<String>) -> Self {
        self.token_raw_amount = Some(value.into());
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    pub fn usd_value(mut self, value: impl Into<String>) -> Self {
        self.usd_value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserTransfer`].
    /// This method will fail if any of the following fields are not set:
    /// - [`block_number`](WsUserTransferBuilder::block_number)
    /// - [`chain_id`](WsUserTransferBuilder::chain_id)
    /// - [`created_at`](WsUserTransferBuilder::created_at)
    /// - [`from`](WsUserTransferBuilder::from)
    /// - [`idempotency_key`](WsUserTransferBuilder::idempotency_key)
    /// - [`log_index`](WsUserTransferBuilder::log_index)
    /// - [`processed_at`](WsUserTransferBuilder::processed_at)
    /// - [`to`](WsUserTransferBuilder::to)
    /// - [`token_address`](WsUserTransferBuilder::token_address)
    /// - [`token_raw_amount`](WsUserTransferBuilder::token_raw_amount)
    /// - [`tx_hash`](WsUserTransferBuilder::tx_hash)
    /// - [`usd_value`](WsUserTransferBuilder::usd_value)
    pub fn build(self) -> Result<WsUserTransfer, BuildError> {
        Ok(WsUserTransfer {
            block_number: self
                .block_number
                .ok_or_else(|| BuildError::missing_field("block_number"))?,
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            idempotency_key: self
                .idempotency_key
                .ok_or_else(|| BuildError::missing_field("idempotency_key"))?,
            log_index: self
                .log_index
                .ok_or_else(|| BuildError::missing_field("log_index"))?,
            processed_at: self
                .processed_at
                .ok_or_else(|| BuildError::missing_field("processed_at"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_raw_amount: self
                .token_raw_amount
                .ok_or_else(|| BuildError::missing_field("token_raw_amount"))?,
            tx_hash: self
                .tx_hash
                .ok_or_else(|| BuildError::missing_field("tx_hash"))?,
            usd_value: self
                .usd_value
                .ok_or_else(|| BuildError::missing_field("usd_value"))?,
        })
    }
}
