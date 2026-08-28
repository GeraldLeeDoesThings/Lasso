use std::{collections::HashSet, fs::File, io::Write};

use reqwest::{Client, Method, Url};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{
    config::Config,
    embedding::{CreateEmbeddingResponse, EmbeddingRequest},
    openai::url_extensions::*,
    tools::{
        custom_tool::{CustomToolCallOutput, CustomToolFormat, CustomToolSignature},
        tool::ToolCaller,
    },
};

mod url_extensions {
    pub const LIST_MODELS: &str = "models";
    pub const CREATE_CHAT: &str = "responses";
    pub const CREATE_EMBEDDING: &str = "embeddings";
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "object")]
struct Model {
    id: String,
    created: Option<usize>,
    owned_by: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "object", rename = "list")]
struct ListModelsResponse {
    data: Vec<Model>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum ResponseErrorCode {
    ServerError,
    RateLimitExceeded,
    InvalidPrompt,
    DataResidencyMismatch,
    BioPolicy,
    VectorStoreTimeout,
    InvalidImage,
    InvalidImageFormat,
    InvalidBase64Image,
    InvalidImageURL,
    ImageTooLarge,
    ImageTooSmall,
    ImageParseError,
    ImageContentPolicyViolation,
    IvalidImageMode,
    ImageFileTooLarge,
    UnsupportedImageMediaType,
    EmptyImageFile,
    FailedToDownloadImage,
    ImageFileNotFound,
    InvalidType,
    Custom,
}

#[derive(Debug, Deserialize, Serialize)]
struct ResponseError {
    code: ResponseErrorCode,
    message: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Instructions {
    Raw(String),
    Parts(Vec<EasyInputMessage>),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseStatus {
    InProgress,
    Completed,
    Incomplete,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchStatus {
    InProgress,
    Searching,
    Completed,
    Incomplete,
    Failed,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum ResponsePhase {
    Commentary,
    FinalAnswer,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase", tag = "type")]
pub enum FunctionCaller {
    Direct {},
    Program { caller_id: String },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case", tag = "type")]
enum ResponseInput {
    InputText { text: String },
    InputImage {},
    InputFile {},
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Output {
    StringOutput(String),
    OutputContentList(Vec<ResponseInput>),
}

impl Output {
    pub fn new_string(string: String) -> Self {
        Self::StringOutput(string)
    }

    pub fn new_list(values: Vec<ResponseInput>) -> Self {
        Self::OutputContentList(values)
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename = "summary_text")]
struct ReasoningSummary {
    text: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename = "reasoning_text")]
struct ReasoningContent {
    text: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ModelOutputItem {
    Message {
        id: String,
        role: String,
        status: ResponseStatus,
        phase: Option<ResponsePhase>,
    },
    Reasoning {
        id: String,
        summary: Vec<ReasoningSummary>,
        content: Vec<ReasoningContent>,
        encrypted_content: Option<String>,
        status: ResponseStatus,
    },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename = "custom_tool_call")]
pub struct CustomToolCall {
    call_id: String,
    input: String,
    name: String,
    id: Option<String>,
    caller: Option<FunctionCaller>,
    namespace: Option<String>,
}

impl CustomToolCall {
    pub fn new(
        call_id: String,
        input: String,
        name: String,
        id: Option<String>,
        caller: Option<FunctionCaller>,
        namespace: Option<String>,
    ) -> Self {
        Self {
            call_id,
            input,
            name,
            id,
            caller,
            namespace,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToolCallItem {
    FileSearchCall {
        id: String,
        queries: Vec<String>,
        status: SearchStatus,
        results: Option<Vec<Value>>,
    },
    FunctionCall {
        arguments: String,
        call_id: String,
        name: String,
        id: Option<String>,
        caller: Option<FunctionCaller>,
        namespace: Option<String>,
        status: ResponseStatus,
    },
    CustomToolCall(CustomToolCall),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename = "function_call_output")]
pub struct FunctionCallOutput {
    id: String,
    output: Output,
    status: ResponseStatus,
    call_id: Option<String>,
    caller: Option<FunctionCaller>,
    created_by: Option<String>,
    name: Option<String>,
    namespace: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum ToolOutputItem {
    FunctionCallOutput(FunctionCallOutput),
    CustomToolCallOutput(CustomToolCallOutput),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum ResponseOutputItem {
    ModelOuput(ModelOutputItem),
    ToolCall(ToolCallItem),
    ToolOutput(ToolOutputItem),
}

#[derive(Debug, Deserialize, Serialize)]
struct CreateResponseResponse {
    id: String,
    created_at: usize,
    error: Option<ResponseError>,
    instructions: Option<Instructions>,
    model: String,
    output: Vec<ResponseOutputItem>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "mode", rename = "explicit")]
struct PromptCacheBreakpoint {}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename = "text")]
struct ChatCompeletionContentPartText {
    text: String,
    prompt_cache_breakpoint: Option<PromptCacheBreakpoint>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
enum ChatCompletionContextPart {
    Full(String),
    Part(Vec<ChatCompeletionContentPartText>),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum InputRole {
    User,
    Assistant,
    System,
}

#[derive(Debug, Deserialize, Serialize)]
struct CallArgs {
    arguments: String,
    name: String,
}

#[derive(Debug, Deserialize, Serialize)]
enum ChatCompletionMessageToolCall {
    Function { id: String, function: CallArgs },
    Custom { id: String, custom: CallArgs },
}

#[derive(Debug, Deserialize, Serialize)]
struct EasyInputMessage {
    content: String,
    role: InputRole,
}

impl EasyInputMessage {
    pub const fn new(content: String, role: InputRole) -> Self {
        Self { content, role }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum ReasoningEffort {
    None,
    Minimal,
    Low,
    Medium,
    High,
    #[serde(rename = "xhigh")]
    ExtraHigh,
    Max,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Verbosity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum GrammarSyntax {
    Lark,
    Regex,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FunctionToolSignature {
    name: String,
    parameters: Option<Value>,
    strict: Option<bool>,
    allowed_callers: Option<HashSet<ToolCaller>>,
    defer_loading: Option<bool>,
    description: Option<String>,
    output_schema: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Namespace {
    description: String,
    name: String,
    tools: Vec<NamespaceTool>,
}

impl Default for Namespace {
    fn default() -> Self {
        Self {
            description: "Default namespace".to_string(),
            name: "Default".to_string(),
            tools: Vec::new(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase", tag = "type")]
pub enum NamespaceTool {
    Function(FunctionToolSignature),
    Custom(CustomToolSignature),
}

impl TryFrom<ChatCompletionTool> for NamespaceTool {
    type Error = ChatCompletionTool;

    fn try_from(value: ChatCompletionTool) -> Result<Self, Self::Error> {
        match value {
            ChatCompletionTool::Function(function_tool_signature) => {
                Ok(NamespaceTool::Function(function_tool_signature))
            }
            ChatCompletionTool::Custom(custom_tool_signature) => {
                Ok(NamespaceTool::Custom(custom_tool_signature))
            }
            _ => Err(value),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase", tag = "type")]
pub enum ChatCompletionTool {
    Function(FunctionToolSignature),
    Custom(CustomToolSignature),
    Namespace(Namespace),
}

impl ChatCompletionTool {
    pub const fn new_function(
        name: String,
        parameters: Option<Value>,
        strict: Option<bool>,
        allowed_callers: Option<HashSet<ToolCaller>>,
        defer_loading: Option<bool>,
        description: Option<String>,
        output_schema: Option<Value>,
    ) -> Self {
        Self::Function(FunctionToolSignature {
            name,
            parameters,
            strict,
            allowed_callers,
            defer_loading,
            description,
            output_schema,
        })
    }

    pub const fn new_custom(signature: CustomToolSignature) -> Self {
        Self::Custom(signature)
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct Reasoning {
    effort: Option<ReasoningEffort>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum ToolChoice {
    None,
    Auto,
    Required,
}

impl Reasoning {
    pub const fn new(effort: Option<ReasoningEffort>) -> Self {
        Self { effort }
    }
}

#[derive(Debug, Serialize)]
struct CreateResponseRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation: Option<String>,
    input: Vec<EasyInputMessage>,
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning: Option<Reasoning>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verbosity: Option<Verbosity>,
    tools: Vec<ChatCompletionTool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_choice: Option<ToolChoice>,
    store: bool,
}

impl CreateResponseRequest {
    pub fn new_empty(model: String, input: Vec<EasyInputMessage>) -> Self {
        Self {
            conversation: None,
            input,
            model,
            frequency_penalty: None,
            reasoning: Some(Reasoning::new(Some(ReasoningEffort::None))),
            verbosity: None,
            tools: vec![ChatCompletionTool::Namespace(Namespace::default())],
            tool_choice: Some(ToolChoice::Auto),
            store: false,
        }
    }

    pub fn add_tool(&mut self, tool: ChatCompletionTool) {
        self.tools.push(tool);
    }
}

struct OpenAIClient {
    base_url: Url,
    embedding_base_url: Url,
    token: Option<String>,
    embedding_token: Option<String>,
    client: Client,
}

#[derive(Debug)]
enum OpenAICallError {
    CallError(reqwest::Error),
    UnreadableText(reqwest::Error),
    FormatError(serde_json::Error),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Usage {
    prompt_tokens: usize,
    total_tokens: usize,
}

impl OpenAIClient {
    pub fn from_config(config: Config) -> Self {
        Self {
            base_url: config.api_base_url,
            embedding_base_url: config.embedding_api_base_url,
            token: config.api_key,
            embedding_token: config.embedding_api_key,
            client: Client::new(),
        }
    }

    async fn make_call<T: DeserializeOwned>(
        &self,
        method: Method,
        url_extension: &'static str,
        body: Option<String>,
        is_embedding: bool,
    ) -> Result<T, OpenAICallError> {
        let base_url = if !is_embedding {
            &self.base_url
        } else {
            &self.embedding_base_url
        };
        let token = if !is_embedding {
            &self.token
        } else {
            &self.embedding_token
        };
        let mut request = self.client.request(
            method,
            base_url
                .join(url_extension)
                .expect("Constant URL join should succeed."),
        );
        if let Some(token) = token {
            request = request.bearer_auth(token);
        }

        if let Some(body) = body {
            println!("{}", body);
            request = request
                .body(body)
                .header("Content-Type", "application/json");
        }

        let result = request.send().await.map_err(OpenAICallError::CallError)?;
        let response_text = result
            .text()
            .await
            .map_err(OpenAICallError::UnreadableText)?;
        println!("Response text:\n{}", response_text);
        let mut log = File::create("log.html").unwrap();
        log.write_all(response_text.as_bytes()).unwrap();
        serde_json::from_str(&response_text).map_err(OpenAICallError::FormatError)
    }

    pub async fn list_models(&self) -> Result<ListModelsResponse, OpenAICallError> {
        self.make_call(Method::GET, LIST_MODELS, None, false).await
    }

    pub async fn create_response(
        &self,
        request: CreateResponseRequest,
    ) -> Result<CreateResponseResponse, OpenAICallError> {
        self.make_call(
            Method::POST,
            CREATE_CHAT,
            Some(serde_json::to_string(&request).unwrap()),
            false,
        )
        .await
    }

    pub async fn create_embedding(
        &self,
        request: EmbeddingRequest,
    ) -> Result<CreateEmbeddingResponse, OpenAICallError> {
        self.make_call(
            Method::POST,
            CREATE_EMBEDDING,
            Some(serde_json::to_string(&request).unwrap()),
            true,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        config::Config,
        tools::custom_tool::{CustomTool, PingTool},
    };

    use super::*;

    #[tokio::test]
    async fn test_get_models() {
        let config = Config::default();
        let client = OpenAIClient::from_config(config);
        client
            .list_models()
            .await
            .expect("Should be able to fetch model list.");
    }

    #[tokio::test]
    async fn test_create_chat() {
        let config = Config::default();
        let client = OpenAIClient::from_config(config);
        client
            .create_response(CreateResponseRequest::new_empty(
                "unsloth/Qwen3.8-27B-GGUF".to_string(),
                vec![
                    EasyInputMessage::new(
                        "Answer impersonally and minimally.".to_string(),
                        InputRole::System,
                    ),
                    EasyInputMessage::new("Hello World!".to_string(), InputRole::User),
                ],
            ))
            .await
            .expect("Should be able to start chat.");
    }

    #[tokio::test]
    async fn test_tool_call() {
        let config = Config::default();
        let client = OpenAIClient::from_config(config);
        let mut request = CreateResponseRequest::new_empty(
            "unsloth/Qwen3.8-27B-GGUF".to_string(),
            vec![
                EasyInputMessage::new(
                    "Answer impersonally and minimally.50236".to_string(),
                    InputRole::System,
                ),
                EasyInputMessage::new("Call the ping tool.".to_string(), InputRole::User),
            ],
        );
        // request.add_tool(ChatCompletionTool::Custom(PingTool::SIGNATURE.into()));
        request.add_tool(ChatCompletionTool::Function(FunctionToolSignature {
            name: "Ping".to_string(),
            parameters: None,
            strict: None,
            allowed_callers: None,
            defer_loading: None,
            description: Some("Responds with 'pong'.".to_string()),
            output_schema: None,
        }));
        client
            .create_response(request)
            .await
            .expect("Should be able to start chat.");
    }

    #[tokio::test]
    async fn test_create_embedding() {
        let config = Config::default();
        let client = OpenAIClient::from_config(config);
        let request = EmbeddingRequest::new(
            "Hello World!".to_string(),
            "bge-m3".to_string(),
            None,
            None,
            None,
        );
        client
            .create_embedding(request)
            .await
            .expect("Embedding should suceed.");
    }
}
