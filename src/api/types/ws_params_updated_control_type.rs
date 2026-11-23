pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsParamsUpdatedControlType {
    #[serde(rename = "params_updated")]
    ParamsUpdated,
}
impl fmt::Display for WsParamsUpdatedControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ParamsUpdated => "params_updated",
        };
        write!(f, "{}", s)
    }
}
