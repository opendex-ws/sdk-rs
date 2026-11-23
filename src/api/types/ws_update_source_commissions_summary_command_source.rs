pub use crate::prelude::*;

/// Data source to replace; send `commissionsSummary`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceCommissionsSummaryCommandSource {
    #[serde(rename = "commissionsSummary")]
    CommissionsSummary,
}
impl fmt::Display for WsUpdateSourceCommissionsSummaryCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CommissionsSummary => "commissionsSummary",
        };
        write!(f, "{}", s)
    }
}
