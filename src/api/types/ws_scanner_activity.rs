pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsScannerActivity {
    #[serde(rename = "fiveMin")]
    #[serde(default)]
    pub five_min: WsScannerActivityWindow,
    #[serde(rename = "oneHour")]
    #[serde(default)]
    pub one_hour: WsScannerActivityWindow,
    #[serde(rename = "sixHours")]
    #[serde(default)]
    pub six_hours: WsScannerActivityWindow,
    #[serde(rename = "twentyFourHours")]
    #[serde(default)]
    pub twenty_four_hours: WsScannerActivityWindow,
}

impl WsScannerActivity {
    pub fn builder() -> WsScannerActivityBuilder {
        <WsScannerActivityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsScannerActivityBuilder {
    five_min: Option<WsScannerActivityWindow>,
    one_hour: Option<WsScannerActivityWindow>,
    six_hours: Option<WsScannerActivityWindow>,
    twenty_four_hours: Option<WsScannerActivityWindow>,
}

impl WsScannerActivityBuilder {
    pub fn five_min(mut self, value: WsScannerActivityWindow) -> Self {
        self.five_min = Some(value);
        self
    }

    pub fn one_hour(mut self, value: WsScannerActivityWindow) -> Self {
        self.one_hour = Some(value);
        self
    }

    pub fn six_hours(mut self, value: WsScannerActivityWindow) -> Self {
        self.six_hours = Some(value);
        self
    }

    pub fn twenty_four_hours(mut self, value: WsScannerActivityWindow) -> Self {
        self.twenty_four_hours = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsScannerActivity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`five_min`](WsScannerActivityBuilder::five_min)
    /// - [`one_hour`](WsScannerActivityBuilder::one_hour)
    /// - [`six_hours`](WsScannerActivityBuilder::six_hours)
    /// - [`twenty_four_hours`](WsScannerActivityBuilder::twenty_four_hours)
    pub fn build(self) -> Result<WsScannerActivity, BuildError> {
        Ok(WsScannerActivity {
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
