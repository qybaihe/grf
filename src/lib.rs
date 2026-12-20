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
pub mod theme;

pub use crate::autofix::{autofix, AppliedFix, AutofixResult};
pub use ast::{
    ArrowHead, Diagram, Direction, Edge, EdgeLine, Node, NodeShape, StyleProps, Subgraph,
};
pub use font::FontSet;
pub use geom::{Point, Rect, Size};
pub use layout::LayoutResult;
pub use lint::report::{FixHint, LintIssue, LintReport, LintSummary, Severity};
pub use parser::{parse, ParseError};
pub use render::png::RenderError;
pub use scene::Scene;
pub use theme::{Theme, ThemeStyle};

/// Parses Mermaid flowchart source into a [`Diagram`] AST.
pub use crate::parser::parse as parse_flowchart;

fn themed_layout(diagram: &Diagram, fonts: &FontSet, theme: &Theme) -> LayoutResult {
    let themed_fonts = if (fonts.line_height_ratio() - theme.line_height).abs() > 1e-6 {
        fonts.clone().with_line_height(theme.line_height)
    } else {
        fonts.clone()
    };
    let tv_has_padding = diagram
        .config
        .theme_variables
        .iter()
        .any(|(k, _)| k == "padding" || k == "nodePadding");
    let need_pad = tv_has_padding || (diagram.config.padding - 12.0).abs() < 1e-6;
    let font_size = if (diagram.config.font_size - 16.0).abs() < 1e-6 {
        theme.font_size
    } else {
        diagram.config.font_size
    };
    let padding = if need_pad {
        theme.padding
    } else {
        diagram.config.padding
    };
    if (font_size - diagram.config.font_size).abs() > 1e-6
        || (padding - diagram.config.padding).abs() > 1e-6
        || diagram.config.cluster_header_left != theme.cluster_header_left
    {
        let mut d = diagram.clone();
        d.config.font_size = font_size;
        d.config.padding = padding;
        d.config.cluster_header_left = theme.cluster_header_left;
        layout::layout(&d, &themed_fonts)
    } else {
        layout::layout(diagram, &themed_fonts)
    }
}

/// Computes a deterministic Sugiyama layout using the embedded font set.
pub fn layout(diagram: &Diagram) -> LayoutResult {
    layout_with_fonts(diagram, &FontSet::embedded())
}

/// Computes a deterministic Sugiyama layout using a custom [`FontSet`].
pub fn layout_with_fonts(diagram: &Diagram, fonts: &FontSet) -> LayoutResult {
    let theme = theme::resolve_theme(
        diagram.config.theme.as_deref(),
        &diagram.config.theme_variables,
        None,
    );
    themed_layout(diagram, fonts, &theme)
}

/// Computes a deterministic Sugiyama layout using an explicit [`Theme`] and [`FontSet`].
pub fn layout_with_theme(diagram: &Diagram, fonts: &FontSet, theme: &Theme) -> LayoutResult {
    let resolved = theme::resolve_theme(
        diagram.config.theme.as_deref(),
        &diagram.config.theme_variables,
        Some(theme),
    );
    themed_layout(diagram, fonts, &resolved)
}

/// Runs all deterministic geometry and WCAG contrast lint rules on a laid-out diagram.
pub fn lint(diagram: &Diagram, layout: &LayoutResult) -> LintReport {
    lint::lint(diagram, layout)
}

/// Runs all deterministic geometry and WCAG contrast lint rules using an explicit [`Theme`].
pub fn lint_with_theme(diagram: &Diagram, layout: &LayoutResult, theme: &Theme) -> LintReport {
    lint::lint_with_theme(diagram, layout, theme)
}

/// Builds the shared vector [`Scene`] consumed by both SVG and PNG renderers.
pub fn build_scene(diagram: &Diagram, layout: &LayoutResult) -> Scene {
    render::build_scene(diagram, layout)
}

/// Builds the shared vector [`Scene`] using an explicit [`Theme`].
pub fn build_scene_with_theme(diagram: &Diagram, layout: &LayoutResult, theme: &Theme) -> Scene {
    render::build_scene_with_theme(diagram, layout, theme)
}

/// Renders a laid-out diagram to a standalone SVG document.
pub fn render_svg(diagram: &Diagram, layout: &LayoutResult) -> String {
    render::svg::render_svg(&render::build_scene(diagram, layout))
}

/// Renders a laid-out diagram to a standalone SVG document using an explicit [`Theme`].
pub fn render_svg_with_theme(diagram: &Diagram, layout: &LayoutResult, theme: &Theme) -> String {
    render::svg::render_svg(&render::build_scene_with_theme(diagram, layout, theme))
}

/// Renders a laid-out diagram to PNG bytes from the shared [`Scene`] using
/// the embedded font set.
pub fn render_png(
    diagram: &Diagram,
    layout: &LayoutResult,
    scale: f64,
) -> Result<Vec<u8>, RenderError> {
    render::png::render_png(
        &render::build_scene(diagram, layout),
        &FontSet::embedded(),
        scale,
    )
}

/// Renders a laid-out diagram to PNG bytes using an explicit [`Theme`].
pub fn render_png_with_theme(
    diagram: &Diagram,
    layout: &LayoutResult,
    theme: &Theme,
    scale: f64,
) -> Result<Vec<u8>, RenderError> {
    render::png::render_png(
        &render::build_scene_with_theme(diagram, layout, theme),
        &FontSet::embedded(),
        scale,
    )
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

/// Stateful convenience wrapper bundling a [`FontSet`] and optional [`Theme`] override.
#[derive(Clone, Default)]
pub struct Engine {
    fonts: FontSet,
    theme: Option<Theme>,
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_fonts(fonts: FontSet) -> Self {
        Self { fonts, theme: None }
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn fonts(&self) -> &FontSet {
        &self.fonts
    }

    /// Resolves the effective theme for `diagram` (CLI/API override > `%%{init}%%` > `default`).
    pub fn theme_for(&self, diagram: &Diagram) -> Theme {
        theme::resolve_theme(
            diagram.config.theme.as_deref(),
            &diagram.config.theme_variables,
            self.theme.as_ref(),
        )
    }

    pub fn parse(&self, input: &str) -> Result<Diagram, ParseError> {
        parse(input)
    }

    pub fn layout(&self, diagram: &Diagram) -> LayoutResult {
        let theme = self.theme_for(diagram);
        themed_layout(diagram, &self.fonts, &theme)
    }

    pub fn lint(&self, diagram: &Diagram, layout: &LayoutResult) -> LintReport {
        let theme = self.theme_for(diagram);
        lint::lint_with_theme(diagram, layout, &theme)
    }

    pub fn scene(&self, diagram: &Diagram, layout: &LayoutResult) -> Scene {
        let theme = self.theme_for(diagram);
        render::build_scene_with_theme(diagram, layout, &theme)
    }

    pub fn render_svg(&self, diagram: &Diagram, layout: &LayoutResult) -> String {
        render::svg::render_svg(&self.scene(diagram, layout))
    }

    pub fn render_png(
        &self,
        diagram: &Diagram,
        layout: &LayoutResult,
        scale: f64,
    ) -> Result<Vec<u8>, RenderError> {
        render::png::render_png(&self.scene(diagram, layout), &self.fonts, scale)
    }

    pub fn analyze(&self, input: &str) -> Result<(Diagram, LayoutResult, LintReport), ParseError> {
        let diagram = self.parse(input)?;
        let layout = self.layout(&diagram);
        let report = self.lint(&diagram, &layout);
        Ok((diagram, layout, report))
    }
}
