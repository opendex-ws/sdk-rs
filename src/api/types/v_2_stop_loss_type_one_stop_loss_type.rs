pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum V2StopLossTypeOneStopLossType {
    #[serde(rename = "TRAILING")]
    Trailing,
}
impl fmt::Display for V2StopLossTypeOneStopLossType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Trailing => "TRAILING",
        };
        write!(f, "{}", s)
    }
}
