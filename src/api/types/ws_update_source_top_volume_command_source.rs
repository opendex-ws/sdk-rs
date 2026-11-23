pub use crate::prelude::*;

/// Identifies the subscription source to replace. This command accepts only `"topVolume"`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTopVolumeCommandSource {
    #[serde(rename = "topVolume")]
    TopVolume,
}
impl fmt::Display for WsUpdateSourceTopVolumeCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TopVolume => "topVolume",
        };
        write!(f, "{}", s)
    }
}
