use async_trait::async_trait;
use fred_application::ports::TradingAgent;
use fred_domain::entities::Agent;
use fred_domain::services::AnalysisContext;
use fred_domain::value_objects::{Percentage, Ticker, TradingSignal};
use fred_infrastructure::llm::OpenAiProvider;
use std::sync::Arc;
use tracing::{debug, error};

/// Warren Buffett - Value investing, wonderful companies at fair prices
pub struct WarrenBuffettAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl WarrenBuffettAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Warren Buffett",
            "The Oracle of Omaha. Invests in wonderful companies with durable competitive advantages at fair prices. Focuses on long-term value creation."
        , Percentage::from_percent(15.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for WarrenBuffettAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Warren Buffett analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Ben Graham - The godfather of value investing, margin of safety
pub struct BenGrahamAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl BenGrahamAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Ben Graham",
            "The father of value investing. Only buys when there is a significant margin of safety. Focuses on low P/E, low P/B, and strong balance sheets."
        , Percentage::from_percent(12.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for BenGrahamAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Ben Graham analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Charlie Munger - Focus on high-quality businesses
pub struct CharlieMungerAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl CharlieMungerAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Charlie Munger",
            "Warren Buffett's partner. Only invests in wonderful businesses at fair prices. Emphasizes mental models and rational decision-making."
        , Percentage::from_percent(12.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for CharlieMungerAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Charlie Munger analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Peter Lynch - Seek ten-baggers in everyday businesses
pub struct PeterLynchAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl PeterLynchAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Peter Lynch",
            "Practical investor who seeks 'ten-baggers' in everyday businesses. Believes in investing in what you know and understanding the story behind the stock."
        , Percentage::from_percent(10.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for PeterLynchAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Peter Lynch analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Cathie Wood - Innovation and disruption
pub struct CathieWoodAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl CathieWoodAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Cathie Wood",
            "The queen of growth investing. Believes in the power of innovation and disruption. Focuses on companies with transformative technologies and exponential growth potential."
        , Percentage::from_percent(10.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for CathieWoodAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Cathie Wood analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Phil Fisher - Meticulous growth investor with scuttlebutt research
pub struct PhilFisherAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl PhilFisherAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Phil Fisher",
            "Meticulous growth investor who uses deep 'scuttlebutt' research. Focuses on companies with strong management, competitive advantages, and long-term growth prospects."
        , Percentage::from_percent(8.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for PhilFisherAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Phil Fisher analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Michael Burry - Deep value contrarian
pub struct MichaelBurryAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl MichaelBurryAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Michael Burry",
            "The Big Short contrarian who hunts for deep value and mispriced assets. Willing to take concentrated positions against the crowd when the data supports it."
        , Percentage::from_percent(8.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for MichaelBurryAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Michael Burry analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Nassim Taleb - Tail risk and antifragility
pub struct NassimTalebAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl NassimTalebAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Nassim Taleb",
            "The Black Swan risk analyst. Focuses on tail risk, antifragility, and asymmetric payoffs. Looks for convex opportunities with limited downside and unlimited upside."
        , Percentage::from_percent(5.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for NassimTalebAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Nassim Taleb analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}

/// Stanley Druckenmiller - Macro legend with asymmetric opportunities
pub struct StanleyDruckenmillerAgent {
    info: Agent,
    llm: Arc<OpenAiProvider>,
}

impl StanleyDruckenmillerAgent {
    pub fn new(llm: Arc<OpenAiProvider>) -> Result<Self, fred_domain::DomainError> {
        let info = Agent::new(
            "Stanley Druckenmiller",
            "Macro legend who hunts for asymmetric opportunities with growth potential. Combines macro analysis with stock picking. Known for making bold, concentrated bets."
        , Percentage::from_percent(8.0)?);
        
        Ok(Self { info, llm })
    }
}

#[async_trait]
impl TradingAgent for StanleyDruckenmillerAgent {
    fn agent_info(&self) -> &Agent {
        &self.info
    }

    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        debug!("Stanley Druckenmiller analyzing {}", ticker);
        self.llm.generate_signal(&self.info, ticker, context).await
    }
}
