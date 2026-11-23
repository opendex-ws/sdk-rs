pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsSeriesPoint {
    #[serde(rename = "solIn")]
    pub sol_in: String,
    #[serde(rename = "solOut")]
    pub sol_out: String,
    #[serde(rename = "solPool")]
    pub sol_pool: String,
    pub t: i64,
    #[serde(rename = "transfersToOthers")]
    pub transfers_to_others: i64,
    #[serde(rename = "transfersToSelf")]
    pub transfers_to_self: i64,
    #[serde(rename = "txPeople")]
    pub tx_people: i64,
    #[serde(rename = "usdcIn")]
    pub usdc_in: String,
    #[serde(rename = "usdcOut")]
    pub usdc_out: String,
    #[serde(rename = "usdcPool")]
    pub usdc_pool: String,
}

impl RingsSeriesPoint {
    pub fn builder() -> RingsSeriesPointBuilder {
        <RingsSeriesPointBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSeriesPointBuilder {
    sol_in: Option<String>,
    sol_out: Option<String>,
    sol_pool: Option<String>,
    t: Option<i64>,
    transfers_to_others: Option<i64>,
    transfers_to_self: Option<i64>,
    tx_people: Option<i64>,
    usdc_in: Option<String>,
    usdc_out: Option<String>,
    usdc_pool: Option<String>,
}

impl RingsSeriesPointBuilder {
    pub fn sol_in(mut self, value: impl Into<String>) -> Self {
        self.sol_in = Some(value.into());
        self
    }

    pub fn sol_out(mut self, value: impl Into<String>) -> Self {
        self.sol_out = Some(value.into());
        self
    }

    pub fn sol_pool(mut self, value: impl Into<String>) -> Self {
        self.sol_pool = Some(value.into());
        self
    }

    pub fn t(mut self, value: i64) -> Self {
        self.t = Some(value);
        self
    }

    pub fn transfers_to_others(mut self, value: i64) -> Self {
        self.transfers_to_others = Some(value);
        self
    }

    pub fn transfers_to_self(mut self, value: i64) -> Self {
        self.transfers_to_self = Some(value);
        self
    }

    pub fn tx_people(mut self, value: i64) -> Self {
        self.tx_people = Some(value);
        self
    }

    pub fn usdc_in(mut self, value: impl Into<String>) -> Self {
        self.usdc_in = Some(value.into());
        self
    }

    pub fn usdc_out(mut self, value: impl Into<String>) -> Self {
        self.usdc_out = Some(value.into());
        self
    }

    pub fn usdc_pool(mut self, value: impl Into<String>) -> Self {
        self.usdc_pool = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RingsSeriesPoint`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sol_in`](RingsSeriesPointBuilder::sol_in)
    /// - [`sol_out`](RingsSeriesPointBuilder::sol_out)
    /// - [`sol_pool`](RingsSeriesPointBuilder::sol_pool)
    /// - [`t`](RingsSeriesPointBuilder::t)
    /// - [`transfers_to_others`](RingsSeriesPointBuilder::transfers_to_others)
    /// - [`transfers_to_self`](RingsSeriesPointBuilder::transfers_to_self)
    /// - [`tx_people`](RingsSeriesPointBuilder::tx_people)
    /// - [`usdc_in`](RingsSeriesPointBuilder::usdc_in)
    /// - [`usdc_out`](RingsSeriesPointBuilder::usdc_out)
    /// - [`usdc_pool`](RingsSeriesPointBuilder::usdc_pool)
    pub fn build(self) -> Result<RingsSeriesPoint, BuildError> {
        Ok(RingsSeriesPoint {
            sol_in: self
                .sol_in
                .ok_or_else(|| BuildError::missing_field("sol_in"))?,
            sol_out: self
                .sol_out
                .ok_or_else(|| BuildError::missing_field("sol_out"))?,
            sol_pool: self
                .sol_pool
                .ok_or_else(|| BuildError::missing_field("sol_pool"))?,
            t: self.t.ok_or_else(|| BuildError::missing_field("t"))?,
            transfers_to_others: self
                .transfers_to_others
                .ok_or_else(|| BuildError::missing_field("transfers_to_others"))?,
            transfers_to_self: self
                .transfers_to_self
                .ok_or_else(|| BuildError::missing_field("transfers_to_self"))?,
            tx_people: self
                .tx_people
                .ok_or_else(|| BuildError::missing_field("tx_people"))?,
            usdc_in: self
                .usdc_in
                .ok_or_else(|| BuildError::missing_field("usdc_in"))?,
            usdc_out: self
                .usdc_out
                .ok_or_else(|| BuildError::missing_field("usdc_out"))?,
            usdc_pool: self
                .usdc_pool
                .ok_or_else(|| BuildError::missing_field("usdc_pool"))?,
        })
    }
}
