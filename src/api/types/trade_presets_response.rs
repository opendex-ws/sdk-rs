pub use crate::prelude::*;

/// The authenticated user's saved trade presets in slots S1, S2, and S3. An unconfigured slot is `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradePresetsResponse {
    /// Preset saved in slot `S1`, or `null` when the slot is empty.
    #[serde(rename = "S1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s_1: Option<TradePreset>,
    /// Preset saved in slot `S2`, or `null` when the slot is empty.
    #[serde(rename = "S2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s_2: Option<TradePreset>,
    /// Preset saved in slot `S3`, or `null` when the slot is empty.
    #[serde(rename = "S3")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s_3: Option<TradePreset>,
}

impl TradePresetsResponse {
    pub fn builder() -> TradePresetsResponseBuilder {
        <TradePresetsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradePresetsResponseBuilder {
    s_1: Option<TradePreset>,
    s_2: Option<TradePreset>,
    s_3: Option<TradePreset>,
}

impl TradePresetsResponseBuilder {
    pub fn s_1(mut self, value: TradePreset) -> Self {
        self.s_1 = Some(value);
        self
    }

    pub fn s_2(mut self, value: TradePreset) -> Self {
        self.s_2 = Some(value);
        self
    }

    pub fn s_3(mut self, value: TradePreset) -> Self {
        self.s_3 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradePresetsResponse`].
    pub fn build(self) -> Result<TradePresetsResponse, BuildError> {
        Ok(TradePresetsResponse {
            s_1: self.s_1,
            s_2: self.s_2,
            s_3: self.s_3,
        })
    }
}
