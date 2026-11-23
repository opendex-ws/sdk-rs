pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum BotSourceIdentity {
    BotSourceIdentityZero(BotSourceIdentityZero),

    BotSourceIdentityOne(BotSourceIdentityOne),

    BotSourceIdentityTwo(BotSourceIdentityTwo),

    BotSourceIdentityThree(BotSourceIdentityThree),

    BotSourceIdentityFour(BotSourceIdentityFour),

    BotSourceIdentityFive(BotSourceIdentityFive),
}

impl BotSourceIdentity {
    pub fn is_bot_source_identity_zero(&self) -> bool {
        matches!(self, Self::BotSourceIdentityZero(_))
    }

    pub fn is_bot_source_identity_one(&self) -> bool {
        matches!(self, Self::BotSourceIdentityOne(_))
    }

    pub fn is_bot_source_identity_two(&self) -> bool {
        matches!(self, Self::BotSourceIdentityTwo(_))
    }

    pub fn is_bot_source_identity_three(&self) -> bool {
        matches!(self, Self::BotSourceIdentityThree(_))
    }

    pub fn is_bot_source_identity_four(&self) -> bool {
        matches!(self, Self::BotSourceIdentityFour(_))
    }

    pub fn is_bot_source_identity_five(&self) -> bool {
        matches!(self, Self::BotSourceIdentityFive(_))
    }

    pub fn as_bot_source_identity_zero(&self) -> Option<&BotSourceIdentityZero> {
        match self {
            Self::BotSourceIdentityZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_bot_source_identity_zero(self) -> Option<BotSourceIdentityZero> {
        match self {
            Self::BotSourceIdentityZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bot_source_identity_one(&self) -> Option<&BotSourceIdentityOne> {
        match self {
            Self::BotSourceIdentityOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_bot_source_identity_one(self) -> Option<BotSourceIdentityOne> {
        match self {
            Self::BotSourceIdentityOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bot_source_identity_two(&self) -> Option<&BotSourceIdentityTwo> {
        match self {
            Self::BotSourceIdentityTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_bot_source_identity_two(self) -> Option<BotSourceIdentityTwo> {
        match self {
            Self::BotSourceIdentityTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bot_source_identity_three(&self) -> Option<&BotSourceIdentityThree> {
        match self {
            Self::BotSourceIdentityThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_bot_source_identity_three(self) -> Option<BotSourceIdentityThree> {
        match self {
            Self::BotSourceIdentityThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bot_source_identity_four(&self) -> Option<&BotSourceIdentityFour> {
        match self {
            Self::BotSourceIdentityFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_bot_source_identity_four(self) -> Option<BotSourceIdentityFour> {
        match self {
            Self::BotSourceIdentityFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bot_source_identity_five(&self) -> Option<&BotSourceIdentityFive> {
        match self {
            Self::BotSourceIdentityFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_bot_source_identity_five(self) -> Option<BotSourceIdentityFive> {
        match self {
            Self::BotSourceIdentityFive(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for BotSourceIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BotSourceIdentityZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::BotSourceIdentityOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::BotSourceIdentityTwo(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::BotSourceIdentityThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::BotSourceIdentityFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::BotSourceIdentityFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
