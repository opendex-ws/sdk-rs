pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalWebhookWarning {
    #[serde(rename = "callerAvatarUpdateFailed")]
    CallerAvatarUpdateFailed,
}
impl fmt::Display for CustomSignalWebhookWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CallerAvatarUpdateFailed => "callerAvatarUpdateFailed",
        };
        write!(f, "{}", s)
    }
}
