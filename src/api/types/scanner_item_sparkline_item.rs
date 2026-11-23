pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerItemSparklineItem {
    /// Price of the token in USD at this point.
    #[serde(with = "crate::core::number_serializers")]
    pub value: f64,
    /// Exact decimal string for `value`.
    #[serde(rename = "valueStr")]
    pub value_str: String,
}

impl ScannerItemSparklineItem {
    pub fn builder() -> ScannerItemSparklineItemBuilder {
        <ScannerItemSparklineItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerItemSparklineItemBuilder {
    value: Option<f64>,
    value_str: Option<String>,
}

impl ScannerItemSparklineItemBuilder {
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn value_str(mut self, value: impl Into<String>) -> Self {
        self.value_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerItemSparklineItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](ScannerItemSparklineItemBuilder::value)
    /// - [`value_str`](ScannerItemSparklineItemBuilder::value_str)
    pub fn build(self) -> Result<ScannerItemSparklineItem, BuildError> {
        Ok(ScannerItemSparklineItem {
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
            value_str: self
                .value_str
                .ok_or_else(|| BuildError::missing_field("value_str"))?,
        })
    }
}
