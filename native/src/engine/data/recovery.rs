// ============================================================
// ff-signal-sf1 — Recovery : restauration d'état après crash
// ============================================================

use crate::shared_types::{Candle, Signal, SwingPoint};
use redis::{Client, Commands, Connection, RedisResult};
use serde_json;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Gère la persistance et la récupération d'état via Redis
pub struct RecoveryManager {
    client: Option<Client>,
    prefix: String,
    ttl_candles: usize,
    ttl_zones: usize,
    ttl_signals: usize,
}

impl RecoveryManager {
    /// Crée un nouveau gestionnaire de recovery
    pub fn new(redis_url: Option<&str>, prefix: &str) -> Self {
        let client = redis_url.and_then(|url| Client::open(url).ok());

        Self {
            client,
            prefix: prefix.to_string(),
            ttl_candles: 86400 * 7,
            ttl_zones: 86400,
            ttl_signals: 3600,
        }
    }

    /// Vérifie si Redis est connecté
    fn get_conn(&self) -> Option<Connection> {
        self.client
            .as_ref()
            .and_then(|c| c.get_connection().ok())
    }

    /// Sauvegarde les bougies dans Redis
    pub fn save_candles(&self, symbol: &str, timeframe: &str, candles: &[Candle]) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:candles:{}:{}", self.prefix, symbol, timeframe);
            let json = serde_json::to_string(candles).unwrap_or_default();

            let result: RedisResult<()> = conn.set_ex(&key, json, self.ttl_candles as u64);
            result.is_ok()
        } else {
            false
        }
    }

    /// Charge les bougies depuis Redis
    pub fn load_candles(&self, symbol: &str, timeframe: &str) -> Vec<Candle> {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:candles:{}:{}", self.prefix, symbol, timeframe);
            let result: RedisResult<String> = conn.get(&key);

            if let Ok(json) = result {
                serde_json::from_str(&json).unwrap_or_default()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        }
    }

    /// Sauvegarde les swing points
    pub fn save_swing_points(&self, symbol: &str, timeframe: &str, swings: &[SwingPoint]) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:swings:{}:{}", self.prefix, symbol, timeframe);
            let json = serde_json::to_string(swings).unwrap_or_default();

            let result: RedisResult<()> = conn.set_ex(&key, json, self.ttl_zones as u64);
            result.is_ok()
        } else {
            false
        }
    }

    /// Charge les swing points
    pub fn load_swing_points(&self, symbol: &str, timeframe: &str) -> Vec<SwingPoint> {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:swings:{}:{}", self.prefix, symbol, timeframe);
            let result: RedisResult<String> = conn.get(&key);

            if let Ok(json) = result {
                serde_json::from_str(&json).unwrap_or_default()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        }
    }

    /// Sauvegarde un signal émis
    pub fn save_signal(&self, signal: &Signal) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:signals:{}", self.prefix, signal.id);
            let json = serde_json::to_string(signal).unwrap_or_default();

            let result: RedisResult<()> = conn.set_ex(&key, json, self.ttl_signals as u64);
            result.is_ok()
        } else {
            false
        }
    }

    /// Récupère tous les signaux actifs
    pub fn load_active_signals(&self) -> Vec<Signal> {
        if let Some(mut conn) = self.get_conn() {
            let pattern = format!("{}:signals:*", self.prefix);
            let keys: RedisResult<Vec<String>> = conn.keys(&pattern);

            if let Ok(keys) = keys {
                keys.iter()
                    .filter_map(|key| {
                        let json: RedisResult<String> = conn.get(key);
                        if let Ok(json) = json {
                            serde_json::from_str(&json).ok()
                        } else {
                            None
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        }
    }

    /// Sauvegarde l'ATR
    pub fn save_atr(&self, symbol: &str, timeframe: &str, atr: f64) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:atr:{}:{}", self.prefix, symbol, timeframe);
            let result: RedisResult<()> = conn.set_ex(&key, atr, self.ttl_zones as u64);
            result.is_ok()
        } else {
            false
        }
    }

    /// Charge l'ATR
    pub fn load_atr(&self, symbol: &str, timeframe: &str) -> Option<f64> {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:atr:{}:{}", self.prefix, symbol, timeframe);
            let result: RedisResult<f64> = conn.get(&key);
            result.ok()
        } else {
            None
        }
    }

    /// Vérifie l'état de santé de Redis
    pub fn health_check(&self) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let result: RedisResult<String> = redis::cmd("PING").query(&mut conn);
            result.map(|r| r == "PONG").unwrap_or(false)
        } else {
            false
        }
    }

    /// Nettoie les clés expirées
    pub fn cleanup(&self) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            let pattern = format!("{}:*", self.prefix);
            let keys: RedisResult<Vec<String>> = conn.keys(&pattern);

            if let Ok(keys) = keys {
                for key in keys {
                    let ttl: RedisResult<i64> = conn.ttl(&key);
                    if let Ok(ttl) = ttl {
                        if ttl < 0 && ttl != -1 {
                            let _: RedisResult<()> = conn.del(&key);
                        }
                    }
                }
            }
            true
        } else {
            false
        }
    }
}