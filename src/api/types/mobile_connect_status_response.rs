pub use crate::prelude::*;

/// Response from polling the status of a desktop-initiated mobile pairing. The status identifies whether the pairing is awaiting a claim, has been claimed, or is no longer usable.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MobileConnectStatusResponse {
    /// Current pairing state: `PENDING` (not yet claimed), `CLAIMED` (claimed by the mobile device), or `EXPIRED` (no longer claimable).
    pub status: MobileConnectStatus,
}

impl MobileConnectStatusResponse {
    pub fn builder() -> MobileConnectStatusResponseBuilder {
        <MobileConnectStatusResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MobileConnectStatusResponseBuilder {
    status: Option<MobileConnectStatus>,
}

impl MobileConnectStatusResponseBuilder {
    pub fn status(mut self, value: MobileConnectStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MobileConnectStatusResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](MobileConnectStatusResponseBuilder::status)
    pub fn build(self) -> Result<MobileConnectStatusResponse, BuildError> {
        Ok(MobileConnectStatusResponse {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
