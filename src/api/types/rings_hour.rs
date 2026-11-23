pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsHour {
    pub hour: i64,
    pub tx: i64,
}

impl RingsHour {
    pub fn builder() -> RingsHourBuilder {
        <RingsHourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsHourBuilder {
    hour: Option<i64>,
    tx: Option<i64>,
}

impl RingsHourBuilder {
    pub fn hour(mut self, value: i64) -> Self {
        self.hour = Some(value);
        self
    }

    pub fn tx(mut self, value: i64) -> Self {
        self.tx = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsHour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`hour`](RingsHourBuilder::hour)
    /// - [`tx`](RingsHourBuilder::tx)
    pub fn build(self) -> Result<RingsHour, BuildError> {
        Ok(RingsHour {
            hour: self.hour.ok_or_else(|| BuildError::missing_field("hour"))?,
            tx: self.tx.ok_or_else(|| BuildError::missing_field("tx"))?,
        })
    }
}
