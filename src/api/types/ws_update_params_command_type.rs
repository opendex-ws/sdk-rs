pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateParamsCommandType {
    #[serde(rename = "update_params")]
    UpdateParams,
}
impl fmt::Display for WsUpdateParamsCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateParams => "update_params",
        };
        write!(f, "{}", s)
    }
}
