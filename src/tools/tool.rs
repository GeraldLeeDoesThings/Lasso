use std::matches;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, PartialEq, Eq, Hash, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum ToolCaller {
    Direct,
    Programmatic,
}

#[derive(Debug, Clone, Copy, Hash)]
pub enum ToolCallerTotal {
    None,
    Direct,
    Programmatic,
    Both,
}

impl ToolCallerTotal {
    pub const fn to_list(&self) -> [Option<ToolCaller>; 2] {
        match self {
            ToolCallerTotal::None => [const { None }; 2],
            ToolCallerTotal::Direct => [Some(ToolCaller::Direct), None],
            ToolCallerTotal::Programmatic => [Some(ToolCaller::Programmatic), None],
            ToolCallerTotal::Both => [Some(ToolCaller::Direct), Some(ToolCaller::Programmatic)],
        }
    }

    pub const fn caller_is_allowed(&self, caller: ToolCaller) -> bool {
        match self {
            ToolCallerTotal::None => false,
            ToolCallerTotal::Direct => matches!(caller, ToolCaller::Direct),
            ToolCallerTotal::Programmatic => matches!(caller, ToolCaller::Programmatic),
            ToolCallerTotal::Both => true,
        }
    }
}
