pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WsSubscribeCommand {
    WsSubscribeUserPnlCommand(WsSubscribeUserPnlCommand),

    WsSubscribePageTerminalCommand(WsSubscribePageTerminalCommand),

    WsSubscribePageScannerCommand(WsSubscribePageScannerCommand),

    WsSubscribePageSearchCommand(WsSubscribePageSearchCommand),

    WsSubscribePageMemepoolCommand(WsSubscribePageMemepoolCommand),

    WsSubscribePageWatchlistCommand(WsSubscribePageWatchlistCommand),

    WsSubscribePageTradingCommand(WsSubscribePageTradingCommand),

    WsSubscribePageBotsCommand(WsSubscribePageBotsCommand),

    WsSubscribePageUserCommand(WsSubscribePageUserCommand),

    WsSubscribePageWalletCommand(WsSubscribePageWalletCommand),

    WsSubscribeTradesActiveCommand(WsSubscribeTradesActiveCommand),

    WsSubscribeTradesCompletedCommand(WsSubscribeTradesCompletedCommand),

    WsSubscribeTradePresetsCommand(WsSubscribeTradePresetsCommand),

    WsSubscribeUserSettingsCommand(WsSubscribeUserSettingsCommand),

    WsSubscribeUserWalletsCommand(WsSubscribeUserWalletsCommand),

    WsSubscribeUserProfileCommand(WsSubscribeUserProfileCommand),

    WsSubscribeReferralCodeCommand(WsSubscribeReferralCodeCommand),

    WsSubscribeReferralCommissionsSummaryCommand(WsSubscribeReferralCommissionsSummaryCommand),

    WsSubscribeWatchlistTgLoginStatusCommand(WsSubscribeWatchlistTgLoginStatusCommand),

    WsSubscribeWatchlistTgChatsCommand(WsSubscribeWatchlistTgChatsCommand),

    WsSubscribeWatchlistTgChatSendersCommand(WsSubscribeWatchlistTgChatSendersCommand),

    WsSubscribeWatchlistTgChatTopicsCommand(WsSubscribeWatchlistTgChatTopicsCommand),

    WsSubscribeWatchlistSourcesAllCommand(WsSubscribeWatchlistSourcesAllCommand),

    WsSubscribeWatchlistSourcesCallersCommand(WsSubscribeWatchlistSourcesCallersCommand),

    WsSubscribeWatchlistSourcesTgCommand(WsSubscribeWatchlistSourcesTgCommand),

    WsSubscribeWatchlistSourcesListsCommand(WsSubscribeWatchlistSourcesListsCommand),

    WsSubscribeWatchlistSourcesWalletsCommand(WsSubscribeWatchlistSourcesWalletsCommand),

    WsSubscribeWatchlistRankingAllCommand(WsSubscribeWatchlistRankingAllCommand),

    WsSubscribeWatchlistRankingCallersCommand(WsSubscribeWatchlistRankingCallersCommand),

    WsSubscribeWatchlistRankingTgCommand(WsSubscribeWatchlistRankingTgCommand),

    WsSubscribeWatchlistRankingListsCommand(WsSubscribeWatchlistRankingListsCommand),

    WsSubscribeWatchlistRankingWalletsCommand(WsSubscribeWatchlistRankingWalletsCommand),

    WsSubscribeWatchlistRankingIntegrationCommand(WsSubscribeWatchlistRankingIntegrationCommand),

    WsSubscribeUserFavouritesCommand(WsSubscribeUserFavouritesCommand),

    WsSubscribeBotsListCommand(WsSubscribeBotsListCommand),

    WsSubscribeBotsStatsCommand(WsSubscribeBotsStatsCommand),

    WsSubscribeBotsTradesActiveCommand(WsSubscribeBotsTradesActiveCommand),

    WsSubscribeBotsTradesCompletedCommand(WsSubscribeBotsTradesCompletedCommand),

    WsSubscribeBotTradesActiveCommand(WsSubscribeBotTradesActiveCommand),

    WsSubscribeBotTradesCompletedCommand(WsSubscribeBotTradesCompletedCommand),

    WsSubscribeBotsLogsCommand(WsSubscribeBotsLogsCommand),

    WsSubscribeBotLogsCommand(WsSubscribeBotLogsCommand),

    WsSubscribeBotsBalanceChangesCommand(WsSubscribeBotsBalanceChangesCommand),

    WsSubscribeBotBalanceChangesCommand(WsSubscribeBotBalanceChangesCommand),

    WsSubscribeTraderRankingCommand(WsSubscribeTraderRankingCommand),

    WsSubscribeTraderOverviewCommand(WsSubscribeTraderOverviewCommand),

    WsSubscribeTradeQuoteCommand(WsSubscribeTradeQuoteCommand),

    WsSubscribeTraderSwapsCommand(WsSubscribeTraderSwapsCommand),

    WsSubscribeTraderTokenPnlCommand(WsSubscribeTraderTokenPnlCommand),

    WsSubscribeTraderTokenSwapsCommand(WsSubscribeTraderTokenSwapsCommand),

    WsSubscribeTraderTokenPnlDetailCommand(WsSubscribeTraderTokenPnlDetailCommand),

    WsSubscribeTwitterFeedCommand(WsSubscribeTwitterFeedCommand),

    WsSubscribeTwitterPersonalCommand(WsSubscribeTwitterPersonalCommand),

    WsSubscribeWalletsFeedCommand(WsSubscribeWalletsFeedCommand),

    WsSubscribeWalletsPersonalCommand(WsSubscribeWalletsPersonalCommand),

    WsSubscribeWalletsThesisCommand(WsSubscribeWalletsThesisCommand),

    WsSubscribeWalletsThesisPersonalCommand(WsSubscribeWalletsThesisPersonalCommand),

    WsSubscribeRingsFeedCommand(WsSubscribeRingsFeedCommand),

    WsSubscribePegPricesCommand(WsSubscribePegPricesCommand),

    WsSubscribeScannerStatsCommand(WsSubscribeScannerStatsCommand),

    WsSubscribeFeeEstimateCommand(WsSubscribeFeeEstimateCommand),

    WsSubscribeTokenDevTokensCommand(WsSubscribeTokenDevTokensCommand),

    WsSubscribeTokenSafetyCommand(WsSubscribeTokenSafetyCommand),

    WsSubscribeScannerTokensCommand(WsSubscribeScannerTokensCommand),

    WsSubscribeScannerTrenchesCommand(WsSubscribeScannerTrenchesCommand),

    WsSubscribeScannerLookupCommand(WsSubscribeScannerLookupCommand),

    WsSubscribeTokenCandleDefaultCommand(WsSubscribeTokenCandleDefaultCommand),

    WsSubscribeTokenCandleCommand(WsSubscribeTokenCandleCommand),

    WsSubscribeTokenPriceCommand(WsSubscribeTokenPriceCommand),

    WsSubscribeTokenStatsCommand(WsSubscribeTokenStatsCommand),

    WsSubscribeTokenSwapsCommand(WsSubscribeTokenSwapsCommand),

    WsSubscribeTokenHoldersCommand(WsSubscribeTokenHoldersCommand),

    WsSubscribeTokenTopTradersCommand(WsSubscribeTokenTopTradersCommand),

    WsSubscribeTokenMigrationCommand(WsSubscribeTokenMigrationCommand),

    WsSubscribeTokenChartMarkersCommand(WsSubscribeTokenChartMarkersCommand),

    WsSubscribeTokenFeedCommand(WsSubscribeTokenFeedCommand),

    WsSubscribeTokenAllCommand(WsSubscribeTokenAllCommand),

    WsSubscribeWatchlistAllCommand(WsSubscribeWatchlistAllCommand),

    WsSubscribeWatchlistCallersCommand(WsSubscribeWatchlistCallersCommand),

    WsSubscribeWatchlistCallersIdCommand(WsSubscribeWatchlistCallersIdCommand),

    WsSubscribeWatchlistIntegrationsCommand(WsSubscribeWatchlistIntegrationsCommand),

    WsSubscribeWatchlistIntegrationsIdCommand(WsSubscribeWatchlistIntegrationsIdCommand),

    WsSubscribeWatchlistIntegrationsIdCallerCommand(
        WsSubscribeWatchlistIntegrationsIdCallerCommand,
    ),

    WsSubscribeWatchlistListsCommand(WsSubscribeWatchlistListsCommand),

    WsSubscribeWatchlistListsIdCommand(WsSubscribeWatchlistListsIdCommand),

    WsSubscribeWatchlistWalletsCommand(WsSubscribeWatchlistWalletsCommand),

    WsSubscribeWatchlistWalletsIdCommand(WsSubscribeWatchlistWalletsIdCommand),

    WsSubscribeWatchlistTgCommand(WsSubscribeWatchlistTgCommand),

    WsSubscribeWatchlistTgFilterCommand(WsSubscribeWatchlistTgFilterCommand),
}

impl WsSubscribeCommand {
    pub fn is_ws_subscribe_user_pnl_command(&self) -> bool {
        matches!(self, Self::WsSubscribeUserPnlCommand(_))
    }

    pub fn is_ws_subscribe_page_terminal_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageTerminalCommand(_))
    }

    pub fn is_ws_subscribe_page_scanner_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageScannerCommand(_))
    }

    pub fn is_ws_subscribe_page_search_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageSearchCommand(_))
    }

    pub fn is_ws_subscribe_page_memepool_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageMemepoolCommand(_))
    }

    pub fn is_ws_subscribe_page_watchlist_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageWatchlistCommand(_))
    }

    pub fn is_ws_subscribe_page_trading_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageTradingCommand(_))
    }

    pub fn is_ws_subscribe_page_bots_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageBotsCommand(_))
    }

    pub fn is_ws_subscribe_page_user_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageUserCommand(_))
    }

    pub fn is_ws_subscribe_page_wallet_command(&self) -> bool {
        matches!(self, Self::WsSubscribePageWalletCommand(_))
    }

    pub fn is_ws_subscribe_trades_active_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTradesActiveCommand(_))
    }

    pub fn is_ws_subscribe_trades_completed_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTradesCompletedCommand(_))
    }

    pub fn is_ws_subscribe_trade_presets_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTradePresetsCommand(_))
    }

    pub fn is_ws_subscribe_user_settings_command(&self) -> bool {
        matches!(self, Self::WsSubscribeUserSettingsCommand(_))
    }

    pub fn is_ws_subscribe_user_wallets_command(&self) -> bool {
        matches!(self, Self::WsSubscribeUserWalletsCommand(_))
    }

    pub fn is_ws_subscribe_user_profile_command(&self) -> bool {
        matches!(self, Self::WsSubscribeUserProfileCommand(_))
    }

    pub fn is_ws_subscribe_referral_code_command(&self) -> bool {
        matches!(self, Self::WsSubscribeReferralCodeCommand(_))
    }

    pub fn is_ws_subscribe_referral_commissions_summary_command(&self) -> bool {
        matches!(self, Self::WsSubscribeReferralCommissionsSummaryCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_tg_login_status_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistTgLoginStatusCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_tg_chats_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistTgChatsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_tg_chat_senders_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistTgChatSendersCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_tg_chat_topics_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistTgChatTopicsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_sources_all_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistSourcesAllCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_sources_callers_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistSourcesCallersCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_sources_tg_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistSourcesTgCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_sources_lists_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistSourcesListsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_sources_wallets_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistSourcesWalletsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_ranking_all_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistRankingAllCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_ranking_callers_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistRankingCallersCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_ranking_tg_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistRankingTgCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_ranking_lists_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistRankingListsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_ranking_wallets_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistRankingWalletsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_ranking_integration_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistRankingIntegrationCommand(_))
    }

    pub fn is_ws_subscribe_user_favourites_command(&self) -> bool {
        matches!(self, Self::WsSubscribeUserFavouritesCommand(_))
    }

    pub fn is_ws_subscribe_bots_list_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotsListCommand(_))
    }

    pub fn is_ws_subscribe_bots_stats_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotsStatsCommand(_))
    }

    pub fn is_ws_subscribe_bots_trades_active_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotsTradesActiveCommand(_))
    }

    pub fn is_ws_subscribe_bots_trades_completed_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotsTradesCompletedCommand(_))
    }

    pub fn is_ws_subscribe_bot_trades_active_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotTradesActiveCommand(_))
    }

    pub fn is_ws_subscribe_bot_trades_completed_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotTradesCompletedCommand(_))
    }

    pub fn is_ws_subscribe_bots_logs_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotsLogsCommand(_))
    }

    pub fn is_ws_subscribe_bot_logs_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotLogsCommand(_))
    }

    pub fn is_ws_subscribe_bots_balance_changes_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotsBalanceChangesCommand(_))
    }

    pub fn is_ws_subscribe_bot_balance_changes_command(&self) -> bool {
        matches!(self, Self::WsSubscribeBotBalanceChangesCommand(_))
    }

    pub fn is_ws_subscribe_trader_ranking_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTraderRankingCommand(_))
    }

    pub fn is_ws_subscribe_trader_overview_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTraderOverviewCommand(_))
    }

    pub fn is_ws_subscribe_trade_quote_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTradeQuoteCommand(_))
    }

    pub fn is_ws_subscribe_trader_swaps_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTraderSwapsCommand(_))
    }

    pub fn is_ws_subscribe_trader_token_pnl_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTraderTokenPnlCommand(_))
    }

    pub fn is_ws_subscribe_trader_token_swaps_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTraderTokenSwapsCommand(_))
    }

    pub fn is_ws_subscribe_trader_token_pnl_detail_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTraderTokenPnlDetailCommand(_))
    }

    pub fn is_ws_subscribe_twitter_feed_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTwitterFeedCommand(_))
    }

    pub fn is_ws_subscribe_twitter_personal_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTwitterPersonalCommand(_))
    }

    pub fn is_ws_subscribe_wallets_feed_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWalletsFeedCommand(_))
    }

    pub fn is_ws_subscribe_wallets_personal_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWalletsPersonalCommand(_))
    }

    pub fn is_ws_subscribe_wallets_thesis_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWalletsThesisCommand(_))
    }

    pub fn is_ws_subscribe_wallets_thesis_personal_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWalletsThesisPersonalCommand(_))
    }

    pub fn is_ws_subscribe_rings_feed_command(&self) -> bool {
        matches!(self, Self::WsSubscribeRingsFeedCommand(_))
    }

    pub fn is_ws_subscribe_peg_prices_command(&self) -> bool {
        matches!(self, Self::WsSubscribePegPricesCommand(_))
    }

    pub fn is_ws_subscribe_scanner_stats_command(&self) -> bool {
        matches!(self, Self::WsSubscribeScannerStatsCommand(_))
    }

    pub fn is_ws_subscribe_fee_estimate_command(&self) -> bool {
        matches!(self, Self::WsSubscribeFeeEstimateCommand(_))
    }

    pub fn is_ws_subscribe_token_dev_tokens_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenDevTokensCommand(_))
    }

    pub fn is_ws_subscribe_token_safety_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenSafetyCommand(_))
    }

    pub fn is_ws_subscribe_scanner_tokens_command(&self) -> bool {
        matches!(self, Self::WsSubscribeScannerTokensCommand(_))
    }

    pub fn is_ws_subscribe_scanner_trenches_command(&self) -> bool {
        matches!(self, Self::WsSubscribeScannerTrenchesCommand(_))
    }

    pub fn is_ws_subscribe_scanner_lookup_command(&self) -> bool {
        matches!(self, Self::WsSubscribeScannerLookupCommand(_))
    }

    pub fn is_ws_subscribe_token_candle_default_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenCandleDefaultCommand(_))
    }

    pub fn is_ws_subscribe_token_candle_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenCandleCommand(_))
    }

    pub fn is_ws_subscribe_token_price_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenPriceCommand(_))
    }

    pub fn is_ws_subscribe_token_stats_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenStatsCommand(_))
    }

    pub fn is_ws_subscribe_token_swaps_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenSwapsCommand(_))
    }

    pub fn is_ws_subscribe_token_holders_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenHoldersCommand(_))
    }

    pub fn is_ws_subscribe_token_top_traders_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenTopTradersCommand(_))
    }

    pub fn is_ws_subscribe_token_migration_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenMigrationCommand(_))
    }

    pub fn is_ws_subscribe_token_chart_markers_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenChartMarkersCommand(_))
    }

    pub fn is_ws_subscribe_token_feed_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenFeedCommand(_))
    }

    pub fn is_ws_subscribe_token_all_command(&self) -> bool {
        matches!(self, Self::WsSubscribeTokenAllCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_all_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistAllCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_callers_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistCallersCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_callers_id_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistCallersIdCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_integrations_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistIntegrationsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_integrations_id_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistIntegrationsIdCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_integrations_id_caller_command(&self) -> bool {
        matches!(
            self,
            Self::WsSubscribeWatchlistIntegrationsIdCallerCommand(_)
        )
    }

    pub fn is_ws_subscribe_watchlist_lists_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistListsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_lists_id_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistListsIdCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_wallets_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistWalletsCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_wallets_id_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistWalletsIdCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_tg_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistTgCommand(_))
    }

    pub fn is_ws_subscribe_watchlist_tg_filter_command(&self) -> bool {
        matches!(self, Self::WsSubscribeWatchlistTgFilterCommand(_))
    }

    pub fn as_ws_subscribe_user_pnl_command(&self) -> Option<&WsSubscribeUserPnlCommand> {
        match self {
            Self::WsSubscribeUserPnlCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_user_pnl_command(self) -> Option<WsSubscribeUserPnlCommand> {
        match self {
            Self::WsSubscribeUserPnlCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_terminal_command(&self) -> Option<&WsSubscribePageTerminalCommand> {
        match self {
            Self::WsSubscribePageTerminalCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_terminal_command(self) -> Option<WsSubscribePageTerminalCommand> {
        match self {
            Self::WsSubscribePageTerminalCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_scanner_command(&self) -> Option<&WsSubscribePageScannerCommand> {
        match self {
            Self::WsSubscribePageScannerCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_scanner_command(self) -> Option<WsSubscribePageScannerCommand> {
        match self {
            Self::WsSubscribePageScannerCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_search_command(&self) -> Option<&WsSubscribePageSearchCommand> {
        match self {
            Self::WsSubscribePageSearchCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_search_command(self) -> Option<WsSubscribePageSearchCommand> {
        match self {
            Self::WsSubscribePageSearchCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_memepool_command(&self) -> Option<&WsSubscribePageMemepoolCommand> {
        match self {
            Self::WsSubscribePageMemepoolCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_memepool_command(self) -> Option<WsSubscribePageMemepoolCommand> {
        match self {
            Self::WsSubscribePageMemepoolCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_watchlist_command(
        &self,
    ) -> Option<&WsSubscribePageWatchlistCommand> {
        match self {
            Self::WsSubscribePageWatchlistCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_watchlist_command(
        self,
    ) -> Option<WsSubscribePageWatchlistCommand> {
        match self {
            Self::WsSubscribePageWatchlistCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_trading_command(&self) -> Option<&WsSubscribePageTradingCommand> {
        match self {
            Self::WsSubscribePageTradingCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_trading_command(self) -> Option<WsSubscribePageTradingCommand> {
        match self {
            Self::WsSubscribePageTradingCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_bots_command(&self) -> Option<&WsSubscribePageBotsCommand> {
        match self {
            Self::WsSubscribePageBotsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_bots_command(self) -> Option<WsSubscribePageBotsCommand> {
        match self {
            Self::WsSubscribePageBotsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_user_command(&self) -> Option<&WsSubscribePageUserCommand> {
        match self {
            Self::WsSubscribePageUserCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_user_command(self) -> Option<WsSubscribePageUserCommand> {
        match self {
            Self::WsSubscribePageUserCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_page_wallet_command(&self) -> Option<&WsSubscribePageWalletCommand> {
        match self {
            Self::WsSubscribePageWalletCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_page_wallet_command(self) -> Option<WsSubscribePageWalletCommand> {
        match self {
            Self::WsSubscribePageWalletCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trades_active_command(&self) -> Option<&WsSubscribeTradesActiveCommand> {
        match self {
            Self::WsSubscribeTradesActiveCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trades_active_command(self) -> Option<WsSubscribeTradesActiveCommand> {
        match self {
            Self::WsSubscribeTradesActiveCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trades_completed_command(
        &self,
    ) -> Option<&WsSubscribeTradesCompletedCommand> {
        match self {
            Self::WsSubscribeTradesCompletedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trades_completed_command(
        self,
    ) -> Option<WsSubscribeTradesCompletedCommand> {
        match self {
            Self::WsSubscribeTradesCompletedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trade_presets_command(&self) -> Option<&WsSubscribeTradePresetsCommand> {
        match self {
            Self::WsSubscribeTradePresetsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trade_presets_command(self) -> Option<WsSubscribeTradePresetsCommand> {
        match self {
            Self::WsSubscribeTradePresetsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_user_settings_command(&self) -> Option<&WsSubscribeUserSettingsCommand> {
        match self {
            Self::WsSubscribeUserSettingsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_user_settings_command(self) -> Option<WsSubscribeUserSettingsCommand> {
        match self {
            Self::WsSubscribeUserSettingsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_user_wallets_command(&self) -> Option<&WsSubscribeUserWalletsCommand> {
        match self {
            Self::WsSubscribeUserWalletsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_user_wallets_command(self) -> Option<WsSubscribeUserWalletsCommand> {
        match self {
            Self::WsSubscribeUserWalletsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_user_profile_command(&self) -> Option<&WsSubscribeUserProfileCommand> {
        match self {
            Self::WsSubscribeUserProfileCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_user_profile_command(self) -> Option<WsSubscribeUserProfileCommand> {
        match self {
            Self::WsSubscribeUserProfileCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_referral_code_command(&self) -> Option<&WsSubscribeReferralCodeCommand> {
        match self {
            Self::WsSubscribeReferralCodeCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_referral_code_command(self) -> Option<WsSubscribeReferralCodeCommand> {
        match self {
            Self::WsSubscribeReferralCodeCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_referral_commissions_summary_command(
        &self,
    ) -> Option<&WsSubscribeReferralCommissionsSummaryCommand> {
        match self {
            Self::WsSubscribeReferralCommissionsSummaryCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_referral_commissions_summary_command(
        self,
    ) -> Option<WsSubscribeReferralCommissionsSummaryCommand> {
        match self {
            Self::WsSubscribeReferralCommissionsSummaryCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_tg_login_status_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistTgLoginStatusCommand> {
        match self {
            Self::WsSubscribeWatchlistTgLoginStatusCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_tg_login_status_command(
        self,
    ) -> Option<WsSubscribeWatchlistTgLoginStatusCommand> {
        match self {
            Self::WsSubscribeWatchlistTgLoginStatusCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_tg_chats_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistTgChatsCommand> {
        match self {
            Self::WsSubscribeWatchlistTgChatsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_tg_chats_command(
        self,
    ) -> Option<WsSubscribeWatchlistTgChatsCommand> {
        match self {
            Self::WsSubscribeWatchlistTgChatsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_tg_chat_senders_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistTgChatSendersCommand> {
        match self {
            Self::WsSubscribeWatchlistTgChatSendersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_tg_chat_senders_command(
        self,
    ) -> Option<WsSubscribeWatchlistTgChatSendersCommand> {
        match self {
            Self::WsSubscribeWatchlistTgChatSendersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_tg_chat_topics_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistTgChatTopicsCommand> {
        match self {
            Self::WsSubscribeWatchlistTgChatTopicsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_tg_chat_topics_command(
        self,
    ) -> Option<WsSubscribeWatchlistTgChatTopicsCommand> {
        match self {
            Self::WsSubscribeWatchlistTgChatTopicsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_sources_all_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistSourcesAllCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesAllCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_sources_all_command(
        self,
    ) -> Option<WsSubscribeWatchlistSourcesAllCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesAllCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_sources_callers_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistSourcesCallersCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesCallersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_sources_callers_command(
        self,
    ) -> Option<WsSubscribeWatchlistSourcesCallersCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesCallersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_sources_tg_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistSourcesTgCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesTgCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_sources_tg_command(
        self,
    ) -> Option<WsSubscribeWatchlistSourcesTgCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesTgCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_sources_lists_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistSourcesListsCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesListsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_sources_lists_command(
        self,
    ) -> Option<WsSubscribeWatchlistSourcesListsCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesListsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_sources_wallets_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistSourcesWalletsCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesWalletsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_sources_wallets_command(
        self,
    ) -> Option<WsSubscribeWatchlistSourcesWalletsCommand> {
        match self {
            Self::WsSubscribeWatchlistSourcesWalletsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_ranking_all_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistRankingAllCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingAllCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_ranking_all_command(
        self,
    ) -> Option<WsSubscribeWatchlistRankingAllCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingAllCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_ranking_callers_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistRankingCallersCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingCallersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_ranking_callers_command(
        self,
    ) -> Option<WsSubscribeWatchlistRankingCallersCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingCallersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_ranking_tg_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistRankingTgCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingTgCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_ranking_tg_command(
        self,
    ) -> Option<WsSubscribeWatchlistRankingTgCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingTgCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_ranking_lists_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistRankingListsCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingListsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_ranking_lists_command(
        self,
    ) -> Option<WsSubscribeWatchlistRankingListsCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingListsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_ranking_wallets_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistRankingWalletsCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingWalletsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_ranking_wallets_command(
        self,
    ) -> Option<WsSubscribeWatchlistRankingWalletsCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingWalletsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_ranking_integration_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistRankingIntegrationCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingIntegrationCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_ranking_integration_command(
        self,
    ) -> Option<WsSubscribeWatchlistRankingIntegrationCommand> {
        match self {
            Self::WsSubscribeWatchlistRankingIntegrationCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_user_favourites_command(
        &self,
    ) -> Option<&WsSubscribeUserFavouritesCommand> {
        match self {
            Self::WsSubscribeUserFavouritesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_user_favourites_command(
        self,
    ) -> Option<WsSubscribeUserFavouritesCommand> {
        match self {
            Self::WsSubscribeUserFavouritesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bots_list_command(&self) -> Option<&WsSubscribeBotsListCommand> {
        match self {
            Self::WsSubscribeBotsListCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bots_list_command(self) -> Option<WsSubscribeBotsListCommand> {
        match self {
            Self::WsSubscribeBotsListCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bots_stats_command(&self) -> Option<&WsSubscribeBotsStatsCommand> {
        match self {
            Self::WsSubscribeBotsStatsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bots_stats_command(self) -> Option<WsSubscribeBotsStatsCommand> {
        match self {
            Self::WsSubscribeBotsStatsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bots_trades_active_command(
        &self,
    ) -> Option<&WsSubscribeBotsTradesActiveCommand> {
        match self {
            Self::WsSubscribeBotsTradesActiveCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bots_trades_active_command(
        self,
    ) -> Option<WsSubscribeBotsTradesActiveCommand> {
        match self {
            Self::WsSubscribeBotsTradesActiveCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bots_trades_completed_command(
        &self,
    ) -> Option<&WsSubscribeBotsTradesCompletedCommand> {
        match self {
            Self::WsSubscribeBotsTradesCompletedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bots_trades_completed_command(
        self,
    ) -> Option<WsSubscribeBotsTradesCompletedCommand> {
        match self {
            Self::WsSubscribeBotsTradesCompletedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bot_trades_active_command(
        &self,
    ) -> Option<&WsSubscribeBotTradesActiveCommand> {
        match self {
            Self::WsSubscribeBotTradesActiveCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bot_trades_active_command(
        self,
    ) -> Option<WsSubscribeBotTradesActiveCommand> {
        match self {
            Self::WsSubscribeBotTradesActiveCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bot_trades_completed_command(
        &self,
    ) -> Option<&WsSubscribeBotTradesCompletedCommand> {
        match self {
            Self::WsSubscribeBotTradesCompletedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bot_trades_completed_command(
        self,
    ) -> Option<WsSubscribeBotTradesCompletedCommand> {
        match self {
            Self::WsSubscribeBotTradesCompletedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bots_logs_command(&self) -> Option<&WsSubscribeBotsLogsCommand> {
        match self {
            Self::WsSubscribeBotsLogsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bots_logs_command(self) -> Option<WsSubscribeBotsLogsCommand> {
        match self {
            Self::WsSubscribeBotsLogsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bot_logs_command(&self) -> Option<&WsSubscribeBotLogsCommand> {
        match self {
            Self::WsSubscribeBotLogsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bot_logs_command(self) -> Option<WsSubscribeBotLogsCommand> {
        match self {
            Self::WsSubscribeBotLogsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bots_balance_changes_command(
        &self,
    ) -> Option<&WsSubscribeBotsBalanceChangesCommand> {
        match self {
            Self::WsSubscribeBotsBalanceChangesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bots_balance_changes_command(
        self,
    ) -> Option<WsSubscribeBotsBalanceChangesCommand> {
        match self {
            Self::WsSubscribeBotsBalanceChangesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_bot_balance_changes_command(
        &self,
    ) -> Option<&WsSubscribeBotBalanceChangesCommand> {
        match self {
            Self::WsSubscribeBotBalanceChangesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_bot_balance_changes_command(
        self,
    ) -> Option<WsSubscribeBotBalanceChangesCommand> {
        match self {
            Self::WsSubscribeBotBalanceChangesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trader_ranking_command(
        &self,
    ) -> Option<&WsSubscribeTraderRankingCommand> {
        match self {
            Self::WsSubscribeTraderRankingCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trader_ranking_command(
        self,
    ) -> Option<WsSubscribeTraderRankingCommand> {
        match self {
            Self::WsSubscribeTraderRankingCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trader_overview_command(
        &self,
    ) -> Option<&WsSubscribeTraderOverviewCommand> {
        match self {
            Self::WsSubscribeTraderOverviewCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trader_overview_command(
        self,
    ) -> Option<WsSubscribeTraderOverviewCommand> {
        match self {
            Self::WsSubscribeTraderOverviewCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trade_quote_command(&self) -> Option<&WsSubscribeTradeQuoteCommand> {
        match self {
            Self::WsSubscribeTradeQuoteCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trade_quote_command(self) -> Option<WsSubscribeTradeQuoteCommand> {
        match self {
            Self::WsSubscribeTradeQuoteCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trader_swaps_command(&self) -> Option<&WsSubscribeTraderSwapsCommand> {
        match self {
            Self::WsSubscribeTraderSwapsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trader_swaps_command(self) -> Option<WsSubscribeTraderSwapsCommand> {
        match self {
            Self::WsSubscribeTraderSwapsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trader_token_pnl_command(
        &self,
    ) -> Option<&WsSubscribeTraderTokenPnlCommand> {
        match self {
            Self::WsSubscribeTraderTokenPnlCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trader_token_pnl_command(
        self,
    ) -> Option<WsSubscribeTraderTokenPnlCommand> {
        match self {
            Self::WsSubscribeTraderTokenPnlCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trader_token_swaps_command(
        &self,
    ) -> Option<&WsSubscribeTraderTokenSwapsCommand> {
        match self {
            Self::WsSubscribeTraderTokenSwapsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trader_token_swaps_command(
        self,
    ) -> Option<WsSubscribeTraderTokenSwapsCommand> {
        match self {
            Self::WsSubscribeTraderTokenSwapsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_trader_token_pnl_detail_command(
        &self,
    ) -> Option<&WsSubscribeTraderTokenPnlDetailCommand> {
        match self {
            Self::WsSubscribeTraderTokenPnlDetailCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_trader_token_pnl_detail_command(
        self,
    ) -> Option<WsSubscribeTraderTokenPnlDetailCommand> {
        match self {
            Self::WsSubscribeTraderTokenPnlDetailCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_twitter_feed_command(&self) -> Option<&WsSubscribeTwitterFeedCommand> {
        match self {
            Self::WsSubscribeTwitterFeedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_twitter_feed_command(self) -> Option<WsSubscribeTwitterFeedCommand> {
        match self {
            Self::WsSubscribeTwitterFeedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_twitter_personal_command(
        &self,
    ) -> Option<&WsSubscribeTwitterPersonalCommand> {
        match self {
            Self::WsSubscribeTwitterPersonalCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_twitter_personal_command(
        self,
    ) -> Option<WsSubscribeTwitterPersonalCommand> {
        match self {
            Self::WsSubscribeTwitterPersonalCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_wallets_feed_command(&self) -> Option<&WsSubscribeWalletsFeedCommand> {
        match self {
            Self::WsSubscribeWalletsFeedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_wallets_feed_command(self) -> Option<WsSubscribeWalletsFeedCommand> {
        match self {
            Self::WsSubscribeWalletsFeedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_wallets_personal_command(
        &self,
    ) -> Option<&WsSubscribeWalletsPersonalCommand> {
        match self {
            Self::WsSubscribeWalletsPersonalCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_wallets_personal_command(
        self,
    ) -> Option<WsSubscribeWalletsPersonalCommand> {
        match self {
            Self::WsSubscribeWalletsPersonalCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_wallets_thesis_command(
        &self,
    ) -> Option<&WsSubscribeWalletsThesisCommand> {
        match self {
            Self::WsSubscribeWalletsThesisCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_wallets_thesis_command(
        self,
    ) -> Option<WsSubscribeWalletsThesisCommand> {
        match self {
            Self::WsSubscribeWalletsThesisCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_wallets_thesis_personal_command(
        &self,
    ) -> Option<&WsSubscribeWalletsThesisPersonalCommand> {
        match self {
            Self::WsSubscribeWalletsThesisPersonalCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_wallets_thesis_personal_command(
        self,
    ) -> Option<WsSubscribeWalletsThesisPersonalCommand> {
        match self {
            Self::WsSubscribeWalletsThesisPersonalCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_rings_feed_command(&self) -> Option<&WsSubscribeRingsFeedCommand> {
        match self {
            Self::WsSubscribeRingsFeedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_rings_feed_command(self) -> Option<WsSubscribeRingsFeedCommand> {
        match self {
            Self::WsSubscribeRingsFeedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_peg_prices_command(&self) -> Option<&WsSubscribePegPricesCommand> {
        match self {
            Self::WsSubscribePegPricesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_peg_prices_command(self) -> Option<WsSubscribePegPricesCommand> {
        match self {
            Self::WsSubscribePegPricesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_scanner_stats_command(&self) -> Option<&WsSubscribeScannerStatsCommand> {
        match self {
            Self::WsSubscribeScannerStatsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_scanner_stats_command(self) -> Option<WsSubscribeScannerStatsCommand> {
        match self {
            Self::WsSubscribeScannerStatsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_fee_estimate_command(&self) -> Option<&WsSubscribeFeeEstimateCommand> {
        match self {
            Self::WsSubscribeFeeEstimateCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_fee_estimate_command(self) -> Option<WsSubscribeFeeEstimateCommand> {
        match self {
            Self::WsSubscribeFeeEstimateCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_dev_tokens_command(
        &self,
    ) -> Option<&WsSubscribeTokenDevTokensCommand> {
        match self {
            Self::WsSubscribeTokenDevTokensCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_dev_tokens_command(
        self,
    ) -> Option<WsSubscribeTokenDevTokensCommand> {
        match self {
            Self::WsSubscribeTokenDevTokensCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_safety_command(&self) -> Option<&WsSubscribeTokenSafetyCommand> {
        match self {
            Self::WsSubscribeTokenSafetyCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_safety_command(self) -> Option<WsSubscribeTokenSafetyCommand> {
        match self {
            Self::WsSubscribeTokenSafetyCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_scanner_tokens_command(
        &self,
    ) -> Option<&WsSubscribeScannerTokensCommand> {
        match self {
            Self::WsSubscribeScannerTokensCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_scanner_tokens_command(
        self,
    ) -> Option<WsSubscribeScannerTokensCommand> {
        match self {
            Self::WsSubscribeScannerTokensCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_scanner_trenches_command(
        &self,
    ) -> Option<&WsSubscribeScannerTrenchesCommand> {
        match self {
            Self::WsSubscribeScannerTrenchesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_scanner_trenches_command(
        self,
    ) -> Option<WsSubscribeScannerTrenchesCommand> {
        match self {
            Self::WsSubscribeScannerTrenchesCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_scanner_lookup_command(
        &self,
    ) -> Option<&WsSubscribeScannerLookupCommand> {
        match self {
            Self::WsSubscribeScannerLookupCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_scanner_lookup_command(
        self,
    ) -> Option<WsSubscribeScannerLookupCommand> {
        match self {
            Self::WsSubscribeScannerLookupCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_candle_default_command(
        &self,
    ) -> Option<&WsSubscribeTokenCandleDefaultCommand> {
        match self {
            Self::WsSubscribeTokenCandleDefaultCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_candle_default_command(
        self,
    ) -> Option<WsSubscribeTokenCandleDefaultCommand> {
        match self {
            Self::WsSubscribeTokenCandleDefaultCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_candle_command(&self) -> Option<&WsSubscribeTokenCandleCommand> {
        match self {
            Self::WsSubscribeTokenCandleCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_candle_command(self) -> Option<WsSubscribeTokenCandleCommand> {
        match self {
            Self::WsSubscribeTokenCandleCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_price_command(&self) -> Option<&WsSubscribeTokenPriceCommand> {
        match self {
            Self::WsSubscribeTokenPriceCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_price_command(self) -> Option<WsSubscribeTokenPriceCommand> {
        match self {
            Self::WsSubscribeTokenPriceCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_stats_command(&self) -> Option<&WsSubscribeTokenStatsCommand> {
        match self {
            Self::WsSubscribeTokenStatsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_stats_command(self) -> Option<WsSubscribeTokenStatsCommand> {
        match self {
            Self::WsSubscribeTokenStatsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_swaps_command(&self) -> Option<&WsSubscribeTokenSwapsCommand> {
        match self {
            Self::WsSubscribeTokenSwapsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_swaps_command(self) -> Option<WsSubscribeTokenSwapsCommand> {
        match self {
            Self::WsSubscribeTokenSwapsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_holders_command(&self) -> Option<&WsSubscribeTokenHoldersCommand> {
        match self {
            Self::WsSubscribeTokenHoldersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_holders_command(self) -> Option<WsSubscribeTokenHoldersCommand> {
        match self {
            Self::WsSubscribeTokenHoldersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_top_traders_command(
        &self,
    ) -> Option<&WsSubscribeTokenTopTradersCommand> {
        match self {
            Self::WsSubscribeTokenTopTradersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_top_traders_command(
        self,
    ) -> Option<WsSubscribeTokenTopTradersCommand> {
        match self {
            Self::WsSubscribeTokenTopTradersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_migration_command(
        &self,
    ) -> Option<&WsSubscribeTokenMigrationCommand> {
        match self {
            Self::WsSubscribeTokenMigrationCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_migration_command(
        self,
    ) -> Option<WsSubscribeTokenMigrationCommand> {
        match self {
            Self::WsSubscribeTokenMigrationCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_chart_markers_command(
        &self,
    ) -> Option<&WsSubscribeTokenChartMarkersCommand> {
        match self {
            Self::WsSubscribeTokenChartMarkersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_chart_markers_command(
        self,
    ) -> Option<WsSubscribeTokenChartMarkersCommand> {
        match self {
            Self::WsSubscribeTokenChartMarkersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_feed_command(&self) -> Option<&WsSubscribeTokenFeedCommand> {
        match self {
            Self::WsSubscribeTokenFeedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_feed_command(self) -> Option<WsSubscribeTokenFeedCommand> {
        match self {
            Self::WsSubscribeTokenFeedCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_token_all_command(&self) -> Option<&WsSubscribeTokenAllCommand> {
        match self {
            Self::WsSubscribeTokenAllCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_token_all_command(self) -> Option<WsSubscribeTokenAllCommand> {
        match self {
            Self::WsSubscribeTokenAllCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_all_command(&self) -> Option<&WsSubscribeWatchlistAllCommand> {
        match self {
            Self::WsSubscribeWatchlistAllCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_all_command(self) -> Option<WsSubscribeWatchlistAllCommand> {
        match self {
            Self::WsSubscribeWatchlistAllCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_callers_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistCallersCommand> {
        match self {
            Self::WsSubscribeWatchlistCallersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_callers_command(
        self,
    ) -> Option<WsSubscribeWatchlistCallersCommand> {
        match self {
            Self::WsSubscribeWatchlistCallersCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_callers_id_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistCallersIdCommand> {
        match self {
            Self::WsSubscribeWatchlistCallersIdCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_callers_id_command(
        self,
    ) -> Option<WsSubscribeWatchlistCallersIdCommand> {
        match self {
            Self::WsSubscribeWatchlistCallersIdCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_integrations_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistIntegrationsCommand> {
        match self {
            Self::WsSubscribeWatchlistIntegrationsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_integrations_command(
        self,
    ) -> Option<WsSubscribeWatchlistIntegrationsCommand> {
        match self {
            Self::WsSubscribeWatchlistIntegrationsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_integrations_id_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistIntegrationsIdCommand> {
        match self {
            Self::WsSubscribeWatchlistIntegrationsIdCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_integrations_id_command(
        self,
    ) -> Option<WsSubscribeWatchlistIntegrationsIdCommand> {
        match self {
            Self::WsSubscribeWatchlistIntegrationsIdCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_integrations_id_caller_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistIntegrationsIdCallerCommand> {
        match self {
            Self::WsSubscribeWatchlistIntegrationsIdCallerCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_integrations_id_caller_command(
        self,
    ) -> Option<WsSubscribeWatchlistIntegrationsIdCallerCommand> {
        match self {
            Self::WsSubscribeWatchlistIntegrationsIdCallerCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_lists_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistListsCommand> {
        match self {
            Self::WsSubscribeWatchlistListsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_lists_command(
        self,
    ) -> Option<WsSubscribeWatchlistListsCommand> {
        match self {
            Self::WsSubscribeWatchlistListsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_lists_id_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistListsIdCommand> {
        match self {
            Self::WsSubscribeWatchlistListsIdCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_lists_id_command(
        self,
    ) -> Option<WsSubscribeWatchlistListsIdCommand> {
        match self {
            Self::WsSubscribeWatchlistListsIdCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_wallets_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistWalletsCommand> {
        match self {
            Self::WsSubscribeWatchlistWalletsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_wallets_command(
        self,
    ) -> Option<WsSubscribeWatchlistWalletsCommand> {
        match self {
            Self::WsSubscribeWatchlistWalletsCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_wallets_id_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistWalletsIdCommand> {
        match self {
            Self::WsSubscribeWatchlistWalletsIdCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_wallets_id_command(
        self,
    ) -> Option<WsSubscribeWatchlistWalletsIdCommand> {
        match self {
            Self::WsSubscribeWatchlistWalletsIdCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_tg_command(&self) -> Option<&WsSubscribeWatchlistTgCommand> {
        match self {
            Self::WsSubscribeWatchlistTgCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_tg_command(self) -> Option<WsSubscribeWatchlistTgCommand> {
        match self {
            Self::WsSubscribeWatchlistTgCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_subscribe_watchlist_tg_filter_command(
        &self,
    ) -> Option<&WsSubscribeWatchlistTgFilterCommand> {
        match self {
            Self::WsSubscribeWatchlistTgFilterCommand(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_subscribe_watchlist_tg_filter_command(
        self,
    ) -> Option<WsSubscribeWatchlistTgFilterCommand> {
        match self {
            Self::WsSubscribeWatchlistTgFilterCommand(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsSubscribeCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsSubscribeUserPnlCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageTerminalCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageScannerCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageSearchCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageMemepoolCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageWatchlistCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageTradingCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageBotsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageUserCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePageWalletCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTradesActiveCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTradesCompletedCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTradePresetsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeUserSettingsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeUserWalletsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeUserProfileCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeReferralCodeCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeReferralCommissionsSummaryCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistTgLoginStatusCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistTgChatsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistTgChatSendersCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistTgChatTopicsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistSourcesAllCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistSourcesCallersCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistSourcesTgCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistSourcesListsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistSourcesWalletsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistRankingAllCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistRankingCallersCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistRankingTgCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistRankingListsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistRankingWalletsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistRankingIntegrationCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeUserFavouritesCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotsListCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotsStatsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotsTradesActiveCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotsTradesCompletedCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotTradesActiveCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotTradesCompletedCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotsLogsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotLogsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotsBalanceChangesCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeBotBalanceChangesCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTraderRankingCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTraderOverviewCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTradeQuoteCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTraderSwapsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTraderTokenPnlCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTraderTokenSwapsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTraderTokenPnlDetailCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTwitterFeedCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTwitterPersonalCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWalletsFeedCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWalletsPersonalCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWalletsThesisCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWalletsThesisPersonalCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeRingsFeedCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribePegPricesCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeScannerStatsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeFeeEstimateCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenDevTokensCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenSafetyCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeScannerTokensCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeScannerTrenchesCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeScannerLookupCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenCandleDefaultCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenCandleCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenPriceCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenStatsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenSwapsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenHoldersCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenTopTradersCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenMigrationCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenChartMarkersCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenFeedCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeTokenAllCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistAllCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistCallersCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistCallersIdCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistIntegrationsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistIntegrationsIdCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistIntegrationsIdCallerCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistListsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistListsIdCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistWalletsCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistWalletsIdCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistTgCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsSubscribeWatchlistTgFilterCommand(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
