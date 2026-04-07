use crate::entities::{Agent, Order, Position};
use crate::value_objects::{Money, Percentage, RiskMetrics, Ticker, TimeRange, TradingSignal};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// The portfolio aggregate - root of the portfolio bounded context
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Portfolio {
    pub id: Uuid,
    pub name: String,
    pub cash: Money,
    pub positions: HashMap<String, Position>,
    pub orders: Vec<Order>,
    pub risk_metrics: Option<RiskMetrics>,
    pub max_position_size: Percentage,
    pub max_concentration: Percentage,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Portfolio {
    pub fn new(name: impl Into<String>, initial_cash: Money) -> Result<Self, crate::DomainError> {
        Ok(Self {
            id: Uuid::new_v4(),
            name: name.into(),
            cash: initial_cash,
            positions: HashMap::new(),
            orders: Vec::new(),
            risk_metrics: None,
            max_position_size: Percentage::from_percent(25.0)?,
            max_concentration: Percentage::from_percent(50.0)?,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
    }

    pub fn total_value(&self) -> Result<Money, crate::DomainError> {
        let mut total = self.cash.amount();
        for position in self.positions.values() {
            total += position.market_value()?.amount();
        }
        Money::new(total, self.cash.currency())
    }

    pub fn add_position(&mut self, position: Position) -> Result<(), crate::DomainError> {
        let key = position.ticker.as_str().to_string();
        
        // Check position size limit
        let position_value = position.market_value()?;
        let total_value = self.total_value()?;
        let position_pct = position_value.amount() / total_value.amount();
        
        if position_pct > self.max_position_size.as_decimal() {
            return Err(crate::DomainError::PositionLimitExceeded(
                format!("Position for {} exceeds maximum size limit", position.ticker)
            ));
        }
        
        self.positions.insert(key, position);
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn get_position(&self, ticker: &Ticker) -> Option<&Position> {
        self.positions.get(ticker.as_str())
    }

    pub fn place_order(&mut self, order: Order) -> Result<(), crate::DomainError> {
        self.orders.push(order);
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn concentration(&self, ticker: &Ticker) -> Result<Percentage, crate::DomainError> {
        let total = self.total_value()?;
        let position_value = self.get_position(ticker)
            .map(|p| p.market_value())
            .unwrap_or_else(|| Money::new(0.0, self.cash.currency()))?;
        
        let concentration = position_value.amount() / total.amount();
        Percentage::new(concentration)
    }
}

/// A trading decision resulting from agent analysis
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradingDecision {
    pub id: Uuid,
    pub ticker: Ticker,
    pub action: crate::value_objects::TradeAction,
    pub quantity: f64,
    pub confidence: Percentage,
    pub agent_signals: Vec<AgentSignal>,
    pub reasoning: String,
    pub executed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentSignal {
    pub agent_id: Uuid,
    pub agent_name: String,
    pub signal: TradingSignal,
    pub weight: Percentage,
}

impl TradingDecision {
    pub fn from_signals(
        ticker: Ticker,
        signals: Vec<AgentSignal>,
        portfolio: &Portfolio,
    ) -> Result<Self, crate::DomainError> {
        // Weighted aggregation of signals
        let mut weighted_score = 0.0;
        let mut total_weight = 0.0;
        let mut reasoning_parts = Vec::new();

        for signal in &signals {
            let weight = signal.weight.as_decimal();
            let score = match signal.signal.action {
                crate::value_objects::TradeAction::StrongSell => -2.0,
                crate::value_objects::TradeAction::Sell => -1.0,
                crate::value_objects::TradeAction::Hold => 0.0,
                crate::value_objects::TradeAction::Buy => 1.0,
                crate::value_objects::TradeAction::StrongBuy => 2.0,
            };
            
            weighted_score += score * weight * signal.signal.confidence.as_decimal();
            total_weight += weight;
            
            reasoning_parts.push(format!(
                "{}: {} (confidence: {:.1}%)",
                signal.agent_name,
                format!("{:?}", signal.signal.action),
                signal.signal.confidence.as_percent()
            ));
        }

        let normalized_score = if total_weight > 0.0 {
            weighted_score / total_weight
        } else {
            0.0
        };

        let action = if normalized_score >= 1.5 {
            crate::value_objects::TradeAction::StrongBuy
        } else if normalized_score >= 0.5 {
            crate::value_objects::TradeAction::Buy
        } else if normalized_score <= -1.5 {
            crate::value_objects::TradeAction::StrongSell
        } else if normalized_score <= -0.5 {
            crate::value_objects::TradeAction::Sell
        } else {
            crate::value_objects::TradeAction::Hold
        };

        let confidence = Percentage::new((normalized_score.abs() / 2.0).min(1.0))?;

        // Calculate quantity based on portfolio value and confidence
        let portfolio_value = portfolio.total_value()?;
        let target_allocation = confidence.as_decimal() * 0.1; // Max 10% per position
        let target_value = portfolio_value.amount() * target_allocation;
        
        // Assume price of $100 for now - in real impl, get from market data
        let estimated_price = 100.0;
        let quantity = target_value / estimated_price;

        Ok(Self {
            id: Uuid::new_v4(),
            ticker,
            action,
            quantity: quantity.max(0.0),
            confidence,
            agent_signals: signals,
            reasoning: reasoning_parts.join("; "),
            executed_at: Utc::now(),
        })
    }
}
