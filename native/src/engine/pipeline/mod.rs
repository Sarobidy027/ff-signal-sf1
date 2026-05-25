// ============================================================
// ff-signal-sf1 — Module Pipeline d'orchestration
// ============================================================

pub mod stage1_bar_builder;
pub mod stage2_feature_compute;
pub mod stage3_ict_detect;
pub mod stage4_vsa_validate;
pub mod stage5_orderflow_confirm;
pub mod stage6_aggregate;

use crate::engine::CombinedAnalysis;
use crate::shared_types::{Candle, Signal, Tick};
use crate::types::{Direction, MarketContext, StrategyResult};
use std::collections::HashMap;

/// Résultat complet du pipeline pour un symbole/timeframe
#[derive(Debug, Clone)]
pub struct PipelineResult {
    pub symbol: String,
    pub timeframe: String,
    pub timestamp: i64,
    pub ict_result: Option<StrategyResult>,
    pub vsa_result: Option<StrategyResult>,
    pub orderflow_result: Option<StrategyResult>,
    pub final_signal: Option<Signal>,
    pub market_context: MarketContext,
    pub candles_used: usize,
}

impl PipelineResult {
    pub fn new(symbol: &str, timeframe: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            timeframe: timeframe.to_string(),
            timestamp: chrono::Utc::now().timestamp_millis(),
            ict_result: None,
            vsa_result: None,
            orderflow_result: None,
            final_signal: None,
            market_context: MarketContext::new(),
            candles_used: 0,
        }
    }
}