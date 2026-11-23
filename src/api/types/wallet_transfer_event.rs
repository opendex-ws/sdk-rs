pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletTransferEvent {
    /// How much was transferred, in whole units of `asset`.
    pub amount: String,
    /// How much was transferred, in the asset's smallest unit.
    #[serde(rename = "amountRaw")]
    pub amount_raw: String,
    /// The asset that was transferred.
    pub asset: WalletTransferAsset,
    /// When the transfer happened.
    #[serde(rename = "blockTime")]
    pub block_time: ReadableTimestamp,
    /// How much to trust the classification.
    pub confidence: WalletTransferEventConfidence,
    /// Address that received the funds.
    #[serde(rename = "destinationAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_address: Option<String>,
    /// Token account the funds arrived in, for token transfers.
    #[serde(rename = "destinationTokenAccount")]
    pub destination_token_account: String,
    /// Whether the wallet received the funds, sent them, or sent them to
    /// itself.
    pub direction: WalletTransferEventDirection,
    /// Identifier of this transfer.
    pub id: String,
    /// Position within the inner instructions, or `-1` when the transfer was
    /// not nested.
    #[serde(rename = "innerInstructionIndex")]
    pub inner_instruction_index: i64,
    /// Position of the instruction within the transaction.
    #[serde(rename = "outerInstructionIndex")]
    pub outer_instruction_index: i64,
    /// Program that made the transfer.
    #[serde(rename = "parentProgram")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_program: Option<String>,
    /// Slot the transfer was confirmed in.
    pub slot: i64,
    /// Address that sent the funds.
    #[serde(rename = "sourceAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_address: Option<String>,
    /// Token account the funds left, for token transfers.
    #[serde(rename = "sourceTokenAccount")]
    pub source_token_account: String,
    /// What the surrounding transaction was doing, such as a swap or a stake.
    #[serde(rename = "transactionActivity")]
    pub transaction_activity: WalletTransferEventTransactionActivity,
    /// Position of the transaction within its block.
    #[serde(rename = "transactionIndex")]
    pub transaction_index: i64,
    /// Signature of the transaction that moved the funds.
    #[serde(rename = "transactionSignature")]
    pub transaction_signature: String,
    /// What part this transfer played in that activity.
    #[serde(rename = "transferClass")]
    pub transfer_class: WalletTransferEventTransferClass,
    /// Position of this transfer within its instruction, when one instruction
    /// moves funds more than once.
    #[serde(rename = "transferOrdinal")]
    pub transfer_ordinal: i64,
}

impl WalletTransferEvent {
    pub fn builder() -> WalletTransferEventBuilder {
        <WalletTransferEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletTransferEventBuilder {
    amount: Option<String>,
    amount_raw: Option<String>,
    asset: Option<WalletTransferAsset>,
    block_time: Option<ReadableTimestamp>,
    confidence: Option<WalletTransferEventConfidence>,
    destination_address: Option<String>,
    destination_token_account: Option<String>,
    direction: Option<WalletTransferEventDirection>,
    id: Option<String>,
    inner_instruction_index: Option<i64>,
    outer_instruction_index: Option<i64>,
    parent_program: Option<String>,
    slot: Option<i64>,
    source_address: Option<String>,
    source_token_account: Option<String>,
    transaction_activity: Option<WalletTransferEventTransactionActivity>,
    transaction_index: Option<i64>,
    transaction_signature: Option<String>,
    transfer_class: Option<WalletTransferEventTransferClass>,
    transfer_ordinal: Option<i64>,
}

impl WalletTransferEventBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn amount_raw(mut self, value: impl Into<String>) -> Self {
        self.amount_raw = Some(value.into());
        self
    }

    pub fn asset(mut self, value: WalletTransferAsset) -> Self {
        self.asset = Some(value);
        self
    }

    pub fn block_time(mut self, value: ReadableTimestamp) -> Self {
        self.block_time = Some(value);
        self
    }

    pub fn confidence(mut self, value: WalletTransferEventConfidence) -> Self {
        self.confidence = Some(value);
        self
    }

    pub fn destination_address(mut self, value: impl Into<String>) -> Self {
        self.destination_address = Some(value.into());
        self
    }

    pub fn destination_token_account(mut self, value: impl Into<String>) -> Self {
        self.destination_token_account = Some(value.into());
        self
    }

    pub fn direction(mut self, value: WalletTransferEventDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn inner_instruction_index(mut self, value: i64) -> Self {
        self.inner_instruction_index = Some(value);
        self
    }

    pub fn outer_instruction_index(mut self, value: i64) -> Self {
        self.outer_instruction_index = Some(value);
        self
    }

    pub fn parent_program(mut self, value: impl Into<String>) -> Self {
        self.parent_program = Some(value.into());
        self
    }

    pub fn slot(mut self, value: i64) -> Self {
        self.slot = Some(value);
        self
    }

    pub fn source_address(mut self, value: impl Into<String>) -> Self {
        self.source_address = Some(value.into());
        self
    }

    pub fn source_token_account(mut self, value: impl Into<String>) -> Self {
        self.source_token_account = Some(value.into());
        self
    }

    pub fn transaction_activity(mut self, value: WalletTransferEventTransactionActivity) -> Self {
        self.transaction_activity = Some(value);
        self
    }

    pub fn transaction_index(mut self, value: i64) -> Self {
        self.transaction_index = Some(value);
        self
    }

    pub fn transaction_signature(mut self, value: impl Into<String>) -> Self {
        self.transaction_signature = Some(value.into());
        self
    }

    pub fn transfer_class(mut self, value: WalletTransferEventTransferClass) -> Self {
        self.transfer_class = Some(value);
        self
    }

    pub fn transfer_ordinal(mut self, value: i64) -> Self {
        self.transfer_ordinal = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletTransferEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](WalletTransferEventBuilder::amount)
    /// - [`amount_raw`](WalletTransferEventBuilder::amount_raw)
    /// - [`asset`](WalletTransferEventBuilder::asset)
    /// - [`block_time`](WalletTransferEventBuilder::block_time)
    /// - [`confidence`](WalletTransferEventBuilder::confidence)
    /// - [`destination_token_account`](WalletTransferEventBuilder::destination_token_account)
    /// - [`direction`](WalletTransferEventBuilder::direction)
    /// - [`id`](WalletTransferEventBuilder::id)
    /// - [`inner_instruction_index`](WalletTransferEventBuilder::inner_instruction_index)
    /// - [`outer_instruction_index`](WalletTransferEventBuilder::outer_instruction_index)
    /// - [`slot`](WalletTransferEventBuilder::slot)
    /// - [`source_token_account`](WalletTransferEventBuilder::source_token_account)
    /// - [`transaction_activity`](WalletTransferEventBuilder::transaction_activity)
    /// - [`transaction_index`](WalletTransferEventBuilder::transaction_index)
    /// - [`transaction_signature`](WalletTransferEventBuilder::transaction_signature)
    /// - [`transfer_class`](WalletTransferEventBuilder::transfer_class)
    /// - [`transfer_ordinal`](WalletTransferEventBuilder::transfer_ordinal)
    pub fn build(self) -> Result<WalletTransferEvent, BuildError> {
        Ok(WalletTransferEvent {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            amount_raw: self
                .amount_raw
                .ok_or_else(|| BuildError::missing_field("amount_raw"))?,
            asset: self
                .asset
                .ok_or_else(|| BuildError::missing_field("asset"))?,
            block_time: self
                .block_time
                .ok_or_else(|| BuildError::missing_field("block_time"))?,
            confidence: self
                .confidence
                .ok_or_else(|| BuildError::missing_field("confidence"))?,
            destination_address: self.destination_address,
            destination_token_account: self
                .destination_token_account
                .ok_or_else(|| BuildError::missing_field("destination_token_account"))?,
            direction: self
                .direction
                .ok_or_else(|| BuildError::missing_field("direction"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            inner_instruction_index: self
                .inner_instruction_index
                .ok_or_else(|| BuildError::missing_field("inner_instruction_index"))?,
            outer_instruction_index: self
                .outer_instruction_index
                .ok_or_else(|| BuildError::missing_field("outer_instruction_index"))?,
            parent_program: self.parent_program,
            slot: self.slot.ok_or_else(|| BuildError::missing_field("slot"))?,
            source_address: self.source_address,
            source_token_account: self
                .source_token_account
                .ok_or_else(|| BuildError::missing_field("source_token_account"))?,
            transaction_activity: self
                .transaction_activity
                .ok_or_else(|| BuildError::missing_field("transaction_activity"))?,
            transaction_index: self
                .transaction_index
                .ok_or_else(|| BuildError::missing_field("transaction_index"))?,
            transaction_signature: self
                .transaction_signature
                .ok_or_else(|| BuildError::missing_field("transaction_signature"))?,
            transfer_class: self
                .transfer_class
                .ok_or_else(|| BuildError::missing_field("transfer_class"))?,
            transfer_ordinal: self
                .transfer_ordinal
                .ok_or_else(|| BuildError::missing_field("transfer_ordinal"))?,
        })
    }
}
