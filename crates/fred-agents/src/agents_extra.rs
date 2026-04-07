use async_trait::async_trait;
use fred_application::ports::TradingAgent;
use fred_domain::entities::Agent;
use fred_domain::services::AnalysisContext;
use fred_domain::value_objects::{Percentage, Ticker, TradingSignal};
use fred_infrastructure::llm::OpenAiProvider;
use std::sync::Arc;
use tracing::debug;

/// Aswath Damodaran - The Dean of Valuation
pub struct AswathDamodaranAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl AswathDamodaranAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Aswath Damodaran",
            "The Dean of Valuation. Focuses on story, numbers, and disciplined valuation. Values companies based on fundamentals and growth prospects, not market sentiment."
        , Percentage::from_percent(10.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for AswathDamodaranAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Aswath Damodaran analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Bill Ackman - Activist investor
pub struct BillAckmanAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl BillAckmanAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Bill Ackman",
            "An activist investor who takes bold positions and pushes for change. Looks for undervalued companies with potential for operational improvements and capital structure optimization."
        , Percentage::from_percent(6.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for BillAckmanAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Bill Ackman analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Mohnish Pabrai - Dhandho investor
pub struct MohnishPabraiAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl MohnishPabraiAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Mohnish Pabrai",
            "The Dhandho investor who looks for doubles at low risk. Focuses on high uncertainty, low risk situations with significant upside potential. Cloning great investors' ideas."
        , Percentage::from_percent(5.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for MohnishPabraiAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Mohnish Pabrai analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Rakesh Jhunjhunwala - The Big Bull of India
pub struct RakeshJhunjhunwalaAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl RakeshJhunjhunwalaAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Rakesh Jhunjhunwala",
            "The Big Bull of India. Known for spotting multi-baggers early and holding with conviction. Combines value investing principles with understanding of Indian markets and growth stories."
        , Percentage::from_percent(4.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for RakeshJhunjhunwalaAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Rakesh Jhunjhunwala analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Valuation Agent - Calculates intrinsic value
pub struct ValuationAgent {
    info: Agent,
}

impl ValuationAgent {
    pub fn new() -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Valuation Agent",
            "Calculates the intrinsic value of a stock using DCF, comparable multiples, and other valuation methodologies. Generates trading signals based on price-to-value gap."
        , Percentage::from_percent(12.0)?);
        
        Ok(Self { info })
    }
}

#[async_trait]
impl TradingAgent for ValuationAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Valuation Agent analyzing {}", ticker);
        
        // TODO: Implement actual valuation model
        // For now, use simple heuristics based on fundamentals
        if let Some(fundamentals) = &context.fundamentals {
            let pe_ratio = fundamentals.pe_ratio;
            let earnings_growth = fundamentals.earnings_growth;
            
            // Simple PEG ratio calculation
            let peg = if earnings_growth > 0.0 {
                pe_ratio / (earnings_growth * 100.0)
            } else {
                999.0
            };
            
            let action = if peg < 1.0 {
                fred_domain::value_objects::TradeAction::StrongBuy
            } else if peg < 2.0 {
                fred_domain::value_objects::TradeAction::Buy
            } else if peg > 3.0 {
                fred_domain::value_objects::TradeAction::Sell
            } else {
                fred_domain::value_objects::TradeAction::Hold
            };
            
            let confidence = Percentage::new((2.0 / peg.min(5.0)).min(1.0))?;
            
            Ok(TradingSignal {
                action,
                confidence,
                reasoning: format!("PEG ratio: {:.2} (P/E: {:.2}, Growth: {:.1}%)", peg, pe_ratio, earnings_growth * 100.0),
            })
        } else {
            Ok(TradingSignal {
                action: fred_domain::value_objects::TradeAction::Hold,
                confidence: Percentage::new(0.5)?,
                reasoning: "No fundamental data available for valuation".to_string(),
            })
        }
    }
}

/// Sentiment Agent - Analyzes market sentiment
pub struct SentimentAgent {
    info: Agent,
}

impl SentimentAgent {
    pub fn new() -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Sentiment Agent",
            "Analyzes market sentiment from news, social media, and analyst ratings. Generates contrarian signals when sentiment extremes are detected."
        , Percentage::from_percent(8.0)?);
        
        Ok(Self { info })
    }
}

#[async_trait]
impl TradingAgent for SentimentAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        _context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Sentiment Agent analyzing {}", ticker);
        
        // TODO: Implement actual sentiment analysis
        // For now, return neutral
        Ok(TradingSignal {
            action: fred_domain::value_objects::TradeAction::Hold,
            confidence: Percentage::new(0.5)?,
            reasoning: "Sentiment analysis not yet implemented".to_string(),
        })
    }
}

/// Fundamentals Agent - Analyzes fundamental data
pub struct FundamentalsAgent {
    info: Agent,
}

impl FundamentalsAgent {
    pub fn new() -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Fundamentals Agent",
            "Analyzes fundamental data including earnings, revenue growth, margins, and balance sheet strength. Focuses on quality metrics and financial health."
        , Percentage::from_percent(10.0)?);
        
        Ok(Self { info })
    }
}

#[async_trait]
impl TradingAgent for FundamentalsAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Fundamentals Agent analyzing {}", ticker);
        
        if let Some(f) = &context.fundamentals {
            let mut score = 0.0;
            let mut checks = 0;
            
            // ROE check
            if f.roe > 0.15 {
                score += 1.0;
            } else if f.roe < 0.10 {
                score -= 1.0;
            }
            checks += 1;
            
            // Revenue growth check
            if f.revenue_growth > 0.10 {
                score += 1.0;
            } else if f.revenue_growth < 0.0 {
                score -= 0.5;
            }
            checks += 1;
            
            // Current ratio check
            if f.current_ratio > 1.5 {
                score += 0.5;
            } else if f.current_ratio < 1.0 {
                score -= 0.5;
            }
            checks += 1;
            
            let avg_score = score / checks as f64;
            
            let action = if avg_score > 0.3 {
                fred_domain::value_objects::TradeAction::Buy
            } else if avg_score < -0.3 {
                fred_domain::value_objects::TradeAction::Sell
            } else {
                fred_domain::value_objects::TradeAction::Hold
            };
            
            let confidence = Percentage::new((avg_score.abs() + 0.5).min(1.0))?;
            
            Ok(TradingSignal {
                action,
                confidence,
                reasoning: format!("ROE: {:.1}%, Rev Growth: {:.1}%, Current Ratio: {:.2}", 
                    f.roe * 100.0, f.revenue_growth * 100.0, f.current_ratio),
            })
        } else {
            Ok(TradingSignal {
                action: fred_domain::value_objects::TradeAction::Hold,
                confidence: Percentage::new(0.5)?,
                reasoning: "No fundamental data available".to_string(),
            })
        }
    }
}

/// Technicals Agent - Analyzes technical indicators
pub struct TechnicalsAgent {
    info: Agent,
}

impl TechnicalsAgent {
    pub fn new() -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Technicals Agent",
            "Analyzes technical indicators including moving averages, RSI, MACD, and support/resistance levels. Generates signals based on price patterns and momentum."
        , Percentage::from_percent(8.0)?);
        
        Ok(Self { info })
    }
}

#[async_trait]
impl TradingAgent for TechnicalsAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Technicals Agent analyzing {}", ticker);
        
        if context.price_history.len() >= 20 {
            let prices: Vec<f64> = context.price_history.iter().map(|p| p.close).collect();
            
            // Simple moving average (20-day)
            let recent_prices = &prices[prices.len()-20..];
            let sma_20 = recent_prices.iter().sum::<f64>() / 20.0;
            let current_price = prices.last().unwrap();
            
            // Simple trend detection
            let action = if *current_price > sma_20 * 1.02 {
                fred_domain::value_objects::TradeAction::Buy
            } else if *current_price < sma_20 * 0.98 {
                fred_domain::value_objects::TradeAction::Sell
            } else {
                fred_domain::value_objects::TradeAction::Hold
            };
            
            let deviation = ((*current_price - sma_20) / sma_20).abs();
            let confidence = Percentage::new((deviation * 10.0).min(1.0).max(0.3))?;
            
            Ok(TradingSignal {
                action,
                confidence,
                reasoning: format!("Price ${:.2} vs 20-day SMA ${:.2}", current_price, sma_20),
            })
        } else {
            Ok(TradingSignal {
                action: fred_domain::value_objects::TradeAction::Hold,
                confidence: Percentage::new(0.5)?,
                reasoning: "Insufficient price history for technical analysis".to_string(),
            })
        }
    }
}

/// Risk Manager Agent - Calculates risk metrics
pub struct RiskManagerAgent {
    info: Agent,
}

impl RiskManagerAgent {
    pub fn new() -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Risk Manager",
            "Calculates risk metrics including VaR, volatility, and drawdowns. Sets position limits and portfolio-level risk constraints."
        , Percentage::from_percent(15.0)?);
        
        Ok(Self { info })
    }
}

#[async_trait]
impl TradingAgent for RiskManagerAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Risk Manager analyzing {}", ticker);
        
        // Risk manager vets decisions but doesn't initiate
        // Returns HOLD with low confidence as default
        Ok(TradingSignal {
            action: fred_domain::value_objects::TradeAction::Hold,
            confidence: Percentage::new(0.5)?,
            reasoning: "Risk Manager - validates other agents' signals".to_string(),
        })
    }
}

/// Portfolio Manager Agent - Makes final trading decisions
pub struct PortfolioManagerAgent {
    info: Agent,
}

impl PortfolioManagerAgent {
    pub fn new() -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Portfolio Manager",
            "Makes final trading decisions by aggregating signals from all agents. Responsible for position sizing and portfolio construction."
        , Percentage::from_percent(20.0)?);
        
        Ok(Self { info })
    }
}

#[async_trait]
impl TradingAgent for PortfolioManagerAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        _ticker: &Ticker,
        _context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        // Portfolio Manager aggregates, doesn't analyze independently
        Ok(TradingSignal {
            action: fred_domain::value_objects::TradeAction::Hold,
            confidence: Percentage::new(0.5)?,
            reasoning: "Portfolio Manager - aggregates other agents' signals".to_string(),
        })
    }
}
