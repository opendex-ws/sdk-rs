pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TradeSettingsSellSlippagePct {
    SlippageAuto(SlippageAuto),

    Percent(Percent),
}

impl TradeSettingsSellSlippagePct {
    pub fn is_slippage_auto(&self) -> bool {
        matches!(self, Self::SlippageAuto(_))
    }

    pub fn is_percent(&self) -> bool {
        matches!(self, Self::Percent(_))
    }

    pub fn as_slippage_auto(&self) -> Option<&SlippageAuto> {
        match self {
            Self::SlippageAuto(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_slippage_auto(self) -> Option<SlippageAuto> {
        match self {
            Self::SlippageAuto(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_percent(&self) -> Option<&Percent> {
        match self {
            Self::Percent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_percent(self) -> Option<Percent> {
        match self {
            Self::Percent(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TradeSettingsSellSlippagePct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SlippageAuto(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::Percent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
