use crate::value_objects::{Money, Percentage, Ticker, TradingSignal, TradeAction};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A stock position in the portfolio
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub id: Uuid,
    pub ticker: Ticker,
    pub quantity: f64,
    pub average_cost_basis: Money,
    pub current_price: Money,
    pub opened_at: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
}

impl Position {
    pub fn new(
        ticker: Ticker,
        quantity: f64,
        price: Money,
    ) -> Result<Self, crate::DomainError> {
        if quantity <= 0.0 {
            return Err(crate::DomainError::InvalidQuantity(quantity));
        }
        
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            ticker,
            quantity,
            average_cost_basis: price.clone(),
            current_price: price,
            opened_at: now,
            last_updated: now,
        })
    }

    pub fn market_value(&self) -> Result<Money, crate::DomainError> {
        Money::new(self.quantity * self.current_price.amount(), self.current_price.currency())
    }

    pub fn unrealized_pnl(&self) -> Result<Money, crate::DomainError> {
        let cost = self.quantity * self.average_cost_basis.amount();
        let value = self.quantity * self.current_price.amount();
        Money::new(value - cost, self.current_price.currency())
    }

    pub fn unrealized_pnl_percent(&self) -> Result<Percentage, crate::DomainError> {
        let cost = self.average_cost_basis.amount();
        let current = self.current_price.amount();
        let pnl_pct = (current - cost) / cost;
        Percentage::new(pnl_pct)
    }

    pub fn update_price(&mut self, new_price: Money) {
        self.current_price = new_price;
        self.last_updated = Utc::now();
    }
}

/// An order to buy or sell a security
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
    pub id: Uuid,
    pub ticker: Ticker,
    pub action: TradeAction,
    pub quantity: f64,
    pub limit_price: Option<Money>,
    pub created_at: DateTime<Utc>,
    pub status: OrderStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    Pending,
    Executed,
    Cancelled,
    Rejected,
}

impl Order {
    pub fn market_buy(ticker: Ticker, quantity: f64) -> Result<Self, crate::DomainError> {
        if quantity <= 0.0 {
            return Err(crate::DomainError::InvalidQuantity(quantity));
        }
        
        Ok(Self {
            id: Uuid::new_v4(),
            ticker,
            action: TradeAction::Buy,
            quantity,
            limit_price: None,
            created_at: Utc::now(),
            status: OrderStatus::Pending,
        })
    }

    pub fn market_sell(ticker: Ticker, quantity: f64) -> Result<Self, crate::DomainError> {
        if quantity <= 0.0 {
            return Err(crate::DomainError::InvalidQuantity(quantity));
        }
        
        Ok(Self {
            id: Uuid::new_v4(),
            ticker,
            action: TradeAction::Sell,
            quantity,
            limit_price: None,
            created_at: Utc::now(),
            status: OrderStatus::Pending,
        })
    }
}

/// A trading agent that generates signals
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agent {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub weight: Percentage,
    pub enabled: bool,
}

impl Agent {
    pub fn new(name: impl Into<String>, description: impl Into<String>, weight: Percentage) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            description: description.into(),
            weight,
            enabled: true,
        }
    }

    pub fn with_weight(mut self, weight: Percentage) -> Self {
        self.weight = weight;
        self
    }
}
