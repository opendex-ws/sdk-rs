pub use crate::prelude::*;

/// Response returned to the phone after a successful one-time pairing claim. It contains the desktop session token for use as the phone’s bearer credential.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MobileConnectClaimResponse {
    /// Opaque session token relayed from the desktop. Store it securely and send it as a bearer credential on authenticated requests from the phone.
    pub token: String,
}

impl MobileConnectClaimResponse {
    pub fn builder() -> MobileConnectClaimResponseBuilder {
        <MobileConnectClaimResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MobileConnectClaimResponseBuilder {
    token: Option<String>,
}

impl MobileConnectClaimResponseBuilder {
    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MobileConnectClaimResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token`](MobileConnectClaimResponseBuilder::token)
    pub fn build(self) -> Result<MobileConnectClaimResponse, BuildError> {
        Ok(MobileConnectClaimResponse {
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
