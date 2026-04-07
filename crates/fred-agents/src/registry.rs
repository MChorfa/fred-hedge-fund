use fred_application::ports::AgentRegistry;
use fred_infrastructure::llm::OpenAiProvider;
use std::sync::Arc;

use crate::agents::*;
use crate::agents_extra::*;

/// Creates a registry with all 19 trading agents configured
pub fn create_full_registry() -> Result<AgentRegistry, fred_domain::DomainError> {
    let llm = Arc::new(OpenAiProvider::new()?);
    let mut registry = AgentRegistry::new();

    // Value Investors
    registry.register(Box::new(WarrenBuffettAgent::new(llm.clone())?));
    registry.register(Box::new(BenGrahamAgent::new(llm.clone())?));
    registry.register(Box::new(CharlieMungerAgent::new(llm.clone())?));

    // Growth Investors
    registry.register(Box::new(CathieWoodAgent::new(llm.clone())?));
    registry.register(Box::new(PhilFisherAgent::new(llm.clone())?));
    registry.register(Box::new(PeterLynchAgent::new(llm.clone())?));

    // Contrarians & Macro
    registry.register(Box::new(MichaelBurryAgent::new(llm.clone())?));
    registry.register(Box::new(NassimTalebAgent::new(llm.clone())?));
    registry.register(Box::new(StanleyDruckenmillerAgent::new(llm.clone())?));

    // Specialists
    registry.register(Box::new(AswathDamodaranAgent::new(llm.clone())?));
    registry.register(Box::new(BillAckmanAgent::new(llm.clone())?));
    registry.register(Box::new(MohnishPabraiAgent::new(llm.clone())?));
    registry.register(Box::new(RakeshJhunjhunwalaAgent::new(llm.clone())?));

    // System Agents (non-LLM based)
    registry.register(Box::new(ValuationAgent::new()?));
    registry.register(Box::new(SentimentAgent::new()?));
    registry.register(Box::new(FundamentalsAgent::new()?));
    registry.register(Box::new(TechnicalsAgent::new()?));
    registry.register(Box::new(RiskManagerAgent::new()?));
    registry.register(Box::new(PortfolioManagerAgent::new()?));

    Ok(registry)
}

/// Creates a minimal registry with only essential agents (for testing/dev)
pub fn create_minimal_registry() -> Result<AgentRegistry, fred_domain::DomainError> {
    let llm = Arc::new(OpenAiProvider::new()?);
    let mut registry = AgentRegistry::new();

    // Core value investors
    registry.register(Box::new(WarrenBuffettAgent::new(llm.clone())?));
    registry.register(Box::new(BenGrahamAgent::new(llm.clone())?));

    // System agents
    registry.register(Box::new(ValuationAgent::new()?));
    registry.register(Box::new(FundamentalsAgent::new()?));
    registry.register(Box::new(TechnicalsAgent::new()?));

    Ok(registry)
}
