pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum V2StopLossTypeZeroStopLossType {
    #[serde(rename = "NORMAL")]
    Normal,
}
impl fmt::Display for V2StopLossTypeZeroStopLossType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Normal => "NORMAL",
        };
        write!(f, "{}", s)
    }
}
