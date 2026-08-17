// AIL Parser - Parses Contract Action Template from AIL format
// AIL = Markdown Context + YAML Contract (frontmatter)

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use super::{Cat, CatHeader, CatIntent, CatStatus, Presentation, InputSpec, OutputSpec, 
            AuthorityLevel, ExecutionSpec, TransportSpec, RendererHints, FieldSpec};

/// Parse AIL file to CAT
pub struct AilParser;

impl AilParser {
    pub fn parse(text: &str) -> Result<Cat, &'static str> {
        // Split YAML frontmatter from markdown
        let (yaml_section, _markdown) = Self::split_frontmatter(text);
        
        // Parse header
        let header = Self::parse_header(&yaml_section)?;
        
        // Parse cat data
        let (namespace, command, presentation, input, output, authority, execution) = 
            Self::parse_sections(&yaml_section)?;
        
        Ok(Cat {
            header,
            namespace,
            command,
            presentation,
            input,
            output,
            authority,
            execution,
            renderer: Self::default_renderer(),
        })
    }
    
    fn split_frontmatter(text: &str) -> (&str, &str) {
        if text.starts_with("---") {
            if let Some(end_pos) = text.find("\n---") {
                let yaml_end = end_pos + 4;
                (&text[3..end_pos], &text[yaml_end..])
            } else {
                ("", text)
            }
        } else {
            ("", text)
        }
    }
    
    fn parse_header(yaml: &str) -> Result<CatHeader, &'static str> {
        let mut id = String::new();
        let mut intent = CatIntent::Execute;
        let mut status = CatStatus::Active;
        
        for line in yaml.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("id:") {
                id = trimmed.trim_start_matches("id:").trim().to_string();
            }
            if trimmed.starts_with("intent:") {
                let val = trimmed.split(':').nth(1).unwrap_or("").trim();
                intent = match val {
                    "EXECUTE_ACTION" => CatIntent::Execute,
                    "QUERY" => CatIntent::Query,
                    "INSPECT" => CatIntent::Inspect,
                    "VERIFY" => CatIntent::Verify,
                    "REPLAY" => CatIntent::Replay,
                    _ => CatIntent::Execute,
                };
            }
            if trimmed.starts_with("status:") {
                let val = trimmed.split(':').nth(1).unwrap_or("").trim();
                status = match val {
                    "ACTIVE" => CatStatus::Active,
                    "DRAFT" => CatStatus::Draft,
                    "DEPRECATED" => CatStatus::Deprecated,
                    _ => CatStatus::Active,
                };
            }
        }
        
        Ok(CatHeader { id, intent, status, locale: None })
    }
    
    fn parse_sections(yaml: &str) -> Result<(String, String, Presentation, InputSpec, OutputSpec, AuthorityLevel, ExecutionSpec), &'static str> {
        let mut namespace = String::new();
        let mut command = String::new();
        let mut cli_cmd = String::new();
        
        for line in yaml.lines() {
            if line.contains("namespace:") {
                namespace = line.split(':').nth(1).unwrap_or("").trim().to_string();
            }
            if line.contains("command:") && !line.contains("brain") {
                command = line.split(':').nth(1).unwrap_or("").trim().to_string();
            }
            if line.contains("cli:") {
                cli_cmd = line.split(':').nth(1).unwrap_or("").trim().trim_matches('"').to_string();
            }
        }
        
        Ok((
            namespace,
            command,
            Presentation {
                title: String::new(),
                description: String::new(),
            },
            InputSpec::default(),
            OutputSpec::default(),
            AuthorityLevel::Public,
            ExecutionSpec {
                cli: cli_cmd,
                transport: TransportSpec::default(),
            },
        ))
    }
    
    fn default_renderer() -> RendererHints {
        RendererHints {
            cli: true,
            html: true,
            avs: true,
            chat: true,
            cri: false,
        }
    }
}