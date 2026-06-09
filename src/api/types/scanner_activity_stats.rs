pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerActivityStats {
    #[serde(rename = "fiveMin")]
    #[serde(default)]
    pub five_min: ScannerActivityWindow,
    #[serde(rename = "oneHour")]
    #[serde(default)]
    pub one_hour: ScannerActivityWindow,
    #[serde(rename = "sixHours")]
    #[serde(default)]
    pub six_hours: ScannerActivityWindow,
    #[serde(rename = "twentyFourHours")]
    #[serde(default)]
    pub twenty_four_hours: ScannerActivityWindow,
}

impl ScannerActivityStats {
    pub fn builder() -> ScannerActivityStatsBuilder {
        <ScannerActivityStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerActivityStatsBuilder {
    five_min: Option<ScannerActivityWindow>,
    one_hour: Option<ScannerActivityWindow>,
    six_hours: Option<ScannerActivityWindow>,
    twenty_four_hours: Option<ScannerActivityWindow>,
}

impl ScannerActivityStatsBuilder {
    pub fn five_min(mut self, value: ScannerActivityWindow) -> Self {
        self.five_min = Some(value);
        self
    }

    pub fn one_hour(mut self, value: ScannerActivityWindow) -> Self {
        self.one_hour = Some(value);
        self
    }

    pub fn six_hours(mut self, value: ScannerActivityWindow) -> Self {
        self.six_hours = Some(value);
        self
    }

    pub fn twenty_four_hours(mut self, value: ScannerActivityWindow) -> Self {
        self.twenty_four_hours = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerActivityStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`five_min`](ScannerActivityStatsBuilder::five_min)
    /// - [`one_hour`](ScannerActivityStatsBuilder::one_hour)
    /// - [`six_hours`](ScannerActivityStatsBuilder::six_hours)
    /// - [`twenty_four_hours`](ScannerActivityStatsBuilder::twenty_four_hours)
    pub fn build(self) -> Result<ScannerActivityStats, BuildError> {
        Ok(ScannerActivityStats {
            five_min: self
                .five_min
                .ok_or_else(|| BuildError::missing_field("five_min"))?,
            one_hour: self
                .one_hour
                .ok_or_else(|| BuildError::missing_field("one_hour"))?,
            six_hours: self
                .six_hours
                .ok_or_else(|| BuildError::missing_field("six_hours"))?,
            twenty_four_hours: self
                .twenty_four_hours
                .ok_or_else(|| BuildError::missing_field("twenty_four_hours"))?,
        })
    }
}
