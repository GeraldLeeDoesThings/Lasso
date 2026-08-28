use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
    openai::{CustomToolCall, FunctionCaller, GrammarSyntax, Output, ResponseStatus},
    tools::tool::{ToolCaller, ToolCallerTotal},
};

#[derive(Debug, Deserialize, Serialize)]
pub struct CustomToolSignature {
    name: String,
    allowed_callers: Option<HashSet<ToolCaller>>,
    defer_loading: Option<bool>,
    description: Option<String>,
    format: Option<CustomToolFormat>,
}

impl CustomToolSignature {
    pub fn new(
        name: String,
        allowed_callers: Option<HashSet<ToolCaller>>,
        defer_loading: Option<bool>,
        description: Option<String>,
        format: Option<CustomToolFormat>,
    ) -> Self {
        Self {
            name,
            allowed_callers,
            defer_loading,
            description,
            format,
        }
    }
}

pub struct ConstantCustomToolSignature {
    name: &'static str,
    allowed_callers: Option<ToolCallerTotal>,
    defer_loading: Option<bool>,
    description: Option<&'static str>,
    format: Option<ConstantCustomToolFormat>,
}

impl ConstantCustomToolSignature {
    pub const fn new(
        name: &'static str,
        allowed_callers: Option<ToolCallerTotal>,
        defer_loading: Option<bool>,
        description: Option<&'static str>,
        format: Option<ConstantCustomToolFormat>,
    ) -> Self {
        Self {
            name,
            allowed_callers,
            defer_loading,
            description,
            format,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase", tag = "type")]
pub enum CustomToolFormat {
    Text,
    Grammar {
        definition: String,
        syntax: GrammarSyntax,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum ConstantCustomToolFormat {
    Text,
    Grammar {
        definition: &'static str,
        syntax: GrammarSyntax,
    },
}

impl Into<CustomToolSignature> for ConstantCustomToolSignature {
    fn into(self) -> CustomToolSignature {
        CustomToolSignature {
            name: self.name.to_string(),
            allowed_callers: self.allowed_callers.map(|caller_enum| {
                HashSet::from_iter(caller_enum.to_list().into_iter().filter_map(|v| v))
            }),
            defer_loading: self.defer_loading,
            description: self.description.map(|description| description.to_string()),
            format: self.format.map(|format| format.into()),
        }
    }
}

impl Into<CustomToolFormat> for ConstantCustomToolFormat {
    fn into(self) -> CustomToolFormat {
        match self {
            ConstantCustomToolFormat::Text => CustomToolFormat::Text,
            ConstantCustomToolFormat::Grammar { definition, syntax } => CustomToolFormat::Grammar {
                definition: definition.to_string(),
                syntax,
            },
        }
    }
}

pub trait CustomTool {
    const SIGNATURE: ConstantCustomToolSignature;

    fn call(&mut self, input: CustomToolCall) -> Output;
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename = "function_call_output")]
pub struct CustomToolCallOutput {
    id: String,
    call_id: String,
    output: Output,
    status: ResponseStatus,
    caller: Option<FunctionCaller>,
    created_by: Option<String>,
}

pub struct PingTool {}

impl CustomTool for PingTool {
    const SIGNATURE: ConstantCustomToolSignature = ConstantCustomToolSignature::new(
        "Ping Tool",
        None,
        None,
        Some("Unconditionally responds with 'pong'."),
        None,
    );

    fn call(&mut self, _input: CustomToolCall) -> Output {
        Output::new_string("pong".to_string())
    }
}

impl PingTool {
    pub const fn new() -> Self {
        Self {}
    }
}
