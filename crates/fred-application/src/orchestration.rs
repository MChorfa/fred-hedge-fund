use crate::ports::{AgentRegistry, TradingAgent};
use fred_domain::aggregates::{Portfolio, TradingDecision};
use fred_domain::entities::Agent;
use fred_domain::services::{AnalysisContext, LlmProvider, MarketDataProvider, Notifier, RiskManager};
use fred_domain::value_objects::{Ticker, TimeRange};
use std::sync::Arc;
use tracing::{info, warn, error};

/// Orchestrates the analysis and decision-making workflow
pub struct AnalysisOrchestrator {
    agent_registry: AgentRegistry,
    market_data: Arc<dyn MarketDataProvider>,
    llm_provider: Arc<dyn LlmProvider>,
    risk_manager: Arc<dyn RiskManager>,
    notifier: Arc<dyn Notifier>,
}

impl AnalysisOrchestrator {
    pub fn new(
        agent_registry: AgentRegistry,
        market_data: Arc<dyn MarketDataProvider>,
        llm_provider: Arc<dyn LlmProvider>,
        risk_manager: Arc<dyn RiskManager>,
        notifier: Arc<dyn Notifier>,
    ) -> Self {
        Self {
            agent_registry,
            market_data,
            llm_provider,
            risk_manager,
            notifier,
        }
    }

    pub async fn analyze_ticker(
        &self,
        ticker: &Ticker,
        portfolio: &Portfolio,
    ) -> Result<TradingDecision, fred_domain::DomainError> {
        info!("Starting analysis for ticker: {}", ticker);

        // Gather market data
        let fundamentals = self.market_data.get_fundamentals(ticker)?;
        let price_history = self.market_data.get_historical_prices(
            ticker,
            TimeRange::new(
                chrono::Utc::now() - chrono::Duration::days(365),
                chrono::Utc::now(),
            )?,
        )?;

        // Build analysis context
        let context = AnalysisContext {
            fundamentals: Some(fundamentals),
            recent_news: Vec::new(), // TODO: Integrate news feed
            price_history,
            market_sentiment: None,
            portfolio_context: None, // TODO: Build from current position
        };

        // Collect signals from all enabled agents
        let mut agent_signals = Vec::new();
        
        for agent in self.agent_registry.get_enabled_agents() {
            let agent_info = agent.agent_info().clone();
            
            match agent.analyze(ticker, &context).await {
                Ok(signal) => {
                    info!(
                        "Agent {} generated signal: {:?} (confidence: {:.1}%)",
                        agent_info.name,
                        signal.action,
                        signal.confidence.as_percent()
                    );
                    
                    agent_signals.push(fred_domain::aggregates::AgentSignal {
                        agent_id: agent_info.id,
                        agent_name: agent_info.name,
                        signal,
                        weight: agent_info.weight,
                    });
                }
                Err(e) => {
                    warn!("Agent {} failed to analyze: {}", agent_info.name, e);
                }
            }
        }

        if agent_signals.is_empty() {
            return Err(fred_domain::DomainError::InvalidTicker(
                format!("No signals generated for {}", ticker)
            ));
        }

        // Aggregate signals into trading decision
        let decision = TradingDecision::from_signals(ticker.clone(), agent_signals, portfolio)?;

        // Check risk limits
        if !self.risk_manager.check_portfolio_limits(portfolio)? {
            warn!("Portfolio risk limits breached, overriding to HOLD");
            // TODO: Override decision
        }

        // Notify of decision
        if let Err(e) = self.notifier.notify_trade_decision(&decision) {
            error!("Failed to notify trade decision: {}", e);
        }

        info!(
            "Analysis complete for {}: {:?} (confidence: {:.1}%)",
            ticker,
            decision.action,
            decision.confidence.as_percent()
        );

        Ok(decision)
    }

    pub async fn analyze_portfolio(
        &self,
        portfolio: &Portfolio,
    ) -> Result<Vec<TradingDecision>, fred_domain::DomainError> {
        let mut decisions = Vec::new();

        // Analyze each unique ticker
        let tickers: Vec<_> = portfolio.positions.keys().cloned().collect();
        
        for ticker_str in tickers {
            let ticker = Ticker::new(&ticker_str)?;
            
            match self.analyze_ticker(&ticker, portfolio).await {
                Ok(decision) => decisions.push(decision),
                Err(e) => {
                    warn!("Failed to analyze {}: {}", ticker, e);
                }
            }
        }

        Ok(decisions)
    }
}
