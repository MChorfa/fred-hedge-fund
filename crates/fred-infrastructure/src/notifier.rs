use fred_domain::aggregates::{Portfolio, TradingDecision};
use fred_domain::services::Notifier;
use tracing::{info, warn};

/// Console-based notifier implementation
pub struct ConsoleNotifier;

impl ConsoleNotifier {
    pub fn new() -> Self {
        Self
    }
}

impl Notifier for ConsoleNotifier {
    fn notify_trade_decision(&self, decision: &TradingDecision) -> Result<(), fred_domain::DomainError> {
        info!(
            "🎯 TRADING DECISION for {}: {:?} (confidence: {:.1}%)\n\
             Reasoning: {}\n\
             Quantity: {:.2} shares",
            decision.ticker,
            decision.action,
            decision.confidence.as_percent(),
            decision.reasoning,
            decision.quantity
        );
        Ok(())
    }

    fn notify_risk_alert(&self, portfolio: &Portfolio, message: &str) -> Result<(), fred_domain::DomainError> {
        warn!(
            "⚠️  RISK ALERT for portfolio {} ({}): {}",
            portfolio.name,
            portfolio.id,
            message
        );
        Ok(())
    }

    fn notify_error(&self, error: &fred_domain::DomainError) -> Result<(), fred_domain::DomainError> {
        warn!("❌ ERROR: {}", error);
        Ok(())
    }
}
