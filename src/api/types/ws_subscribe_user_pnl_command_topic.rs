pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeUserPnlCommandTopic {
    #[serde(rename = "USER_PNL")]
    UserPnl,
}
impl fmt::Display for WsSubscribeUserPnlCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserPnl => "USER_PNL",
        };
        write!(f, "{}", s)
    }
}
