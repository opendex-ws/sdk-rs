pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CustomSignalFilterField {
    CustomSignalStringFilterField(CustomSignalStringFilterField),

    CustomSignalEnumFilterField(CustomSignalEnumFilterField),

    CustomSignalNumberFilterField(CustomSignalNumberFilterField),

    CustomSignalBooleanFilterField(CustomSignalBooleanFilterField),

    CustomSignalStringListFilterField(CustomSignalStringListFilterField),

    CustomSignalEnumListFilterField(CustomSignalEnumListFilterField),

    CustomSignalNumberListFilterField(CustomSignalNumberListFilterField),
}

impl CustomSignalFilterField {
    pub fn is_custom_signal_string_filter_field(&self) -> bool {
        matches!(self, Self::CustomSignalStringFilterField(_))
    }

    pub fn is_custom_signal_enum_filter_field(&self) -> bool {
        matches!(self, Self::CustomSignalEnumFilterField(_))
    }

    pub fn is_custom_signal_number_filter_field(&self) -> bool {
        matches!(self, Self::CustomSignalNumberFilterField(_))
    }

    pub fn is_custom_signal_boolean_filter_field(&self) -> bool {
        matches!(self, Self::CustomSignalBooleanFilterField(_))
    }

    pub fn is_custom_signal_string_list_filter_field(&self) -> bool {
        matches!(self, Self::CustomSignalStringListFilterField(_))
    }

    pub fn is_custom_signal_enum_list_filter_field(&self) -> bool {
        matches!(self, Self::CustomSignalEnumListFilterField(_))
    }

    pub fn is_custom_signal_number_list_filter_field(&self) -> bool {
        matches!(self, Self::CustomSignalNumberListFilterField(_))
    }

    pub fn as_custom_signal_string_filter_field(&self) -> Option<&CustomSignalStringFilterField> {
        match self {
            Self::CustomSignalStringFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_string_filter_field(self) -> Option<CustomSignalStringFilterField> {
        match self {
            Self::CustomSignalStringFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_enum_filter_field(&self) -> Option<&CustomSignalEnumFilterField> {
        match self {
            Self::CustomSignalEnumFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_enum_filter_field(self) -> Option<CustomSignalEnumFilterField> {
        match self {
            Self::CustomSignalEnumFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_number_filter_field(&self) -> Option<&CustomSignalNumberFilterField> {
        match self {
            Self::CustomSignalNumberFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_number_filter_field(self) -> Option<CustomSignalNumberFilterField> {
        match self {
            Self::CustomSignalNumberFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_boolean_filter_field(&self) -> Option<&CustomSignalBooleanFilterField> {
        match self {
            Self::CustomSignalBooleanFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_boolean_filter_field(self) -> Option<CustomSignalBooleanFilterField> {
        match self {
            Self::CustomSignalBooleanFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_string_list_filter_field(
        &self,
    ) -> Option<&CustomSignalStringListFilterField> {
        match self {
            Self::CustomSignalStringListFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_string_list_filter_field(
        self,
    ) -> Option<CustomSignalStringListFilterField> {
        match self {
            Self::CustomSignalStringListFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_enum_list_filter_field(
        &self,
    ) -> Option<&CustomSignalEnumListFilterField> {
        match self {
            Self::CustomSignalEnumListFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_enum_list_filter_field(
        self,
    ) -> Option<CustomSignalEnumListFilterField> {
        match self {
            Self::CustomSignalEnumListFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_number_list_filter_field(
        &self,
    ) -> Option<&CustomSignalNumberListFilterField> {
        match self {
            Self::CustomSignalNumberListFilterField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_number_list_filter_field(
        self,
    ) -> Option<CustomSignalNumberListFilterField> {
        match self {
            Self::CustomSignalNumberListFilterField(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CustomSignalFilterField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CustomSignalStringFilterField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalEnumFilterField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalNumberFilterField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalBooleanFilterField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalStringListFilterField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalEnumListFilterField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalNumberListFilterField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
