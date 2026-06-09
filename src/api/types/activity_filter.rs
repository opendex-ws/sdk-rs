pub use crate::prelude::*;

/// Trading activity filters across different time windows. Tokens must match all specified windows.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ActivityFilter {
    #[serde(rename = "fiveMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub five_min: Option<ActivityWindow>,
    #[serde(rename = "oneHour")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_hour: Option<ActivityWindow>,
    #[serde(rename = "sixHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub six_hours: Option<ActivityWindow>,
    #[serde(rename = "twentyFourHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twenty_four_hours: Option<ActivityWindow>,
}

impl ActivityFilter {
    pub fn builder() -> ActivityFilterBuilder {
        <ActivityFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActivityFilterBuilder {
    five_min: Option<ActivityWindow>,
    one_hour: Option<ActivityWindow>,
    six_hours: Option<ActivityWindow>,
    twenty_four_hours: Option<ActivityWindow>,
}

impl ActivityFilterBuilder {
    pub fn five_min(mut self, value: ActivityWindow) -> Self {
        self.five_min = Some(value);
        self
    }

    pub fn one_hour(mut self, value: ActivityWindow) -> Self {
        self.one_hour = Some(value);
        self
    }

    pub fn six_hours(mut self, value: ActivityWindow) -> Self {
        self.six_hours = Some(value);
        self
    }

    pub fn twenty_four_hours(mut self, value: ActivityWindow) -> Self {
        self.twenty_four_hours = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ActivityFilter`].
    pub fn build(self) -> Result<ActivityFilter, BuildError> {
        Ok(ActivityFilter {
            five_min: self.five_min,
            one_hour: self.one_hour,
            six_hours: self.six_hours,
            twenty_four_hours: self.twenty_four_hours,
        })
    }
}
