pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum V2StopLossTypeZeroStopLossTargetType {
    #[serde(rename = "MARKETCAP")]
    Marketcap,
}
impl fmt::Display for V2StopLossTypeZeroStopLossTargetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Marketcap => "MARKETCAP",
        };
        write!(f, "{}", s)
    }
}
