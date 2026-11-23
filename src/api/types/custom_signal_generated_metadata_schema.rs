pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum CustomSignalGeneratedMetadataSchema {
    CustomSignalGeneratedStringSchema(CustomSignalGeneratedStringSchema),

    CustomSignalGeneratedEnumSchema(CustomSignalGeneratedEnumSchema),

    CustomSignalGeneratedNumberSchema(CustomSignalGeneratedNumberSchema),

    CustomSignalGeneratedBooleanSchema(CustomSignalGeneratedBooleanSchema),

    CustomSignalGeneratedStringListSchema(CustomSignalGeneratedStringListSchema),

    CustomSignalGeneratedEnumListSchema(CustomSignalGeneratedEnumListSchema),

    CustomSignalGeneratedNumberListSchema(CustomSignalGeneratedNumberListSchema),
}

impl CustomSignalGeneratedMetadataSchema {
    pub fn is_custom_signal_generated_string_schema(&self) -> bool {
        matches!(self, Self::CustomSignalGeneratedStringSchema(_))
    }

    pub fn is_custom_signal_generated_enum_schema(&self) -> bool {
        matches!(self, Self::CustomSignalGeneratedEnumSchema(_))
    }

    pub fn is_custom_signal_generated_number_schema(&self) -> bool {
        matches!(self, Self::CustomSignalGeneratedNumberSchema(_))
    }

    pub fn is_custom_signal_generated_boolean_schema(&self) -> bool {
        matches!(self, Self::CustomSignalGeneratedBooleanSchema(_))
    }

    pub fn is_custom_signal_generated_string_list_schema(&self) -> bool {
        matches!(self, Self::CustomSignalGeneratedStringListSchema(_))
    }

    pub fn is_custom_signal_generated_enum_list_schema(&self) -> bool {
        matches!(self, Self::CustomSignalGeneratedEnumListSchema(_))
    }

    pub fn is_custom_signal_generated_number_list_schema(&self) -> bool {
        matches!(self, Self::CustomSignalGeneratedNumberListSchema(_))
    }

    pub fn as_custom_signal_generated_string_schema(
        &self,
    ) -> Option<&CustomSignalGeneratedStringSchema> {
        match self {
            Self::CustomSignalGeneratedStringSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_generated_string_schema(
        self,
    ) -> Option<CustomSignalGeneratedStringSchema> {
        match self {
            Self::CustomSignalGeneratedStringSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_generated_enum_schema(
        &self,
    ) -> Option<&CustomSignalGeneratedEnumSchema> {
        match self {
            Self::CustomSignalGeneratedEnumSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_generated_enum_schema(
        self,
    ) -> Option<CustomSignalGeneratedEnumSchema> {
        match self {
            Self::CustomSignalGeneratedEnumSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_generated_number_schema(
        &self,
    ) -> Option<&CustomSignalGeneratedNumberSchema> {
        match self {
            Self::CustomSignalGeneratedNumberSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_generated_number_schema(
        self,
    ) -> Option<CustomSignalGeneratedNumberSchema> {
        match self {
            Self::CustomSignalGeneratedNumberSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_generated_boolean_schema(
        &self,
    ) -> Option<&CustomSignalGeneratedBooleanSchema> {
        match self {
            Self::CustomSignalGeneratedBooleanSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_generated_boolean_schema(
        self,
    ) -> Option<CustomSignalGeneratedBooleanSchema> {
        match self {
            Self::CustomSignalGeneratedBooleanSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_generated_string_list_schema(
        &self,
    ) -> Option<&CustomSignalGeneratedStringListSchema> {
        match self {
            Self::CustomSignalGeneratedStringListSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_generated_string_list_schema(
        self,
    ) -> Option<CustomSignalGeneratedStringListSchema> {
        match self {
            Self::CustomSignalGeneratedStringListSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_generated_enum_list_schema(
        &self,
    ) -> Option<&CustomSignalGeneratedEnumListSchema> {
        match self {
            Self::CustomSignalGeneratedEnumListSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_generated_enum_list_schema(
        self,
    ) -> Option<CustomSignalGeneratedEnumListSchema> {
        match self {
            Self::CustomSignalGeneratedEnumListSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_signal_generated_number_list_schema(
        &self,
    ) -> Option<&CustomSignalGeneratedNumberListSchema> {
        match self {
            Self::CustomSignalGeneratedNumberListSchema(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_signal_generated_number_list_schema(
        self,
    ) -> Option<CustomSignalGeneratedNumberListSchema> {
        match self {
            Self::CustomSignalGeneratedNumberListSchema(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CustomSignalGeneratedMetadataSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CustomSignalGeneratedStringSchema(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalGeneratedEnumSchema(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalGeneratedNumberSchema(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalGeneratedBooleanSchema(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalGeneratedStringListSchema(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalGeneratedEnumListSchema(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomSignalGeneratedNumberListSchema(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
