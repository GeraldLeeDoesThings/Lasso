use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, PartialEq, Eq, Hash, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum ToolCaller {
    Direct,
    Programmatic,
}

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
}
