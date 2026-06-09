pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PriceInfo {
    #[serde(default)]
    pub peg: StringEncodedDecimal,
    #[serde(default)]
    pub usd: StringEncodedDecimal,
}

impl PriceInfo {
    pub fn builder() -> PriceInfoBuilder {
        <PriceInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PriceInfoBuilder {
    peg: Option<StringEncodedDecimal>,
    usd: Option<StringEncodedDecimal>,
}

impl PriceInfoBuilder {
    pub fn peg(mut self, value: StringEncodedDecimal) -> Self {
        self.peg = Some(value);
        self
    }

    pub fn usd(mut self, value: StringEncodedDecimal) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PriceInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`peg`](PriceInfoBuilder::peg)
    /// - [`usd`](PriceInfoBuilder::usd)
    pub fn build(self) -> Result<PriceInfo, BuildError> {
        Ok(PriceInfo {
            peg: self.peg.ok_or_else(|| BuildError::missing_field("peg"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
