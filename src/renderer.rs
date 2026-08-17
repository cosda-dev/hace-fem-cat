// CAT Renderer - renders CAT to multiple output formats

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use super::{Cat, RendererHints};

/// Render CAT to different output formats
pub struct CatRenderer;

impl CatRenderer {
    /// Render to CLI command
    pub fn render_cli(cat: &Cat) -> String {
        format!("{} {}", cat.execution.cli, "PLACEHOLDER_ARGS")
    }

    /// Render to AVS approval card
    pub fn render_avs(cat: &Cat) -> String {
        let _ = cat;
        String::from("AVS_CARD_TEMPLATE")
    }

    /// Render to Chat action card
    pub fn render_chat(cat: &Cat) -> String {
        format!("💬 {}: {}", cat.presentation.title, cat.presentation.description)
    }

    /// Check which renderers are supported
    pub fn supported_renderers(cat: &Cat) -> Vec<&'static str> {
        let mut renderers = Vec::new();
        let hints = &cat.renderer;
        if hints.cli { renderers.push("CLI"); }
        if hints.html { renderers.push("HTML"); }
        if hints.avs { renderers.push("AVS"); }
        if hints.chat { renderers.push("Chat"); }
        if hints.cri { renderers.push("CRI"); }
        renderers
    }
}