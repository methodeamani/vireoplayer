use crate::error::AppResult;
use url::Url;

/// Modèles Ollama courants (extensible).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OllamaModel {
    Llama3_1_8b,
    Llama3_2_3b,
    Mistral_7b,
    CodeLlama_7b,
    Phi3_Mini,
    Gemma2_2b,
    Custom(&'static str),
}

impl OllamaModel {
    pub fn name(&self) -> &'static str {
        match self {
            OllamaModel::Llama3_1_8b => "llama3.1:8b",
            OllamaModel::Mistral_7b => "mistral:7b",
            OllamaModel::CodeLlama_7b => "codellama:7b",
            OllamaModel::Phi3_Mini => "phi3:mini",
            OllamaModel::Gemma2_2b => "gemma2:2b",
            OllamaModel::Llama3_2_3b => "llama3.2:3b",
            OllamaModel::Custom(s) => s,
        }
    }

    pub fn all() -> &'static [OllamaModel] {
        &[
            OllamaModel::Llama3_2_3b,
            OllamaModel::Llama3_1_8b,
            OllamaModel::Mistral_7b,
            OllamaModel::CodeLlama_7b,
            OllamaModel::Phi3_Mini,
            OllamaModel::Gemma2_2b,
        ]
    }
}

/// Provider Ollama local pour LLM.
pub struct OllamaProvider {
    client: ollama_rs::Ollama,
    model: String,
}

impl OllamaProvider {
    pub fn new(model: OllamaModel, endpoint: &str) -> AppResult<Self> {
        let url = Url::parse(endpoint)
            .map_err(|e| crate::error::AppError::Validation(format!("URL invalide: {e}")))?;
        let host = url
            .host_str()
            .ok_or_else(|| crate::error::AppError::Validation("hôte invalide".to_string()))?;
        let port = url.port().unwrap_or(11434);
        let client = ollama_rs::Ollama::new(host, port);
        Ok(Self {
            client,
            model: model.name().to_string(),
        })
    }

    /// Liste les modèles disponibles sur le serveur Ollama.
    pub async fn list_models(endpoint: &str) -> AppResult<Vec<String>> {
        let url = Url::parse(endpoint)
            .map_err(|e| crate::error::AppError::Validation(format!("URL invalide: {e}")))?;
        let host = url
            .host_str()
            .ok_or_else(|| crate::error::AppError::Validation("hôte invalide".to_string()))?;
        let port = url.port().unwrap_or(11434);
        let ollama = ollama_rs::Ollama::new(host, port);
        let models = ollama.list_local_models().await.map_err(|e| {
            crate::error::AppError::Validation(format!("échec liste modèles Ollama: {e}"))
        })?;
        Ok(models.into_iter().map(|m| m.name).collect())
    }
}

#[async_trait::async_trait]
impl crate::ai::providers::LlmProvider for OllamaProvider {
    async fn generate(
        &self,
        prompt: &str,
        system: Option<&str>,
    ) -> AppResult<crate::ai::providers::LlmResponse> {
        let mut request = ollama_rs::generation::completion::request::GenerationRequest::new(
            self.model.clone(),
            prompt.to_string(),
        );
        if let Some(sys) = system {
            request.system = Some(sys.into());
        }

        let resp = self.client.generate(request).await.map_err(|e| {
            crate::error::AppError::Validation(format!("échec génération Ollama: {e}"))
        })?;

        Ok(crate::ai::providers::LlmResponse {
            text: resp.response,
            model: self.model.clone(),
            usage: None,
        })
    }

    async fn chat(
        &self,
        messages: Vec<crate::ai::providers::LlmMessage>,
    ) -> AppResult<crate::ai::providers::LlmResponse> {
        let chat_messages: Vec<ollama_rs::generation::chat::ChatMessage> = messages
            .iter()
            .map(|m| match m.role.as_str() {
                "system" => ollama_rs::generation::chat::ChatMessage::system(m.content.clone()),
                "user" => ollama_rs::generation::chat::ChatMessage::user(m.content.clone()),
                "assistant" => {
                    ollama_rs::generation::chat::ChatMessage::assistant(m.content.clone())
                }
                _ => ollama_rs::generation::chat::ChatMessage::user(m.content.clone()),
            })
            .collect();

        let request = ollama_rs::generation::chat::request::ChatMessageRequest::new(
            self.model.clone(),
            chat_messages,
        );
        let resp =
            self.client.send_chat_messages(request).await.map_err(|e| {
                crate::error::AppError::Validation(format!("échec chat Ollama: {e}"))
            })?;

        Ok(crate::ai::providers::LlmResponse {
            text: resp.message.content,
            model: self.model.clone(),
            usage: None,
        })
    }

    fn model_name(&self) -> &str {
        &self.model
    }
}
