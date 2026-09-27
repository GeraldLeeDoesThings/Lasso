use crate::openai::Output;

pub trait Signature {
    type CallType;

    fn call_matches(&self, call: &Self::CallType) -> bool;
}

pub trait ToolOutput {
    type CallType;

    fn from_output_call_pair(output: Output, call: Self::CallType) -> Self;
}
