pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BuiltinCaller {
    /// The caller identifier. Use this value in `sources.callers` when creating a user list via `POST /v2/user-list`,
    /// or as `identifier` with `type: CALL` when creating an autobuy bot via `POST /v2/autobuy`.
    #[serde(rename = "callerId")]
    #[serde(default)]
    pub caller_id: String,
    #[serde(default)]
    pub losses: i64,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    #[serde(rename = "totalCalls")]
    #[serde(default)]
    pub total_calls: i64,
    #[serde(rename = "winRate")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub win_rate: f64,
    #[serde(default)]
    pub wins: i64,
}

impl BuiltinCaller {
    pub fn builder() -> BuiltinCallerBuilder {
        <BuiltinCallerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuiltinCallerBuilder {
    caller_id: Option<String>,
    losses: Option<i64>,
    name: Option<String>,
    photo_id: Option<String>,
    total_calls: Option<i64>,
    win_rate: Option<f64>,
    wins: Option<i64>,
}

impl BuiltinCallerBuilder {
    pub fn caller_id(mut self, value: impl Into<String>) -> Self {
        self.caller_id = Some(value.into());
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn total_calls(mut self, value: i64) -> Self {
        self.total_calls = Some(value);
        self
    }

    pub fn win_rate(mut self, value: f64) -> Self {
        self.win_rate = Some(value);
        self
    }

    pub fn wins(mut self, value: i64) -> Self {
        self.wins = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuiltinCaller`].
    /// This method will fail if any of the following fields are not set:
    /// - [`caller_id`](BuiltinCallerBuilder::caller_id)
    /// - [`losses`](BuiltinCallerBuilder::losses)
    /// - [`name`](BuiltinCallerBuilder::name)
    /// - [`total_calls`](BuiltinCallerBuilder::total_calls)
    /// - [`win_rate`](BuiltinCallerBuilder::win_rate)
    /// - [`wins`](BuiltinCallerBuilder::wins)
    pub fn build(self) -> Result<BuiltinCaller, BuildError> {
        Ok(BuiltinCaller {
            caller_id: self
                .caller_id
                .ok_or_else(|| BuildError::missing_field("caller_id"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            total_calls: self
                .total_calls
                .ok_or_else(|| BuildError::missing_field("total_calls"))?,
            win_rate: self
                .win_rate
                .ok_or_else(|| BuildError::missing_field("win_rate"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
