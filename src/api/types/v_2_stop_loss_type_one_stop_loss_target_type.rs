pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum V2StopLossTypeOneStopLossTargetType {
    #[serde(rename = "MARKETCAP")]
    Marketcap,
}
impl fmt::Display for V2StopLossTypeOneStopLossTargetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Marketcap => "MARKETCAP",
        };
        write!(f, "{}", s)
    }
}
