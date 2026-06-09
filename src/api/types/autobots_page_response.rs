pub use crate::prelude::*;

/// Full autobots (automated trading) page payload.
///
/// Contains the user's autobuy and copytrade bots, aggregate stats for each bot type,
/// the source catalogs needed for the create-bot modal (callers, Telegram chats, user lists,
/// wallets), the user's connected wallets and copy wallets, and paginated active/completed
/// positions across all bots of each type.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutobotsPageResponse {
    #[serde(rename = "autobuyActiveTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autobuy_active_trades: Option<PaginatedTradeResponse>,
    /// All autobuy bots (scanner-filter-driven automatic buyers).
    #[serde(rename = "autobuyBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autobuy_bots: Option<Vec<AutobuyBotResponse>>,
    #[serde(rename = "autobuyCompletedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autobuy_completed_trades: Option<PaginatedTradeResponse>,
    #[serde(rename = "autobuyStats")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autobuy_stats: Option<BotStatsResponse>,
    #[serde(rename = "builtinCallers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builtin_callers: Option<PaginatedBuiltinCallerResponse>,
    #[serde(rename = "callerWallets")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_wallets: Option<PaginatedWalletCallerResponse>,
    /// Copy wallets — saved external wallets available as copytrade targets.
    #[serde(rename = "copyWallets")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_wallets: Option<Vec<CopyWalletResponse>>,
    #[serde(rename = "copytradeActiveTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copytrade_active_trades: Option<PaginatedTradeResponse>,
    /// All copytrade bots (wallet-mirroring bots).
    #[serde(rename = "copytradeBots")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copytrade_bots: Option<Vec<CopytradeBotResponse>>,
    #[serde(rename = "copytradeCompletedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copytrade_completed_trades: Option<PaginatedTradeResponse>,
    #[serde(rename = "copytradeStats")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copytrade_stats: Option<BotStatsResponse>,
    #[serde(rename = "telegramChats")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram_chats: Option<PaginatedTelegramChatCallerResponse>,
    #[serde(rename = "userLists")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_lists: Option<PaginatedUserListCallerResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WalletsResponse>,
}

impl AutobotsPageResponse {
    pub fn builder() -> AutobotsPageResponseBuilder {
        <AutobotsPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutobotsPageResponseBuilder {
    autobuy_active_trades: Option<PaginatedTradeResponse>,
    autobuy_bots: Option<Vec<AutobuyBotResponse>>,
    autobuy_completed_trades: Option<PaginatedTradeResponse>,
    autobuy_stats: Option<BotStatsResponse>,
    builtin_callers: Option<PaginatedBuiltinCallerResponse>,
    caller_wallets: Option<PaginatedWalletCallerResponse>,
    copy_wallets: Option<Vec<CopyWalletResponse>>,
    copytrade_active_trades: Option<PaginatedTradeResponse>,
    copytrade_bots: Option<Vec<CopytradeBotResponse>>,
    copytrade_completed_trades: Option<PaginatedTradeResponse>,
    copytrade_stats: Option<BotStatsResponse>,
    telegram_chats: Option<PaginatedTelegramChatCallerResponse>,
    user_lists: Option<PaginatedUserListCallerResponse>,
    wallets: Option<WalletsResponse>,
}

impl AutobotsPageResponseBuilder {
    pub fn autobuy_active_trades(mut self, value: PaginatedTradeResponse) -> Self {
        self.autobuy_active_trades = Some(value);
        self
    }

    pub fn autobuy_bots(mut self, value: Vec<AutobuyBotResponse>) -> Self {
        self.autobuy_bots = Some(value);
        self
    }

    pub fn autobuy_completed_trades(mut self, value: PaginatedTradeResponse) -> Self {
        self.autobuy_completed_trades = Some(value);
        self
    }

    pub fn autobuy_stats(mut self, value: BotStatsResponse) -> Self {
        self.autobuy_stats = Some(value);
        self
    }

    pub fn builtin_callers(mut self, value: PaginatedBuiltinCallerResponse) -> Self {
        self.builtin_callers = Some(value);
        self
    }

    pub fn caller_wallets(mut self, value: PaginatedWalletCallerResponse) -> Self {
        self.caller_wallets = Some(value);
        self
    }

    pub fn copy_wallets(mut self, value: Vec<CopyWalletResponse>) -> Self {
        self.copy_wallets = Some(value);
        self
    }

    pub fn copytrade_active_trades(mut self, value: PaginatedTradeResponse) -> Self {
        self.copytrade_active_trades = Some(value);
        self
    }

    pub fn copytrade_bots(mut self, value: Vec<CopytradeBotResponse>) -> Self {
        self.copytrade_bots = Some(value);
        self
    }

    pub fn copytrade_completed_trades(mut self, value: PaginatedTradeResponse) -> Self {
        self.copytrade_completed_trades = Some(value);
        self
    }

    pub fn copytrade_stats(mut self, value: BotStatsResponse) -> Self {
        self.copytrade_stats = Some(value);
        self
    }

    pub fn telegram_chats(mut self, value: PaginatedTelegramChatCallerResponse) -> Self {
        self.telegram_chats = Some(value);
        self
    }

    pub fn user_lists(mut self, value: PaginatedUserListCallerResponse) -> Self {
        self.user_lists = Some(value);
        self
    }

    pub fn wallets(mut self, value: WalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutobotsPageResponse`].
    pub fn build(self) -> Result<AutobotsPageResponse, BuildError> {
        Ok(AutobotsPageResponse {
            autobuy_active_trades: self.autobuy_active_trades,
            autobuy_bots: self.autobuy_bots,
            autobuy_completed_trades: self.autobuy_completed_trades,
            autobuy_stats: self.autobuy_stats,
            builtin_callers: self.builtin_callers,
            caller_wallets: self.caller_wallets,
            copy_wallets: self.copy_wallets,
            copytrade_active_trades: self.copytrade_active_trades,
            copytrade_bots: self.copytrade_bots,
            copytrade_completed_trades: self.copytrade_completed_trades,
            copytrade_stats: self.copytrade_stats,
            telegram_chats: self.telegram_chats,
            user_lists: self.user_lists,
            wallets: self.wallets,
        })
    }
}
