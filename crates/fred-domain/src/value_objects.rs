use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Unique identifier for a ticker symbol
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Ticker(String);

impl Ticker {
    pub fn new(symbol: impl Into<String>) -> Result<Self, DomainError> {
        let symbol = symbol.into().to_uppercase();
        if symbol.is_empty() || symbol.len() > 10 {
            return Err(DomainError::InvalidTicker(symbol));
        }
        Ok(Self(symbol))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Ticker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Monetary amount with currency
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Money {
    amount: f64,
    currency: Currency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Currency {
    USD,
    EUR,
    GBP,
    JPY,
}

impl Money {
    pub fn new(amount: f64, currency: Currency) -> Result<Self, DomainError> {
        if amount.is_nan() || amount.is_infinite() || amount < 0.0 {
            return Err(DomainError::InvalidAmount(amount));
        }
        Ok(Self { amount, currency })
    }

    pub fn usd(amount: f64) -> Result<Self, DomainError> {
        Self::new(amount, Currency::USD)
    }

    pub fn amount(&self) -> f64 {
        self.amount
    }

    pub fn currency(&self) -> Currency {
        self.currency
    }
}

/// Percentage value (0.0 to 1.0)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Percentage(f64);

impl Percentage {
    pub fn new(value: f64) -> Result<Self, DomainError> {
        if value.is_nan() || value.is_infinite() || value < 0.0 || value > 1.0 {
            return Err(DomainError::InvalidPercentage(value));
        }
        Ok(Self(value))
    }

    pub fn from_percent(percent: f64) -> Result<Self, DomainError> {
        Self::new(percent / 100.0)
    }

    pub fn as_decimal(&self) -> f64 {
        self.0
    }

    pub fn as_percent(&self) -> f64 {
        self.0 * 100.0
    }
}

/// A trading signal with confidence level
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradingSignal {
    pub action: TradeAction,
    pub confidence: Percentage,
    pub reasoning: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeAction {
    Buy,
    Sell,
    Hold,
    StrongBuy,
    StrongSell,
}

/// Time range for analysis
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl TimeRange {
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Self, DomainError> {
        if start >= end {
            return Err(DomainError::InvalidTimeRange);
        }
        Ok(Self { start, end })
    }

    pub fn duration_days(&self) -> i64 {
        (self.end - self.start).num_days()
    }
}

/// Risk metrics for a position or portfolio
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskMetrics {
    pub var_95: f64,           // Value at Risk (95% confidence)
    pub var_99: f64,           // Value at Risk (99% confidence)
    pub beta: f64,             // Market beta
    pub volatility: Percentage, // Annualized volatility
    pub max_drawdown: Percentage,
    pub sharpe_ratio: f64,
}

#[derive(Debug, Error, Clone, PartialEq)]
pub enum DomainError {
    #[error("Invalid ticker symbol: {0}")]
    InvalidTicker(String),
    
    #[error("Invalid monetary amount: {0}")]
    InvalidAmount(f64),
    
    #[error("Invalid percentage: {0}")]
    InvalidPercentage(f64),
    
    #[error("Invalid time range: start must be before end")]
    InvalidTimeRange,
    
    #[error("Invalid quantity: {0}")]
    InvalidQuantity(f64),
    
    #[error("Insufficient funds: required {required:?}, available {available:?}")]
    InsufficientFunds { required: Money, available: Money },
    
    #[error("Position limit exceeded: {0}")]
    PositionLimitExceeded(String),
}
