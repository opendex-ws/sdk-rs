pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum BotIntegrationSourceIdentityMetaFilterItem {
    CustomMetaStringPredicate(CustomMetaStringPredicate),

    CustomMetaStringSetPredicate(CustomMetaStringSetPredicate),

    CustomMetaNumberPredicate(CustomMetaNumberPredicate),

    CustomMetaBooleanPredicate(CustomMetaBooleanPredicate),

    CustomMetaCountPredicate(CustomMetaCountPredicate),

    CustomMetaNumberRangePredicate(CustomMetaNumberRangePredicate),
}

impl BotIntegrationSourceIdentityMetaFilterItem {
    pub fn is_custom_meta_string_predicate(&self) -> bool {
        matches!(self, Self::CustomMetaStringPredicate(_))
    }

    pub fn is_custom_meta_string_set_predicate(&self) -> bool {
        matches!(self, Self::CustomMetaStringSetPredicate(_))
    }

    pub fn is_custom_meta_number_predicate(&self) -> bool {
        matches!(self, Self::CustomMetaNumberPredicate(_))
    }

    pub fn is_custom_meta_boolean_predicate(&self) -> bool {
        matches!(self, Self::CustomMetaBooleanPredicate(_))
    }

    pub fn is_custom_meta_count_predicate(&self) -> bool {
        matches!(self, Self::CustomMetaCountPredicate(_))
    }

    pub fn is_custom_meta_number_range_predicate(&self) -> bool {
        matches!(self, Self::CustomMetaNumberRangePredicate(_))
    }

    pub fn as_custom_meta_string_predicate(&self) -> Option<&CustomMetaStringPredicate> {
        match self {
            Self::CustomMetaStringPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_meta_string_predicate(self) -> Option<CustomMetaStringPredicate> {
        match self {
            Self::CustomMetaStringPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_meta_string_set_predicate(&self) -> Option<&CustomMetaStringSetPredicate> {
        match self {
            Self::CustomMetaStringSetPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_meta_string_set_predicate(self) -> Option<CustomMetaStringSetPredicate> {
        match self {
            Self::CustomMetaStringSetPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_meta_number_predicate(&self) -> Option<&CustomMetaNumberPredicate> {
        match self {
            Self::CustomMetaNumberPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_meta_number_predicate(self) -> Option<CustomMetaNumberPredicate> {
        match self {
            Self::CustomMetaNumberPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_meta_boolean_predicate(&self) -> Option<&CustomMetaBooleanPredicate> {
        match self {
            Self::CustomMetaBooleanPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_meta_boolean_predicate(self) -> Option<CustomMetaBooleanPredicate> {
        match self {
            Self::CustomMetaBooleanPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_meta_count_predicate(&self) -> Option<&CustomMetaCountPredicate> {
        match self {
            Self::CustomMetaCountPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_meta_count_predicate(self) -> Option<CustomMetaCountPredicate> {
        match self {
            Self::CustomMetaCountPredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_custom_meta_number_range_predicate(&self) -> Option<&CustomMetaNumberRangePredicate> {
        match self {
            Self::CustomMetaNumberRangePredicate(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_custom_meta_number_range_predicate(self) -> Option<CustomMetaNumberRangePredicate> {
        match self {
            Self::CustomMetaNumberRangePredicate(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for BotIntegrationSourceIdentityMetaFilterItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CustomMetaStringPredicate(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomMetaStringSetPredicate(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomMetaNumberPredicate(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomMetaBooleanPredicate(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomMetaCountPredicate(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CustomMetaNumberRangePredicate(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
