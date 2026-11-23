pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MobileConnectInitRequest {
    /// The initiating desktop's session token. It must exactly match the token used to authenticate this request. It is retained only for the pairing's 120-second lifetime and returned only by a successful single-use claim.
    pub token: String,
}

impl MobileConnectInitRequest {
    pub fn builder() -> MobileConnectInitRequestBuilder {
        <MobileConnectInitRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MobileConnectInitRequestBuilder {
    token: Option<String>,
}

impl MobileConnectInitRequestBuilder {
    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MobileConnectInitRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token`](MobileConnectInitRequestBuilder::token)
    pub fn build(self) -> Result<MobileConnectInitRequest, BuildError> {
        Ok(MobileConnectInitRequest {
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
