use clap::{Parser, Subcommand};
use fred_agents::create_full_registry;
use fred_application::orchestration::AnalysisOrchestrator;
use fred_application::use_cases::{CreatePortfolioUseCase, BacktestUseCase};
use fred_application::ports::AgentRegistry;
use fred_domain::value_objects::{Ticker, TimeRange, Money, Currency};
use fred_infrastructure::{FinancialDataProvider, OpenAiProvider, SimpleRiskManager, ConsoleNotifier, InMemoryPortfolioRepository};
use std::sync::Arc;
use std::time::Duration;
use tracing::{info, error};

#[derive(Parser)]
#[command(name = "fred")]
#[command(about = "Fred Hedge Fund - AI-powered trading system")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze a ticker and generate trading signals
    Analyze {
        /// Ticker symbol(s) to analyze (comma-separated)
        #[arg(short, long, value_delimiter = ',')]
        tickers: Vec<String>,
        
        /// Start date for analysis (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,
        
        /// End date for analysis (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,
    },
    
    /// Run backtest on historical data
    Backtest {
        /// Ticker symbol(s) to backtest (comma-separated)
        #[arg(short, long, value_delimiter = ',')]
        tickers: Vec<String>,
        
        /// Start date for backtest (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: String,
        
        /// End date for backtest (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: String,
        
        /// Initial cash for backtest
        #[arg(short, long, default_value = "100000")]
        initial_cash: f64,
    },
    
    /// List all available agents
    Agents,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env()
            .add_directive(tracing::Level::INFO.into()))
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze { tickers, start_date, end_date } => {
            run_analysis(tickers, start_date, end_date).await?;
        }
        Commands::Backtest { tickers, start_date, end_date, initial_cash } => {
            run_backtest(tickers, start_date, end_date, initial_cash).await?;
        }
        Commands::Agents => {
            list_agents().await?;
        }
    }

    Ok(())
}

async fn run_analysis(
    tickers: Vec<String>,
    _start_date: Option<String>,
    _end_date: Option<String>,
) -> anyhow::Result<()> {
    info!("🚀 Fred Hedge Fund - Starting Analysis");
    info!("Tickers: {:?}", tickers);

    // Check for API key
    if std::env::var("OPENAI_API_KEY").is_err() {
        error!("❌ OPENAI_API_KEY not set. Please set your OpenAI API key.");
        std::process::exit(1);
    }

    // Initialize infrastructure
    let repository = Arc::new(InMemoryPortfolioRepository::new());
    let market_data = Arc::new(FinancialDataProvider::new()?);
    let llm = Arc::new(OpenAiProvider::new()?);
    let risk_manager = Arc::new(SimpleRiskManager::new());
    let notifier = Arc::new(ConsoleNotifier::new());

    // Create portfolio
    let create_portfolio = CreatePortfolioUseCase::new(repository.clone());
    let portfolio = create_portfolio.execute(
        "Fred Portfolio",
        Money::new(100000.0, fred_domain::value_objects::Currency::USD)?,
    ).await?;

    info!("💼 Portfolio created: {} (ID: {})", portfolio.name, portfolio.id);

    // Create agent registry with all 19 agents
    let registry = create_full_registry()?;
    info!("🤖 Loaded {} agents", registry.list_agents().len());

    // Create orchestrator
    let orchestrator = AnalysisOrchestrator::new(
        registry,
        market_data,
        llm,
        risk_manager,
        notifier,
    );

    // Analyze each ticker
    for ticker_str in tickers {
        let ticker = match Ticker::new(&ticker_str) {
            Ok(t) => t,
            Err(e) => {
                error!("Invalid ticker '{}': {}", ticker_str, e);
                continue;
            }
        };

        match orchestrator.analyze_ticker(&ticker, &portfolio).await {
            Ok(decision) => {
                info!(
                    "\n✅ Decision for {}:\n  Action: {:?}\n  Confidence: {:.1}%\n  Reasoning: {}",
                    ticker,
                    decision.action,
                    decision.confidence.as_percent(),
                    decision.reasoning
                );
            }
            Err(e) => {
                error!("❌ Analysis failed for {}: {}", ticker, e);
            }
        }

        // Small delay to avoid rate limiting
        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    info!("\n✨ Analysis complete!");
    Ok(())
}

async fn run_backtest(
    tickers: Vec<String>,
    start_date: String,
    end_date: String,
    initial_cash: f64,
) -> anyhow::Result<()> {
    info!("📊 Fred Hedge Fund - Starting Backtest");
    info!("Tickers: {:?}", tickers);
    info!("Period: {} to {}", start_date, end_date);

    let repository = Arc::new(InMemoryPortfolioRepository::new());
    let backtest = BacktestUseCase::new(repository);

    let ticker_objects: Vec<_> = tickers.iter()
        .map(|t| Ticker::new(t))
        .collect::<Result<Vec<_>, _>>()?;

    let start = chrono::NaiveDate::parse_from_str(&start_date, "%Y-%m-%d")?
        .and_hms_opt(0, 0, 0)
        .unwrap();
    let end = chrono::NaiveDate::parse_from_str(&end_date, "%Y-%m-%d")?
        .and_hms_opt(23, 59, 59)
        .unwrap();

    let time_range = TimeRange::new(
        chrono::DateTime::from_naive_utc_and_offset(start, chrono::Utc),
        chrono::DateTime::from_naive_utc_and_offset(end, chrono::Utc),
    )?;

    let result = backtest.execute(
        ticker_objects,
        time_range,
        Money::new(initial_cash, fred_domain::value_objects::Currency::USD)?,
    ).await?;

    info!("\n📈 Backtest Results:");
    info!("  Total Return: {:.2}%", result.total_return.as_percent());
    info!("  Sharpe Ratio: {:.2}", result.sharpe_ratio);
    info!("  Max Drawdown: {:.2}%", result.max_drawdown.as_percent());
    info!("  Trades Executed: {}", result.trades_executed);

    Ok(())
}

async fn list_agents() -> anyhow::Result<()> {
    info!("🤖 Fred Hedge Fund - Available Agents\n");

    let registry = create_full_registry()?;
    let agents = registry.list_agents();

    println!("┌────────────────────────────────────────────────────────────────────────────────┐");
    println!("│ {:^78} │", "TRADING AGENTS");
    println!("├────────────────────────────────────────────────────────────────────────────────┤");
    
    for (i, agent) in agents.iter().enumerate() {
        let weight_pct = agent.weight.as_percent();
        let enabled = if agent.enabled { "✓" } else { "✗" };
        println!("│ {:2}. {:25} │ Weight: {:5.1}% │ {} │", 
            i + 1, 
            agent.name,
            weight_pct,
            enabled
        );
    }
    
    println!("└────────────────────────────────────────────────────────────────────────────────┘");
    println!("\nTotal: {} agents", agents.len());
    
    Ok(())
}
