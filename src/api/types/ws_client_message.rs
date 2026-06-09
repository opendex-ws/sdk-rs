pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WsClientMessage {
    WsClientMessageToken(WsClientMessageToken),

    WsClientMessageParams(WsClientMessageParams),

    WsClientMessageSubId(WsClientMessageSubId),

    WsClientMessageThree(WsClientMessageThree),

    WsClientMessageFour(WsClientMessageFour),
}

impl WsClientMessage {
    pub fn is_ws_client_message_token(&self) -> bool {
        matches!(self, Self::WsClientMessageToken(_))
    }

    pub fn is_ws_client_message_params(&self) -> bool {
        matches!(self, Self::WsClientMessageParams(_))
    }

    pub fn is_ws_client_message_sub_id(&self) -> bool {
        matches!(self, Self::WsClientMessageSubId(_))
    }

    pub fn is_ws_client_message_three(&self) -> bool {
        matches!(self, Self::WsClientMessageThree(_))
    }

    pub fn is_ws_client_message_four(&self) -> bool {
        matches!(self, Self::WsClientMessageFour(_))
    }

    pub fn as_ws_client_message_token(&self) -> Option<&WsClientMessageToken> {
        match self {
            Self::WsClientMessageToken(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_client_message_token(self) -> Option<WsClientMessageToken> {
        match self {
            Self::WsClientMessageToken(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_client_message_params(&self) -> Option<&WsClientMessageParams> {
        match self {
            Self::WsClientMessageParams(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_client_message_params(self) -> Option<WsClientMessageParams> {
        match self {
            Self::WsClientMessageParams(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_client_message_sub_id(&self) -> Option<&WsClientMessageSubId> {
        match self {
            Self::WsClientMessageSubId(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_client_message_sub_id(self) -> Option<WsClientMessageSubId> {
        match self {
            Self::WsClientMessageSubId(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_client_message_three(&self) -> Option<&WsClientMessageThree> {
        match self {
            Self::WsClientMessageThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_client_message_three(self) -> Option<WsClientMessageThree> {
        match self {
            Self::WsClientMessageThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_client_message_four(&self) -> Option<&WsClientMessageFour> {
        match self {
            Self::WsClientMessageFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_client_message_four(self) -> Option<WsClientMessageFour> {
        match self {
            Self::WsClientMessageFour(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsClientMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsClientMessageToken(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsClientMessageParams(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsClientMessageSubId(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsClientMessageThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsClientMessageFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
