pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WsBroadcastEvent {
    WsBroadcastPegPricesEvent(WsBroadcastPegPricesEvent),

    WsBroadcastScannerOverviewEvent(WsBroadcastScannerOverviewEvent),

    WsBroadcastFeeEstimateEvent(WsBroadcastFeeEstimateEvent),

    WsBroadcastTwitterEventEvent(WsBroadcastTwitterEventEvent),

    WsBroadcastLabeledWalletSwapEvent(WsBroadcastLabeledWalletSwapEvent),

    WsBroadcastThesisEvent(WsBroadcastThesisEvent),

    WsBroadcastRingsFeedRowEvent(WsBroadcastRingsFeedRowEvent),

    WsBroadcastTokenCandleEvent(WsBroadcastTokenCandleEvent),

    WsBroadcastTokenPriceEvent(WsBroadcastTokenPriceEvent),

    WsBroadcastTokenStatsEvent(WsBroadcastTokenStatsEvent),

    WsBroadcastTokenSwapsEvent(WsBroadcastTokenSwapsEvent),

    WsBroadcastTokenHolderCountEvent(WsBroadcastTokenHolderCountEvent),

    WsBroadcastTokenHolderBalancesEvent(WsBroadcastTokenHolderBalancesEvent),

    WsBroadcastTokenHoldersChangeEvent(WsBroadcastTokenHoldersChangeEvent),

    WsBroadcastTokenHoldersEvent(WsBroadcastTokenHoldersEvent),

    WsBroadcastTokenTopTradersEvent(WsBroadcastTokenTopTradersEvent),

    WsBroadcastTokenMigrationEvent(WsBroadcastTokenMigrationEvent),

    WsBroadcastChartMarkersEvent(WsBroadcastChartMarkersEvent),

    WsBroadcastTokenDevTokensEvent(WsBroadcastTokenDevTokensEvent),

    WsBroadcastTokenSafetyEvent(WsBroadcastTokenSafetyEvent),

    WsBroadcastTraderRankingEvent(WsBroadcastTraderRankingEvent),

    WsBroadcastTraderOverviewEvent(WsBroadcastTraderOverviewEvent),

    WsBroadcastUserPnlEvent(WsBroadcastUserPnlEvent),

    WsBroadcastTradeQuoteEvent(WsBroadcastTradeQuoteEvent),

    WsBroadcastTraderSwapsEvent(WsBroadcastTraderSwapsEvent),

    WsBroadcastTraderTokenPnlEvent(WsBroadcastTraderTokenPnlEvent),

    WsBroadcastTraderTokenSwapsEvent(WsBroadcastTraderTokenSwapsEvent),

    WsBroadcastTraderTokenPnlDetailEvent(WsBroadcastTraderTokenPnlDetailEvent),

    WsBroadcastBotsLogsEvent(WsBroadcastBotsLogsEvent),

    WsBroadcastBotsBalanceChangesEvent(WsBroadcastBotsBalanceChangesEvent),

    WsBroadcastBotsEvent(WsBroadcastBotsEvent),

    WsBroadcastBotsStatsEvent(WsBroadcastBotsStatsEvent),

    WsBroadcastBotsTradesEvent(WsBroadcastBotsTradesEvent),

    WsBroadcastTradePresetsEvent(WsBroadcastTradePresetsEvent),

    WsBroadcastUserSettingsEvent(WsBroadcastUserSettingsEvent),

    WsBroadcastUserProfileEvent(WsBroadcastUserProfileEvent),

    WsBroadcastUserFavouritesEvent(WsBroadcastUserFavouritesEvent),

    WsBroadcastReferralCodeEvent(WsBroadcastReferralCodeEvent),

    WsBroadcastReferralCommissionsSummaryEvent(WsBroadcastReferralCommissionsSummaryEvent),

    WsBroadcastRewardsClaimedConfirmedEvent(WsBroadcastRewardsClaimedConfirmedEvent),

    WsBroadcastUserTgStatusEvent(WsBroadcastUserTgStatusEvent),

    WsBroadcastWatchlistTgChatsEvent(WsBroadcastWatchlistTgChatsEvent),

    WsBroadcastWatchlistTgChatSendersEvent(WsBroadcastWatchlistTgChatSendersEvent),

    WsBroadcastWatchlistTgChatTopicsEvent(WsBroadcastWatchlistTgChatTopicsEvent),

    WsBroadcastTradeBuyCreatedUserTradeUpdateEvent(WsBroadcastTradeBuyCreatedUserTradeUpdateEvent),

    WsBroadcastTradeBuyCreatedUserTradesUpdateEvent(
        WsBroadcastTradeBuyCreatedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeSellCreatedUserTradeUpdateEvent(
        WsBroadcastTradeSellCreatedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeSellCreatedUserTradesUpdateEvent(
        WsBroadcastTradeSellCreatedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeBuySubmittedUserTradeUpdateEvent(
        WsBroadcastTradeBuySubmittedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeBuySubmittedUserTradesUpdateEvent(
        WsBroadcastTradeBuySubmittedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeSellSubmittedUserTradeUpdateEvent(
        WsBroadcastTradeSellSubmittedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeSellSubmittedUserTradesUpdateEvent(
        WsBroadcastTradeSellSubmittedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent(
        WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent(
        WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent(
        WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent(
        WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent,
    ),

    WsBroadcastTradePriceUpdatedUserTradesUpdateEvent(
        WsBroadcastTradePriceUpdatedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeTargetMetUserTradeUpdateEvent(WsBroadcastTradeTargetMetUserTradeUpdateEvent),

    WsBroadcastTradeTargetMetUserTradesUpdateEvent(WsBroadcastTradeTargetMetUserTradesUpdateEvent),

    WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent(
        WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent(
        WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeTargetAddedUserTradeUpdateEvent(
        WsBroadcastTradeTargetAddedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeTargetAddedUserTradesUpdateEvent(
        WsBroadcastTradeTargetAddedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent(
        WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent(
        WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeTargetRemovedUserTradeUpdateEvent(
        WsBroadcastTradeTargetRemovedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeTargetRemovedUserTradesUpdateEvent(
        WsBroadcastTradeTargetRemovedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent(
        WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent(
        WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent(
        WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent,
    ),

    WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent(
        WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent,
    ),

    WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent(
        WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent,
    ),

    WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent(
        WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent,
    ),

    WsBroadcastUserBalanceEvent(WsBroadcastUserBalanceEvent),

    WsBroadcastUserDepositEvent(WsBroadcastUserDepositEvent),

    WsBroadcastUserWithdrawEvent(WsBroadcastUserWithdrawEvent),

    WsBroadcastVenueFundingStatusEvent(WsBroadcastVenueFundingStatusEvent),

    WsBroadcastUserTradesEvent(WsBroadcastUserTradesEvent),

    WsBroadcastUserTgQrLoginEvent(WsBroadcastUserTgQrLoginEvent),

    WsBroadcastUserTgActionEvent(WsBroadcastUserTgActionEvent),

    WsBroadcastWatchlistCallEvent(WsBroadcastWatchlistCallEvent),

    WsBroadcastWatchlistUpdateEvent(WsBroadcastWatchlistUpdateEvent),

    WsBroadcastWatchlistFeedEvent(WsBroadcastWatchlistFeedEvent),

    WsBroadcastWatchlistSourcesEvent(WsBroadcastWatchlistSourcesEvent),

    WsBroadcastWatchlistRankingEvent(WsBroadcastWatchlistRankingEvent),

    WsBroadcastTokenFeedCallEvent(WsBroadcastTokenFeedCallEvent),

    WsBroadcastTokenFeedUpdateEvent(WsBroadcastTokenFeedUpdateEvent),

    WsBroadcastTokenFeedEvent(WsBroadcastTokenFeedEvent),

    WsBroadcastScannerTokensEvent(WsBroadcastScannerTokensEvent),

    WsBroadcastScannerUpdateEvent(WsBroadcastScannerUpdateEvent),

    WsBroadcastCustomSignalWatchlistFeedEvent(WsBroadcastCustomSignalWatchlistFeedEvent),

    WsBroadcastCustomSignalWatchlistRankingEvent(WsBroadcastCustomSignalWatchlistRankingEvent),
}

impl WsBroadcastEvent {
    pub fn is_ws_broadcast_peg_prices_event(&self) -> bool {
        matches!(self, Self::WsBroadcastPegPricesEvent(_))
    }

    pub fn is_ws_broadcast_scanner_overview_event(&self) -> bool {
        matches!(self, Self::WsBroadcastScannerOverviewEvent(_))
    }

    pub fn is_ws_broadcast_fee_estimate_event(&self) -> bool {
        matches!(self, Self::WsBroadcastFeeEstimateEvent(_))
    }

    pub fn is_ws_broadcast_twitter_event_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTwitterEventEvent(_))
    }

    pub fn is_ws_broadcast_labeled_wallet_swap_event(&self) -> bool {
        matches!(self, Self::WsBroadcastLabeledWalletSwapEvent(_))
    }

    pub fn is_ws_broadcast_thesis_event(&self) -> bool {
        matches!(self, Self::WsBroadcastThesisEvent(_))
    }

    pub fn is_ws_broadcast_rings_feed_row_event(&self) -> bool {
        matches!(self, Self::WsBroadcastRingsFeedRowEvent(_))
    }

    pub fn is_ws_broadcast_token_candle_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenCandleEvent(_))
    }

    pub fn is_ws_broadcast_token_price_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenPriceEvent(_))
    }

    pub fn is_ws_broadcast_token_stats_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenStatsEvent(_))
    }

    pub fn is_ws_broadcast_token_swaps_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenSwapsEvent(_))
    }

    pub fn is_ws_broadcast_token_holder_count_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenHolderCountEvent(_))
    }

    pub fn is_ws_broadcast_token_holder_balances_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenHolderBalancesEvent(_))
    }

    pub fn is_ws_broadcast_token_holders_change_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenHoldersChangeEvent(_))
    }

    pub fn is_ws_broadcast_token_holders_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenHoldersEvent(_))
    }

    pub fn is_ws_broadcast_token_top_traders_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenTopTradersEvent(_))
    }

    pub fn is_ws_broadcast_token_migration_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenMigrationEvent(_))
    }

    pub fn is_ws_broadcast_chart_markers_event(&self) -> bool {
        matches!(self, Self::WsBroadcastChartMarkersEvent(_))
    }

    pub fn is_ws_broadcast_token_dev_tokens_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenDevTokensEvent(_))
    }

    pub fn is_ws_broadcast_token_safety_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenSafetyEvent(_))
    }

    pub fn is_ws_broadcast_trader_ranking_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTraderRankingEvent(_))
    }

    pub fn is_ws_broadcast_trader_overview_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTraderOverviewEvent(_))
    }

    pub fn is_ws_broadcast_user_pnl_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserPnlEvent(_))
    }

    pub fn is_ws_broadcast_trade_quote_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTradeQuoteEvent(_))
    }

    pub fn is_ws_broadcast_trader_swaps_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTraderSwapsEvent(_))
    }

    pub fn is_ws_broadcast_trader_token_pnl_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTraderTokenPnlEvent(_))
    }

    pub fn is_ws_broadcast_trader_token_swaps_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTraderTokenSwapsEvent(_))
    }

    pub fn is_ws_broadcast_trader_token_pnl_detail_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTraderTokenPnlDetailEvent(_))
    }

    pub fn is_ws_broadcast_bots_logs_event(&self) -> bool {
        matches!(self, Self::WsBroadcastBotsLogsEvent(_))
    }

    pub fn is_ws_broadcast_bots_balance_changes_event(&self) -> bool {
        matches!(self, Self::WsBroadcastBotsBalanceChangesEvent(_))
    }

    pub fn is_ws_broadcast_bots_event(&self) -> bool {
        matches!(self, Self::WsBroadcastBotsEvent(_))
    }

    pub fn is_ws_broadcast_bots_stats_event(&self) -> bool {
        matches!(self, Self::WsBroadcastBotsStatsEvent(_))
    }

    pub fn is_ws_broadcast_bots_trades_event(&self) -> bool {
        matches!(self, Self::WsBroadcastBotsTradesEvent(_))
    }

    pub fn is_ws_broadcast_trade_presets_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTradePresetsEvent(_))
    }

    pub fn is_ws_broadcast_user_settings_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserSettingsEvent(_))
    }

    pub fn is_ws_broadcast_user_profile_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserProfileEvent(_))
    }

    pub fn is_ws_broadcast_user_favourites_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserFavouritesEvent(_))
    }

    pub fn is_ws_broadcast_referral_code_event(&self) -> bool {
        matches!(self, Self::WsBroadcastReferralCodeEvent(_))
    }

    pub fn is_ws_broadcast_referral_commissions_summary_event(&self) -> bool {
        matches!(self, Self::WsBroadcastReferralCommissionsSummaryEvent(_))
    }

    pub fn is_ws_broadcast_rewards_claimed_confirmed_event(&self) -> bool {
        matches!(self, Self::WsBroadcastRewardsClaimedConfirmedEvent(_))
    }

    pub fn is_ws_broadcast_user_tg_status_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserTgStatusEvent(_))
    }

    pub fn is_ws_broadcast_watchlist_tg_chats_event(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistTgChatsEvent(_))
    }

    pub fn is_ws_broadcast_watchlist_tg_chat_senders_event(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistTgChatSendersEvent(_))
    }

    pub fn is_ws_broadcast_watchlist_tg_chat_topics_event(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistTgChatTopicsEvent(_))
    }

    pub fn is_ws_broadcast_trade_buy_created_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeBuyCreatedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_buy_created_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeBuyCreatedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_sell_created_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSellCreatedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_sell_created_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSellCreatedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_buy_submitted_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeBuySubmittedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_buy_submitted_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeBuySubmittedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_sell_submitted_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSellSubmittedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_sell_submitted_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSellSubmittedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_swap_confirmed_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_swap_confirmed_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_swap_finalized_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_swap_finalized_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_price_updated_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradePriceUpdatedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_target_met_user_trade_update_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTradeTargetMetUserTradeUpdateEvent(_))
    }

    pub fn is_ws_broadcast_trade_target_met_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeTargetMetUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_settings_updated_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_settings_updated_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_target_added_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeTargetAddedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_target_added_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeTargetAddedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_target_updated_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_target_updated_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_target_removed_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeTargetRemovedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_target_removed_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeTargetRemovedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_abort_confirmed_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_abort_confirmed_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_cancel_confirmed_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_cancel_confirmed_user_trades_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_swap_quick_confirm_user_trade_update_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent(_)
        )
    }

    pub fn is_ws_broadcast_trade_update_error_user_trade_update_error_event(&self) -> bool {
        matches!(
            self,
            Self::WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent(_)
        )
    }

    pub fn is_ws_broadcast_user_balance_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserBalanceEvent(_))
    }

    pub fn is_ws_broadcast_user_deposit_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserDepositEvent(_))
    }

    pub fn is_ws_broadcast_user_withdraw_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserWithdrawEvent(_))
    }

    pub fn is_ws_broadcast_venue_funding_status_event(&self) -> bool {
        matches!(self, Self::WsBroadcastVenueFundingStatusEvent(_))
    }

    pub fn is_ws_broadcast_user_trades_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserTradesEvent(_))
    }

    pub fn is_ws_broadcast_user_tg_qr_login_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserTgQrLoginEvent(_))
    }

    pub fn is_ws_broadcast_user_tg_action_event(&self) -> bool {
        matches!(self, Self::WsBroadcastUserTgActionEvent(_))
    }

    pub fn is_ws_broadcast_watchlist_call_event(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistCallEvent(_))
    }

    pub fn is_ws_broadcast_watchlist_update_event(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistUpdateEvent(_))
    }

    pub fn is_ws_broadcast_watchlist_feed_event(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistFeedEvent(_))
    }

    pub fn is_ws_broadcast_watchlist_sources_event(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistSourcesEvent(_))
    }

    pub fn is_ws_broadcast_watchlist_ranking_event(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistRankingEvent(_))
    }

    pub fn is_ws_broadcast_token_feed_call_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenFeedCallEvent(_))
    }

    pub fn is_ws_broadcast_token_feed_update_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenFeedUpdateEvent(_))
    }

    pub fn is_ws_broadcast_token_feed_event(&self) -> bool {
        matches!(self, Self::WsBroadcastTokenFeedEvent(_))
    }

    pub fn is_ws_broadcast_scanner_tokens_event(&self) -> bool {
        matches!(self, Self::WsBroadcastScannerTokensEvent(_))
    }

    pub fn is_ws_broadcast_scanner_update_event(&self) -> bool {
        matches!(self, Self::WsBroadcastScannerUpdateEvent(_))
    }

    pub fn is_ws_broadcast_custom_signal_watchlist_feed_event(&self) -> bool {
        matches!(self, Self::WsBroadcastCustomSignalWatchlistFeedEvent(_))
    }

    pub fn is_ws_broadcast_custom_signal_watchlist_ranking_event(&self) -> bool {
        matches!(self, Self::WsBroadcastCustomSignalWatchlistRankingEvent(_))
    }

    pub fn as_ws_broadcast_peg_prices_event(&self) -> Option<&WsBroadcastPegPricesEvent> {
        match self {
            Self::WsBroadcastPegPricesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_peg_prices_event(self) -> Option<WsBroadcastPegPricesEvent> {
        match self {
            Self::WsBroadcastPegPricesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_scanner_overview_event(
        &self,
    ) -> Option<&WsBroadcastScannerOverviewEvent> {
        match self {
            Self::WsBroadcastScannerOverviewEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_scanner_overview_event(
        self,
    ) -> Option<WsBroadcastScannerOverviewEvent> {
        match self {
            Self::WsBroadcastScannerOverviewEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_fee_estimate_event(&self) -> Option<&WsBroadcastFeeEstimateEvent> {
        match self {
            Self::WsBroadcastFeeEstimateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_fee_estimate_event(self) -> Option<WsBroadcastFeeEstimateEvent> {
        match self {
            Self::WsBroadcastFeeEstimateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_twitter_event_event(&self) -> Option<&WsBroadcastTwitterEventEvent> {
        match self {
            Self::WsBroadcastTwitterEventEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_twitter_event_event(self) -> Option<WsBroadcastTwitterEventEvent> {
        match self {
            Self::WsBroadcastTwitterEventEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_labeled_wallet_swap_event(
        &self,
    ) -> Option<&WsBroadcastLabeledWalletSwapEvent> {
        match self {
            Self::WsBroadcastLabeledWalletSwapEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_labeled_wallet_swap_event(
        self,
    ) -> Option<WsBroadcastLabeledWalletSwapEvent> {
        match self {
            Self::WsBroadcastLabeledWalletSwapEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_thesis_event(&self) -> Option<&WsBroadcastThesisEvent> {
        match self {
            Self::WsBroadcastThesisEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_thesis_event(self) -> Option<WsBroadcastThesisEvent> {
        match self {
            Self::WsBroadcastThesisEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_rings_feed_row_event(&self) -> Option<&WsBroadcastRingsFeedRowEvent> {
        match self {
            Self::WsBroadcastRingsFeedRowEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_rings_feed_row_event(self) -> Option<WsBroadcastRingsFeedRowEvent> {
        match self {
            Self::WsBroadcastRingsFeedRowEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_candle_event(&self) -> Option<&WsBroadcastTokenCandleEvent> {
        match self {
            Self::WsBroadcastTokenCandleEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_candle_event(self) -> Option<WsBroadcastTokenCandleEvent> {
        match self {
            Self::WsBroadcastTokenCandleEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_price_event(&self) -> Option<&WsBroadcastTokenPriceEvent> {
        match self {
            Self::WsBroadcastTokenPriceEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_price_event(self) -> Option<WsBroadcastTokenPriceEvent> {
        match self {
            Self::WsBroadcastTokenPriceEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_stats_event(&self) -> Option<&WsBroadcastTokenStatsEvent> {
        match self {
            Self::WsBroadcastTokenStatsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_stats_event(self) -> Option<WsBroadcastTokenStatsEvent> {
        match self {
            Self::WsBroadcastTokenStatsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_swaps_event(&self) -> Option<&WsBroadcastTokenSwapsEvent> {
        match self {
            Self::WsBroadcastTokenSwapsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_swaps_event(self) -> Option<WsBroadcastTokenSwapsEvent> {
        match self {
            Self::WsBroadcastTokenSwapsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_holder_count_event(
        &self,
    ) -> Option<&WsBroadcastTokenHolderCountEvent> {
        match self {
            Self::WsBroadcastTokenHolderCountEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_holder_count_event(
        self,
    ) -> Option<WsBroadcastTokenHolderCountEvent> {
        match self {
            Self::WsBroadcastTokenHolderCountEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_holder_balances_event(
        &self,
    ) -> Option<&WsBroadcastTokenHolderBalancesEvent> {
        match self {
            Self::WsBroadcastTokenHolderBalancesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_holder_balances_event(
        self,
    ) -> Option<WsBroadcastTokenHolderBalancesEvent> {
        match self {
            Self::WsBroadcastTokenHolderBalancesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_holders_change_event(
        &self,
    ) -> Option<&WsBroadcastTokenHoldersChangeEvent> {
        match self {
            Self::WsBroadcastTokenHoldersChangeEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_holders_change_event(
        self,
    ) -> Option<WsBroadcastTokenHoldersChangeEvent> {
        match self {
            Self::WsBroadcastTokenHoldersChangeEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_holders_event(&self) -> Option<&WsBroadcastTokenHoldersEvent> {
        match self {
            Self::WsBroadcastTokenHoldersEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_holders_event(self) -> Option<WsBroadcastTokenHoldersEvent> {
        match self {
            Self::WsBroadcastTokenHoldersEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_top_traders_event(
        &self,
    ) -> Option<&WsBroadcastTokenTopTradersEvent> {
        match self {
            Self::WsBroadcastTokenTopTradersEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_top_traders_event(
        self,
    ) -> Option<WsBroadcastTokenTopTradersEvent> {
        match self {
            Self::WsBroadcastTokenTopTradersEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_migration_event(&self) -> Option<&WsBroadcastTokenMigrationEvent> {
        match self {
            Self::WsBroadcastTokenMigrationEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_migration_event(self) -> Option<WsBroadcastTokenMigrationEvent> {
        match self {
            Self::WsBroadcastTokenMigrationEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_chart_markers_event(&self) -> Option<&WsBroadcastChartMarkersEvent> {
        match self {
            Self::WsBroadcastChartMarkersEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_chart_markers_event(self) -> Option<WsBroadcastChartMarkersEvent> {
        match self {
            Self::WsBroadcastChartMarkersEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_dev_tokens_event(
        &self,
    ) -> Option<&WsBroadcastTokenDevTokensEvent> {
        match self {
            Self::WsBroadcastTokenDevTokensEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_dev_tokens_event(
        self,
    ) -> Option<WsBroadcastTokenDevTokensEvent> {
        match self {
            Self::WsBroadcastTokenDevTokensEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_safety_event(&self) -> Option<&WsBroadcastTokenSafetyEvent> {
        match self {
            Self::WsBroadcastTokenSafetyEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_safety_event(self) -> Option<WsBroadcastTokenSafetyEvent> {
        match self {
            Self::WsBroadcastTokenSafetyEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trader_ranking_event(&self) -> Option<&WsBroadcastTraderRankingEvent> {
        match self {
            Self::WsBroadcastTraderRankingEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trader_ranking_event(self) -> Option<WsBroadcastTraderRankingEvent> {
        match self {
            Self::WsBroadcastTraderRankingEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trader_overview_event(&self) -> Option<&WsBroadcastTraderOverviewEvent> {
        match self {
            Self::WsBroadcastTraderOverviewEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trader_overview_event(self) -> Option<WsBroadcastTraderOverviewEvent> {
        match self {
            Self::WsBroadcastTraderOverviewEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_pnl_event(&self) -> Option<&WsBroadcastUserPnlEvent> {
        match self {
            Self::WsBroadcastUserPnlEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_pnl_event(self) -> Option<WsBroadcastUserPnlEvent> {
        match self {
            Self::WsBroadcastUserPnlEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_quote_event(&self) -> Option<&WsBroadcastTradeQuoteEvent> {
        match self {
            Self::WsBroadcastTradeQuoteEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_quote_event(self) -> Option<WsBroadcastTradeQuoteEvent> {
        match self {
            Self::WsBroadcastTradeQuoteEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trader_swaps_event(&self) -> Option<&WsBroadcastTraderSwapsEvent> {
        match self {
            Self::WsBroadcastTraderSwapsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trader_swaps_event(self) -> Option<WsBroadcastTraderSwapsEvent> {
        match self {
            Self::WsBroadcastTraderSwapsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trader_token_pnl_event(
        &self,
    ) -> Option<&WsBroadcastTraderTokenPnlEvent> {
        match self {
            Self::WsBroadcastTraderTokenPnlEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trader_token_pnl_event(
        self,
    ) -> Option<WsBroadcastTraderTokenPnlEvent> {
        match self {
            Self::WsBroadcastTraderTokenPnlEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trader_token_swaps_event(
        &self,
    ) -> Option<&WsBroadcastTraderTokenSwapsEvent> {
        match self {
            Self::WsBroadcastTraderTokenSwapsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trader_token_swaps_event(
        self,
    ) -> Option<WsBroadcastTraderTokenSwapsEvent> {
        match self {
            Self::WsBroadcastTraderTokenSwapsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trader_token_pnl_detail_event(
        &self,
    ) -> Option<&WsBroadcastTraderTokenPnlDetailEvent> {
        match self {
            Self::WsBroadcastTraderTokenPnlDetailEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trader_token_pnl_detail_event(
        self,
    ) -> Option<WsBroadcastTraderTokenPnlDetailEvent> {
        match self {
            Self::WsBroadcastTraderTokenPnlDetailEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_bots_logs_event(&self) -> Option<&WsBroadcastBotsLogsEvent> {
        match self {
            Self::WsBroadcastBotsLogsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_bots_logs_event(self) -> Option<WsBroadcastBotsLogsEvent> {
        match self {
            Self::WsBroadcastBotsLogsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_bots_balance_changes_event(
        &self,
    ) -> Option<&WsBroadcastBotsBalanceChangesEvent> {
        match self {
            Self::WsBroadcastBotsBalanceChangesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_bots_balance_changes_event(
        self,
    ) -> Option<WsBroadcastBotsBalanceChangesEvent> {
        match self {
            Self::WsBroadcastBotsBalanceChangesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_bots_event(&self) -> Option<&WsBroadcastBotsEvent> {
        match self {
            Self::WsBroadcastBotsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_bots_event(self) -> Option<WsBroadcastBotsEvent> {
        match self {
            Self::WsBroadcastBotsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_bots_stats_event(&self) -> Option<&WsBroadcastBotsStatsEvent> {
        match self {
            Self::WsBroadcastBotsStatsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_bots_stats_event(self) -> Option<WsBroadcastBotsStatsEvent> {
        match self {
            Self::WsBroadcastBotsStatsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_bots_trades_event(&self) -> Option<&WsBroadcastBotsTradesEvent> {
        match self {
            Self::WsBroadcastBotsTradesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_bots_trades_event(self) -> Option<WsBroadcastBotsTradesEvent> {
        match self {
            Self::WsBroadcastBotsTradesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_presets_event(&self) -> Option<&WsBroadcastTradePresetsEvent> {
        match self {
            Self::WsBroadcastTradePresetsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_presets_event(self) -> Option<WsBroadcastTradePresetsEvent> {
        match self {
            Self::WsBroadcastTradePresetsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_settings_event(&self) -> Option<&WsBroadcastUserSettingsEvent> {
        match self {
            Self::WsBroadcastUserSettingsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_settings_event(self) -> Option<WsBroadcastUserSettingsEvent> {
        match self {
            Self::WsBroadcastUserSettingsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_profile_event(&self) -> Option<&WsBroadcastUserProfileEvent> {
        match self {
            Self::WsBroadcastUserProfileEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_profile_event(self) -> Option<WsBroadcastUserProfileEvent> {
        match self {
            Self::WsBroadcastUserProfileEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_favourites_event(&self) -> Option<&WsBroadcastUserFavouritesEvent> {
        match self {
            Self::WsBroadcastUserFavouritesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_favourites_event(self) -> Option<WsBroadcastUserFavouritesEvent> {
        match self {
            Self::WsBroadcastUserFavouritesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_referral_code_event(&self) -> Option<&WsBroadcastReferralCodeEvent> {
        match self {
            Self::WsBroadcastReferralCodeEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_referral_code_event(self) -> Option<WsBroadcastReferralCodeEvent> {
        match self {
            Self::WsBroadcastReferralCodeEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_referral_commissions_summary_event(
        &self,
    ) -> Option<&WsBroadcastReferralCommissionsSummaryEvent> {
        match self {
            Self::WsBroadcastReferralCommissionsSummaryEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_referral_commissions_summary_event(
        self,
    ) -> Option<WsBroadcastReferralCommissionsSummaryEvent> {
        match self {
            Self::WsBroadcastReferralCommissionsSummaryEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_rewards_claimed_confirmed_event(
        &self,
    ) -> Option<&WsBroadcastRewardsClaimedConfirmedEvent> {
        match self {
            Self::WsBroadcastRewardsClaimedConfirmedEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_rewards_claimed_confirmed_event(
        self,
    ) -> Option<WsBroadcastRewardsClaimedConfirmedEvent> {
        match self {
            Self::WsBroadcastRewardsClaimedConfirmedEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_tg_status_event(&self) -> Option<&WsBroadcastUserTgStatusEvent> {
        match self {
            Self::WsBroadcastUserTgStatusEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_tg_status_event(self) -> Option<WsBroadcastUserTgStatusEvent> {
        match self {
            Self::WsBroadcastUserTgStatusEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_tg_chats_event(
        &self,
    ) -> Option<&WsBroadcastWatchlistTgChatsEvent> {
        match self {
            Self::WsBroadcastWatchlistTgChatsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_tg_chats_event(
        self,
    ) -> Option<WsBroadcastWatchlistTgChatsEvent> {
        match self {
            Self::WsBroadcastWatchlistTgChatsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_tg_chat_senders_event(
        &self,
    ) -> Option<&WsBroadcastWatchlistTgChatSendersEvent> {
        match self {
            Self::WsBroadcastWatchlistTgChatSendersEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_tg_chat_senders_event(
        self,
    ) -> Option<WsBroadcastWatchlistTgChatSendersEvent> {
        match self {
            Self::WsBroadcastWatchlistTgChatSendersEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_tg_chat_topics_event(
        &self,
    ) -> Option<&WsBroadcastWatchlistTgChatTopicsEvent> {
        match self {
            Self::WsBroadcastWatchlistTgChatTopicsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_tg_chat_topics_event(
        self,
    ) -> Option<WsBroadcastWatchlistTgChatTopicsEvent> {
        match self {
            Self::WsBroadcastWatchlistTgChatTopicsEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_buy_created_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeBuyCreatedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeBuyCreatedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_buy_created_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeBuyCreatedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeBuyCreatedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_buy_created_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeBuyCreatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeBuyCreatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_buy_created_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeBuyCreatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeBuyCreatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_sell_created_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSellCreatedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSellCreatedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_sell_created_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeSellCreatedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSellCreatedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_sell_created_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSellCreatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSellCreatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_sell_created_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeSellCreatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSellCreatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_buy_submitted_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeBuySubmittedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeBuySubmittedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_buy_submitted_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeBuySubmittedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeBuySubmittedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_buy_submitted_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeBuySubmittedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeBuySubmittedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_buy_submitted_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeBuySubmittedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeBuySubmittedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_sell_submitted_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSellSubmittedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSellSubmittedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_sell_submitted_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeSellSubmittedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSellSubmittedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_sell_submitted_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSellSubmittedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSellSubmittedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_sell_submitted_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeSellSubmittedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSellSubmittedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_swap_confirmed_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_swap_confirmed_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_swap_confirmed_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_swap_confirmed_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_swap_finalized_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_swap_finalized_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_swap_finalized_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_swap_finalized_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_price_updated_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradePriceUpdatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradePriceUpdatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_price_updated_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradePriceUpdatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradePriceUpdatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_target_met_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeTargetMetUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetMetUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_target_met_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeTargetMetUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetMetUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_target_met_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeTargetMetUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetMetUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_target_met_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeTargetMetUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetMetUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_settings_updated_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_settings_updated_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_settings_updated_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_settings_updated_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_target_added_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeTargetAddedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetAddedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_target_added_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeTargetAddedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetAddedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_target_added_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeTargetAddedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetAddedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_target_added_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeTargetAddedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetAddedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_target_updated_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_target_updated_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_target_updated_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_target_updated_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_target_removed_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeTargetRemovedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetRemovedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_target_removed_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeTargetRemovedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetRemovedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_target_removed_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeTargetRemovedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetRemovedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_target_removed_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeTargetRemovedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeTargetRemovedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_abort_confirmed_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_abort_confirmed_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_abort_confirmed_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_abort_confirmed_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_cancel_confirmed_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_cancel_confirmed_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_cancel_confirmed_user_trades_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_cancel_confirmed_user_trades_update_event(
        self,
    ) -> Option<WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent> {
        match self {
            Self::WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_swap_quick_confirm_user_trade_update_event(
        &self,
    ) -> Option<&WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_swap_quick_confirm_user_trade_update_event(
        self,
    ) -> Option<WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent> {
        match self {
            Self::WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_trade_update_error_user_trade_update_error_event(
        &self,
    ) -> Option<&WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent> {
        match self {
            Self::WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_trade_update_error_user_trade_update_error_event(
        self,
    ) -> Option<WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent> {
        match self {
            Self::WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_balance_event(&self) -> Option<&WsBroadcastUserBalanceEvent> {
        match self {
            Self::WsBroadcastUserBalanceEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_balance_event(self) -> Option<WsBroadcastUserBalanceEvent> {
        match self {
            Self::WsBroadcastUserBalanceEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_deposit_event(&self) -> Option<&WsBroadcastUserDepositEvent> {
        match self {
            Self::WsBroadcastUserDepositEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_deposit_event(self) -> Option<WsBroadcastUserDepositEvent> {
        match self {
            Self::WsBroadcastUserDepositEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_withdraw_event(&self) -> Option<&WsBroadcastUserWithdrawEvent> {
        match self {
            Self::WsBroadcastUserWithdrawEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_withdraw_event(self) -> Option<WsBroadcastUserWithdrawEvent> {
        match self {
            Self::WsBroadcastUserWithdrawEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_venue_funding_status_event(
        &self,
    ) -> Option<&WsBroadcastVenueFundingStatusEvent> {
        match self {
            Self::WsBroadcastVenueFundingStatusEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_venue_funding_status_event(
        self,
    ) -> Option<WsBroadcastVenueFundingStatusEvent> {
        match self {
            Self::WsBroadcastVenueFundingStatusEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_trades_event(&self) -> Option<&WsBroadcastUserTradesEvent> {
        match self {
            Self::WsBroadcastUserTradesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_trades_event(self) -> Option<WsBroadcastUserTradesEvent> {
        match self {
            Self::WsBroadcastUserTradesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_tg_qr_login_event(&self) -> Option<&WsBroadcastUserTgQrLoginEvent> {
        match self {
            Self::WsBroadcastUserTgQrLoginEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_tg_qr_login_event(self) -> Option<WsBroadcastUserTgQrLoginEvent> {
        match self {
            Self::WsBroadcastUserTgQrLoginEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_user_tg_action_event(&self) -> Option<&WsBroadcastUserTgActionEvent> {
        match self {
            Self::WsBroadcastUserTgActionEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_user_tg_action_event(self) -> Option<WsBroadcastUserTgActionEvent> {
        match self {
            Self::WsBroadcastUserTgActionEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_call_event(&self) -> Option<&WsBroadcastWatchlistCallEvent> {
        match self {
            Self::WsBroadcastWatchlistCallEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_call_event(self) -> Option<WsBroadcastWatchlistCallEvent> {
        match self {
            Self::WsBroadcastWatchlistCallEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_update_event(
        &self,
    ) -> Option<&WsBroadcastWatchlistUpdateEvent> {
        match self {
            Self::WsBroadcastWatchlistUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_update_event(
        self,
    ) -> Option<WsBroadcastWatchlistUpdateEvent> {
        match self {
            Self::WsBroadcastWatchlistUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_feed_event(&self) -> Option<&WsBroadcastWatchlistFeedEvent> {
        match self {
            Self::WsBroadcastWatchlistFeedEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_feed_event(self) -> Option<WsBroadcastWatchlistFeedEvent> {
        match self {
            Self::WsBroadcastWatchlistFeedEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_sources_event(
        &self,
    ) -> Option<&WsBroadcastWatchlistSourcesEvent> {
        match self {
            Self::WsBroadcastWatchlistSourcesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_sources_event(
        self,
    ) -> Option<WsBroadcastWatchlistSourcesEvent> {
        match self {
            Self::WsBroadcastWatchlistSourcesEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_ranking_event(
        &self,
    ) -> Option<&WsBroadcastWatchlistRankingEvent> {
        match self {
            Self::WsBroadcastWatchlistRankingEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_ranking_event(
        self,
    ) -> Option<WsBroadcastWatchlistRankingEvent> {
        match self {
            Self::WsBroadcastWatchlistRankingEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_feed_call_event(&self) -> Option<&WsBroadcastTokenFeedCallEvent> {
        match self {
            Self::WsBroadcastTokenFeedCallEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_feed_call_event(self) -> Option<WsBroadcastTokenFeedCallEvent> {
        match self {
            Self::WsBroadcastTokenFeedCallEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_feed_update_event(
        &self,
    ) -> Option<&WsBroadcastTokenFeedUpdateEvent> {
        match self {
            Self::WsBroadcastTokenFeedUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_feed_update_event(
        self,
    ) -> Option<WsBroadcastTokenFeedUpdateEvent> {
        match self {
            Self::WsBroadcastTokenFeedUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_token_feed_event(&self) -> Option<&WsBroadcastTokenFeedEvent> {
        match self {
            Self::WsBroadcastTokenFeedEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_token_feed_event(self) -> Option<WsBroadcastTokenFeedEvent> {
        match self {
            Self::WsBroadcastTokenFeedEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_scanner_tokens_event(&self) -> Option<&WsBroadcastScannerTokensEvent> {
        match self {
            Self::WsBroadcastScannerTokensEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_scanner_tokens_event(self) -> Option<WsBroadcastScannerTokensEvent> {
        match self {
            Self::WsBroadcastScannerTokensEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_scanner_update_event(&self) -> Option<&WsBroadcastScannerUpdateEvent> {
        match self {
            Self::WsBroadcastScannerUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_scanner_update_event(self) -> Option<WsBroadcastScannerUpdateEvent> {
        match self {
            Self::WsBroadcastScannerUpdateEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_custom_signal_watchlist_feed_event(
        &self,
    ) -> Option<&WsBroadcastCustomSignalWatchlistFeedEvent> {
        match self {
            Self::WsBroadcastCustomSignalWatchlistFeedEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_custom_signal_watchlist_feed_event(
        self,
    ) -> Option<WsBroadcastCustomSignalWatchlistFeedEvent> {
        match self {
            Self::WsBroadcastCustomSignalWatchlistFeedEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_custom_signal_watchlist_ranking_event(
        &self,
    ) -> Option<&WsBroadcastCustomSignalWatchlistRankingEvent> {
        match self {
            Self::WsBroadcastCustomSignalWatchlistRankingEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_custom_signal_watchlist_ranking_event(
        self,
    ) -> Option<WsBroadcastCustomSignalWatchlistRankingEvent> {
        match self {
            Self::WsBroadcastCustomSignalWatchlistRankingEvent(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsBroadcastEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsBroadcastPegPricesEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastScannerOverviewEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastFeeEstimateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTwitterEventEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastLabeledWalletSwapEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastThesisEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastRingsFeedRowEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenCandleEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenPriceEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenStatsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenSwapsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenHolderCountEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenHolderBalancesEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenHoldersChangeEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenHoldersEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenTopTradersEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenMigrationEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastChartMarkersEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenDevTokensEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenSafetyEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTraderRankingEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTraderOverviewEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserPnlEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeQuoteEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTraderSwapsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTraderTokenPnlEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTraderTokenSwapsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTraderTokenPnlDetailEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastBotsLogsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastBotsBalanceChangesEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastBotsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastBotsStatsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastBotsTradesEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradePresetsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserSettingsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserProfileEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserFavouritesEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastReferralCodeEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastReferralCommissionsSummaryEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastRewardsClaimedConfirmedEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserTgStatusEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistTgChatsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistTgChatSendersEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistTgChatTopicsEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeBuyCreatedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeBuyCreatedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSellCreatedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSellCreatedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeBuySubmittedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeBuySubmittedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSellSubmittedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSellSubmittedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradePriceUpdatedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeTargetMetUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeTargetMetUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeTargetAddedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeTargetAddedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeTargetRemovedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeTargetRemovedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserBalanceEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserDepositEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserWithdrawEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastVenueFundingStatusEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserTradesEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserTgQrLoginEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastUserTgActionEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistCallEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistFeedEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistSourcesEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistRankingEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenFeedCallEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenFeedUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastTokenFeedEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastScannerTokensEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastScannerUpdateEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastCustomSignalWatchlistFeedEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastCustomSignalWatchlistRankingEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
