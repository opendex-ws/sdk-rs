pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RingFeedRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(rename = "blockTime")]
    pub block_time: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimals: Option<i64>,
    pub id: String,
    #[serde(rename = "isBot")]
    pub is_bot: bool,
    #[serde(rename = "ixKind")]
    pub ix_kind: String,
    pub kind: RingFeedRowKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver: Option<RingReceiver>,
    /// Wallet that paid the transaction fee when it is not the owner (a relayer). Absent when the owner paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relayer: Option<String>,
    pub slot: i64,
    pub tx: String,
    #[serde(rename = "usdValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd_value: Option<f64>,
    pub wallet: String,
}

impl RingFeedRow {
    pub fn builder() -> RingFeedRowBuilder {
        <RingFeedRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingFeedRowBuilder {
    amount: Option<String>,
    block_time: Option<i64>,
    decimals: Option<i64>,
    id: Option<String>,
    is_bot: Option<bool>,
    ix_kind: Option<String>,
    kind: Option<RingFeedRowKind>,
    mint: Option<String>,
    receiver: Option<RingReceiver>,
    relayer: Option<String>,
    slot: Option<i64>,
    tx: Option<String>,
    usd_value: Option<f64>,
    wallet: Option<String>,
}

impl RingFeedRowBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn block_time(mut self, value: i64) -> Self {
        self.block_time = Some(value);
        self
    }

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_bot(mut self, value: bool) -> Self {
        self.is_bot = Some(value);
        self
    }

    pub fn ix_kind(mut self, value: impl Into<String>) -> Self {
        self.ix_kind = Some(value.into());
        self
    }

    pub fn kind(mut self, value: RingFeedRowKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn mint(mut self, value: impl Into<String>) -> Self {
        self.mint = Some(value.into());
        self
    }

    pub fn receiver(mut self, value: RingReceiver) -> Self {
        self.receiver = Some(value);
        self
    }

    pub fn relayer(mut self, value: impl Into<String>) -> Self {
        self.relayer = Some(value.into());
        self
    }

    pub fn slot(mut self, value: i64) -> Self {
        self.slot = Some(value);
        self
    }

    pub fn tx(mut self, value: impl Into<String>) -> Self {
        self.tx = Some(value.into());
        self
    }

    pub fn usd_value(mut self, value: f64) -> Self {
        self.usd_value = Some(value);
        self
    }

    pub fn wallet(mut self, value: impl Into<String>) -> Self {
        self.wallet = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingFeedRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`block_time`](RingFeedRowBuilder::block_time)
    /// - [`id`](RingFeedRowBuilder::id)
    /// - [`is_bot`](RingFeedRowBuilder::is_bot)
    /// - [`ix_kind`](RingFeedRowBuilder::ix_kind)
    /// - [`kind`](RingFeedRowBuilder::kind)
    /// - [`slot`](RingFeedRowBuilder::slot)
    /// - [`tx`](RingFeedRowBuilder::tx)
    /// - [`wallet`](RingFeedRowBuilder::wallet)
    pub fn build(self) -> Result<RingFeedRow, BuildError> {
        Ok(RingFeedRow {
            amount: self.amount,
            block_time: self.block_time.ok_or_else(|| BuildError::missing_field("block_time"))?,
            decimals: self.decimals,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_bot: self.is_bot.ok_or_else(|| BuildError::missing_field("is_bot"))?,
            ix_kind: self.ix_kind.ok_or_else(|| BuildError::missing_field("ix_kind"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            mint: self.mint,
            receiver: self.receiver,
            relayer: self.relayer,
            slot: self.slot.ok_or_else(|| BuildError::missing_field("slot"))?,
            tx: self.tx.ok_or_else(|| BuildError::missing_field("tx"))?,
            usd_value: self.usd_value,
            wallet: self.wallet.ok_or_else(|| BuildError::missing_field("wallet"))?,
        })
    }
}
