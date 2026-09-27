use std::collections::HashSet;

use serde::{Deserialize, Serialize, ser::SerializeStruct};
use serde_json::Value;

use crate::{
    openai::{FunctionCaller, Output, ResponseStatus, ToolOutputItem},
    tools::{
        tool::{ToolCaller, ToolCallerTotal},
        traits::{Signature, ToolOutput},
    },
};

#[derive(Debug, Clone)]
pub struct FunctionToolSignature {
    name: &'static str,
    parameters: Option<Value>,
    strict: Option<bool>,
    allowed_callers: Option<ToolCallerTotal>,
    defer_loading: Option<bool>,
    description: Option<String>,
    output_schema: Option<Value>,
}

impl Serialize for FunctionToolSignature {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("FunctionToolSignature", 7)?;
        state.serialize_field("name", self.name)?;
        match &self.parameters {
            Some(parameters) => state.serialize_field("parameters", parameters)?,
            None => state.skip_field("parameters")?,
        }
        match self.strict {
            Some(strict) => state.serialize_field("strict", &strict)?,
            None => state.skip_field("strict")?,
        }
        match self.allowed_callers {
            Some(allowed_callers) => {
                state.serialize_field("allowed_callers", &allowed_callers.to_list())?
            }
            None => state.skip_field("allowed_callers")?,
        }
        match &self.defer_loading {
            Some(defer_loading) => state.serialize_field("defer_loading", defer_loading)?,
            None => state.skip_field("defer_loading")?,
        }
        match &self.description {
            Some(description) => state.serialize_field("description", description)?,
            None => state.skip_field("description")?,
        }
        match &self.output_schema {
            Some(format) => state.serialize_field("format", format)?,
            None => state.skip_field("format")?,
        }
        state.end()
    }
}

impl Signature for FunctionToolSignature {
    type CallType = FunctionCall;

    fn call_matches(&self, call: &Self::CallType) -> bool {
        if call.name != self.name {
            return false;
        }
        // Skip parameter check for now
        if !self.allowed_callers.is_none_or(|allowed| {
            call.caller
                .as_ref()
                .is_none_or(|caller| allowed.caller_is_allowed(caller.into()))
        }) {
            return false;
        }
        true
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FunctionCall {
    arguments: String,
    call_id: String,
    name: String,
    id: Option<String>,
    caller: Option<FunctionCaller>,
    namespace: Option<String>,
    status: ResponseStatus,
}

impl FunctionCall {
    pub const fn new(
        arguments: String,
        call_id: String,
        name: String,
        id: Option<String>,
        caller: Option<FunctionCaller>,
        namespace: Option<String>,
        status: ResponseStatus,
    ) -> Self {
        Self {
            arguments,
            call_id,
            name,
            id,
            caller,
            namespace,
            status,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(tag = "type", rename = "function_call_output")]
pub struct FunctionCallOutput {
    output: Output,
    id: Option<String>,
    call_id: Option<String>,
    caller: Option<FunctionCaller>,
    name: Option<String>,
    namespace: Option<String>,
    status: ResponseStatus,
}

impl Into<ToolOutputItem> for FunctionCallOutput {
    fn into(self) -> ToolOutputItem {
        ToolOutputItem::FunctionCallOutput(self)
    }
}

impl ToolOutput for FunctionCallOutput {
    type CallType = FunctionCall;

    fn from_output_call_pair(output: Output, call: FunctionCall) -> Self {
        Self {
            output,
            id: None,
            call_id: Some(call.call_id),
            caller: call.caller,
            name: Some(call.name),
            namespace: call.namespace,
            status: ResponseStatus::Completed,
        }
    }
}

pub trait FunctionTool {
    fn get_signature(&self) -> FunctionToolSignature;

    fn call(&mut self, input: &FunctionCall) -> Output;
}

pub struct PingTool {}

impl FunctionTool for PingTool {
    fn get_signature(&self) -> FunctionToolSignature {
        FunctionToolSignature {
            name: "Ping",
            parameters: None,
            strict: None,
            allowed_callers: None,
            defer_loading: None,
            description: Some("Responds with 'pong'.".to_string()),
            output_schema: None,
        }
    }

    fn call(&mut self, _input: &FunctionCall) -> Output {
        Output::new_string("pong".to_string())
    }
}

impl PingTool {
    pub const fn new() -> Self {
        Self {}
    }
}
