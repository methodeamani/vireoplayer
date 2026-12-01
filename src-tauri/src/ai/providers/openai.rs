use crate::ai::providers::{LlmMessage, LlmProvider, LlmResponse, LlmUsage};
use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};

const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";

/// Provider cloud compatible avec l'API OpenAI (`/chat/completions`).
pub struct OpenAiProvider {
    client: reqwest::Client,
    api_key: String,
    model: String,
    base_url: String,
}

impl OpenAiProvider {
    pub fn new(api_key: String, model: String, endpoint: &str) -> AppResult<Self> {
        if api_key.trim().is_empty() {
            return Err(AppError::Validation("clé d'API OpenAI requise".to_string()));
        }
        let base_url = {
            let trimmed = endpoint.trim().trim_end_matches('/');
            if trimmed.is_empty() {
                DEFAULT_BASE_URL.to_string()
            } else {
                trimmed.to_string()
            }
        };
        let model = if model.trim().is_empty() {
            "gpt-4o-mini".to_string()
        } else {
            model.trim().to_string()
        };
        Ok(Self {
            client: reqwest::Client::new(),
            api_key,
            model,
            base_url,
        })
    }

    async fn complete(&self, messages: Vec<ChatPayload>) -> AppResult<LlmResponse> {
        let url = format!("{}/chat/completions", self.base_url);
        let body = ChatRequest {
            model: self.model.clone(),
            messages,
            stream: false,
        };
        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::Validation(format!("requête OpenAI: {e}")))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(AppError::Validation(format!(
                "erreur OpenAI (HTTP {status}): {text}"
            )));
        }

        let payload: ChatResponse = response
            .json()
            .await
            .map_err(|e| AppError::Validation(format!("réponse OpenAI invalide: {e}")))?;

        let text = payload
            .choices
            .into_iter()
            .next()
            .map(|choice| choice.message.content)
            .ok_or_else(|| AppError::Validation("réponse OpenAI vide".to_string()))?;

        let usage = payload.usage.map(|usage| LlmUsage {
            prompt_tokens: usage.prompt_tokens,
            completion_tokens: usage.completion_tokens,
            total_tokens: usage.total_tokens,
        });

        Ok(LlmResponse {
            text,
            model: self.model.clone(),
            usage,
        })
    }
}

#[async_trait::async_trait]
impl LlmProvider for OpenAiProvider {
    async fn generate(&self, prompt: &str, system: Option<&str>) -> AppResult<LlmResponse> {
        let mut messages = Vec::new();
        if let Some(system) = system {
            messages.push(ChatPayload {
                role: "system".to_string(),
                content: system.to_string(),
            });
        }
        messages.push(ChatPayload {
            role: "user".to_string(),
            content: prompt.to_string(),
        });
        self.complete(messages).await
    }

    async fn chat(&self, messages: Vec<LlmMessage>) -> AppResult<LlmResponse> {
        let payload = messages
            .into_iter()
            .map(|message| ChatPayload {
                role: message.role,
                content: message.content,
            })
            .collect();
        self.complete(payload).await
    }

    fn model_name(&self) -> &str {
        &self.model
    }
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatPayload>,
    stream: bool,
}

#[derive(Serialize, Deserialize)]
struct ChatPayload {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: ChatPayload,
}

#[derive(Deserialize)]
struct Usage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_api_key() {
        let result = OpenAiProvider::new(String::new(), "gpt-4o-mini".to_string(), "");
        assert!(result.is_err());
    }

    #[test]
    fn defaults_model_and_endpoint() {
        let provider =
            OpenAiProvider::new("sk-test".to_string(), String::new(), "").expect("provider");
        assert_eq!(provider.model, "gpt-4o-mini");
        assert_eq!(provider.base_url, DEFAULT_BASE_URL);
    }

    #[test]
    fn strips_trailing_slash_from_endpoint() {
        let provider = OpenAiProvider::new(
            "sk-test".to_string(),
            "gpt-4o".to_string(),
            "https://example.test/v1/",
        )
        .expect("provider");
        assert_eq!(provider.base_url, "https://example.test/v1");
    }
}
