pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WsClientMessage {
    WsAuthCommand(WsAuthCommand),

    WsUnauthCommand(WsUnauthCommand),

    WsSubscribeCommand(WsSubscribeCommand),

    WsUnsubscribeCommand(WsUnsubscribeCommand),

    WsUpdateSourceCommand(WsUpdateSourceCommand),

    WsUpdateParamsCommand(WsUpdateParamsCommand),

    WsTgQrLoginCommand(WsTgQrLoginCommand),

    WsPingCommand(WsPingCommand),
}

impl WsClientMessage {
    pub fn is_ws_auth_command(&self) -> bool {
        matches!(self, Self::WsAuthCommand(_))
    }

    pub fn is_ws_unauth_command(&self) -> bool {
        matches!(self, Self::WsUnauthCommand(_))
    }

    pub fn is_ws_subscribe_command(&self) -> bool {
        matches!(self, Self::WsSubscribeCommand(_))
    }

    pub fn is_ws_unsubscribe_command(&self) -> bool {
        matches!(self, Self::WsUnsubscribeCommand(_))
    }

    pub fn is_ws_update_source_command(&self) -> bool {
        matches!(self, Self::WsUpdateSourceCommand(_))
    }

    pub fn is_ws_update_params_command(&self) -> bool {
        matches!(self, Self::WsUpdateParamsCommand(_))
    }

    pub fn is_ws_tg_qr_login_command(&self) -> bool {
        matches!(self, Self::WsTgQrLoginCommand(_))
    }

    pub fn is_ws_ping_command(&self) -> bool {
        matches!(self, Self::WsPingCommand(_))
    }

    pub fn as_ws_auth_command(&self) -> Option<&WsAuthCommand> {
        match self {
            Self::WsAuthCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_auth_command(self) -> Option<WsAuthCommand> {
        match self {
            Self::WsAuthCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_unauth_command(&self) -> Option<&WsUnauthCommand> {
        match self {
            Self::WsUnauthCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_unauth_command(self) -> Option<WsUnauthCommand> {
        match self {
            Self::WsUnauthCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_command(&self) -> Option<&WsSubscribeCommand> {
        match self {
            Self::WsSubscribeCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_command(self) -> Option<WsSubscribeCommand> {
        match self {
            Self::WsSubscribeCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_unsubscribe_command(&self) -> Option<&WsUnsubscribeCommand> {
        match self {
            Self::WsUnsubscribeCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_unsubscribe_command(self) -> Option<WsUnsubscribeCommand> {
        match self {
            Self::WsUnsubscribeCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_update_source_command(&self) -> Option<&WsUpdateSourceCommand> {
        match self {
            Self::WsUpdateSourceCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_update_source_command(self) -> Option<WsUpdateSourceCommand> {
        match self {
            Self::WsUpdateSourceCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_update_params_command(&self) -> Option<&WsUpdateParamsCommand> {
        match self {
            Self::WsUpdateParamsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_update_params_command(self) -> Option<WsUpdateParamsCommand> {
        match self {
            Self::WsUpdateParamsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_tg_qr_login_command(&self) -> Option<&WsTgQrLoginCommand> {
        match self {
            Self::WsTgQrLoginCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_tg_qr_login_command(self) -> Option<WsTgQrLoginCommand> {
        match self {
            Self::WsTgQrLoginCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_ping_command(&self) -> Option<&WsPingCommand> {
        match self {
            Self::WsPingCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_ping_command(self) -> Option<WsPingCommand> {
        match self {
            Self::WsPingCommand(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsClientMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsAuthCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsUnauthCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsUnsubscribeCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsUpdateSourceCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsUpdateParamsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsTgQrLoginCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsPingCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
