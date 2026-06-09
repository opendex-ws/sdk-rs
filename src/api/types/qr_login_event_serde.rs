pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "eventType")]
#[non_exhaustive]
pub enum QrLoginEventSerde {
    #[serde(rename = "new_qr")]
    #[non_exhaustive]
    NewQr {
        #[serde(rename = "qrCodeUrl")]
        #[serde(default)]
        qr_code_url: String,
        #[serde(rename = "sessionId")]
        #[serde(default)]
        session_id: String,
    },

    #[serde(rename = "success")]
    #[non_exhaustive]
    Success {
        #[serde(rename = "phoneNumber")]
        #[serde(default)]
        phone_number: String,
        #[serde(rename = "sessionId")]
        #[serde(default)]
        session_id: String,
    },

    #[serde(rename = "password_required")]
    #[non_exhaustive]
    PasswordRequired {
        #[serde(rename = "sessionId")]
        #[serde(default)]
        session_id: String,
    },

    #[serde(rename = "invalid_password")]
    #[non_exhaustive]
    InvalidPassword {
        #[serde(rename = "sessionId")]
        #[serde(default)]
        session_id: String,
    },

    #[serde(rename = "error")]
    #[non_exhaustive]
    Error {
        #[serde(rename = "errorMessage")]
        #[serde(default)]
        error_message: String,
        #[serde(rename = "sessionId")]
        #[serde(default)]
        session_id: String,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl QrLoginEventSerde {
    pub fn new_qr(qr_code_url: String, session_id: String) -> Self {
        Self::NewQr {
            qr_code_url,
            session_id,
        }
    }

    pub fn success(phone_number: String, session_id: String) -> Self {
        Self::Success {
            phone_number,
            session_id,
        }
    }

    pub fn password_required(session_id: String) -> Self {
        Self::PasswordRequired { session_id }
    }

    pub fn invalid_password(session_id: String) -> Self {
        Self::InvalidPassword { session_id }
    }

    pub fn error(error_message: String, session_id: String) -> Self {
        Self::Error {
            error_message,
            session_id,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
