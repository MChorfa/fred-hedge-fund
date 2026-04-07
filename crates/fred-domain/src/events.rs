use crate::aggregates::Portfolio;
use crate::entities::Position;
use crate::value_objects::{Money, Percentage, Ticker, TimeRange};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Domain events for audit trail and event sourcing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DomainEvent {
    PortfolioCreated {
        portfolio_id: String,
        name: String,
        initial_cash: Money,
        created_at: DateTime<Utc>,
    },
    PositionOpened {
        portfolio_id: String,
        ticker: Ticker,
        quantity: f64,
        price: Money,
        opened_at: DateTime<Utc>,
    },
    PositionClosed {
        portfolio_id: String,
        ticker: Ticker,
        quantity: f64,
        realized_pnl: Money,
        closed_at: DateTime<Utc>,
    },
    PositionUpdated {
        portfolio_id: String,
        ticker: Ticker,
        new_price: Money,
        unrealized_pnl: Money,
        updated_at: DateTime<Utc>,
    },
    OrderPlaced {
        portfolio_id: String,
        order_id: String,
        ticker: Ticker,
        action: crate::value_objects::TradeAction,
        quantity: f64,
        placed_at: DateTime<Utc>,
    },
    OrderExecuted {
        portfolio_id: String,
        order_id: String,
        ticker: Ticker,
        executed_price: Money,
        executed_quantity: f64,
        executed_at: DateTime<Utc>,
    },
    TradingDecisionMade {
        portfolio_id: String,
        decision_id: String,
        ticker: Ticker,
        action: crate::value_objects::TradeAction,
        confidence: Percentage,
        reasoning: String,
        decided_at: DateTime<Utc>,
    },
    RiskLimitsBreached {
        portfolio_id: String,
        limit_type: String,
        current_value: f64,
        limit_value: f64,
        detected_at: DateTime<Utc>,
    },
}

impl DomainEvent {
    pub fn event_type(&self) -> &'static str {
        match self {
            DomainEvent::PortfolioCreated { .. } => "portfolio_created",
            DomainEvent::PositionOpened { .. } => "position_opened",
            DomainEvent::PositionClosed { .. } => "position_closed",
            DomainEvent::PositionUpdated { .. } => "position_updated",
            DomainEvent::OrderPlaced { .. } => "order_placed",
            DomainEvent::OrderExecuted { .. } => "order_executed",
            DomainEvent::TradingDecisionMade { .. } => "trading_decision_made",
            DomainEvent::RiskLimitsBreached { .. } => "risk_limits_breached",
        }
    }

    pub fn timestamp(&self) -> DateTime<Utc> {
        match self {
            DomainEvent::PortfolioCreated { created_at, .. } => *created_at,
            DomainEvent::PositionOpened { opened_at, .. } => *opened_at,
            DomainEvent::PositionClosed { closed_at, .. } => *closed_at,
            DomainEvent::PositionUpdated { updated_at, .. } => *updated_at,
            DomainEvent::OrderPlaced { placed_at, .. } => *placed_at,
            DomainEvent::OrderExecuted { executed_at, .. } => *executed_at,
            DomainEvent::TradingDecisionMade { decided_at, .. } => *decided_at,
            DomainEvent::RiskLimitsBreached { detected_at, .. } => *detected_at,
        }
    }

    pub fn portfolio_id(&self) -> &str {
        match self {
            DomainEvent::PortfolioCreated { portfolio_id, .. } => portfolio_id,
            DomainEvent::PositionOpened { portfolio_id, .. } => portfolio_id,
            DomainEvent::PositionClosed { portfolio_id, .. } => portfolio_id,
            DomainEvent::PositionUpdated { portfolio_id, .. } => portfolio_id,
            DomainEvent::OrderPlaced { portfolio_id, .. } => portfolio_id,
            DomainEvent::OrderExecuted { portfolio_id, .. } => portfolio_id,
            DomainEvent::TradingDecisionMade { portfolio_id, .. } => portfolio_id,
            DomainEvent::RiskLimitsBreached { portfolio_id, .. } => portfolio_id,
        }
    }
}

/// Event store trait for persistence
pub trait EventStore: Send + Sync {
    fn append(&self, event: DomainEvent) -> Result<(), crate::DomainError>;
    fn get_events(&self, portfolio_id: &str) -> Result<Vec<DomainEvent>, crate::DomainError>;
    fn get_events_since(&self, since: DateTime<Utc>) -> Result<Vec<DomainEvent>, crate::DomainError>;
}
