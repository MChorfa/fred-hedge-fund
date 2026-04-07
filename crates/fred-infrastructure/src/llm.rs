use async_trait::async_trait;
use fred_domain::entities::Agent;
use fred_domain::services::{AnalysisContext, LlmProvider};
use fred_domain::value_objects::{Ticker, TradingSignal, TradeAction, Percentage};
use reqwest;
use serde::{Deserialize, Serialize};
use std::env;
use thiserror::Error;
use tracing::{info, debug, error};

/// OpenAI LLM provider implementation
pub struct OpenAiProvider {
    client: reqwest::Client,
    api_key: String,
    model: String,
    base_url: String,
}

#[derive(Debug, Error)]
pub enum LlmError {
    #[error("API request failed: {0}")]
    ApiError(String),
    #[error("Invalid response format: {0}")]
    InvalidResponse(String),
    #[error("Environment variable not set: {0}")]
    MissingEnv(String),
}

impl From<LlmError> for fred_domain::DomainError {
    fn from(err: LlmError) -> Self {
        fred_domain::DomainError::InvalidTicker(err.to_string())
    }
}

impl OpenAiProvider {
    pub fn new() -> Result<Self, LlmError> {
        let api_key = env::var("OPENAI_API_KEY")
            .map_err(|_| LlmError::MissingEnv("OPENAI_API_KEY".to_string()))?;
        
        let model = env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4o".to_string());
        let base_url = env::var("OPENAI_BASE_URL")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_string());

        Ok(Self {
            client: reqwest::Client::new(),
            api_key,
            model,
            base_url,
        })
    }

    fn build_agent_prompt(&self, agent: &Agent, ticker: &Ticker, context: &AnalysisContext) -> String {
        let fundamentals = context.fundamentals.as_ref()
            .map(|f| format!(
                "Fundamentals:\n- Market Cap: ${:.2}B\n- P/E: {:.2}\n- P/B: {:.2}\n- ROE: {:.2}%\n- Revenue Growth: {:.2}%\n",
                f.market_cap / 1e9,
                f.pe_ratio,
                f.pb_ratio,
                f.roe * 100.0,
                f.revenue_growth * 100.0,
            ))
            .unwrap_or_else(|| "Fundamentals: Not available".to_string());

        let price_info = if !context.price_history.is_empty() {
            let latest = context.price_history.last().unwrap();
            let earliest = context.price_history.first().unwrap();
            let change = (latest.close - earliest.close) / earliest.close * 100.0;
            format!(
                "Price History:\n- Current: ${:.2}\n- 1Y Change: {:.2}%\n- Volume: {}",
                latest.close,
                change,
                latest.volume
            )
        } else {
            "Price History: Not available".to_string()
        };

        format!(
            "You are {} - {}\n\nAnalyze {} for a trading decision.\n\n{}",
            agent.name,
            agent.description,
            ticker,
            fundamentals
        ) + &format!("\n{}\n\n", price_info) +
        &format!(
            "Based on your investment philosophy, provide:\n\
            1. Your trading signal (STRONG_BUY, BUY, HOLD, SELL, or STRONG_SELL)\n\
            2. Your confidence level (0-100%)\n\
            3. A brief reasoning (2-3 sentences)\n\n\
            Respond in JSON format:\n\
            {{\"action\": \"BUY\", \"confidence\": 75, \"reasoning\": \"...\"}}"
        )
    }
}

#[async_trait]
impl LlmProvider for OpenAiProvider {
    fn analyze(&self, _prompt: &str, _context: &AnalysisContext) -> Result<String, fred_domain::DomainError> {
        // TODO: Implement generic analysis
        Ok("Analysis not implemented".to_string())
    }

    async fn generate_signal(
        &self,
        agent: &Agent,
        ticker: &Ticker,
        context: &AnalysisContext,
    ) -> Result<TradingSignal, fred_domain::DomainError> {
        let prompt = self.build_agent_prompt(agent, ticker, context);
        
        debug!("Sending prompt to OpenAI for agent {}: {}...", agent.name, &prompt[..100.min(prompt.len())]);

        let request = ChatRequest {
            model: self.model.clone(),
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt,
            }],
            response_format: Some(ResponseFormat::default()),
        };

        let response = self.client
            .post(format!("{}/chat/completions", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| LlmError::ApiError(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await
                .unwrap_or_else(|_| "Unknown error".to_string());
            error!("OpenAI API error: {}", error_text);
            return Err(LlmError::ApiError(error_text).into());
        }

        let chat_response: ChatResponse = response.json().await
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;

        let content = chat_response.choices.first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| LlmError::InvalidResponse("No response content".to_string()))?;

        debug!("Raw LLM response: {}", content);

        // Parse the JSON response
        let signal_response: SignalResponse = serde_json::from_str(&content)
            .map_err(|e| {
                error!("Failed to parse LLM response: {} - Content: {}", e, content);
                LlmError::InvalidResponse(format!("JSON parse error: {}", e))
            })?;

        let action = match signal_response.action.to_uppercase().as_str() {
            "STRONG_BUY" | "STRONGBUY" => TradeAction::StrongBuy,
            "BUY" => TradeAction::Buy,
            "HOLD" => TradeAction::Hold,
            "SELL" => TradeAction::Sell,
            "STRONG_SELL" | "STRONGSELL" => TradeAction::StrongSell,
            _ => TradeAction::Hold,
        };

        let confidence = Percentage::from_percent(signal_response.confidence as f64)
            .unwrap_or_else(|_| Percentage::new(0.5).unwrap());

        info!(
            "Agent {} signal for {}: {:?} ({}%)",
            agent.name,
            ticker,
            action,
            confidence.as_percent()
        );

        Ok(TradingSignal {
            action,
            confidence,
            reasoning: signal_response.reasoning,
        })
    }
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<ResponseFormat>,
}

#[derive(Debug, Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct ResponseFormat {
    #[serde(rename = "type")]
    format_type: String,
}

impl Default for ResponseFormat {
    fn default() -> Self {
        Self {
            format_type: "json_object".to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: String,
}

#[derive(Debug, Deserialize)]
struct SignalResponse {
    action: String,
    confidence: u8,
    reasoning: String,
}
