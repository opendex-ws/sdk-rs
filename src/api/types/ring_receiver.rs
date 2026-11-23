pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RingReceiver {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    pub kind: RingReceiverKind,
}

impl RingReceiver {
    pub fn builder() -> RingReceiverBuilder {
        <RingReceiverBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingReceiverBuilder {
    address: Option<String>,
    kind: Option<RingReceiverKind>,
}

impl RingReceiverBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn kind(mut self, value: RingReceiverKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingReceiver`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](RingReceiverBuilder::kind)
    pub fn build(self) -> Result<RingReceiver, BuildError> {
        Ok(RingReceiver {
            address: self.address,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
