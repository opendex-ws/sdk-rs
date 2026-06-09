pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DailyMaxMultiplier {
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub date: DateTime<FixedOffset>,
    #[serde(default)]
    pub multiplier: StringEncodedDecimal,
}

impl DailyMaxMultiplier {
    pub fn builder() -> DailyMaxMultiplierBuilder {
        <DailyMaxMultiplierBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DailyMaxMultiplierBuilder {
    date: Option<DateTime<FixedOffset>>,
    multiplier: Option<StringEncodedDecimal>,
}

impl DailyMaxMultiplierBuilder {
    pub fn date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.date = Some(value);
        self
    }

    pub fn multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.multiplier = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DailyMaxMultiplier`].
    /// This method will fail if any of the following fields are not set:
    /// - [`date`](DailyMaxMultiplierBuilder::date)
    /// - [`multiplier`](DailyMaxMultiplierBuilder::multiplier)
    pub fn build(self) -> Result<DailyMaxMultiplier, BuildError> {
        Ok(DailyMaxMultiplier {
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
            multiplier: self
                .multiplier
                .ok_or_else(|| BuildError::missing_field("multiplier"))?,
        })
    }
}
