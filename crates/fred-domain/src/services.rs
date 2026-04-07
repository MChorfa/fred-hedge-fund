use crate::aggregates::{Portfolio, TradingDecision};
use crate::entities::Agent;
use crate::value_objects::{RiskMetrics, Ticker, TimeRange, TradingSignal};

/// Port for risk management operations
pub trait RiskManager: Send + Sync {
    fn calculate_risk_metrics(&self, portfolio: &Portfolio) -> Result<RiskMetrics, crate::DomainError>;
    fn check_position_limits(&self, portfolio: &Portfolio, ticker: &Ticker) -> Result<bool, crate::DomainError>;
    fn check_portfolio_limits(&self, portfolio: &Portfolio) -> Result<bool, crate::DomainError>;
    fn calculate_var(&self, portfolio: &Portfolio, confidence: f64) -> Result<f64, crate::DomainError>;
}

/// Port for market data access
pub trait MarketDataProvider: Send + Sync {
    fn get_current_price(&self, ticker: &Ticker) -> Result<crate::value_objects::Money, crate::DomainError>;
    fn get_historical_prices(&self, ticker: &Ticker, range: TimeRange) -> Result<Vec<PricePoint>, crate::DomainError>;
    fn get_fundamentals(&self, ticker: &Ticker) -> Result<Fundamentals, crate::DomainError>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct PricePoint {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fundamentals {
    pub ticker: Ticker,
    pub market_cap: f64,
    pub pe_ratio: f64,
    pub pb_ratio: f64,
    pub debt_to_equity: f64,
    pub roe: f64,
    pub revenue_growth: f64,
    pub earnings_growth: f64,
    pub current_ratio: f64,
    pub quick_ratio: f64,
}

/// Port for LLM/AI analysis
pub trait LlmProvider: Send + Sync {
    fn analyze(&self, prompt: &str, context: &AnalysisContext) -> Result<String, crate::DomainError>;
    fn generate_signal(&self, agent: &Agent, ticker: &Ticker, context: &AnalysisContext) -> Result<TradingSignal, crate::DomainError>;
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnalysisContext {
    pub fundamentals: Option<Fundamentals>,
    pub recent_news: Vec<String>,
    pub price_history: Vec<PricePoint>,
    pub market_sentiment: Option<String>,
    pub portfolio_context: Option<PortfolioContext>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PortfolioContext {
    pub current_position: Option<crate::entities::Position>,
    pub portfolio_value: crate::value_objects::Money,
    pub risk_metrics: RiskMetrics,
}

/// Port for notification/alerting
pub trait Notifier: Send + Sync {
    fn notify_trade_decision(&self, decision: &TradingDecision) -> Result<(), crate::DomainError>;
    fn notify_risk_alert(&self, portfolio: &Portfolio, message: &str) -> Result<(), crate::DomainError>;
    fn notify_error(&self, error: &crate::DomainError) -> Result<(), crate::DomainError>;
}

/// Port for portfolio repository
pub trait PortfolioRepository: Send + Sync {
    fn save(&self, portfolio: &Portfolio) -> Result<(), crate::DomainError>;
    fn load(&self, id: &str) -> Result<Option<Portfolio>, crate::DomainError>;
    fn list(&self) -> Result<Vec<Portfolio>, crate::DomainError>;
}
