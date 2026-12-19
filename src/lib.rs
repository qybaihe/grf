//! `grf` — deterministic, zero-GPU, pure-Rust Mermaid flowchart layout,
//! rendering (SVG + PNG), and geometry linting engine.
//!
//! All layout, text measurement, and rendering operations use embedded or
//! explicitly supplied font bytes, producing identical output on native and
//! `wasm32-unknown-unknown` targets.

pub mod ast;
pub mod autofix;
pub mod font;
pub mod geom;
pub mod layout;
pub mod lint;
pub mod parser;
pub mod render;
pub mod scene;
pub mod semantics;
pub mod shape;
mod sorted_map;

pub use ast::{ArrowHead, Diagram, Direction, Edge, EdgeLine, Node, NodeShape, StyleProps, Subgraph};
pub use crate::autofix::{autofix, AppliedFix, AutofixResult};
pub use font::FontSet;
pub use geom::{Point, Rect, Size};
pub use layout::LayoutResult;
pub use lint::report::{FixHint, LintIssue, LintReport, LintSummary, Severity};
pub use parser::{parse, ParseError};
pub use render::png::RenderError;
pub use scene::{Scene, Theme};

/// Parses Mermaid flowchart source into a [`Diagram`] AST.
pub use crate::parser::parse as parse_flowchart;

/// Computes a deterministic Sugiyama layout using the embedded font set.
pub fn layout(diagram: &Diagram) -> LayoutResult {
    layout::layout(diagram, &FontSet::embedded())
}

/// Computes a deterministic Sugiyama layout using a custom [`FontSet`].
pub fn layout_with_fonts(diagram: &Diagram, fonts: &FontSet) -> LayoutResult {
    layout::layout(diagram, fonts)
}

/// Runs all deterministic geometry lint rules on a laid-out diagram.
pub fn lint(diagram: &Diagram, layout: &LayoutResult) -> LintReport {
    lint::lint(diagram, layout)
}

/// Builds the shared vector [`Scene`] consumed by both SVG and PNG renderers.
pub fn build_scene(diagram: &Diagram, layout: &LayoutResult) -> Scene {
    render::build_scene(diagram, layout)
}

/// Renders a laid-out diagram to a standalone SVG document.
pub fn render_svg(diagram: &Diagram, layout: &LayoutResult) -> String {
    render::svg::render_svg(&render::build_scene(diagram, layout))
}

/// Renders a laid-out diagram to PNG bytes from the shared [`Scene`] using
/// the embedded font set.
pub fn render_png(diagram: &Diagram, layout: &LayoutResult, scale: f64) -> Result<Vec<u8>, RenderError> {
    render::png::render_png(&render::build_scene(diagram, layout), &FontSet::embedded(), scale)
}

/// Renders a laid-out diagram to PNG bytes using a custom [`FontSet`].
pub fn render_png_with_fonts(
    diagram: &Diagram,
    layout: &LayoutResult,
    fonts: &FontSet,
    scale: f64,
) -> Result<Vec<u8>, RenderError> {
    render::png::render_png(&render::build_scene(diagram, layout), fonts, scale)
}

/// Stateful convenience wrapper bundling a [`FontSet`] and [`Theme`].
#[derive(Clone, Default)]
pub struct Engine {
    fonts: FontSet,
    theme: Theme,
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_fonts(fonts: FontSet) -> Self {
        Self {
            fonts,
            theme: Theme::default(),
        }
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    pub fn fonts(&self) -> &FontSet {
        &self.fonts
    }

    pub fn parse(&self, input: &str) -> Result<Diagram, ParseError> {
        parse(input)
    }

    pub fn layout(&self, diagram: &Diagram) -> LayoutResult {
        layout::layout(diagram, &self.fonts)
    }

    pub fn lint(&self, diagram: &Diagram, layout: &LayoutResult) -> LintReport {
        lint::lint(diagram, layout)
    }

    pub fn scene(&self, diagram: &Diagram, layout: &LayoutResult) -> Scene {
        render::build_scene_with_theme(diagram, layout, &self.theme)
    }

    pub fn render_svg(&self, diagram: &Diagram, layout: &LayoutResult) -> String {
        render::svg::render_svg(&self.scene(diagram, layout))
    }

    pub fn render_png(&self, diagram: &Diagram, layout: &LayoutResult, scale: f64) -> Result<Vec<u8>, RenderError> {
        render::png::render_png(&self.scene(diagram, layout), &self.fonts, scale)
    }

    pub fn analyze(&self, input: &str) -> Result<(Diagram, LayoutResult, LintReport), ParseError> {
        let diagram = self.parse(input)?;
        let layout = self.layout(&diagram);
        let report = self.lint(&diagram, &layout);
        Ok((diagram, layout, report))
    }
}
