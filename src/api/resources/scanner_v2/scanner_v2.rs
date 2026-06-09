use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ScannerV2Client {
    pub http_client: HttpClient,
}

impl ScannerV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn scanner_list(
        &self,
        request: &ScannerListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/scanner",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .serialize("timeFrame", request.time_frame.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize_array("platforms", request.platforms.clone())
                    .bool("dexPaid", request.dex_paid.clone())
                    .bool(
                        "freezeAuthorityDisabled",
                        request.freeze_authority_disabled.clone(),
                    )
                    .bool(
                        "mintAuthorityDisabled",
                        request.mint_authority_disabled.clone(),
                    )
                    .bool("isRenounced", request.is_renounced.clone())
                    .bool("isVerified", request.is_verified.clone())
                    .bool("lpLocked", request.lp_locked.clone())
                    .bool("notHoneypot", request.not_honeypot.clone())
                    .bool("notProxy", request.not_proxy.clone())
                    .bool("hideBondingCurve", request.hide_bonding_curve.clone())
                    .bool(
                        "hideBondingCurveGraduated",
                        request.hide_bonding_curve_graduated.clone(),
                    )
                    .float(
                        "maxDevWalletPercent",
                        request.max_dev_wallet_percent.clone(),
                    )
                    .float("maxWalletPercent", request.max_wallet_percent.clone())
                    .float("maxTxPercent", request.max_tx_percent.clone())
                    .float("minMarketCap", request.min_market_cap.clone())
                    .float("maxMarketCap", request.max_market_cap.clone())
                    .float("minLiquidity", request.min_liquidity.clone())
                    .float("maxLiquidity", request.max_liquidity.clone())
                    .float("minAgeHours", request.min_age_hours.clone())
                    .float("maxAgeHours", request.max_age_hours.clone())
                    .float("maxBuyTax", request.max_buy_tax.clone())
                    .float("maxSellTax", request.max_sell_tax.clone())
                    .float("maxTransferTax", request.max_transfer_tax.clone())
                    .int("minBuys5m", request.min_buys5m.clone())
                    .int("maxBuys5m", request.max_buys5m.clone())
                    .int("minBuys1h", request.min_buys1h.clone())
                    .int("maxBuys1h", request.max_buys1h.clone())
                    .int("minBuys6h", request.min_buys6h.clone())
                    .int("maxBuys6h", request.max_buys6h.clone())
                    .int("minBuys24h", request.min_buys24h.clone())
                    .int("maxBuys24h", request.max_buys24h.clone())
                    .int("minSells5m", request.min_sells5m.clone())
                    .int("maxSells5m", request.max_sells5m.clone())
                    .int("minSells1h", request.min_sells1h.clone())
                    .int("maxSells1h", request.max_sells1h.clone())
                    .int("minSells6h", request.min_sells6h.clone())
                    .int("maxSells6h", request.max_sells6h.clone())
                    .int("minSells24h", request.min_sells24h.clone())
                    .int("maxSells24h", request.max_sells24h.clone())
                    .int("minTxns5m", request.min_txns5m.clone())
                    .int("maxTxns5m", request.max_txns5m.clone())
                    .int("minTxns1h", request.min_txns1h.clone())
                    .int("maxTxns1h", request.max_txns1h.clone())
                    .int("minTxns6h", request.min_txns6h.clone())
                    .int("maxTxns6h", request.max_txns6h.clone())
                    .int("minTxns24h", request.min_txns24h.clone())
                    .int("maxTxns24h", request.max_txns24h.clone())
                    .float("minVolume5m", request.min_volume5m.clone())
                    .float("maxVolume5m", request.max_volume5m.clone())
                    .float("minVolume1h", request.min_volume1h.clone())
                    .float("maxVolume1h", request.max_volume1h.clone())
                    .float("minVolume6h", request.min_volume6h.clone())
                    .float("maxVolume6h", request.max_volume6h.clone())
                    .float("minVolume24h", request.min_volume24h.clone())
                    .float("maxVolume24h", request.max_volume24h.clone())
                    .float("minPriceChange5m", request.min_price_change5m.clone())
                    .float("maxPriceChange5m", request.max_price_change5m.clone())
                    .float("minPriceChange1h", request.min_price_change1h.clone())
                    .float("maxPriceChange1h", request.max_price_change1h.clone())
                    .float("minPriceChange6h", request.min_price_change6h.clone())
                    .float("maxPriceChange6h", request.max_price_change6h.clone())
                    .float("minPriceChange24h", request.min_price_change24h.clone())
                    .float("maxPriceChange24h", request.max_price_change24h.clone())
                    .bool("hasWebsite", request.has_website.clone())
                    .bool("hasTwitter", request.has_twitter.clone())
                    .bool("hasTelegram", request.has_telegram.clone())
                    .bool("hasDiscord", request.has_discord.clone())
                    .bool("hasAnySocial", request.has_any_social.clone())
                    .int("minSnipers", request.min_snipers.clone())
                    .int("maxSnipers", request.max_snipers.clone())
                    .int("minBundlers", request.min_bundlers.clone())
                    .int("maxBundlers", request.max_bundlers.clone())
                    .int("minInsiders", request.min_insiders.clone())
                    .int("maxInsiders", request.max_insiders.clone())
                    .int("minTraders", request.min_traders.clone())
                    .int("maxTraders", request.max_traders.clone())
                    .float(
                        "minSniperHoldingPct",
                        request.min_sniper_holding_pct.clone(),
                    )
                    .float(
                        "maxSniperHoldingPct",
                        request.max_sniper_holding_pct.clone(),
                    )
                    .float(
                        "minBundlerHoldingPct",
                        request.min_bundler_holding_pct.clone(),
                    )
                    .float(
                        "maxBundlerHoldingPct",
                        request.max_bundler_holding_pct.clone(),
                    )
                    .float(
                        "minInsiderHoldingPct",
                        request.min_insider_holding_pct.clone(),
                    )
                    .float(
                        "maxInsiderHoldingPct",
                        request.max_insider_holding_pct.clone(),
                    )
                    .float(
                        "minTraderHoldingPct",
                        request.min_trader_holding_pct.clone(),
                    )
                    .float(
                        "maxTraderHoldingPct",
                        request.max_trader_holding_pct.clone(),
                    )
                    .float("minDevHoldingPct", request.min_dev_holding_pct.clone())
                    .float("maxDevHoldingPct", request.max_dev_holding_pct.clone())
                    .float("minTop10HoldingPct", request.min_top10holding_pct.clone())
                    .float("maxTop10HoldingPct", request.max_top10holding_pct.clone())
                    .string_array("callers", request.callers.clone())
                    .string_array("algos", request.algos.clone())
                    .string_array("telegramConnections", request.telegram_connections.clone())
                    .int_array("telegramSenders", request.telegram_senders.clone())
                    .string_array("wallets", request.wallets.clone())
                    .int("minCallCount", request.min_call_count.clone())
                    .int("maxCallCount", request.max_call_count.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn scanner_gainers(
        &self,
        request: &ScannerGainersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/scanner/gainers",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .serialize("timeFrame", request.time_frame.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize_array("platforms", request.platforms.clone())
                    .bool("dexPaid", request.dex_paid.clone())
                    .bool(
                        "freezeAuthorityDisabled",
                        request.freeze_authority_disabled.clone(),
                    )
                    .bool(
                        "mintAuthorityDisabled",
                        request.mint_authority_disabled.clone(),
                    )
                    .bool("isRenounced", request.is_renounced.clone())
                    .bool("isVerified", request.is_verified.clone())
                    .bool("lpLocked", request.lp_locked.clone())
                    .bool("notHoneypot", request.not_honeypot.clone())
                    .bool("notProxy", request.not_proxy.clone())
                    .bool("hideBondingCurve", request.hide_bonding_curve.clone())
                    .bool(
                        "hideBondingCurveGraduated",
                        request.hide_bonding_curve_graduated.clone(),
                    )
                    .float(
                        "maxDevWalletPercent",
                        request.max_dev_wallet_percent.clone(),
                    )
                    .float("maxWalletPercent", request.max_wallet_percent.clone())
                    .float("maxTxPercent", request.max_tx_percent.clone())
                    .float("minMarketCap", request.min_market_cap.clone())
                    .float("maxMarketCap", request.max_market_cap.clone())
                    .float("minLiquidity", request.min_liquidity.clone())
                    .float("maxLiquidity", request.max_liquidity.clone())
                    .float("minAgeHours", request.min_age_hours.clone())
                    .float("maxAgeHours", request.max_age_hours.clone())
                    .float("maxBuyTax", request.max_buy_tax.clone())
                    .float("maxSellTax", request.max_sell_tax.clone())
                    .float("maxTransferTax", request.max_transfer_tax.clone())
                    .int("minBuys5m", request.min_buys5m.clone())
                    .int("maxBuys5m", request.max_buys5m.clone())
                    .int("minBuys1h", request.min_buys1h.clone())
                    .int("maxBuys1h", request.max_buys1h.clone())
                    .int("minBuys6h", request.min_buys6h.clone())
                    .int("maxBuys6h", request.max_buys6h.clone())
                    .int("minBuys24h", request.min_buys24h.clone())
                    .int("maxBuys24h", request.max_buys24h.clone())
                    .int("minSells5m", request.min_sells5m.clone())
                    .int("maxSells5m", request.max_sells5m.clone())
                    .int("minSells1h", request.min_sells1h.clone())
                    .int("maxSells1h", request.max_sells1h.clone())
                    .int("minSells6h", request.min_sells6h.clone())
                    .int("maxSells6h", request.max_sells6h.clone())
                    .int("minSells24h", request.min_sells24h.clone())
                    .int("maxSells24h", request.max_sells24h.clone())
                    .int("minTxns5m", request.min_txns5m.clone())
                    .int("maxTxns5m", request.max_txns5m.clone())
                    .int("minTxns1h", request.min_txns1h.clone())
                    .int("maxTxns1h", request.max_txns1h.clone())
                    .int("minTxns6h", request.min_txns6h.clone())
                    .int("maxTxns6h", request.max_txns6h.clone())
                    .int("minTxns24h", request.min_txns24h.clone())
                    .int("maxTxns24h", request.max_txns24h.clone())
                    .float("minVolume5m", request.min_volume5m.clone())
                    .float("maxVolume5m", request.max_volume5m.clone())
                    .float("minVolume1h", request.min_volume1h.clone())
                    .float("maxVolume1h", request.max_volume1h.clone())
                    .float("minVolume6h", request.min_volume6h.clone())
                    .float("maxVolume6h", request.max_volume6h.clone())
                    .float("minVolume24h", request.min_volume24h.clone())
                    .float("maxVolume24h", request.max_volume24h.clone())
                    .float("minPriceChange5m", request.min_price_change5m.clone())
                    .float("maxPriceChange5m", request.max_price_change5m.clone())
                    .float("minPriceChange1h", request.min_price_change1h.clone())
                    .float("maxPriceChange1h", request.max_price_change1h.clone())
                    .float("minPriceChange6h", request.min_price_change6h.clone())
                    .float("maxPriceChange6h", request.max_price_change6h.clone())
                    .float("minPriceChange24h", request.min_price_change24h.clone())
                    .float("maxPriceChange24h", request.max_price_change24h.clone())
                    .bool("hasWebsite", request.has_website.clone())
                    .bool("hasTwitter", request.has_twitter.clone())
                    .bool("hasTelegram", request.has_telegram.clone())
                    .bool("hasDiscord", request.has_discord.clone())
                    .bool("hasAnySocial", request.has_any_social.clone())
                    .int("minSnipers", request.min_snipers.clone())
                    .int("maxSnipers", request.max_snipers.clone())
                    .int("minBundlers", request.min_bundlers.clone())
                    .int("maxBundlers", request.max_bundlers.clone())
                    .int("minInsiders", request.min_insiders.clone())
                    .int("maxInsiders", request.max_insiders.clone())
                    .int("minTraders", request.min_traders.clone())
                    .int("maxTraders", request.max_traders.clone())
                    .float(
                        "minSniperHoldingPct",
                        request.min_sniper_holding_pct.clone(),
                    )
                    .float(
                        "maxSniperHoldingPct",
                        request.max_sniper_holding_pct.clone(),
                    )
                    .float(
                        "minBundlerHoldingPct",
                        request.min_bundler_holding_pct.clone(),
                    )
                    .float(
                        "maxBundlerHoldingPct",
                        request.max_bundler_holding_pct.clone(),
                    )
                    .float(
                        "minInsiderHoldingPct",
                        request.min_insider_holding_pct.clone(),
                    )
                    .float(
                        "maxInsiderHoldingPct",
                        request.max_insider_holding_pct.clone(),
                    )
                    .float(
                        "minTraderHoldingPct",
                        request.min_trader_holding_pct.clone(),
                    )
                    .float(
                        "maxTraderHoldingPct",
                        request.max_trader_holding_pct.clone(),
                    )
                    .float("minDevHoldingPct", request.min_dev_holding_pct.clone())
                    .float("maxDevHoldingPct", request.max_dev_holding_pct.clone())
                    .float("minTop10HoldingPct", request.min_top10holding_pct.clone())
                    .float("maxTop10HoldingPct", request.max_top10holding_pct.clone())
                    .string_array("callers", request.callers.clone())
                    .string_array("algos", request.algos.clone())
                    .string_array("telegramConnections", request.telegram_connections.clone())
                    .int_array("telegramSenders", request.telegram_senders.clone())
                    .string_array("wallets", request.wallets.clone())
                    .int("minCallCount", request.min_call_count.clone())
                    .int("maxCallCount", request.max_call_count.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn scanner_hot(
        &self,
        request: &ScannerHotQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/scanner/hot",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .serialize("timeFrame", request.time_frame.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize_array("platforms", request.platforms.clone())
                    .bool("dexPaid", request.dex_paid.clone())
                    .bool(
                        "freezeAuthorityDisabled",
                        request.freeze_authority_disabled.clone(),
                    )
                    .bool(
                        "mintAuthorityDisabled",
                        request.mint_authority_disabled.clone(),
                    )
                    .bool("isRenounced", request.is_renounced.clone())
                    .bool("isVerified", request.is_verified.clone())
                    .bool("lpLocked", request.lp_locked.clone())
                    .bool("notHoneypot", request.not_honeypot.clone())
                    .bool("notProxy", request.not_proxy.clone())
                    .bool("hideBondingCurve", request.hide_bonding_curve.clone())
                    .bool(
                        "hideBondingCurveGraduated",
                        request.hide_bonding_curve_graduated.clone(),
                    )
                    .float(
                        "maxDevWalletPercent",
                        request.max_dev_wallet_percent.clone(),
                    )
                    .float("maxWalletPercent", request.max_wallet_percent.clone())
                    .float("maxTxPercent", request.max_tx_percent.clone())
                    .float("minMarketCap", request.min_market_cap.clone())
                    .float("maxMarketCap", request.max_market_cap.clone())
                    .float("minLiquidity", request.min_liquidity.clone())
                    .float("maxLiquidity", request.max_liquidity.clone())
                    .float("minAgeHours", request.min_age_hours.clone())
                    .float("maxAgeHours", request.max_age_hours.clone())
                    .float("maxBuyTax", request.max_buy_tax.clone())
                    .float("maxSellTax", request.max_sell_tax.clone())
                    .float("maxTransferTax", request.max_transfer_tax.clone())
                    .int("minBuys5m", request.min_buys5m.clone())
                    .int("maxBuys5m", request.max_buys5m.clone())
                    .int("minBuys1h", request.min_buys1h.clone())
                    .int("maxBuys1h", request.max_buys1h.clone())
                    .int("minBuys6h", request.min_buys6h.clone())
                    .int("maxBuys6h", request.max_buys6h.clone())
                    .int("minBuys24h", request.min_buys24h.clone())
                    .int("maxBuys24h", request.max_buys24h.clone())
                    .int("minSells5m", request.min_sells5m.clone())
                    .int("maxSells5m", request.max_sells5m.clone())
                    .int("minSells1h", request.min_sells1h.clone())
                    .int("maxSells1h", request.max_sells1h.clone())
                    .int("minSells6h", request.min_sells6h.clone())
                    .int("maxSells6h", request.max_sells6h.clone())
                    .int("minSells24h", request.min_sells24h.clone())
                    .int("maxSells24h", request.max_sells24h.clone())
                    .int("minTxns5m", request.min_txns5m.clone())
                    .int("maxTxns5m", request.max_txns5m.clone())
                    .int("minTxns1h", request.min_txns1h.clone())
                    .int("maxTxns1h", request.max_txns1h.clone())
                    .int("minTxns6h", request.min_txns6h.clone())
                    .int("maxTxns6h", request.max_txns6h.clone())
                    .int("minTxns24h", request.min_txns24h.clone())
                    .int("maxTxns24h", request.max_txns24h.clone())
                    .float("minVolume5m", request.min_volume5m.clone())
                    .float("maxVolume5m", request.max_volume5m.clone())
                    .float("minVolume1h", request.min_volume1h.clone())
                    .float("maxVolume1h", request.max_volume1h.clone())
                    .float("minVolume6h", request.min_volume6h.clone())
                    .float("maxVolume6h", request.max_volume6h.clone())
                    .float("minVolume24h", request.min_volume24h.clone())
                    .float("maxVolume24h", request.max_volume24h.clone())
                    .float("minPriceChange5m", request.min_price_change5m.clone())
                    .float("maxPriceChange5m", request.max_price_change5m.clone())
                    .float("minPriceChange1h", request.min_price_change1h.clone())
                    .float("maxPriceChange1h", request.max_price_change1h.clone())
                    .float("minPriceChange6h", request.min_price_change6h.clone())
                    .float("maxPriceChange6h", request.max_price_change6h.clone())
                    .float("minPriceChange24h", request.min_price_change24h.clone())
                    .float("maxPriceChange24h", request.max_price_change24h.clone())
                    .bool("hasWebsite", request.has_website.clone())
                    .bool("hasTwitter", request.has_twitter.clone())
                    .bool("hasTelegram", request.has_telegram.clone())
                    .bool("hasDiscord", request.has_discord.clone())
                    .bool("hasAnySocial", request.has_any_social.clone())
                    .int("minSnipers", request.min_snipers.clone())
                    .int("maxSnipers", request.max_snipers.clone())
                    .int("minBundlers", request.min_bundlers.clone())
                    .int("maxBundlers", request.max_bundlers.clone())
                    .int("minInsiders", request.min_insiders.clone())
                    .int("maxInsiders", request.max_insiders.clone())
                    .int("minTraders", request.min_traders.clone())
                    .int("maxTraders", request.max_traders.clone())
                    .float(
                        "minSniperHoldingPct",
                        request.min_sniper_holding_pct.clone(),
                    )
                    .float(
                        "maxSniperHoldingPct",
                        request.max_sniper_holding_pct.clone(),
                    )
                    .float(
                        "minBundlerHoldingPct",
                        request.min_bundler_holding_pct.clone(),
                    )
                    .float(
                        "maxBundlerHoldingPct",
                        request.max_bundler_holding_pct.clone(),
                    )
                    .float(
                        "minInsiderHoldingPct",
                        request.min_insider_holding_pct.clone(),
                    )
                    .float(
                        "maxInsiderHoldingPct",
                        request.max_insider_holding_pct.clone(),
                    )
                    .float(
                        "minTraderHoldingPct",
                        request.min_trader_holding_pct.clone(),
                    )
                    .float(
                        "maxTraderHoldingPct",
                        request.max_trader_holding_pct.clone(),
                    )
                    .float("minDevHoldingPct", request.min_dev_holding_pct.clone())
                    .float("maxDevHoldingPct", request.max_dev_holding_pct.clone())
                    .float("minTop10HoldingPct", request.min_top10holding_pct.clone())
                    .float("maxTop10HoldingPct", request.max_top10holding_pct.clone())
                    .string_array("callers", request.callers.clone())
                    .string_array("algos", request.algos.clone())
                    .string_array("telegramConnections", request.telegram_connections.clone())
                    .int_array("telegramSenders", request.telegram_senders.clone())
                    .string_array("wallets", request.wallets.clone())
                    .int("minCallCount", request.min_call_count.clone())
                    .int("maxCallCount", request.max_call_count.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn scanner_new(
        &self,
        request: &ScannerNewQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/scanner/new",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .serialize("timeFrame", request.time_frame.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize_array("platforms", request.platforms.clone())
                    .bool("dexPaid", request.dex_paid.clone())
                    .bool(
                        "freezeAuthorityDisabled",
                        request.freeze_authority_disabled.clone(),
                    )
                    .bool(
                        "mintAuthorityDisabled",
                        request.mint_authority_disabled.clone(),
                    )
                    .bool("isRenounced", request.is_renounced.clone())
                    .bool("isVerified", request.is_verified.clone())
                    .bool("lpLocked", request.lp_locked.clone())
                    .bool("notHoneypot", request.not_honeypot.clone())
                    .bool("notProxy", request.not_proxy.clone())
                    .bool("hideBondingCurve", request.hide_bonding_curve.clone())
                    .bool(
                        "hideBondingCurveGraduated",
                        request.hide_bonding_curve_graduated.clone(),
                    )
                    .float(
                        "maxDevWalletPercent",
                        request.max_dev_wallet_percent.clone(),
                    )
                    .float("maxWalletPercent", request.max_wallet_percent.clone())
                    .float("maxTxPercent", request.max_tx_percent.clone())
                    .float("minMarketCap", request.min_market_cap.clone())
                    .float("maxMarketCap", request.max_market_cap.clone())
                    .float("minLiquidity", request.min_liquidity.clone())
                    .float("maxLiquidity", request.max_liquidity.clone())
                    .float("minAgeHours", request.min_age_hours.clone())
                    .float("maxAgeHours", request.max_age_hours.clone())
                    .float("maxBuyTax", request.max_buy_tax.clone())
                    .float("maxSellTax", request.max_sell_tax.clone())
                    .float("maxTransferTax", request.max_transfer_tax.clone())
                    .int("minBuys5m", request.min_buys5m.clone())
                    .int("maxBuys5m", request.max_buys5m.clone())
                    .int("minBuys1h", request.min_buys1h.clone())
                    .int("maxBuys1h", request.max_buys1h.clone())
                    .int("minBuys6h", request.min_buys6h.clone())
                    .int("maxBuys6h", request.max_buys6h.clone())
                    .int("minBuys24h", request.min_buys24h.clone())
                    .int("maxBuys24h", request.max_buys24h.clone())
                    .int("minSells5m", request.min_sells5m.clone())
                    .int("maxSells5m", request.max_sells5m.clone())
                    .int("minSells1h", request.min_sells1h.clone())
                    .int("maxSells1h", request.max_sells1h.clone())
                    .int("minSells6h", request.min_sells6h.clone())
                    .int("maxSells6h", request.max_sells6h.clone())
                    .int("minSells24h", request.min_sells24h.clone())
                    .int("maxSells24h", request.max_sells24h.clone())
                    .int("minTxns5m", request.min_txns5m.clone())
                    .int("maxTxns5m", request.max_txns5m.clone())
                    .int("minTxns1h", request.min_txns1h.clone())
                    .int("maxTxns1h", request.max_txns1h.clone())
                    .int("minTxns6h", request.min_txns6h.clone())
                    .int("maxTxns6h", request.max_txns6h.clone())
                    .int("minTxns24h", request.min_txns24h.clone())
                    .int("maxTxns24h", request.max_txns24h.clone())
                    .float("minVolume5m", request.min_volume5m.clone())
                    .float("maxVolume5m", request.max_volume5m.clone())
                    .float("minVolume1h", request.min_volume1h.clone())
                    .float("maxVolume1h", request.max_volume1h.clone())
                    .float("minVolume6h", request.min_volume6h.clone())
                    .float("maxVolume6h", request.max_volume6h.clone())
                    .float("minVolume24h", request.min_volume24h.clone())
                    .float("maxVolume24h", request.max_volume24h.clone())
                    .float("minPriceChange5m", request.min_price_change5m.clone())
                    .float("maxPriceChange5m", request.max_price_change5m.clone())
                    .float("minPriceChange1h", request.min_price_change1h.clone())
                    .float("maxPriceChange1h", request.max_price_change1h.clone())
                    .float("minPriceChange6h", request.min_price_change6h.clone())
                    .float("maxPriceChange6h", request.max_price_change6h.clone())
                    .float("minPriceChange24h", request.min_price_change24h.clone())
                    .float("maxPriceChange24h", request.max_price_change24h.clone())
                    .bool("hasWebsite", request.has_website.clone())
                    .bool("hasTwitter", request.has_twitter.clone())
                    .bool("hasTelegram", request.has_telegram.clone())
                    .bool("hasDiscord", request.has_discord.clone())
                    .bool("hasAnySocial", request.has_any_social.clone())
                    .int("minSnipers", request.min_snipers.clone())
                    .int("maxSnipers", request.max_snipers.clone())
                    .int("minBundlers", request.min_bundlers.clone())
                    .int("maxBundlers", request.max_bundlers.clone())
                    .int("minInsiders", request.min_insiders.clone())
                    .int("maxInsiders", request.max_insiders.clone())
                    .int("minTraders", request.min_traders.clone())
                    .int("maxTraders", request.max_traders.clone())
                    .float(
                        "minSniperHoldingPct",
                        request.min_sniper_holding_pct.clone(),
                    )
                    .float(
                        "maxSniperHoldingPct",
                        request.max_sniper_holding_pct.clone(),
                    )
                    .float(
                        "minBundlerHoldingPct",
                        request.min_bundler_holding_pct.clone(),
                    )
                    .float(
                        "maxBundlerHoldingPct",
                        request.max_bundler_holding_pct.clone(),
                    )
                    .float(
                        "minInsiderHoldingPct",
                        request.min_insider_holding_pct.clone(),
                    )
                    .float(
                        "maxInsiderHoldingPct",
                        request.max_insider_holding_pct.clone(),
                    )
                    .float(
                        "minTraderHoldingPct",
                        request.min_trader_holding_pct.clone(),
                    )
                    .float(
                        "maxTraderHoldingPct",
                        request.max_trader_holding_pct.clone(),
                    )
                    .float("minDevHoldingPct", request.min_dev_holding_pct.clone())
                    .float("maxDevHoldingPct", request.max_dev_holding_pct.clone())
                    .float("minTop10HoldingPct", request.min_top10holding_pct.clone())
                    .float("maxTop10HoldingPct", request.max_top10holding_pct.clone())
                    .string_array("callers", request.callers.clone())
                    .string_array("algos", request.algos.clone())
                    .string_array("telegramConnections", request.telegram_connections.clone())
                    .int_array("telegramSenders", request.telegram_senders.clone())
                    .string_array("wallets", request.wallets.clone())
                    .int("minCallCount", request.min_call_count.clone())
                    .int("maxCallCount", request.max_call_count.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn scanner_search(
        &self,
        request: &ScannerSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SearchResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/scanner/search",
                None,
                QueryBuilder::new()
                    .string("q", request.q.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize("timeFrame", request.time_frame.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns bonding-curve (meme) tokens filtered by lifecycle phase. Any supplied filter parameter overrides the phase default for that field. Forced parameters cannot be overridden.
    ///
    /// **Platform defaults (all phases, overridable):** `platforms=PUMPFUN&platforms=MOONSHOT&platforms=RAYDIUM_LAUNCH&platforms=METEORA_BONDING_CURVE&platforms=FOURMEME_V2&platforms=LETS_BONK&platforms=BELIEVE&platforms=BAGS`
    ///
    /// ***
    ///
    /// **`new`** — Newly created bonding-curve tokens.
    /// | Param | Value | Forced? |
    /// |---|---|---|
    /// | `rankBy` | `age` | yes |
    /// | `orderBy` | `desc` | yes |
    ///
    /// ***
    ///
    /// **`graduating`** — Tokens approaching graduation.
    /// | Param | Value | Forced? |
    /// |---|---|---|
    /// | `rankBy` | `migration` | yes |
    /// | `orderBy` | `desc` | yes |
    /// | `hideBondingCurveGraduated` | `true` | yes |
    /// | `maxAgeHours` | `24` | no |
    /// | `minTxns1h` | `1` | no |
    /// | `minBuys1h` | `1` | no |
    /// | `minVolume1h` | `10` | no |
    ///
    /// ***
    ///
    /// **`graduated`** — Recently graduated tokens (must have migrated from a bonding curve).
    /// | Param | Value | Forced? |
    /// |---|---|---|
    /// | `rankBy` | `age` | yes |
    /// | `orderBy` | `desc` | yes |
    /// | `hideBondingCurve` | `true` | yes |
    /// | `requireGraduated` | `true` | yes |
    /// | `maxAgeHours` | `24` | no |
    ///
    /// # Arguments
    ///
    /// * `phase` - Bonding-curve lifecycle phase (required)
    /// * `min_sniper_holding_pct` - Minimum percentage of total supply held by snipers (0.00–100.00).
    /// * `max_sniper_holding_pct` - Maximum percentage of total supply held by snipers (0.00–100.00).
    /// * `min_bundler_holding_pct` - Minimum percentage of total supply held by bundlers (0.00–100.00).
    /// * `max_bundler_holding_pct` - Maximum percentage of total supply held by bundlers (0.00–100.00).
    /// * `min_insider_holding_pct` - Minimum percentage of total supply held by insiders (0.00–100.00).
    /// * `max_insider_holding_pct` - Maximum percentage of total supply held by insiders (0.00–100.00).
    /// * `min_trader_holding_pct` - Minimum percentage of total supply held by traders (0.00–100.00).
    /// * `max_trader_holding_pct` - Maximum percentage of total supply held by traders (0.00–100.00).
    /// * `min_dev_holding_pct` - Minimum percentage of total supply held by the dev wallet (0.00–100.00).
    /// * `max_dev_holding_pct` - Maximum percentage of total supply held by the dev wallet (0.00–100.00).
    /// * `min_top10holding_pct` - Minimum percentage of total supply held by top 10 wallets (0.00–100.00).
    /// * `max_top10holding_pct` - Maximum percentage of total supply held by top 10 wallets (0.00–100.00).
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_trenches(
        &self,
        request: &ScannerTrenchesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/scanner/trenches",
                None,
                QueryBuilder::new()
                    .serialize("phase", Some(request.phase.clone()))
                    .int("page", request.page.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .serialize("timeFrame", request.time_frame.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize_array("platforms", request.platforms.clone())
                    .bool("dexPaid", request.dex_paid.clone())
                    .bool(
                        "freezeAuthorityDisabled",
                        request.freeze_authority_disabled.clone(),
                    )
                    .bool(
                        "mintAuthorityDisabled",
                        request.mint_authority_disabled.clone(),
                    )
                    .bool("isRenounced", request.is_renounced.clone())
                    .bool("isVerified", request.is_verified.clone())
                    .bool("lpLocked", request.lp_locked.clone())
                    .bool("notHoneypot", request.not_honeypot.clone())
                    .bool("notProxy", request.not_proxy.clone())
                    .bool("hideBondingCurve", request.hide_bonding_curve.clone())
                    .bool(
                        "hideBondingCurveGraduated",
                        request.hide_bonding_curve_graduated.clone(),
                    )
                    .float(
                        "maxDevWalletPercent",
                        request.max_dev_wallet_percent.clone(),
                    )
                    .float("maxWalletPercent", request.max_wallet_percent.clone())
                    .float("maxTxPercent", request.max_tx_percent.clone())
                    .float("minMarketCap", request.min_market_cap.clone())
                    .float("maxMarketCap", request.max_market_cap.clone())
                    .float("minLiquidity", request.min_liquidity.clone())
                    .float("maxLiquidity", request.max_liquidity.clone())
                    .float("minAgeHours", request.min_age_hours.clone())
                    .float("maxAgeHours", request.max_age_hours.clone())
                    .float("maxBuyTax", request.max_buy_tax.clone())
                    .float("maxSellTax", request.max_sell_tax.clone())
                    .float("maxTransferTax", request.max_transfer_tax.clone())
                    .int("minBuys5m", request.min_buys5m.clone())
                    .int("maxBuys5m", request.max_buys5m.clone())
                    .int("minBuys1h", request.min_buys1h.clone())
                    .int("maxBuys1h", request.max_buys1h.clone())
                    .int("minBuys6h", request.min_buys6h.clone())
                    .int("maxBuys6h", request.max_buys6h.clone())
                    .int("minBuys24h", request.min_buys24h.clone())
                    .int("maxBuys24h", request.max_buys24h.clone())
                    .int("minSells5m", request.min_sells5m.clone())
                    .int("maxSells5m", request.max_sells5m.clone())
                    .int("minSells1h", request.min_sells1h.clone())
                    .int("maxSells1h", request.max_sells1h.clone())
                    .int("minSells6h", request.min_sells6h.clone())
                    .int("maxSells6h", request.max_sells6h.clone())
                    .int("minSells24h", request.min_sells24h.clone())
                    .int("maxSells24h", request.max_sells24h.clone())
                    .int("minTxns5m", request.min_txns5m.clone())
                    .int("maxTxns5m", request.max_txns5m.clone())
                    .int("minTxns1h", request.min_txns1h.clone())
                    .int("maxTxns1h", request.max_txns1h.clone())
                    .int("minTxns6h", request.min_txns6h.clone())
                    .int("maxTxns6h", request.max_txns6h.clone())
                    .int("minTxns24h", request.min_txns24h.clone())
                    .int("maxTxns24h", request.max_txns24h.clone())
                    .float("minVolume5m", request.min_volume5m.clone())
                    .float("maxVolume5m", request.max_volume5m.clone())
                    .float("minVolume1h", request.min_volume1h.clone())
                    .float("maxVolume1h", request.max_volume1h.clone())
                    .float("minVolume6h", request.min_volume6h.clone())
                    .float("maxVolume6h", request.max_volume6h.clone())
                    .float("minVolume24h", request.min_volume24h.clone())
                    .float("maxVolume24h", request.max_volume24h.clone())
                    .float("minPriceChange5m", request.min_price_change5m.clone())
                    .float("maxPriceChange5m", request.max_price_change5m.clone())
                    .float("minPriceChange1h", request.min_price_change1h.clone())
                    .float("maxPriceChange1h", request.max_price_change1h.clone())
                    .float("minPriceChange6h", request.min_price_change6h.clone())
                    .float("maxPriceChange6h", request.max_price_change6h.clone())
                    .float("minPriceChange24h", request.min_price_change24h.clone())
                    .float("maxPriceChange24h", request.max_price_change24h.clone())
                    .bool("hasWebsite", request.has_website.clone())
                    .bool("hasTwitter", request.has_twitter.clone())
                    .bool("hasTelegram", request.has_telegram.clone())
                    .bool("hasDiscord", request.has_discord.clone())
                    .bool("hasAnySocial", request.has_any_social.clone())
                    .int("minSnipers", request.min_snipers.clone())
                    .int("maxSnipers", request.max_snipers.clone())
                    .int("minBundlers", request.min_bundlers.clone())
                    .int("maxBundlers", request.max_bundlers.clone())
                    .int("minInsiders", request.min_insiders.clone())
                    .int("maxInsiders", request.max_insiders.clone())
                    .int("minTraders", request.min_traders.clone())
                    .int("maxTraders", request.max_traders.clone())
                    .float(
                        "minSniperHoldingPct",
                        request.min_sniper_holding_pct.clone(),
                    )
                    .float(
                        "maxSniperHoldingPct",
                        request.max_sniper_holding_pct.clone(),
                    )
                    .float(
                        "minBundlerHoldingPct",
                        request.min_bundler_holding_pct.clone(),
                    )
                    .float(
                        "maxBundlerHoldingPct",
                        request.max_bundler_holding_pct.clone(),
                    )
                    .float(
                        "minInsiderHoldingPct",
                        request.min_insider_holding_pct.clone(),
                    )
                    .float(
                        "maxInsiderHoldingPct",
                        request.max_insider_holding_pct.clone(),
                    )
                    .float(
                        "minTraderHoldingPct",
                        request.min_trader_holding_pct.clone(),
                    )
                    .float(
                        "maxTraderHoldingPct",
                        request.max_trader_holding_pct.clone(),
                    )
                    .float("minDevHoldingPct", request.min_dev_holding_pct.clone())
                    .float("maxDevHoldingPct", request.max_dev_holding_pct.clone())
                    .float("minTop10HoldingPct", request.min_top10holding_pct.clone())
                    .float("maxTop10HoldingPct", request.max_top10holding_pct.clone())
                    .string_array("callers", request.callers.clone())
                    .string_array("algos", request.algos.clone())
                    .string_array("telegramConnections", request.telegram_connections.clone())
                    .int_array("telegramSenders", request.telegram_senders.clone())
                    .string_array("wallets", request.wallets.clone())
                    .int("minCallCount", request.min_call_count.clone())
                    .int("maxCallCount", request.max_call_count.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn scanner_volume(
        &self,
        request: &ScannerVolumeQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/scanner/volume",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .serialize("timeFrame", request.time_frame.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize_array("platforms", request.platforms.clone())
                    .bool("dexPaid", request.dex_paid.clone())
                    .bool(
                        "freezeAuthorityDisabled",
                        request.freeze_authority_disabled.clone(),
                    )
                    .bool(
                        "mintAuthorityDisabled",
                        request.mint_authority_disabled.clone(),
                    )
                    .bool("isRenounced", request.is_renounced.clone())
                    .bool("isVerified", request.is_verified.clone())
                    .bool("lpLocked", request.lp_locked.clone())
                    .bool("notHoneypot", request.not_honeypot.clone())
                    .bool("notProxy", request.not_proxy.clone())
                    .bool("hideBondingCurve", request.hide_bonding_curve.clone())
                    .bool(
                        "hideBondingCurveGraduated",
                        request.hide_bonding_curve_graduated.clone(),
                    )
                    .float(
                        "maxDevWalletPercent",
                        request.max_dev_wallet_percent.clone(),
                    )
                    .float("maxWalletPercent", request.max_wallet_percent.clone())
                    .float("maxTxPercent", request.max_tx_percent.clone())
                    .float("minMarketCap", request.min_market_cap.clone())
                    .float("maxMarketCap", request.max_market_cap.clone())
                    .float("minLiquidity", request.min_liquidity.clone())
                    .float("maxLiquidity", request.max_liquidity.clone())
                    .float("minAgeHours", request.min_age_hours.clone())
                    .float("maxAgeHours", request.max_age_hours.clone())
                    .float("maxBuyTax", request.max_buy_tax.clone())
                    .float("maxSellTax", request.max_sell_tax.clone())
                    .float("maxTransferTax", request.max_transfer_tax.clone())
                    .int("minBuys5m", request.min_buys5m.clone())
                    .int("maxBuys5m", request.max_buys5m.clone())
                    .int("minBuys1h", request.min_buys1h.clone())
                    .int("maxBuys1h", request.max_buys1h.clone())
                    .int("minBuys6h", request.min_buys6h.clone())
                    .int("maxBuys6h", request.max_buys6h.clone())
                    .int("minBuys24h", request.min_buys24h.clone())
                    .int("maxBuys24h", request.max_buys24h.clone())
                    .int("minSells5m", request.min_sells5m.clone())
                    .int("maxSells5m", request.max_sells5m.clone())
                    .int("minSells1h", request.min_sells1h.clone())
                    .int("maxSells1h", request.max_sells1h.clone())
                    .int("minSells6h", request.min_sells6h.clone())
                    .int("maxSells6h", request.max_sells6h.clone())
                    .int("minSells24h", request.min_sells24h.clone())
                    .int("maxSells24h", request.max_sells24h.clone())
                    .int("minTxns5m", request.min_txns5m.clone())
                    .int("maxTxns5m", request.max_txns5m.clone())
                    .int("minTxns1h", request.min_txns1h.clone())
                    .int("maxTxns1h", request.max_txns1h.clone())
                    .int("minTxns6h", request.min_txns6h.clone())
                    .int("maxTxns6h", request.max_txns6h.clone())
                    .int("minTxns24h", request.min_txns24h.clone())
                    .int("maxTxns24h", request.max_txns24h.clone())
                    .float("minVolume5m", request.min_volume5m.clone())
                    .float("maxVolume5m", request.max_volume5m.clone())
                    .float("minVolume1h", request.min_volume1h.clone())
                    .float("maxVolume1h", request.max_volume1h.clone())
                    .float("minVolume6h", request.min_volume6h.clone())
                    .float("maxVolume6h", request.max_volume6h.clone())
                    .float("minVolume24h", request.min_volume24h.clone())
                    .float("maxVolume24h", request.max_volume24h.clone())
                    .float("minPriceChange5m", request.min_price_change5m.clone())
                    .float("maxPriceChange5m", request.max_price_change5m.clone())
                    .float("minPriceChange1h", request.min_price_change1h.clone())
                    .float("maxPriceChange1h", request.max_price_change1h.clone())
                    .float("minPriceChange6h", request.min_price_change6h.clone())
                    .float("maxPriceChange6h", request.max_price_change6h.clone())
                    .float("minPriceChange24h", request.min_price_change24h.clone())
                    .float("maxPriceChange24h", request.max_price_change24h.clone())
                    .bool("hasWebsite", request.has_website.clone())
                    .bool("hasTwitter", request.has_twitter.clone())
                    .bool("hasTelegram", request.has_telegram.clone())
                    .bool("hasDiscord", request.has_discord.clone())
                    .bool("hasAnySocial", request.has_any_social.clone())
                    .int("minSnipers", request.min_snipers.clone())
                    .int("maxSnipers", request.max_snipers.clone())
                    .int("minBundlers", request.min_bundlers.clone())
                    .int("maxBundlers", request.max_bundlers.clone())
                    .int("minInsiders", request.min_insiders.clone())
                    .int("maxInsiders", request.max_insiders.clone())
                    .int("minTraders", request.min_traders.clone())
                    .int("maxTraders", request.max_traders.clone())
                    .float(
                        "minSniperHoldingPct",
                        request.min_sniper_holding_pct.clone(),
                    )
                    .float(
                        "maxSniperHoldingPct",
                        request.max_sniper_holding_pct.clone(),
                    )
                    .float(
                        "minBundlerHoldingPct",
                        request.min_bundler_holding_pct.clone(),
                    )
                    .float(
                        "maxBundlerHoldingPct",
                        request.max_bundler_holding_pct.clone(),
                    )
                    .float(
                        "minInsiderHoldingPct",
                        request.min_insider_holding_pct.clone(),
                    )
                    .float(
                        "maxInsiderHoldingPct",
                        request.max_insider_holding_pct.clone(),
                    )
                    .float(
                        "minTraderHoldingPct",
                        request.min_trader_holding_pct.clone(),
                    )
                    .float(
                        "maxTraderHoldingPct",
                        request.max_trader_holding_pct.clone(),
                    )
                    .float("minDevHoldingPct", request.min_dev_holding_pct.clone())
                    .float("maxDevHoldingPct", request.max_dev_holding_pct.clone())
                    .float("minTop10HoldingPct", request.min_top10holding_pct.clone())
                    .float("maxTop10HoldingPct", request.max_top10holding_pct.clone())
                    .string_array("callers", request.callers.clone())
                    .string_array("algos", request.algos.clone())
                    .string_array("telegramConnections", request.telegram_connections.clone())
                    .int_array("telegramSenders", request.telegram_senders.clone())
                    .string_array("wallets", request.wallets.clone())
                    .int("minCallCount", request.min_call_count.clone())
                    .int("maxCallCount", request.max_call_count.clone())
                    .build(),
                options,
            )
            .await
    }
}
