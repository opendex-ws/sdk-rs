pub use crate::prelude::*;

/// The authenticated user's saved trade presets in slots S1, S2, and S3. An unconfigured slot is `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradePresetsResponse {
    /// Preset saved in slot `S1`, or `null` when the slot is empty.
    #[serde(rename = "S1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s1: Option<TradePreset>,
    /// Preset saved in slot `S2`, or `null` when the slot is empty.
    #[serde(rename = "S2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s2: Option<TradePreset>,
    /// Preset saved in slot `S3`, or `null` when the slot is empty.
    #[serde(rename = "S3")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s3: Option<TradePreset>,
}

impl TradePresetsResponse {
    pub fn builder() -> TradePresetsResponseBuilder {
        <TradePresetsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradePresetsResponseBuilder {
    s1: Option<TradePreset>,
    s2: Option<TradePreset>,
    s3: Option<TradePreset>,
}

impl TradePresetsResponseBuilder {
    pub fn s1(mut self, value: TradePreset) -> Self {
        self.s1 = Some(value);
        self
    }

    pub fn s2(mut self, value: TradePreset) -> Self {
        self.s2 = Some(value);
        self
    }

    pub fn s3(mut self, value: TradePreset) -> Self {
        self.s3 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradePresetsResponse`].
    pub fn build(self) -> Result<TradePresetsResponse, BuildError> {
        Ok(TradePresetsResponse {
            s1: self.s1,
            s2: self.s2,
            s3: self.s3,
        })
    }
}
