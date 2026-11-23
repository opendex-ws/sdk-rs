pub use crate::prelude::*;

/// Response returned when a mobile-connect pairing is created. Encode `pairingId` and `pairingSecret` in the QR code for the phone to scan.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MobileConnectInitResponse {
    /// Pairing validity period in seconds from creation. This value is `120`; after it expires, the pairing cannot be claimed.
    #[serde(rename = "expiresInSecs")]
    pub expires_in_secs: i64,
    /// Opaque identifier for the newly created pairing. Include it with `pairingSecret` in the QR code; the identifier alone cannot claim the pairing.
    #[serde(rename = "pairingId")]
    pub pairing_id: String,
    /// Secret credential for claiming the pairing. Include it with `pairingId` in the QR code, keep it confidential, and do not render it as plain text or reuse it after a successful claim.
    #[serde(rename = "pairingSecret")]
    pub pairing_secret: String,
}

impl MobileConnectInitResponse {
    pub fn builder() -> MobileConnectInitResponseBuilder {
        <MobileConnectInitResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MobileConnectInitResponseBuilder {
    expires_in_secs: Option<i64>,
    pairing_id: Option<String>,
    pairing_secret: Option<String>,
}

impl MobileConnectInitResponseBuilder {
    pub fn expires_in_secs(mut self, value: i64) -> Self {
        self.expires_in_secs = Some(value);
        self
    }

    pub fn pairing_id(mut self, value: impl Into<String>) -> Self {
        self.pairing_id = Some(value.into());
        self
    }

    pub fn pairing_secret(mut self, value: impl Into<String>) -> Self {
        self.pairing_secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MobileConnectInitResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expires_in_secs`](MobileConnectInitResponseBuilder::expires_in_secs)
    /// - [`pairing_id`](MobileConnectInitResponseBuilder::pairing_id)
    /// - [`pairing_secret`](MobileConnectInitResponseBuilder::pairing_secret)
    pub fn build(self) -> Result<MobileConnectInitResponse, BuildError> {
        Ok(MobileConnectInitResponse {
            expires_in_secs: self
                .expires_in_secs
                .ok_or_else(|| BuildError::missing_field("expires_in_secs"))?,
            pairing_id: self
                .pairing_id
                .ok_or_else(|| BuildError::missing_field("pairing_id"))?,
            pairing_secret: self
                .pairing_secret
                .ok_or_else(|| BuildError::missing_field("pairing_secret"))?,
        })
    }
}
