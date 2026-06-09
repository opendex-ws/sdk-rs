pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsClientMessageFour {
    pub r#type: WsClientMessageFourType,
}

impl WsClientMessageFour {
    pub fn builder() -> WsClientMessageFourBuilder {
        <WsClientMessageFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsClientMessageFourBuilder {
    r#type: Option<WsClientMessageFourType>,
}

impl WsClientMessageFourBuilder {
    pub fn r#type(mut self, value: WsClientMessageFourType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsClientMessageFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](WsClientMessageFourBuilder::r#type)
    pub fn build(self) -> Result<WsClientMessageFour, BuildError> {
        Ok(WsClientMessageFour {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
