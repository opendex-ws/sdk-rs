pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MobileConnectClaimRequest {
    /// Pairing identifier from the scanned QR code. Send it as a UUID string with the matching `pairingSecret`; leading and trailing whitespace is ignored. An invalid UUID produces a malformed-request error.
    #[serde(rename = "pairingId")]
    pub pairing_id: String,
    /// Pairing secret from the scanned QR code. Send it with the matching `pairingId` to authenticate the unauthenticated claim request; leading and trailing whitespace is ignored, and a mismatched or otherwise unusable secret returns a not-found error.
    #[serde(rename = "pairingSecret")]
    pub pairing_secret: String,
}

impl MobileConnectClaimRequest {
    pub fn builder() -> MobileConnectClaimRequestBuilder {
        <MobileConnectClaimRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MobileConnectClaimRequestBuilder {
    pairing_id: Option<String>,
    pairing_secret: Option<String>,
}

impl MobileConnectClaimRequestBuilder {
    pub fn pairing_id(mut self, value: impl Into<String>) -> Self {
        self.pairing_id = Some(value.into());
        self
    }

    pub fn pairing_secret(mut self, value: impl Into<String>) -> Self {
        self.pairing_secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MobileConnectClaimRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pairing_id`](MobileConnectClaimRequestBuilder::pairing_id)
    /// - [`pairing_secret`](MobileConnectClaimRequestBuilder::pairing_secret)
    pub fn build(self) -> Result<MobileConnectClaimRequest, BuildError> {
        Ok(MobileConnectClaimRequest {
            pairing_id: self
                .pairing_id
                .ok_or_else(|| BuildError::missing_field("pairing_id"))?,
            pairing_secret: self
                .pairing_secret
                .ok_or_else(|| BuildError::missing_field("pairing_secret"))?,
        })
    }
}
