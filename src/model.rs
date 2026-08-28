use std::{collections::HashMap, time::Duration};

use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::config::Config;

const LIST_MODELS_EXTENSION: &str = "/api/v1/models";
const CHAT_EXTENSION: &str = "/api/v1/chat";
const DOWNLOAD_MODEL_EXTENSION: &str = "/api/v1/models/download";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(unused)]
pub enum ModelType {
    #[allow(clippy::upper_case_acronyms)]
    LLM,
    Embedding,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ModelReasoningLevel {
    Off,
    On,
    Low,
    Medium,
    High,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(clippy::upper_case_acronyms)]
pub enum ModelFormat {
    GGUF,
    MLX,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub struct ModelQuantization {
    name: Option<String>,
    bits_per_weight: Option<usize>,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub struct ModelInstanceConfig {
    context_length: usize,
    eval_batch_size: Option<usize>,
    parallel: Option<usize>,
    flash_attention: Option<bool>,
    num_experts: Option<usize>,
    offload_kv_cache_to_gpu: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub struct ModelInstance {
    id: String,
    config: ModelInstanceConfig,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub struct ModelReasoningCapabilities {
    allowed_options: Vec<ModelReasoningLevel>,
    default: ModelReasoningLevel,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub struct ModelCapabilities {
    vision: bool,
    trained_for_tool_use: bool,
    reasoning: Option<ModelReasoningCapabilities>,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub struct ModelDetail {
    #[serde(alias = "type")]
    model_type: ModelType,
    publisher: String,
    key: String,
    display_name: String,
    architecture: Option<String>,
    quantization: Option<ModelQuantization>,
    size_bytes: usize,
    params_string: Option<String>,
    loaded_instances: Vec<ModelInstance>,
    max_context_length: usize,
    format: Option<ModelFormat>,
    capabilities: Option<ModelCapabilities>,
    description: Option<String>,
    variants: Option<Vec<String>>,
    selected_variant: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ModelList {
    models: Vec<ModelDetail>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase", untagged)]
pub enum ModelMixedInput {
    TextInput { content: Option<String> },
    ImageInput { content: Option<String> },
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum ModelInput {
    PureText(String),
    Mixed(ModelMixedInput),
}

impl Default for ModelInput {
    fn default() -> Self {
        Self::PureText("Hello World!".to_string())
    }
}

#[derive(Debug, Default, Serialize)]
pub struct ModelChatRequest {
    model: String,
    input: ModelInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    system_prompt: Option<String>,
    // integrations: Option(...)
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_k: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repeat_penality: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning: Option<ModelReasoningLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context_length: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    store: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    previous_response_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub enum ModelToolType {
    Plugin,
    EphemeralMap,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub struct ModelToolProvider {
    tool_type: ModelToolType,
    plugin_id: Option<String>,
    server_label: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase", tag = "type")]
#[allow(unused)]
pub enum ModelOutput {
    Message {
        content: String,
    },
    ToolCall {
        tool: String,
        arguments: HashMap<String, String>,
        output: String,
        provider_info: ModelToolProvider,
    },
    Reasoning {
        content: String,
    },
    InvalidToolCall {
        reason: String,
        metadata: ModelInvalidToolCall,
    },
}

#[derive(Debug, Deserialize)]
pub struct ModelToolCallMetadata {
    tool_name: String,
    arguments: Option<Vec<String>>,
    provider_info: Option<ModelToolProvider>,
}

#[derive(Debug, Deserialize)]
pub struct ModelInvalidToolCall {
    reason: String,
    metadata: ModelToolCallMetadata,
}

#[derive(Debug, Default, Deserialize)]
pub struct ModelChatStats {
    input_tokens: f64,
    total_output_tokens: f64,
    reasoning_output_tokens: f64,
    tokens_per_second: f64,
    time_to_first_token_seconds: f64,
    model_load_time_seconds: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ModelChatResponse {
    model_instance_id: String,
    output: Vec<ModelOutput>,
    stats: ModelChatStats,
    response_id: Option<String>,
}

pub struct ModelService {
    config: Config,
    target_model: Option<String>,
    client: Client,
}

#[derive(Debug)]
pub enum ModelCallError {
    ModelDoesNotExist,
    APICallFailed(reqwest::Error),
    ResponseTextParseFailed(reqwest::Error),
    UnknownResponseFormat(serde_json::Error),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelDownloadStatus {
    Downloading,
    Paused,
    Completed,
    Failed,
    AlreadyDownloaded,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ModelDownloadJob {
    job_id: Option<String>,
    status: ModelDownloadStatus,
    completed_at: Option<String>,
    total_size_bytes: Option<usize>,
    started_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ModelDownloadRequest {
    model: String,
    quantization: Option<String>,
}

impl ModelService {
    async fn get_models(&self) -> Result<ModelList, ModelCallError> {
        let result = self
            .client
            .get(
                self.config
                    .api_base_url
                    .join(LIST_MODELS_EXTENSION)
                    .expect("LM Studio URL should be well formed."),
            )
            .send()
            .await
            .map_err(ModelCallError::APICallFailed)?;
        let text = result
            .text()
            .await
            .map_err(ModelCallError::ResponseTextParseFailed)?;
        println!("AAA {}", text);
        let models: ModelList =
            serde_json::from_str(&text).map_err(ModelCallError::UnknownResponseFormat)?;
        println!("{:#?}", models);
        Ok(models)
    }

    async fn check_if_model_exists(&self, model: &str) -> Result<bool, ModelCallError> {
        let known_models = self.get_models().await?;
        Ok(known_models
            .models
            .iter()
            .any(|known_model| known_model.key == model))
    }

    pub async fn set_model(&mut self, model: &str) -> Result<(), ()> {
        if self.check_if_model_exists(model).await.unwrap_or(false) {
            self.target_model = Some(model.to_string());
            Ok(())
        } else {
            Err(())
        }
    }

    pub fn new(config: &Config) -> Self {
        Self {
            config: config.clone(),
            target_model: None,
            client: Client::new(),
        }
    }

    pub async fn call(&self, request: &mut ModelChatRequest) -> ModelChatResponse {
        request.model = self
            .target_model
            .as_ref()
            .expect("Tried to call without a model set.")
            .clone();
        request.system_prompt = Some("Answer literally and minimally. Do not use personal language. When reasoning, omit all unescessary grammar, and use as few words as possible.".to_string());
        let response = self
            .client
            .post(self.config.api_base_url.join(CHAT_EXTENSION).unwrap())
            .header("Content-Type", "application/json")
            .body(serde_json::to_string(request).unwrap())
            .timeout(Duration::from_hours(1))
            .send()
            .await
            .unwrap()
            .text()
            .await;
        println!("{:#?}", response);
        let maybe_parsed: Result<ModelChatResponse, _> = serde_json::from_str(&response.unwrap());
        println!("{:#?}", maybe_parsed);
        ModelChatResponse::default()
    }

    pub async fn download(&self, model: &str, quantization: Option<&str>) -> ModelDownloadJob {
        let response = self
            .client
            .post(
                self.config
                    .api_base_url
                    .join(DOWNLOAD_MODEL_EXTENSION)
                    .unwrap(),
            )
            .header("Content-Type", "application/json")
            .body(
                serde_json::to_string(&ModelDownloadRequest {
                    model: model.to_string(),
                    quantization: quantization.map(|str| str.to_string()),
                })
                .unwrap(),
            )
            .send()
            .await
            .unwrap()
            .text()
            .await;
        println!("{:#?}", response);
        let maybe_parsed: Result<ModelDownloadJob, _> = serde_json::from_str(&response.unwrap());
        println!("{:#?}", maybe_parsed);
        maybe_parsed.unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::Config,
        model::{ModelChatRequest, ModelService},
    };

    #[tokio::test]
    async fn test_get_models() {
        let service = ModelService::new(&Config::default());
        let result = service.get_models().await;
        println!("{:#?}", result);
    }

    #[tokio::test]
    async fn test_complete() {
        let mut service = ModelService::new(&Config::default());
        service
            .set_model("qwen/qwen3.5-9b")
            .await
            .expect("Model list must be reachable.");
        let mut request = ModelChatRequest::default();
        request.reasoning = Some(ModelReasoningLevel::Off);
        service.call(&mut request).await;
    }

    #[test]
    fn test_deserialize_dowloading_model() {
        let maybe_job: Result<ModelDownloadJob, _> = serde_json::from_str(
            "{
    \"job_id\": \"job_foo\",
    \"status\": \"PAUSED\",
    \"total_size_bytes\": 1357832
}",
        );
        maybe_job.expect("Well formed payload.");
    }

    #[tokio::test]
    async fn test_download() {
        let mut service = ModelService::new(&Config::default());
        service.download("qwen/qwen3.5-9b", None).await;
    }
}
