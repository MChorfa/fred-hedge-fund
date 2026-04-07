use fred_domain::aggregates::Portfolio;
use fred_domain::entities::Order;
use fred_domain::services::PortfolioRepository;
use std::sync::Arc;
use tracing::{info, error};

/// Use case: Create a new portfolio
pub struct CreatePortfolioUseCase {
    repository: Arc<dyn PortfolioRepository>,
}

impl CreatePortfolioUseCase {
    pub fn new(repository: Arc<dyn PortfolioRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        name: impl Into<String>,
        initial_cash: fred_domain::value_objects::Money,
    ) -> Result<Portfolio, fred_domain::DomainError> {
        let portfolio = Portfolio::new(name, initial_cash)?;
        
        info!("Creating portfolio: {} (ID: {})", portfolio.name, portfolio.id);
        
        self.repository.save(&portfolio)?;
        
        info!("Portfolio created successfully");
        Ok(portfolio)
    }
}

/// Use case: Execute a trading decision
pub struct ExecuteTradeUseCase {
    repository: Arc<dyn PortfolioRepository>,
}

impl ExecuteTradeUseCase {
    pub fn new(repository: Arc<dyn PortfolioRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        portfolio_id: &str,
        decision: &fred_domain::aggregates::TradingDecision,
    ) -> Result<Order, fred_domain::DomainError> {
        let mut portfolio = self.repository
            .load(portfolio_id)?
            .ok_or_else(|| fred_domain::DomainError::InvalidTicker(
                format!("Portfolio not found: {}", portfolio_id)
            ))?;

        info!(
            "Executing trade for {}: {:?} {} shares",
            decision.ticker,
            decision.action,
            decision.quantity
        );

        // Create order based on decision
        let order = match decision.action {
            fred_domain::value_objects::TradeAction::Buy | 
            fred_domain::value_objects::TradeAction::StrongBuy => {
                Order::market_buy(decision.ticker.clone(), decision.quantity)
            }
            fred_domain::value_objects::TradeAction::Sell | 
            fred_domain::value_objects::TradeAction::StrongSell => {
                Order::market_sell(decision.ticker.clone(), decision.quantity)
            }
            _ => {
                info!("No trade executed - HOLD signal");
                return Err(fred_domain::DomainError::InvalidTicker(
                    "HOLD decision - no order created".to_string()
                ));
            }
        }?;

        portfolio.place_order(order.clone())?;
        self.repository.save(&portfolio)?;

        info!("Trade executed: Order ID {}", order.id);
        Ok(order)
    }
}

/// Use case: Run backtest
pub struct BacktestUseCase {
    repository: Arc<dyn PortfolioRepository>,
}

impl BacktestUseCase {
    pub fn new(repository: Arc<dyn PortfolioRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        tickers: Vec<fred_domain::value_objects::Ticker>,
        range: fred_domain::value_objects::TimeRange,
        initial_cash: fred_domain::value_objects::Money,
    ) -> Result<BacktestResult, fred_domain::DomainError> {
        info!(
            "Starting backtest for {} tickers from {} to {}",
            tickers.len(),
            range.start,
            range.end
        );

        // TODO: Implement backtest logic
        // This would involve:
        // 1. Creating a simulated portfolio
        // 2. Running analysis for each time period
        // 3. Executing trades based on historical data
        // 4. Calculating performance metrics

        let result = BacktestResult {
            total_return: fred_domain::value_objects::Percentage::new(0.0)?,
            sharpe_ratio: 0.0,
            max_drawdown: fred_domain::value_objects::Percentage::new(0.0)?,
            trades_executed: 0,
        };

        info!("Backtest complete");
        Ok(result)
    }
}

#[derive(Debug, Clone)]
pub struct BacktestResult {
    pub total_return: fred_domain::value_objects::Percentage,
    pub sharpe_ratio: f64,
    pub max_drawdown: fred_domain::value_objects::Percentage,
    pub trades_executed: u32,
}
