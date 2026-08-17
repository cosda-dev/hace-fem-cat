// CAT v1.0.0 - Contract Action Template
// AIL format: Markdown Context + YAML Contract
// CAT ⊂ SIO - Structured Info Object for action execution

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod parser;
pub mod manifest;
pub mod renderer;

use alloc::string::String;
use alloc::vec::Vec;

/// CAT Header - Action metadata
#[derive(Debug, Clone)]
pub struct CatHeader {
    pub id: String,
    pub intent: CatIntent,
    pub status: CatStatus,
    pub locale: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatIntent {
    Execute,
    Query,
    Inspect,
    Verify,
    Replay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatStatus {
    Active,
    Draft,
    Deprecated,
}

/// Contract Action Template
#[derive(Debug, Clone)]
pub struct Cat {
    pub header: CatHeader,
    pub namespace: String,
    pub command: String,
    pub presentation: Presentation,
    pub input: InputSpec,
    pub output: OutputSpec,
    pub authority: AuthorityLevel,
    pub execution: ExecutionSpec,
    pub renderer: RendererHints,
}

/// Presentation layer (human readable)
#[derive(Debug, Clone)]
pub struct Presentation {
    pub title: String,
    pub description: String,
}

/// Input specification
#[derive(Debug, Clone, Default)]
pub struct InputSpec {
    pub model_path: Option<FieldSpec>,
    pub prompt: Option<FieldSpec>,
    pub path: Option<FieldSpec>,
}

/// Field specification
#[derive(Debug, Clone)]
pub struct FieldSpec {
    pub field_type: String,
    pub required: bool,
}

/// Output specification
#[derive(Debug, Clone, Default)]
pub struct OutputSpec {
    pub result: Option<FieldSpec>,
    pub report: Option<FieldSpec>,
}

/// Authority level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AuthorityLevel {
    #[default]
    Public,
    Trusted,
    Enforce,
}

/// Execution specification
#[derive(Debug, Clone, Default)]
pub struct ExecutionSpec {
    pub cli: String,
    pub transport: TransportSpec,
}

/// Transport specification
#[derive(Debug, Clone, Default)]
pub struct TransportSpec {
    pub serialize: bool,
    pub compress: bool,
    pub encrypt: bool,
    pub split: bool,
}

/// Renderer hints - supported output formats
#[derive(Debug, Clone, Default)]
pub struct RendererHints {
    pub cli: bool,
    pub html: bool,
    pub avs: bool,
    pub chat: bool,
    pub cri: bool,
}

impl Cat {
    /// Get full command path (namespace.command)
    pub fn command_path(&self) -> String {
        format!("{}.{}", self.namespace, self.command)
    }
}