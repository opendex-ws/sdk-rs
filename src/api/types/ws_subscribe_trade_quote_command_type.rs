pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeTradeQuoteCommandType {
    #[serde(rename = "subscribe")]
    Subscribe,
}
impl fmt::Display for WsSubscribeTradeQuoteCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Subscribe => "subscribe",
        };
        write!(f, "{}", s)
    }
}
