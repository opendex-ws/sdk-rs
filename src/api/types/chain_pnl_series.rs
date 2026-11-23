pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChainPnlSeries {
    pub chain: Chain,
    pub series: PnlSeries,
}

impl ChainPnlSeries {
    pub fn builder() -> ChainPnlSeriesBuilder {
        <ChainPnlSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChainPnlSeriesBuilder {
    chain: Option<Chain>,
    series: Option<PnlSeries>,
}

impl ChainPnlSeriesBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn series(mut self, value: PnlSeries) -> Self {
        self.series = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChainPnlSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ChainPnlSeriesBuilder::chain)
    /// - [`series`](ChainPnlSeriesBuilder::series)
    pub fn build(self) -> Result<ChainPnlSeries, BuildError> {
        Ok(ChainPnlSeries {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            series: self
                .series
                .ok_or_else(|| BuildError::missing_field("series"))?,
        })
    }
}
