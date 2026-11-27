pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RingsWalletResponse {
    pub address: String,
    pub balances: Vec<RingsWalletBalance>,
    pub counts: RingsWalletCounts,
    pub deposits: Vec<RingFeedRow>,
    #[serde(rename = "firstSeen")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen: Option<i64>,
    #[serde(rename = "isBot")]
    pub is_bot: bool,
    pub linked: Vec<RingsLinkRow>,
    pub paid: Vec<RingsWalletPaidRow>,
    #[serde(rename = "paidBy")]
    pub paid_by: Vec<RingsWalletPaidByRow>,
    pub pool: RingsWalletPool,
    #[serde(rename = "registeredAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_at: Option<i64>,
    pub withdrawals: Vec<RingFeedRow>,
}

impl RingsWalletResponse {
    pub fn builder() -> RingsWalletResponseBuilder {
        <RingsWalletResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsWalletResponseBuilder {
    address: Option<String>,
    balances: Option<Vec<RingsWalletBalance>>,
    counts: Option<RingsWalletCounts>,
    deposits: Option<Vec<RingFeedRow>>,
    first_seen: Option<i64>,
    is_bot: Option<bool>,
    linked: Option<Vec<RingsLinkRow>>,
    paid: Option<Vec<RingsWalletPaidRow>>,
    paid_by: Option<Vec<RingsWalletPaidByRow>>,
    pool: Option<RingsWalletPool>,
    registered_at: Option<i64>,
    withdrawals: Option<Vec<RingFeedRow>>,
}

impl RingsWalletResponseBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn balances(mut self, value: Vec<RingsWalletBalance>) -> Self {
        self.balances = Some(value);
        self
    }

    pub fn counts(mut self, value: RingsWalletCounts) -> Self {
        self.counts = Some(value);
        self
    }

    pub fn deposits(mut self, value: Vec<RingFeedRow>) -> Self {
        self.deposits = Some(value);
        self
    }

    pub fn first_seen(mut self, value: i64) -> Self {
        self.first_seen = Some(value);
        self
    }

    pub fn is_bot(mut self, value: bool) -> Self {
        self.is_bot = Some(value);
        self
    }

    pub fn linked(mut self, value: Vec<RingsLinkRow>) -> Self {
        self.linked = Some(value);
        self
    }

    pub fn paid(mut self, value: Vec<RingsWalletPaidRow>) -> Self {
        self.paid = Some(value);
        self
    }

    pub fn paid_by(mut self, value: Vec<RingsWalletPaidByRow>) -> Self {
        self.paid_by = Some(value);
        self
    }

    pub fn pool(mut self, value: RingsWalletPool) -> Self {
        self.pool = Some(value);
        self
    }

    pub fn registered_at(mut self, value: i64) -> Self {
        self.registered_at = Some(value);
        self
    }

    pub fn withdrawals(mut self, value: Vec<RingFeedRow>) -> Self {
        self.withdrawals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsWalletResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](RingsWalletResponseBuilder::address)
    /// - [`balances`](RingsWalletResponseBuilder::balances)
    /// - [`counts`](RingsWalletResponseBuilder::counts)
    /// - [`deposits`](RingsWalletResponseBuilder::deposits)
    /// - [`is_bot`](RingsWalletResponseBuilder::is_bot)
    /// - [`linked`](RingsWalletResponseBuilder::linked)
    /// - [`paid`](RingsWalletResponseBuilder::paid)
    /// - [`paid_by`](RingsWalletResponseBuilder::paid_by)
    /// - [`pool`](RingsWalletResponseBuilder::pool)
    /// - [`withdrawals`](RingsWalletResponseBuilder::withdrawals)
    pub fn build(self) -> Result<RingsWalletResponse, BuildError> {
        Ok(RingsWalletResponse {
            address: self.address.ok_or_else(|| BuildError::missing_field("address"))?,
            balances: self.balances.ok_or_else(|| BuildError::missing_field("balances"))?,
            counts: self.counts.ok_or_else(|| BuildError::missing_field("counts"))?,
            deposits: self.deposits.ok_or_else(|| BuildError::missing_field("deposits"))?,
            first_seen: self.first_seen,
            is_bot: self.is_bot.ok_or_else(|| BuildError::missing_field("is_bot"))?,
            linked: self.linked.ok_or_else(|| BuildError::missing_field("linked"))?,
            paid: self.paid.ok_or_else(|| BuildError::missing_field("paid"))?,
            paid_by: self.paid_by.ok_or_else(|| BuildError::missing_field("paid_by"))?,
            pool: self.pool.ok_or_else(|| BuildError::missing_field("pool"))?,
            registered_at: self.registered_at,
            withdrawals: self.withdrawals.ok_or_else(|| BuildError::missing_field("withdrawals"))?,
        })
    }
}
