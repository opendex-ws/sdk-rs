pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsClientMessageThreeAction {
    #[serde(rename = "cancel")]
    Cancel,
}
impl fmt::Display for WsClientMessageThreeAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Cancel => "cancel",
        };
        write!(f, "{}", s)
    }
}
