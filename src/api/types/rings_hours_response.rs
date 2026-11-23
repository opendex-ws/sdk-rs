pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RingsHoursResponse {
    pub hours: Vec<RingsHour>,
}

impl RingsHoursResponse {
    pub fn builder() -> RingsHoursResponseBuilder {
        <RingsHoursResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsHoursResponseBuilder {
    hours: Option<Vec<RingsHour>>,
}

impl RingsHoursResponseBuilder {
    pub fn hours(mut self, value: Vec<RingsHour>) -> Self {
        self.hours = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsHoursResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`hours`](RingsHoursResponseBuilder::hours)
    pub fn build(self) -> Result<RingsHoursResponse, BuildError> {
        Ok(RingsHoursResponse {
            hours: self
                .hours
                .ok_or_else(|| BuildError::missing_field("hours"))?,
        })
    }
}
