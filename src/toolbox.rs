use std::{fmt::Debug, todo, unimplemented};

use crate::{
    openai::{ChatCompletionTool, ToolCallItem, ToolOutputItem},
    tools::{
        custom_tool::{CustomTool, CustomToolCall, CustomToolCallOutput},
        function_tool::{FunctionCall, FunctionCallOutput, FunctionTool},
        traits::{Signature, ToolOutput},
    },
};

pub struct Toolbox {
    custom_tools: Vec<Box<dyn CustomTool + Send>>,
    function_tools: Vec<Box<dyn FunctionTool + Send>>,
}

impl Toolbox {
    pub fn new() -> Self {
        Self {
            custom_tools: Vec::new(),
            function_tools: Vec::new(),
        }
    }

    pub fn add_custom_tool<T: CustomTool + Send + 'static>(&mut self, tool: T) {
        self.custom_tools.push(Box::new(tool));
    }

    pub fn add_function_tool<T: FunctionTool + Send + 'static>(&mut self, tool: T) {
        self.function_tools.push(Box::new(tool));
    }

    pub fn process_custom_tool_call(
        &mut self,
        call: &CustomToolCall,
    ) -> Option<CustomToolCallOutput> {
        for custom_tool in &mut self.custom_tools {
            if custom_tool.get_signature().call_matches(call) {
                return Some(CustomToolCallOutput::from_output_call_pair(
                    custom_tool.call(call),
                    call.clone(),
                ));
            }
        }
        None
    }

    pub fn process_function_tool_call(
        &mut self,
        call: &FunctionCall,
    ) -> Option<FunctionCallOutput> {
        for function in &mut self.function_tools {
            if function.get_signature().call_matches(call) {
                return Some(FunctionCallOutput::from_output_call_pair(
                    function.call(call),
                    call.clone(),
                ));
            }
        }
        None
    }

    pub fn make_calls<'a>(
        &mut self,
        calls: impl Iterator<Item = &'a ToolCallItem>,
    ) -> impl Iterator<Item = ToolOutputItem> {
        calls.filter_map(|call| match call {
            ToolCallItem::CustomToolCall(custom_tool_call) => self
                .process_custom_tool_call(custom_tool_call)
                .map(|output| output.into()),
            ToolCallItem::FunctionCall(function_call) => self
                .process_function_tool_call(function_call)
                .map(|output| output.into()),
            _ => None,
        })
    }

    pub fn iter_tools(&self) -> impl Iterator<Item = ChatCompletionTool> {
        self.custom_tools
            .iter()
            .map(|custom_tool| ChatCompletionTool::Custom(custom_tool.get_signature()))
            .chain(
                self.function_tools.iter().map(|function_tool| {
                    ChatCompletionTool::Function(function_tool.get_signature())
                }),
            )
    }
}
