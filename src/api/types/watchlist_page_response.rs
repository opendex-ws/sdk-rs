pub use crate::prelude::*;

/// Full watchlist page payload.
///
/// Contains the feed data for each watchlist tab (caller signals, copy-trade activity,
/// Telegram-sourced calls, user-list calls) **plus** the source catalogs needed to
/// populate picker UIs (builtin callers, user's Telegram chats, user lists, tracked wallets)
/// and the user's Telegram login status.
///
/// When unauthenticated, only `callers` and `builtinCallers` are populated — all
/// user-specific fields (`copyTrade`, `telegram`, `userList`, source catalogs,
/// `telegramStatus`) are `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistPageResponse {
    #[serde(rename = "builtinCallers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builtin_callers: Option<PaginatedBuiltinCallerResponse>,
    #[serde(rename = "callerWallets")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_wallets: Option<PaginatedWalletCallerResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<WatchlistCallResponse>,
    #[serde(rename = "copyTrade")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_trade: Option<WatchlistCallResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram: Option<WatchlistCallResponse>,
    #[serde(rename = "telegramChats")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram_chats: Option<PaginatedTelegramChatCallerResponse>,
    #[serde(rename = "telegramStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram_status: Option<LoginStatusResponse>,
    #[serde(rename = "userList")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_list: Option<WatchlistCallResponse>,
    #[serde(rename = "userLists")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_lists: Option<PaginatedUserListCallerResponse>,
}

impl WatchlistPageResponse {
    pub fn builder() -> WatchlistPageResponseBuilder {
        <WatchlistPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistPageResponseBuilder {
    builtin_callers: Option<PaginatedBuiltinCallerResponse>,
    caller_wallets: Option<PaginatedWalletCallerResponse>,
    callers: Option<WatchlistCallResponse>,
    copy_trade: Option<WatchlistCallResponse>,
    telegram: Option<WatchlistCallResponse>,
    telegram_chats: Option<PaginatedTelegramChatCallerResponse>,
    telegram_status: Option<LoginStatusResponse>,
    user_list: Option<WatchlistCallResponse>,
    user_lists: Option<PaginatedUserListCallerResponse>,
}

impl WatchlistPageResponseBuilder {
    pub fn builtin_callers(mut self, value: PaginatedBuiltinCallerResponse) -> Self {
        self.builtin_callers = Some(value);
        self
    }

    pub fn caller_wallets(mut self, value: PaginatedWalletCallerResponse) -> Self {
        self.caller_wallets = Some(value);
        self
    }

    pub fn callers(mut self, value: WatchlistCallResponse) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn copy_trade(mut self, value: WatchlistCallResponse) -> Self {
        self.copy_trade = Some(value);
        self
    }

    pub fn telegram(mut self, value: WatchlistCallResponse) -> Self {
        self.telegram = Some(value);
        self
    }

    pub fn telegram_chats(mut self, value: PaginatedTelegramChatCallerResponse) -> Self {
        self.telegram_chats = Some(value);
        self
    }

    pub fn telegram_status(mut self, value: LoginStatusResponse) -> Self {
        self.telegram_status = Some(value);
        self
    }

    pub fn user_list(mut self, value: WatchlistCallResponse) -> Self {
        self.user_list = Some(value);
        self
    }

    pub fn user_lists(mut self, value: PaginatedUserListCallerResponse) -> Self {
        self.user_lists = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistPageResponse`].
    pub fn build(self) -> Result<WatchlistPageResponse, BuildError> {
        Ok(WatchlistPageResponse {
            builtin_callers: self.builtin_callers,
            caller_wallets: self.caller_wallets,
            callers: self.callers,
            copy_trade: self.copy_trade,
            telegram: self.telegram,
            telegram_chats: self.telegram_chats,
            telegram_status: self.telegram_status,
            user_list: self.user_list,
            user_lists: self.user_lists,
        })
    }
}
