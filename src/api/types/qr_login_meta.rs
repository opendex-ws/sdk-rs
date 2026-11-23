pub use crate::prelude::*;

/// Metadata identifying the current state of a Telegram QR-login session.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QrLoginMeta {
    /// Current Telegram QR-login state: `new_qr` indicates that a QR code is available, `success` indicates that login completed, `password_required` indicates that a Telegram cloud password is needed, `invalid_password` indicates that the submitted password was rejected, and `error` indicates that login failed.
    #[serde(rename = "qrStatus")]
    pub qr_status: QrLoginStatus,
}

impl QrLoginMeta {
    pub fn builder() -> QrLoginMetaBuilder {
        <QrLoginMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QrLoginMetaBuilder {
    qr_status: Option<QrLoginStatus>,
}

impl QrLoginMetaBuilder {
    pub fn qr_status(mut self, value: QrLoginStatus) -> Self {
        self.qr_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QrLoginMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`qr_status`](QrLoginMetaBuilder::qr_status)
    pub fn build(self) -> Result<QrLoginMeta, BuildError> {
        Ok(QrLoginMeta {
            qr_status: self
                .qr_status
                .ok_or_else(|| BuildError::missing_field("qr_status"))?,
        })
    }
}
