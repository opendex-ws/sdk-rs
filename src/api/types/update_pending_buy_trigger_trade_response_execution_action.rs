pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdatePendingBuyTriggerTradeResponseExecutionAction {
    #[serde(rename = "UPDATE_PENDING_BUY_TRIGGER")]
    UpdatePendingBuyTrigger,
}
impl fmt::Display for UpdatePendingBuyTriggerTradeResponseExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdatePendingBuyTrigger => "UPDATE_PENDING_BUY_TRIGGER",
        };
        write!(f, "{}", s)
    }
}
