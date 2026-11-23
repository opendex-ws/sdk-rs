pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddressPnlSeries {
    pub address: String,
    pub chain: Chain,
    pub series: PnlSeries,
}

impl AddressPnlSeries {
    pub fn builder() -> AddressPnlSeriesBuilder {
        <AddressPnlSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddressPnlSeriesBuilder {
    address: Option<String>,
    chain: Option<Chain>,
    series: Option<PnlSeries>,
}

impl AddressPnlSeriesBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn series(mut self, value: PnlSeries) -> Self {
        self.series = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddressPnlSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](AddressPnlSeriesBuilder::address)
    /// - [`chain`](AddressPnlSeriesBuilder::chain)
    /// - [`series`](AddressPnlSeriesBuilder::series)
    pub fn build(self) -> Result<AddressPnlSeries, BuildError> {
        Ok(AddressPnlSeries {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            series: self
                .series
                .ok_or_else(|| BuildError::missing_field("series"))?,
        })
    }
}
