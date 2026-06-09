pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ParticipantsResponse {
    #[serde(default)]
    pub data: Vec<SenderEntry>,
}

impl ParticipantsResponse {
    pub fn builder() -> ParticipantsResponseBuilder {
        <ParticipantsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ParticipantsResponseBuilder {
    data: Option<Vec<SenderEntry>>,
}

impl ParticipantsResponseBuilder {
    pub fn data(mut self, value: Vec<SenderEntry>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ParticipantsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ParticipantsResponseBuilder::data)
    pub fn build(self) -> Result<ParticipantsResponse, BuildError> {
        Ok(ParticipantsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
