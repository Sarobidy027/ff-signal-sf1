// ============================================================
// ff-signal-sf1 — Constructeur de bougies multi-timeframes
// ============================================================

use crate::shared_types::{Candle, Tick};
use dashmap::DashMap;
use std::collections::HashMap;

/// Construit et maintient les bougies pour tous les symboles et timeframes
pub struct BarBuilder {
    /// Bougies en cours de construction : clé = "SYMBOL:TF"
    active_bars: DashMap<String, Candle>,
    /// Historique des bougies complétées : clé = "SYMBOL:TF"
    completed_bars: DashMap<String, Vec<Candle>>,
    /// Timeframes gérés en minutes
    timeframes: Vec<(String, i64)>,
    /// Nombre maximum de bougies historiques par symbole/TF
    max_history: usize,
}

impl BarBuilder {
    /// Crée un nouveau constructeur avec les 8 timeframes
    pub fn new() -> Self {
        let timeframes = vec![
            ("1m".to_string(), 1),
            ("5m".to_string(), 5),
            ("15m".to_string(), 15),
            ("30m".to_string(), 30),
            ("1h".to_string(), 60),
            ("2h".to_string(), 120),
            ("4h".to_string(), 240),
            ("1d".to_string(), 1440),
        ];

        Self {
            active_bars: DashMap::new(),
            completed_bars: DashMap::new(),
            timeframes,
            max_history: 500,
        }
    }

    /// Calcule le timestamp de début de la bougie pour un temps donné et une période
    fn bar_start_timestamp(&self, timestamp_ms: i64, period_minutes: i64) -> i64 {
        let period_ms = period_minutes * 60 * 1000;
        (timestamp_ms / period_ms) * period_ms
    }

    /// Traite un tick entrant et met à jour les bougies
    pub fn process_tick(&self, tick: &Tick) -> Vec<Candle> {
        let mut completed = Vec::new();

        for (tf_name, tf_minutes) in &self.timeframes {
            let bar_key = format!("{}:{}", tick.symbol, tf_name);
            let bar_start = self.bar_start_timestamp(tick.timestamp, *tf_minutes);

            // Récupérer ou créer la bougie active
            if let Some(mut active) = self.active_bars.get_mut(&bar_key) {
                // Vérifier si on a changé de période
                if active.timestamp < bar_start {
                    // Clôturer la bougie précédente
                    let closed = active.clone();
                    self.store_completed(&bar_key, closed.clone());
                    completed.push(closed);

                    // Créer une nouvelle bougie
                    let new_bar = Candle {
                        symbol: tick.symbol.clone(),
                        timeframe: tf_name.clone(),
                        timestamp: bar_start,
                        open: tick.price,
                        high: tick.price,
                        low: tick.price,
                        close: tick.price,
                        volume: tick.volume,
                        bid: tick.bid,
                        ask: tick.ask,
                        tick_count: Some(1),
                    };
                    *active = new_bar;
                } else {
                    // Mettre à jour la bougie existante
                    active.high = active.high.max(tick.price);
                    active.low = active.low.min(tick.price);
                    active.close = tick.price;
                    active.volume += tick.volume;
                    active.bid = tick.bid.or(active.bid);
                    active.ask = tick.ask.or(active.ask);
                    *active.tick_count.get_or_insert(0) += 1;
                }
            } else {
                // Créer la première bougie pour ce symbole/TF
                let bar = Candle {
                    symbol: tick.symbol.clone(),
                    timeframe: tf_name.clone(),
                    timestamp: bar_start,
                    open: tick.price,
                    high: tick.price,
                    low: tick.price,
                    close: tick.price,
                    volume: tick.volume,
                    bid: tick.bid,
                    ask: tick.ask,
                    tick_count: Some(1),
                };
                self.active_bars.insert(bar_key, bar);
            }
        }

        completed
    }

    /// Traite une bougie déjà formée (depuis Binance ou FCS API)
    pub fn process_candle(&self, candle: &Candle) -> Vec<Candle> {
        let mut completed = Vec::new();
        let bar_key = format!("{}:{}", candle.symbol, candle.timeframe);

        // Clôturer la bougie active si elle existe
        if let Some((_, active)) = self.active_bars.remove(&bar_key) {
            if active.timestamp < candle.timestamp {
                self.store_completed(&bar_key, active.clone());
                completed.push(active);
            }
        }

        // Stocker la nouvelle bougie complétée
        self.store_completed(&bar_key, candle.clone());
        completed.push(candle.clone());

        // Créer une nouvelle bougie active avec les mêmes valeurs
        let new_active = Candle {
            symbol: candle.symbol.clone(),
            timeframe: candle.timeframe.clone(),
            timestamp: candle.timestamp,
            open: candle.close,
            high: candle.close,
            low: candle.close,
            close: candle.close,
            volume: 0.0,
            bid: candle.bid,
            ask: candle.ask,
            tick_count: Some(0),
        };
        self.active_bars.insert(bar_key, new_active);

        completed
    }

    /// Stocke une bougie complétée dans l'historique
    fn store_completed(&self, key: &str, candle: Candle) {
        let mut bars = self.completed_bars.entry(key.to_string()).or_insert_with(Vec::new);
        bars.push(candle);
        if bars.len() > self.max_history {
            bars.remove(0);
        }
    }

    /// Récupère l'historique des bougies pour un symbole et timeframe
    pub fn get_history(&self, symbol: &str, timeframe: &str) -> Vec<Candle> {
        let key = format!("{}:{}", symbol, timeframe);
        self.completed_bars
            .get(&key)
            .map(|bars| bars.clone())
            .unwrap_or_default()
    }

    /// Récupère la bougie active pour un symbole et timeframe
    pub fn get_active(&self, symbol: &str, timeframe: &str) -> Option<Candle> {
        let key = format!("{}:{}", symbol, timeframe);
        self.active_bars.get(&key).map(|bar| bar.clone())
    }

    /// Récupère les N dernières bougies (actives + complétées)
    pub fn get_recent_bars(&self, symbol: &str, timeframe: &str, n: usize) -> Vec<Candle> {
        let key = format!("{}:{}", symbol, timeframe);
        let mut bars = self
            .completed_bars
            .get(&key)
            .map(|b| b.clone())
            .unwrap_or_default();

        if let Some(active) = self.active_bars.get(&key) {
            bars.push(active.clone());
        }

        let start = if bars.len() > n { bars.len() - n } else { 0 };
        bars[start..].to_vec()
    }

    /// Compte le nombre de bougies actives
    pub fn active_count(&self) -> usize {
        self.active_bars.len()
    }

    /// Compte le nombre total de bougies stockées
    pub fn total_bars_count(&self) -> usize {
        self.completed_bars.iter().map(|entry| entry.value().len()).sum()
    }

    /// Vide toutes les données
    pub fn clear(&self) {
        self.active_bars.clear();
        self.completed_bars.clear();
    }
}

impl Default for BarBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_tick(symbol: &str, price: f64, volume: f64, ts: i64) -> Tick {
        Tick {
            symbol: symbol.to_string(),
            provider: "test".to_string(),
            timestamp: ts,
            price,
            volume,
            direction: None,
            bid: None,
            ask: None,
        }
    }

    #[test]
    fn test_bar_creation() {
        let builder = BarBuilder::new();
        let tick = create_tick("EUR/USD", 1.1000, 1.0, 1700000000000);
        let completed = builder.process_tick(&tick);
        assert!(completed.is_empty());

        let active = builder.get_active("EUR/USD", "1m");
        assert!(active.is_some());
        assert_eq!(active.unwrap().open, 1.1000);
    }

    #[test]
    fn test_bar_update() {
        let builder = BarBuilder::new();
        let ts = 1700000000000i64;

        builder.process_tick(&create_tick("EUR/USD", 1.1000, 1.0, ts));
        builder.process_tick(&create_tick("EUR/USD", 1.1010, 1.0, ts + 30000));
        builder.process_tick(&create_tick("EUR/USD", 1.0990, 1.0, ts + 45000));

        let active = builder.get_active("EUR/USD", "1m").unwrap();
        assert_eq!(active.high, 1.1010);
        assert_eq!(active.low, 1.0990);
        assert_eq!(active.close, 1.0990);
        assert_eq!(active.volume, 3.0);
    }
}