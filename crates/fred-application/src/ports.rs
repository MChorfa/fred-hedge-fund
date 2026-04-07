use async_trait::async_trait;
use fred_domain::entities::Agent;
use fred_domain::value_objects::{Ticker, TradingSignal};
use fred_domain::services::AnalysisContext;

/// Core trait for all trading agents
#[async_trait]
pub trait TradingAgent: Send + Sync {
    fn agent_info(&self) -> &Agent;
    
    async fn analyze(
        &self,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError>;
    
    fn weight(&self) -> f64 {
        self.agent_info().weight.as_decimal()
    }
}

/// Registry for managing all agents
pub struct AgentRegistry {
    agents: Vec<Box<dyn TradingAgent>>,
}

impl AgentRegistry {
    pub fn new() -> Self {
        Self { agents: Vec::new() }
    }

    pub fn register(&mut self, agent: Box<dyn TradingAgent>) {
        self.agents.push(agent);
    }

    pub fn get_enabled_agents(&self) -> Vec<&dyn TradingAgent> {
        self.agents
            .iter()
            .filter(|a| a.agent_info().enabled)
            .map(|a| a.as_ref())
            .collect()
    }

    pub fn get_agent_by_name(&self, name: &str) -> Option<&dyn TradingAgent> {
        self.agents
            .iter()
            .find(|a| a.agent_info().name == name)
            .map(|a| a.as_ref())
    }

    pub fn list_agents(&self) -> Vec<&Agent> {
        self.agents.iter().map(|a| a.agent_info()).collect()
    }
}

impl Default for AgentRegistry {
    fn default() -> Self {
        Self::new()
    }
}
