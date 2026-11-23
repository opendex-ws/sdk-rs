pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EvidenceStamp {
    #[serde(rename = "blockHash")]
    pub block_hash: String,
    #[serde(rename = "blockNumber")]
    pub block_number: i64,
    #[serde(rename = "eventTime")]
    pub event_time: i64,
    #[serde(rename = "logIndex")]
    pub log_index: i64,
    #[serde(rename = "observedAt")]
    pub observed_at: i64,
    #[serde(rename = "transactionHash")]
    pub transaction_hash: String,
}

impl EvidenceStamp {
    pub fn builder() -> EvidenceStampBuilder {
        <EvidenceStampBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EvidenceStampBuilder {
    block_hash: Option<String>,
    block_number: Option<i64>,
    event_time: Option<i64>,
    log_index: Option<i64>,
    observed_at: Option<i64>,
    transaction_hash: Option<String>,
}

impl EvidenceStampBuilder {
    pub fn block_hash(mut self, value: impl Into<String>) -> Self {
        self.block_hash = Some(value.into());
        self
    }

    pub fn block_number(mut self, value: i64) -> Self {
        self.block_number = Some(value);
        self
    }

    pub fn event_time(mut self, value: i64) -> Self {
        self.event_time = Some(value);
        self
    }

    pub fn log_index(mut self, value: i64) -> Self {
        self.log_index = Some(value);
        self
    }

    pub fn observed_at(mut self, value: i64) -> Self {
        self.observed_at = Some(value);
        self
    }

    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EvidenceStamp`].
    /// This method will fail if any of the following fields are not set:
    /// - [`block_hash`](EvidenceStampBuilder::block_hash)
    /// - [`block_number`](EvidenceStampBuilder::block_number)
    /// - [`event_time`](EvidenceStampBuilder::event_time)
    /// - [`log_index`](EvidenceStampBuilder::log_index)
    /// - [`observed_at`](EvidenceStampBuilder::observed_at)
    /// - [`transaction_hash`](EvidenceStampBuilder::transaction_hash)
    pub fn build(self) -> Result<EvidenceStamp, BuildError> {
        Ok(EvidenceStamp {
            block_hash: self
                .block_hash
                .ok_or_else(|| BuildError::missing_field("block_hash"))?,
            block_number: self
                .block_number
                .ok_or_else(|| BuildError::missing_field("block_number"))?,
            event_time: self
                .event_time
                .ok_or_else(|| BuildError::missing_field("event_time"))?,
            log_index: self
                .log_index
                .ok_or_else(|| BuildError::missing_field("log_index"))?,
            observed_at: self
                .observed_at
                .ok_or_else(|| BuildError::missing_field("observed_at"))?,
            transaction_hash: self
                .transaction_hash
                .ok_or_else(|| BuildError::missing_field("transaction_hash"))?,
        })
    }
}
