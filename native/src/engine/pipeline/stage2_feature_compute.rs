// ============================================================
// ff-signal-sf1 — Pipeline Stage 2 : Calcul des features
// ============================================================

use crate::engine::data::feature_store::FeatureStore;
use crate::shared_types::Candle;
use crate::types::{MarketContext, VolatilityRegime};
use std::collections::HashMap;
use std::sync::Arc;

/// Stage 2 : Calcule ATR, Swing Points, Volume SMA pour chaque symbole/TF
pub struct Stage2FeatureCompute {
    store: Arc<FeatureStore>,
}

impl Stage2FeatureCompute {
    pub fn new(store: Arc<FeatureStore>) -> Self {
        Self { store }
    }

    /// Calcule toutes les features pour un symbole/timeframe
    pub fn compute(
        &self,
        symbol: &str,
        timeframe: &str,
        candles: &[Candle],
    ) -> (HashMap<String, f64>, MarketContext) {
        let features = self.store.update_all(symbol, timeframe, candles);

        let atr = features.get("atr").copied().unwrap_or(0.0);
        let avg_range = features.get("avg_range").copied().unwrap_or(0.0);
        let volume_sma = features.get("volume_sma").copied().unwrap_or(0.0);

        // Déterminer le régime de volatilité
        let volatility_regime = if atr > 0.0 && avg_range > 0.0 {
            let ratio = atr / avg_range;
            if ratio < 0.7 {
                VolatilityRegime::Low
            } else if ratio > 1.5 {
                VolatilityRegime::High
            } else {
                VolatilityRegime::Normal
            }
        } else {
            VolatilityRegime::Normal
        };

        let last_volume = candles.last().map(|c| c.volume).unwrap_or(0.0);
        let volume_ratio = if volume_sma > 0.0 {
            last_volume / volume_sma
        } else {
            1.0
        };

        let context = MarketContext {
            symbol: symbol.to_string(),
            timeframe: timeframe.to_string(),
            atr,
            atr_percentile: 50.0,
            volume_ratio,
            volatility_regime,
            trend_strength: 0.0,
        };

        (features, context)
    }

    /// Récupère l'ATR courant
    pub fn get_atr(&self, symbol: &str, timeframe: &str) -> f64 {
        self.store.get_atr(symbol, timeframe)
    }

    /// Récupère les swing points
    pub fn get_swing_points(
        &self,
        symbol: &str,
        timeframe: &str,
    ) -> Vec<crate::shared_types::SwingPoint> {
        self.store.get_swing_points(symbol, timeframe)
    }

    /// Récupère le dernier swing high
    pub fn get_last_swing_high(&self, symbol: &str, timeframe: &str) -> Option<f64> {
        self.store.get_last_swing_high(symbol, timeframe)
    }

    /// Récupère le dernier swing low
    pub fn get_last_swing_low(&self, symbol: &str, timeframe: &str) -> Option<f64> {
        self.store.get_last_swing_low(symbol, timeframe)
    }

    /// Récupère la SMA volume
    pub fn get_volume_sma(&self, symbol: &str, timeframe: &str) -> f64 {
        self.store.get_volume_sma(symbol, timeframe)
    }
}