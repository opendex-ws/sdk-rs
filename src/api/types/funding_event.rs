pub use crate::prelude::*;

/// Decimal-safe amount type: string.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct FundingEvent {
    /// How much was transferred, in whole units of `asset`.
    pub amount: String,
    /// How much was transferred, in the asset's smallest unit.
    #[serde(rename = "amountRaw")]
    pub amount_raw: String,
    /// The asset that was transferred.
    pub asset: FundingAsset,
    /// When the transfer happened.
    #[serde(rename = "blockTime")]
    pub block_time: ReadableTimestamp,
    /// How much to trust that this transfer really funded the wallet.
    pub confidence: FundingEventConfidence,
    /// Address that received the funds.
    #[serde(rename = "destinationAddress")]
    pub destination_address: String,
    /// Identifier of this transfer.
    pub id: String,
    /// Position within the inner instructions, or `-1` when the transfer was
    /// not nested.
    #[serde(rename = "innerInstructionIndex")]
    pub inner_instruction_index: i64,
    #[serde(rename = "labelEvidence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_evidence: Option<FundingLabelEvidence>,
    /// Position of the instruction within the transaction.
    #[serde(rename = "outerInstructionIndex")]
    pub outer_instruction_index: i64,
    /// Slot the transfer was confirmed in.
    pub slot: i64,
    /// Address that sent the funds.
    #[serde(rename = "sourceAddress")]
    pub source_address: String,
    /// Position of the transaction within its block.
    #[serde(rename = "transactionIndex")]
    pub transaction_index: i64,
    /// Signature of the transaction that moved the funds.
    #[serde(rename = "transactionSignature")]
    pub transaction_signature: String,
    /// Position of this transfer within its instruction, when one instruction
    /// moves funds more than once.
    #[serde(rename = "transferOrdinal")]
    pub transfer_ordinal: i64,
}

impl FundingEvent {
    pub fn builder() -> FundingEventBuilder {
        <FundingEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingEventBuilder {
    amount: Option<String>,
    amount_raw: Option<String>,
    asset: Option<FundingAsset>,
    block_time: Option<ReadableTimestamp>,
    confidence: Option<FundingEventConfidence>,
    destination_address: Option<String>,
    id: Option<String>,
    inner_instruction_index: Option<i64>,
    label_evidence: Option<FundingLabelEvidence>,
    outer_instruction_index: Option<i64>,
    slot: Option<i64>,
    source_address: Option<String>,
    transaction_index: Option<i64>,
    transaction_signature: Option<String>,
    transfer_ordinal: Option<i64>,
}

impl FundingEventBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn amount_raw(mut self, value: impl Into<String>) -> Self {
        self.amount_raw = Some(value.into());
        self
    }

    pub fn asset(mut self, value: FundingAsset) -> Self {
        self.asset = Some(value);
        self
    }

    pub fn block_time(mut self, value: ReadableTimestamp) -> Self {
        self.block_time = Some(value);
        self
    }

    pub fn confidence(mut self, value: FundingEventConfidence) -> Self {
        self.confidence = Some(value);
        self
    }

    pub fn destination_address(mut self, value: impl Into<String>) -> Self {
        self.destination_address = Some(value.into());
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

    pub fn label_evidence(mut self, value: FundingLabelEvidence) -> Self {
        self.label_evidence = Some(value);
        self
    }

    pub fn outer_instruction_index(mut self, value: i64) -> Self {
        self.outer_instruction_index = Some(value);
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

    pub fn transaction_index(mut self, value: i64) -> Self {
        self.transaction_index = Some(value);
        self
    }

    pub fn transaction_signature(mut self, value: impl Into<String>) -> Self {
        self.transaction_signature = Some(value.into());
        self
    }

    pub fn transfer_ordinal(mut self, value: i64) -> Self {
        self.transfer_ordinal = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FundingEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](FundingEventBuilder::amount)
    /// - [`amount_raw`](FundingEventBuilder::amount_raw)
    /// - [`asset`](FundingEventBuilder::asset)
    /// - [`block_time`](FundingEventBuilder::block_time)
    /// - [`confidence`](FundingEventBuilder::confidence)
    /// - [`destination_address`](FundingEventBuilder::destination_address)
    /// - [`id`](FundingEventBuilder::id)
    /// - [`inner_instruction_index`](FundingEventBuilder::inner_instruction_index)
    /// - [`outer_instruction_index`](FundingEventBuilder::outer_instruction_index)
    /// - [`slot`](FundingEventBuilder::slot)
    /// - [`source_address`](FundingEventBuilder::source_address)
    /// - [`transaction_index`](FundingEventBuilder::transaction_index)
    /// - [`transaction_signature`](FundingEventBuilder::transaction_signature)
    /// - [`transfer_ordinal`](FundingEventBuilder::transfer_ordinal)
    pub fn build(self) -> Result<FundingEvent, BuildError> {
        Ok(FundingEvent {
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
            destination_address: self
                .destination_address
                .ok_or_else(|| BuildError::missing_field("destination_address"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            inner_instruction_index: self
                .inner_instruction_index
                .ok_or_else(|| BuildError::missing_field("inner_instruction_index"))?,
            label_evidence: self.label_evidence,
            outer_instruction_index: self
                .outer_instruction_index
                .ok_or_else(|| BuildError::missing_field("outer_instruction_index"))?,
            slot: self.slot.ok_or_else(|| BuildError::missing_field("slot"))?,
            source_address: self
                .source_address
                .ok_or_else(|| BuildError::missing_field("source_address"))?,
            transaction_index: self
                .transaction_index
                .ok_or_else(|| BuildError::missing_field("transaction_index"))?,
            transaction_signature: self
                .transaction_signature
                .ok_or_else(|| BuildError::missing_field("transaction_signature"))?,
            transfer_ordinal: self
                .transfer_ordinal
                .ok_or_else(|| BuildError::missing_field("transfer_ordinal"))?,
        })
    }
}
