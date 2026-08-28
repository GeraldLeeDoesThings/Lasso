use serde::{Deserialize, Serialize};

use crate::openai::Usage;

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum EmbeddingFormat {
    Float,
    Base64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmbeddingRequest {
    input: String,
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    dimensions: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    encoding_format: Option<EmbeddingFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    user: Option<String>,
}

impl EmbeddingRequest {
    pub const fn new(
        input: String,
        model: String,
        dimensions: Option<usize>,
        encoding_format: Option<EmbeddingFormat>,
        user: Option<String>,
    ) -> Self {
        Self {
            input,
            model,
            dimensions,
            encoding_format,
            user,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "object", rename = "embedding")]
pub struct Embedding {
    embedding: Vec<f64>,
    index: usize,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "object", rename = "list")]
pub struct CreateEmbeddingResponse {
    data: Vec<Embedding>,
    model: String,
    usage: Usage,
}
