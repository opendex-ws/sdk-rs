pub use crate::prelude::*;

/// Combines independent token activity criteria for the last 5 minutes, 1 hour, 6 hours, and 24 hours. Omitted or `null` periods impose no constraints.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenActivityFilter {
    /// Activity criteria for the last 5 minutes. Every populated window applies.
    #[serde(rename = "fiveMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub five_min: Option<TokenActivityWindowFilter>,
    /// Activity criteria for the last hour. Every populated window applies.
    #[serde(rename = "oneHour")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_hour: Option<TokenActivityWindowFilter>,
    /// Activity criteria for the last 6 hours. Every populated window applies.
    #[serde(rename = "sixHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub six_hours: Option<TokenActivityWindowFilter>,
    /// Activity criteria for the last 24 hours. Every populated window applies.
    #[serde(rename = "twentyFourHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twenty_four_hours: Option<TokenActivityWindowFilter>,
}

impl TokenActivityFilter {
    pub fn builder() -> TokenActivityFilterBuilder {
        <TokenActivityFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenActivityFilterBuilder {
    five_min: Option<TokenActivityWindowFilter>,
    one_hour: Option<TokenActivityWindowFilter>,
    six_hours: Option<TokenActivityWindowFilter>,
    twenty_four_hours: Option<TokenActivityWindowFilter>,
}

impl TokenActivityFilterBuilder {
    pub fn five_min(mut self, value: TokenActivityWindowFilter) -> Self {
        self.five_min = Some(value);
        self
    }

    pub fn one_hour(mut self, value: TokenActivityWindowFilter) -> Self {
        self.one_hour = Some(value);
        self
    }

    pub fn six_hours(mut self, value: TokenActivityWindowFilter) -> Self {
        self.six_hours = Some(value);
        self
    }

    pub fn twenty_four_hours(mut self, value: TokenActivityWindowFilter) -> Self {
        self.twenty_four_hours = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenActivityFilter`].
    pub fn build(self) -> Result<TokenActivityFilter, BuildError> {
        Ok(TokenActivityFilter {
            five_min: self.five_min,
            one_hour: self.one_hour,
            six_hours: self.six_hours,
            twenty_four_hours: self.twenty_four_hours,
        })
    }
}
