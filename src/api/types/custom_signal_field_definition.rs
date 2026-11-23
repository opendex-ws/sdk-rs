pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CustomSignalFieldDefinition {
    CustomSignalStringField(CustomSignalStringField),

    CustomSignalEnumField(CustomSignalEnumField),

    CustomSignalNumberField(CustomSignalNumberField),

    CustomSignalBooleanField(CustomSignalBooleanField),

    CustomSignalStringListField(CustomSignalStringListField),

    CustomSignalEnumListField(CustomSignalEnumListField),

    CustomSignalNumberListField(CustomSignalNumberListField),
}

impl CustomSignalFieldDefinition {
    pub fn is_custom_signal_string_field(&self) -> bool {
        matches!(self, Self::CustomSignalStringField(_))
    }

    pub fn is_custom_signal_enum_field(&self) -> bool {
        matches!(self, Self::CustomSignalEnumField(_))
    }

    pub fn is_custom_signal_number_field(&self) -> bool {
        matches!(self, Self::CustomSignalNumberField(_))
    }

    pub fn is_custom_signal_boolean_field(&self) -> bool {
        matches!(self, Self::CustomSignalBooleanField(_))
    }

    pub fn is_custom_signal_string_list_field(&self) -> bool {
        matches!(self, Self::CustomSignalStringListField(_))
    }

    pub fn is_custom_signal_enum_list_field(&self) -> bool {
        matches!(self, Self::CustomSignalEnumListField(_))
    }

    pub fn is_custom_signal_number_list_field(&self) -> bool {
        matches!(self, Self::CustomSignalNumberListField(_))
    }

    pub fn as_custom_signal_string_field(&self) -> Option<&CustomSignalStringField> {
        match self {
            Self::CustomSignalStringField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_string_field(self) -> Option<CustomSignalStringField> {
        match self {
            Self::CustomSignalStringField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_enum_field(&self) -> Option<&CustomSignalEnumField> {
        match self {
            Self::CustomSignalEnumField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_enum_field(self) -> Option<CustomSignalEnumField> {
        match self {
            Self::CustomSignalEnumField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_number_field(&self) -> Option<&CustomSignalNumberField> {
        match self {
            Self::CustomSignalNumberField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_number_field(self) -> Option<CustomSignalNumberField> {
        match self {
            Self::CustomSignalNumberField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_boolean_field(&self) -> Option<&CustomSignalBooleanField> {
        match self {
            Self::CustomSignalBooleanField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_boolean_field(self) -> Option<CustomSignalBooleanField> {
        match self {
            Self::CustomSignalBooleanField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_string_list_field(&self) -> Option<&CustomSignalStringListField> {
        match self {
            Self::CustomSignalStringListField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_string_list_field(self) -> Option<CustomSignalStringListField> {
        match self {
            Self::CustomSignalStringListField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_enum_list_field(&self) -> Option<&CustomSignalEnumListField> {
        match self {
            Self::CustomSignalEnumListField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_enum_list_field(self) -> Option<CustomSignalEnumListField> {
        match self {
            Self::CustomSignalEnumListField(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_number_list_field(&self) -> Option<&CustomSignalNumberListField> {
        match self {
            Self::CustomSignalNumberListField(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_number_list_field(self) -> Option<CustomSignalNumberListField> {
        match self {
            Self::CustomSignalNumberListField(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CustomSignalFieldDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CustomSignalStringField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalEnumField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalNumberField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalBooleanField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalStringListField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalEnumListField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalNumberListField(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
