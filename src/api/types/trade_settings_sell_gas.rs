pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TradeSettingsSellGas {
    GasPreset(GasPreset),

    NativePriorityFee(NativePriorityFee),
}

impl TradeSettingsSellGas {
    pub fn is_gas_preset(&self) -> bool {
        matches!(self, Self::GasPreset(_))
    }

    pub fn is_native_priority_fee(&self) -> bool {
        matches!(self, Self::NativePriorityFee(_))
    }

    pub fn as_gas_preset(&self) -> Option<&GasPreset> {
        match self {
            Self::GasPreset(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_gas_preset(self) -> Option<GasPreset> {
        match self {
            Self::GasPreset(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_native_priority_fee(&self) -> Option<&NativePriorityFee> {
        match self {
            Self::NativePriorityFee(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_native_priority_fee(self) -> Option<NativePriorityFee> {
        match self {
            Self::NativePriorityFee(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TradeSettingsSellGas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GasPreset(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::NativePriorityFee(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
