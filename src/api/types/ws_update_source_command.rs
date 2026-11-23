pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "source")]
#[non_exhaustive]
pub enum WsUpdateSourceCommand {
    #[serde(rename = "activeTrades")]
    #[non_exhaustive]
    ActiveTrades {
        params: WsUpdateSourceActiveTradesCommandParams,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceActiveTradesCommandType,
    },

    #[serde(rename = "balanceChanges")]
    #[non_exhaustive]
    BalanceChanges {
        params: BotsBalanceChangesPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceBalanceChangesCommandType,
    },

    #[serde(rename = "bots")]
    #[non_exhaustive]
    Bots {
        params: BotsListPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceBotsCommandType,
    },

    #[serde(rename = "calls")]
    #[non_exhaustive]
    Calls {
        params: TokenCallsQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceCallsCommandType,
    },

    #[serde(rename = "candles")]
    #[non_exhaustive]
    Candles {
        params: TokenCandlesQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceCandlesCommandType,
    },

    #[serde(rename = "commissionsSummary")]
    #[non_exhaustive]
    CommissionsSummary {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceCommissionsSummaryCommandType,
    },

    #[serde(rename = "completedTrades")]
    #[non_exhaustive]
    CompletedTrades {
        params: WsUpdateSourceCompletedTradesCommandParams,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceCompletedTradesCommandType,
    },

    #[serde(rename = "devTokens")]
    #[non_exhaustive]
    DevTokens {
        params: TokenDevTokensQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceDevTokensCommandType,
    },

    #[serde(rename = "favourites")]
    #[non_exhaustive]
    Favourites {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceFavouritesCommandType,
    },

    #[serde(rename = "feed.all")]
    #[non_exhaustive]
    FeedAll {
        params: WatchlistFeedQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceFeedAllCommandType,
    },

    #[serde(rename = "feed.callers")]
    #[non_exhaustive]
    FeedCallers {
        params: WatchlistFeedQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceFeedCallersCommandType,
    },

    #[serde(rename = "feed.lists")]
    #[non_exhaustive]
    FeedLists {
        params: WatchlistFeedQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceFeedListsCommandType,
    },

    #[serde(rename = "feed.tg")]
    #[non_exhaustive]
    FeedTg {
        params: WatchlistFeedQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceFeedTgCommandType,
    },

    #[serde(rename = "feed.wallets")]
    #[non_exhaustive]
    FeedWallets {
        params: WatchlistFeedQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceFeedWalletsCommandType,
    },

    #[serde(rename = "graduated")]
    #[non_exhaustive]
    Graduated {
        params: MemepoolPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceGraduatedCommandType,
    },

    #[serde(rename = "graduating")]
    #[non_exhaustive]
    Graduating {
        params: MemepoolPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceGraduatingCommandType,
    },

    #[serde(rename = "holders")]
    #[non_exhaustive]
    Holders {
        params: TokenHoldersQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceHoldersCommandType,
    },

    #[serde(rename = "logs")]
    #[non_exhaustive]
    Logs {
        params: BotsLogsPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceLogsCommandType,
    },

    #[serde(rename = "new")]
    #[non_exhaustive]
    New {
        params: WsUpdateSourceNewCommandParams,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceNewCommandType,
    },

    #[serde(rename = "profile")]
    #[non_exhaustive]
    Profile {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceProfileCommandType,
    },

    #[serde(rename = "ranking.all")]
    #[non_exhaustive]
    RankingAll {
        params: WatchlistRankingQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceRankingAllCommandType,
    },

    #[serde(rename = "ranking.callers")]
    #[non_exhaustive]
    RankingCallers {
        params: WatchlistRankingQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceRankingCallersCommandType,
    },

    #[serde(rename = "ranking.lists")]
    #[non_exhaustive]
    RankingLists {
        params: WatchlistRankingQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceRankingListsCommandType,
    },

    #[serde(rename = "ranking.tg")]
    #[non_exhaustive]
    RankingTg {
        params: WatchlistRankingQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceRankingTgCommandType,
    },

    #[serde(rename = "ranking.wallets")]
    #[non_exhaustive]
    RankingWallets {
        params: WatchlistRankingQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceRankingWalletsCommandType,
    },

    #[serde(rename = "referralCode")]
    #[non_exhaustive]
    ReferralCode {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceReferralCodeCommandType,
    },

    #[serde(rename = "results")]
    #[non_exhaustive]
    Results {
        params: SearchPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceResultsCommandType,
    },

    #[serde(rename = "safety")]
    #[non_exhaustive]
    Safety {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceSafetyCommandType,
    },

    #[serde(rename = "settings")]
    #[non_exhaustive]
    Settings {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceSettingsCommandType,
    },

    #[serde(rename = "sources.all")]
    #[non_exhaustive]
    SourcesAll {
        params: WatchlistSourcesPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceSourcesAllCommandType,
    },

    #[serde(rename = "sources.callers")]
    #[non_exhaustive]
    SourcesCallers {
        params: WatchlistSourcesPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceSourcesCallersCommandType,
    },

    #[serde(rename = "sources.lists")]
    #[non_exhaustive]
    SourcesLists {
        params: WatchlistSourcesPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceSourcesListsCommandType,
    },

    #[serde(rename = "sources.tg")]
    #[non_exhaustive]
    SourcesTg {
        params: WatchlistSourcesPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceSourcesTgCommandType,
    },

    #[serde(rename = "sources.wallets")]
    #[non_exhaustive]
    SourcesWallets {
        params: WatchlistSourcesPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceSourcesWalletsCommandType,
    },

    #[serde(rename = "stats")]
    #[non_exhaustive]
    Stats {
        params: BotsStatsPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceStatsCommandType,
    },

    #[serde(rename = "swaps")]
    #[non_exhaustive]
    Swaps {
        params: TokenSwapsQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceSwapsCommandType,
    },

    #[serde(rename = "tgChatSenders")]
    #[non_exhaustive]
    TgChatSenders {
        params: TgChatCatalogPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTgChatSendersCommandType,
    },

    #[serde(rename = "tgChatTopics")]
    #[non_exhaustive]
    TgChatTopics {
        params: TgChatCatalogPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTgChatTopicsCommandType,
    },

    #[serde(rename = "tgChats")]
    #[non_exhaustive]
    TgChats {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTgChatsCommandType,
    },

    #[serde(rename = "tgLoginStatus")]
    #[non_exhaustive]
    TgLoginStatus {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTgLoginStatusCommandType,
    },

    #[serde(rename = "token")]
    #[non_exhaustive]
    Token {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTokenCommandType,
    },

    #[serde(rename = "topGainers")]
    #[non_exhaustive]
    TopGainers {
        params: ScannerPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTopGainersCommandType,
    },

    #[serde(rename = "topTraders")]
    #[non_exhaustive]
    TopTraders {
        params: TokenTopTradersQuery,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTopTradersCommandType,
    },

    #[serde(rename = "topVolume")]
    #[non_exhaustive]
    TopVolume {
        params: ScannerPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTopVolumeCommandType,
    },

    #[serde(rename = "tradePresets")]
    #[non_exhaustive]
    TradePresets {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTradePresetsCommandType,
    },

    #[serde(rename = "trending")]
    #[non_exhaustive]
    Trending {
        params: ScannerPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceTrendingCommandType,
    },

    #[serde(rename = "wallets")]
    #[non_exhaustive]
    Wallets {
        params: FixedPageSource,
        #[serde(rename = "requestId")]
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<String>,
        #[serde(rename = "subId")]
        sub_id: String,
        r#type: WsUpdateSourceWalletsCommandType,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl WsUpdateSourceCommand {
    pub fn active_trades(
        params: WsUpdateSourceActiveTradesCommandParams,
        sub_id: String,
        r#type: WsUpdateSourceActiveTradesCommandType,
    ) -> Self {
        Self::ActiveTrades {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn balance_changes(
        params: BotsBalanceChangesPageSource,
        sub_id: String,
        r#type: WsUpdateSourceBalanceChangesCommandType,
    ) -> Self {
        Self::BalanceChanges {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn bots(
        params: BotsListPageSource,
        sub_id: String,
        r#type: WsUpdateSourceBotsCommandType,
    ) -> Self {
        Self::Bots {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn calls(
        params: TokenCallsQuery,
        sub_id: String,
        r#type: WsUpdateSourceCallsCommandType,
    ) -> Self {
        Self::Calls {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn candles(
        params: TokenCandlesQuery,
        sub_id: String,
        r#type: WsUpdateSourceCandlesCommandType,
    ) -> Self {
        Self::Candles {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn commissions_summary(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceCommissionsSummaryCommandType,
    ) -> Self {
        Self::CommissionsSummary {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn completed_trades(
        params: WsUpdateSourceCompletedTradesCommandParams,
        sub_id: String,
        r#type: WsUpdateSourceCompletedTradesCommandType,
    ) -> Self {
        Self::CompletedTrades {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn dev_tokens(
        params: TokenDevTokensQuery,
        sub_id: String,
        r#type: WsUpdateSourceDevTokensCommandType,
    ) -> Self {
        Self::DevTokens {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn favourites(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceFavouritesCommandType,
    ) -> Self {
        Self::Favourites {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn feed_all(
        params: WatchlistFeedQuery,
        sub_id: String,
        r#type: WsUpdateSourceFeedAllCommandType,
    ) -> Self {
        Self::FeedAll {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn feed_callers(
        params: WatchlistFeedQuery,
        sub_id: String,
        r#type: WsUpdateSourceFeedCallersCommandType,
    ) -> Self {
        Self::FeedCallers {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn feed_lists(
        params: WatchlistFeedQuery,
        sub_id: String,
        r#type: WsUpdateSourceFeedListsCommandType,
    ) -> Self {
        Self::FeedLists {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn feed_tg(
        params: WatchlistFeedQuery,
        sub_id: String,
        r#type: WsUpdateSourceFeedTgCommandType,
    ) -> Self {
        Self::FeedTg {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn feed_wallets(
        params: WatchlistFeedQuery,
        sub_id: String,
        r#type: WsUpdateSourceFeedWalletsCommandType,
    ) -> Self {
        Self::FeedWallets {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn graduated(
        params: MemepoolPageSource,
        sub_id: String,
        r#type: WsUpdateSourceGraduatedCommandType,
    ) -> Self {
        Self::Graduated {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn graduating(
        params: MemepoolPageSource,
        sub_id: String,
        r#type: WsUpdateSourceGraduatingCommandType,
    ) -> Self {
        Self::Graduating {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn holders(
        params: TokenHoldersQuery,
        sub_id: String,
        r#type: WsUpdateSourceHoldersCommandType,
    ) -> Self {
        Self::Holders {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn logs(
        params: BotsLogsPageSource,
        sub_id: String,
        r#type: WsUpdateSourceLogsCommandType,
    ) -> Self {
        Self::Logs {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn new(
        params: WsUpdateSourceNewCommandParams,
        sub_id: String,
        r#type: WsUpdateSourceNewCommandType,
    ) -> Self {
        Self::New {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn profile(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceProfileCommandType,
    ) -> Self {
        Self::Profile {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn ranking_all(
        params: WatchlistRankingQuery,
        sub_id: String,
        r#type: WsUpdateSourceRankingAllCommandType,
    ) -> Self {
        Self::RankingAll {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn ranking_callers(
        params: WatchlistRankingQuery,
        sub_id: String,
        r#type: WsUpdateSourceRankingCallersCommandType,
    ) -> Self {
        Self::RankingCallers {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn ranking_lists(
        params: WatchlistRankingQuery,
        sub_id: String,
        r#type: WsUpdateSourceRankingListsCommandType,
    ) -> Self {
        Self::RankingLists {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn ranking_tg(
        params: WatchlistRankingQuery,
        sub_id: String,
        r#type: WsUpdateSourceRankingTgCommandType,
    ) -> Self {
        Self::RankingTg {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn ranking_wallets(
        params: WatchlistRankingQuery,
        sub_id: String,
        r#type: WsUpdateSourceRankingWalletsCommandType,
    ) -> Self {
        Self::RankingWallets {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn referral_code(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceReferralCodeCommandType,
    ) -> Self {
        Self::ReferralCode {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn results(
        params: SearchPageSource,
        sub_id: String,
        r#type: WsUpdateSourceResultsCommandType,
    ) -> Self {
        Self::Results {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn safety(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceSafetyCommandType,
    ) -> Self {
        Self::Safety {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn settings(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceSettingsCommandType,
    ) -> Self {
        Self::Settings {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn sources_all(
        params: WatchlistSourcesPageSource,
        sub_id: String,
        r#type: WsUpdateSourceSourcesAllCommandType,
    ) -> Self {
        Self::SourcesAll {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn sources_callers(
        params: WatchlistSourcesPageSource,
        sub_id: String,
        r#type: WsUpdateSourceSourcesCallersCommandType,
    ) -> Self {
        Self::SourcesCallers {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn sources_lists(
        params: WatchlistSourcesPageSource,
        sub_id: String,
        r#type: WsUpdateSourceSourcesListsCommandType,
    ) -> Self {
        Self::SourcesLists {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn sources_tg(
        params: WatchlistSourcesPageSource,
        sub_id: String,
        r#type: WsUpdateSourceSourcesTgCommandType,
    ) -> Self {
        Self::SourcesTg {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn sources_wallets(
        params: WatchlistSourcesPageSource,
        sub_id: String,
        r#type: WsUpdateSourceSourcesWalletsCommandType,
    ) -> Self {
        Self::SourcesWallets {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn stats(
        params: BotsStatsPageSource,
        sub_id: String,
        r#type: WsUpdateSourceStatsCommandType,
    ) -> Self {
        Self::Stats {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn swaps(
        params: TokenSwapsQuery,
        sub_id: String,
        r#type: WsUpdateSourceSwapsCommandType,
    ) -> Self {
        Self::Swaps {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn tg_chat_senders(
        params: TgChatCatalogPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTgChatSendersCommandType,
    ) -> Self {
        Self::TgChatSenders {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn tg_chat_topics(
        params: TgChatCatalogPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTgChatTopicsCommandType,
    ) -> Self {
        Self::TgChatTopics {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn tg_chats(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTgChatsCommandType,
    ) -> Self {
        Self::TgChats {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn tg_login_status(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTgLoginStatusCommandType,
    ) -> Self {
        Self::TgLoginStatus {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn token(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTokenCommandType,
    ) -> Self {
        Self::Token {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn top_gainers(
        params: ScannerPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTopGainersCommandType,
    ) -> Self {
        Self::TopGainers {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn top_traders(
        params: TokenTopTradersQuery,
        sub_id: String,
        r#type: WsUpdateSourceTopTradersCommandType,
    ) -> Self {
        Self::TopTraders {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn top_volume(
        params: ScannerPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTopVolumeCommandType,
    ) -> Self {
        Self::TopVolume {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn trade_presets(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTradePresetsCommandType,
    ) -> Self {
        Self::TradePresets {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn trending(
        params: ScannerPageSource,
        sub_id: String,
        r#type: WsUpdateSourceTrendingCommandType,
    ) -> Self {
        Self::Trending {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn wallets(
        params: FixedPageSource,
        sub_id: String,
        r#type: WsUpdateSourceWalletsCommandType,
    ) -> Self {
        Self::Wallets {
            params,
            request_id: None,
            sub_id,
            r#type,
        }
    }

    pub fn active_trades_with_request_id(
        params: WsUpdateSourceActiveTradesCommandParams,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceActiveTradesCommandType,
    ) -> Self {
        Self::ActiveTrades {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn balance_changes_with_request_id(
        params: BotsBalanceChangesPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceBalanceChangesCommandType,
    ) -> Self {
        Self::BalanceChanges {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn bots_with_request_id(
        params: BotsListPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceBotsCommandType,
    ) -> Self {
        Self::Bots {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn calls_with_request_id(
        params: TokenCallsQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceCallsCommandType,
    ) -> Self {
        Self::Calls {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn candles_with_request_id(
        params: TokenCandlesQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceCandlesCommandType,
    ) -> Self {
        Self::Candles {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn commissions_summary_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceCommissionsSummaryCommandType,
    ) -> Self {
        Self::CommissionsSummary {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn completed_trades_with_request_id(
        params: WsUpdateSourceCompletedTradesCommandParams,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceCompletedTradesCommandType,
    ) -> Self {
        Self::CompletedTrades {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn dev_tokens_with_request_id(
        params: TokenDevTokensQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceDevTokensCommandType,
    ) -> Self {
        Self::DevTokens {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn favourites_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceFavouritesCommandType,
    ) -> Self {
        Self::Favourites {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn feed_all_with_request_id(
        params: WatchlistFeedQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceFeedAllCommandType,
    ) -> Self {
        Self::FeedAll {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn feed_callers_with_request_id(
        params: WatchlistFeedQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceFeedCallersCommandType,
    ) -> Self {
        Self::FeedCallers {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn feed_lists_with_request_id(
        params: WatchlistFeedQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceFeedListsCommandType,
    ) -> Self {
        Self::FeedLists {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn feed_tg_with_request_id(
        params: WatchlistFeedQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceFeedTgCommandType,
    ) -> Self {
        Self::FeedTg {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn feed_wallets_with_request_id(
        params: WatchlistFeedQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceFeedWalletsCommandType,
    ) -> Self {
        Self::FeedWallets {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn graduated_with_request_id(
        params: MemepoolPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceGraduatedCommandType,
    ) -> Self {
        Self::Graduated {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn graduating_with_request_id(
        params: MemepoolPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceGraduatingCommandType,
    ) -> Self {
        Self::Graduating {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn holders_with_request_id(
        params: TokenHoldersQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceHoldersCommandType,
    ) -> Self {
        Self::Holders {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn logs_with_request_id(
        params: BotsLogsPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceLogsCommandType,
    ) -> Self {
        Self::Logs {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn new_with_request_id(
        params: WsUpdateSourceNewCommandParams,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceNewCommandType,
    ) -> Self {
        Self::New {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn profile_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceProfileCommandType,
    ) -> Self {
        Self::Profile {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn ranking_all_with_request_id(
        params: WatchlistRankingQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceRankingAllCommandType,
    ) -> Self {
        Self::RankingAll {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn ranking_callers_with_request_id(
        params: WatchlistRankingQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceRankingCallersCommandType,
    ) -> Self {
        Self::RankingCallers {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn ranking_lists_with_request_id(
        params: WatchlistRankingQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceRankingListsCommandType,
    ) -> Self {
        Self::RankingLists {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn ranking_tg_with_request_id(
        params: WatchlistRankingQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceRankingTgCommandType,
    ) -> Self {
        Self::RankingTg {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn ranking_wallets_with_request_id(
        params: WatchlistRankingQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceRankingWalletsCommandType,
    ) -> Self {
        Self::RankingWallets {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn referral_code_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceReferralCodeCommandType,
    ) -> Self {
        Self::ReferralCode {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn results_with_request_id(
        params: SearchPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceResultsCommandType,
    ) -> Self {
        Self::Results {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn safety_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceSafetyCommandType,
    ) -> Self {
        Self::Safety {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn settings_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceSettingsCommandType,
    ) -> Self {
        Self::Settings {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn sources_all_with_request_id(
        params: WatchlistSourcesPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceSourcesAllCommandType,
    ) -> Self {
        Self::SourcesAll {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn sources_callers_with_request_id(
        params: WatchlistSourcesPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceSourcesCallersCommandType,
    ) -> Self {
        Self::SourcesCallers {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn sources_lists_with_request_id(
        params: WatchlistSourcesPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceSourcesListsCommandType,
    ) -> Self {
        Self::SourcesLists {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn sources_tg_with_request_id(
        params: WatchlistSourcesPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceSourcesTgCommandType,
    ) -> Self {
        Self::SourcesTg {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn sources_wallets_with_request_id(
        params: WatchlistSourcesPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceSourcesWalletsCommandType,
    ) -> Self {
        Self::SourcesWallets {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn stats_with_request_id(
        params: BotsStatsPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceStatsCommandType,
    ) -> Self {
        Self::Stats {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn swaps_with_request_id(
        params: TokenSwapsQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceSwapsCommandType,
    ) -> Self {
        Self::Swaps {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn tg_chat_senders_with_request_id(
        params: TgChatCatalogPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTgChatSendersCommandType,
    ) -> Self {
        Self::TgChatSenders {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn tg_chat_topics_with_request_id(
        params: TgChatCatalogPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTgChatTopicsCommandType,
    ) -> Self {
        Self::TgChatTopics {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn tg_chats_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTgChatsCommandType,
    ) -> Self {
        Self::TgChats {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn tg_login_status_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTgLoginStatusCommandType,
    ) -> Self {
        Self::TgLoginStatus {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn token_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTokenCommandType,
    ) -> Self {
        Self::Token {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn top_gainers_with_request_id(
        params: ScannerPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTopGainersCommandType,
    ) -> Self {
        Self::TopGainers {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn top_traders_with_request_id(
        params: TokenTopTradersQuery,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTopTradersCommandType,
    ) -> Self {
        Self::TopTraders {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn top_volume_with_request_id(
        params: ScannerPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTopVolumeCommandType,
    ) -> Self {
        Self::TopVolume {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn trade_presets_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTradePresetsCommandType,
    ) -> Self {
        Self::TradePresets {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn trending_with_request_id(
        params: ScannerPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceTrendingCommandType,
    ) -> Self {
        Self::Trending {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn wallets_with_request_id(
        params: FixedPageSource,
        request_id: String,
        sub_id: String,
        r#type: WsUpdateSourceWalletsCommandType,
    ) -> Self {
        Self::Wallets {
            params,
            request_id: Some(request_id),
            sub_id,
            r#type,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
