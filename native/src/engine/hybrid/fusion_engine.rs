// ============================================================
// ff-signal-sf1 — Fusion Engine (fusion optimisée)
// ============================================================

use crate::types::{Direction, StrategyResult};

pub struct FusionEngine {
    pub min_consensus_ratio: f64,
}

impl FusionEngine {
    pub fn new() -> Self {
        Self {
            min_consensus_ratio: 0.6,
        }
    }

    pub fn compute_entry(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
    ) -> f64 {
        let mut entries = Vec::new();

        if let Some(r) = ict { if r.is_valid { entries.push(r.entry_price); } }
        if let Some(r) = vsa { if r.is_valid { entries.push(r.entry_price); } }
        if let Some(r) = orderflow { if r.is_valid { entries.push(r.entry_price); } }

        if entries.is_empty() { return 0.0; }
        if entries.len() == 1 { return entries[0]; }

        // Vérifier la dispersion des prix d'entrée
        let avg = entries.iter().sum::<f64>() / entries.len() as f64;
        let max_deviation = entries.iter().map(|e| (e - avg).abs()).fold(0.0f64, f64::max);

        if max_deviation > avg * 0.002 {
            entries.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mid = entries.len() / 2;
            entries[mid]
        } else {
            avg
        }
    }

    pub fn compute_stop_loss(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
        direction: Direction,
    ) -> f64 {
        let mut stops = Vec::new();
        for result in [ict, vsa, orderflow].iter() {
            if let Some(r) = result {
                if r.is_valid && r.direction == direction {
                    stops.push(r.stop_loss);
                }
            }
        }

        if stops.is_empty() { return 0.0; }

        match direction {
            Direction::Long => {
                stops.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
                if stops.len() >= 2 && (stops[0] - stops[1]).abs() > stops[0] * 0.005 {
                    stops[1]
                } else {
                    stops[0]
                }
            }
            Direction::Short => {
                stops.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                if stops.len() >= 2 && (stops[1] - stops[0]).abs() > stops[0] * 0.005 {
                    stops[1]
                } else {
                    stops[0]
                }
            }
            Direction::Neutral => stops.iter().sum::<f64>() / stops.len() as f64,
        }
    }

    pub fn compute_take_profit(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
        direction: Direction,
    ) -> f64 {
        let mut tps = Vec::new();
        for result in [ict, vsa, orderflow].iter() {
            if let Some(r) = result {
                if r.is_valid && r.direction == direction {
                    tps.push(r.take_profit);
                }
            }
        }

        if tps.is_empty() { return 0.0; }

        match direction {
            Direction::Long => {
                tps.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let consensus_count = (tps.len() as f64 * self.min_consensus_ratio).ceil() as usize;
                tps[consensus_count.min(tps.len() - 1)]
            }
            Direction::Short => {
                tps.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
                let consensus_count = (tps.len() as f64 * self.min_consensus_ratio).ceil() as usize;
                tps[consensus_count.min(tps.len() - 1)]
            }
            Direction::Neutral => tps.iter().sum::<f64>() / tps.len() as f64,
        }
    }

    pub fn compute_score(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
        weights: (f64, f64, f64),
    ) -> f64 {
        let mut total_score = 0.0;
        let mut total_weight = 0.0;
        let mut count = 0;

        if let Some(r) = ict {
            if r.is_valid {
                total_score += r.score * weights.0;
                total_weight += weights.0;
                count += 1;
            }
        }
        if let Some(r) = vsa {
            if r.is_valid {
                total_score += r.score * weights.1;
                total_weight += weights.1;
                count += 1;
            }
        }
        if let Some(r) = orderflow {
            if r.is_valid {
                total_score += r.score * weights.2;
                total_weight += weights.2;
                count += 1;
            }
        }

        if total_weight > 0.0 {
            let base_score = total_score / total_weight;
            if count >= 3 { (base_score + 5.0).min(100.0) }
            else if count == 2 { base_score }
            else { base_score - 5.0 }
        } else {
            0.0
        }
    }
}

impl Default for FusionEngine {
    fn default() -> Self {
        Self::new()
    }
}