// ============================================================
// ff-signal-sf1 — ICT Confidence (scoring strict)
// ============================================================

use crate::types::{Direction, MarketContext, VolatilityRegime};
use std::collections::HashMap;

pub struct IctConfidence {
    min_score: f64,
    max_score: f64,
}

impl IctConfidence {
    pub fn new() -> Self {
        Self {
            min_score: 0.0,
            max_score: 100.0,
        }
    }

    pub fn compute(
        &self,
        tools: &[ToolResult],
        direction: Direction,
        context: &MarketContext,
    ) -> f64 {
        if direction == Direction::Neutral {
            return 0.0;
        }

        let weights: HashMap<&str, f64> = [
            ("OB_Touched", 30.0),
            ("FVG_Touched", 28.0),
            ("OTE_Reached", 25.0),
            ("MSS_Confirmed", 22.0),
            ("Liquidity_Grab", 18.0),
            ("Breaker_Block", 16.0),
            ("BOS_CHoCH", 14.0),
            ("Rejection_Block", 12.0),
            ("Turtle_Soup", 10.0),
            ("IFVG", 10.0),
            ("SMR", 8.0),
            ("Vacuum", 6.0),
            ("Swing_Points", 5.0),
            ("PD_Zone", 5.0),
        ]
        .iter()
        .cloned()
        .collect();

        let mut score = 0.0;
        let mut confirmations = 0;
        let mut contradictions = 0;
        let mut top_tools_triggered = 0;
        let top_tools = ["OB_Touched", "FVG_Touched", "OTE_Reached", "MSS_Confirmed"];

        for tool in tools {
            if tool.aligns_with(direction) {
                let w = weights.get(tool.name.as_str()).unwrap_or(&3.0);
                score += w;
                confirmations += 1;
                if top_tools.contains(&tool.name.as_str()) {
                    top_tools_triggered += 1;
                }
            } else if tool.contradicts(direction) {
                contradictions += 1;
            }
        }

        // Bonus de confluence (top tools)
        let confluence_bonus = top_tools_triggered as f64 * 8.0;

        // Pénalité de contradiction (exponentielle)
        let contradiction_penalty = if contradictions > 0 {
            15.0 * (2.0f64).powi(contradictions - 1)
        } else {
            0.0
        };

        // Facteur de volatilité
        let volatility_factor = match context.volatility_regime {
            VolatilityRegime::High => 1.05,
            VolatilityRegime::Normal => 1.0,
            VolatilityRegime::Low => 0.9,
        };

        // Minimum de confirmations requis
        if confirmations < 2 {
            return (score + confluence_bonus - contradiction_penalty).min(55.0).max(0.0);
        }

        let raw_score = (score + confluence_bonus - contradiction_penalty) * volatility_factor;
        raw_score.min(self.max_score).max(self.min_score)
    }
}

#[derive(Debug, Clone)]
pub struct ToolResult {
    pub name: String,
    pub direction_bias: Option<Direction>,
}

impl ToolResult {
    pub fn aligns_with(&self, direction: Direction) -> bool {
        self.direction_bias.map(|d| d == direction).unwrap_or(false)
    }

    pub fn contradicts(&self, direction: Direction) -> bool {
        self.direction_bias.map(|d| d != direction && d != Direction::Neutral).unwrap_or(false)
    }
}

impl Default for IctConfidence {
    fn default() -> Self {
        Self::new()
    }
}