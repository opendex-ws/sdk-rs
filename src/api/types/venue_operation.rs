pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum VenueOperation {
    WithdrawalOperation(WithdrawalOperation),

    HyperliquidWithdrawalOperation(HyperliquidWithdrawalOperation),

    FundingOperation(FundingOperation),
}

impl VenueOperation {
    pub fn is_withdrawal_operation(&self) -> bool {
        matches!(self, Self::WithdrawalOperation(_))
    }

    pub fn is_hyperliquid_withdrawal_operation(&self) -> bool {
        matches!(self, Self::HyperliquidWithdrawalOperation(_))
    }

    pub fn is_funding_operation(&self) -> bool {
        matches!(self, Self::FundingOperation(_))
    }

    pub fn as_withdrawal_operation(&self) -> Option<&WithdrawalOperation> {
        match self {
            Self::WithdrawalOperation(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_withdrawal_operation(self) -> Option<WithdrawalOperation> {
        match self {
            Self::WithdrawalOperation(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_hyperliquid_withdrawal_operation(&self) -> Option<&HyperliquidWithdrawalOperation> {
        match self {
            Self::HyperliquidWithdrawalOperation(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_hyperliquid_withdrawal_operation(self) -> Option<HyperliquidWithdrawalOperation> {
        match self {
            Self::HyperliquidWithdrawalOperation(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_funding_operation(&self) -> Option<&FundingOperation> {
        match self {
            Self::FundingOperation(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_funding_operation(self) -> Option<FundingOperation> {
        match self {
            Self::FundingOperation(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for VenueOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WithdrawalOperation(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::HyperliquidWithdrawalOperation(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::FundingOperation(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
