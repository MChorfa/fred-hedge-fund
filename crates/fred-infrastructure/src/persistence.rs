use fred_domain::aggregates::Portfolio;
use fred_domain::services::PortfolioRepository;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// In-memory portfolio repository for development/testing
pub struct InMemoryPortfolioRepository {
    portfolios: Arc<RwLock<HashMap<String, Portfolio>>>,
}

impl InMemoryPortfolioRepository {
    pub fn new() -> Self {
        Self {
            portfolios: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl PortfolioRepository for InMemoryPortfolioRepository {
    fn save(&self, portfolio: &Portfolio) -> Result<(), fred_domain::DomainError> {
        let mut portfolios = self.portfolios.write()
            .map_err(|_| fred_domain::DomainError::InvalidTicker("Lock poisoned".to_string()))?;
        portfolios.insert(portfolio.id.to_string(), portfolio.clone());
        Ok(())
    }

    fn load(&self, id: &str) -> Result<Option<Portfolio>, fred_domain::DomainError> {
        let portfolios = self.portfolios.read()
            .map_err(|_| fred_domain::DomainError::InvalidTicker("Lock poisoned".to_string()))?;
        Ok(portfolios.get(id).cloned())
    }

    fn list(&self) -> Result<Vec<Portfolio>, fred_domain::DomainError> {
        let portfolios = self.portfolios.read()
            .map_err(|_| fred_domain::DomainError::InvalidTicker("Lock poisoned".to_string()))?;
        Ok(portfolios.values().cloned().collect())
    }
}
