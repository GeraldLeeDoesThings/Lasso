use std::{collections::HashSet, todo, unimplemented};

use serde::{Deserialize, Serialize, ser::SerializeStruct};

use crate::{
    openai::{FunctionCaller, GrammarSyntax, Output, ResponseStatus, ToolOutputItem},
    tools::{
        tool::{ToolCaller, ToolCallerTotal},
        traits::{Signature, ToolOutput},
    },
};

#[derive(Debug, Clone, Copy, Hash)]
pub struct CustomToolSignature {
    name: &'static str,
    allowed_callers: Option<ToolCallerTotal>,
    defer_loading: Option<bool>,
    description: Option<&'static str>,
    format: Option<CustomToolFormat>,
}

impl Serialize for CustomToolSignature {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("CustomToolSignature", 5)?;
        state.serialize_field("name", self.name)?;
        match self.allowed_callers {
            Some(allowed_callers) => {
                state.serialize_field("allowed_callers", &allowed_callers.to_list())?
            }
            None => state.skip_field("allowed_callers")?,
        }
        match self.defer_loading {
            Some(defer_loading) => state.serialize_field("defer_loading", &defer_loading)?,
            None => state.skip_field("defer_loading")?,
        }
        match self.description {
            Some(description) => state.serialize_field("description", description)?,
            None => state.skip_field("description")?,
        }
        match self.format {
            Some(format) => state.serialize_field("format", &format)?,
            None => state.skip_field("format")?,
        }
        state.end()
    }
}

impl CustomToolSignature {
    pub const fn new(
        name: &'static str,
        allowed_callers: Option<ToolCallerTotal>,
        defer_loading: Option<bool>,
        description: Option<&'static str>,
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

impl Signature for CustomToolSignature {
    type CallType = CustomToolCall;

    fn call_matches(&self, call: &CustomToolCall) -> bool {
        if call.name != self.name {
            return false;
        }
        if !self.allowed_callers.is_none_or(|allowed| {
            call.caller
                .as_ref()
                .is_none_or(|caller| allowed.caller_is_allowed(caller.into()))
        }) {
            return false;
        }
        if !self
            .format
            .is_none_or(|format| format.matches_input(&call.input))
        {
            return false;
        }
        true
    }
}

#[derive(Debug, Clone, Copy, Hash, Serialize)]
pub enum CustomToolFormat {
    Text,
    Grammar {
        definition: &'static str,
        syntax: GrammarSyntax,
    },
}

impl CustomToolFormat {
    pub fn matches_input(&self, _input: &String) -> bool {
        match self {
            CustomToolFormat::Text => true,
            CustomToolFormat::Grammar {
                definition: _,
                syntax: _,
            } => unimplemented!(),
        }
    }
}

pub trait CustomTool {
    fn get_signature(&self) -> CustomToolSignature;

    fn call(&mut self, input: &CustomToolCall) -> Output;
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(tag = "type", rename = "custom_tool_call_output")]
pub struct CustomToolCallOutput {
    call_id: String,
    output: Output,
    id: Option<String>,
    caller: Option<FunctionCaller>,
}

impl Into<ToolOutputItem> for CustomToolCallOutput {
    fn into(self) -> ToolOutputItem {
        ToolOutputItem::CustomToolCallOutput(self)
    }
}

impl ToolOutput for CustomToolCallOutput {
    type CallType = CustomToolCall;

    fn from_output_call_pair(output: Output, call: CustomToolCall) -> Self {
        Self {
            call_id: call.call_id,
            output,
            id: None,
            caller: call.caller,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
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
    pub const fn new(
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
