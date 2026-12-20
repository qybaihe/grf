//! `wasm-bindgen` bindings for `grf`.
//!
//! Uses zero OS, filesystem, network, or clock APIs so `wasm32-unknown-unknown`
//! produces byte-identical SVG/PNG output to native builds.
//!
//! The `*_impl` functions are pure Rust (`Result<_, String>`) so the exact
//! wrapper logic can be tested natively (`cargo test -p grf-wasm`) without a
//! JavaScript runtime.

use grf::autofix::autofix as run_autofix;
use grf::geom::round2;
use grf::theme::{builtin_themes, get_theme, ThemeFamily, ThemeStyle};
use grf::{Engine, FontSet};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

fn engine_for(theme: Option<&str>) -> Result<Engine, String> {
    let mut engine = Engine::with_fonts(FontSet::embedded());
    if let Some(name) = theme.filter(|s| !s.trim().is_empty()) {
        let preset = get_theme(name).ok_or_else(|| {
            let names: Vec<&str> = builtin_themes().iter().map(|t| t.name).collect();
            format!("unknown theme `{name}` (available: {})", names.join(", "))
        })?;
        engine = engine.with_theme(preset);
    }
    Ok(engine)
}

pub fn render_svg_impl(mmd: &str, theme: Option<&str>) -> Result<String, String> {
    let engine = engine_for(theme)?;
    let (diagram, layout, _) = engine.analyze(mmd).map_err(|e| e.to_string())?;
    Ok(engine.render_svg(&diagram, &layout))
}

pub fn render_png_impl(
    mmd: &str,
    theme: Option<&str>,
    scale: Option<f64>,
) -> Result<Vec<u8>, String> {
    let scale = scale.unwrap_or(2.0);
    if !scale.is_finite() || !(0.25..=8.0).contains(&scale) {
        return Err("`scale` must be a finite number in [0.25, 8.0]".to_string());
    }
    let engine = engine_for(theme)?;
    let (diagram, layout, _) = engine.analyze(mmd).map_err(|e| e.to_string())?;
    engine
        .render_png(&diagram, &layout, scale)
        .map_err(|e| e.to_string())
}

pub fn lint_json_impl(mmd: &str, theme: Option<&str>) -> Result<String, String> {
    let engine = engine_for(theme)?;
    let diagram = engine.parse(mmd).map_err(|e| e.to_string())?;
    let theme_name = engine.theme_for(&diagram).name;
    let layout = engine.layout(&diagram);
    let report = engine.lint(&diagram, &layout);
    let payload = json!({
        "theme": theme_name,
        "report": report
    });
    serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())
}

pub fn autofix_impl(mmd: &str, theme: Option<&str>) -> Result<String, String> {
    let engine = engine_for(theme)?;
    let res = run_autofix(&engine, mmd).map_err(|e| e.to_string())?;
    let payload = json!({
        "changed": res.changed,
        "semantics_preserved": res.semantics_preserved,
        "mermaid": res.fixed_source,
        "applied": res.applied.iter().map(|f| json!({
            "rule": f.rule,
            "description": f.description
        })).collect::<Vec<_>>(),
        "before": {
            "clean": res.before.clean,
            "summary": res.before.summary
        },
        "after": {
            "clean": res.after.clean,
            "summary": res.after.summary
        }
    });
    serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())
}

fn family_slug(f: ThemeFamily) -> &'static str {
    match f {
        ThemeFamily::EditorialMinimal => "editorial_minimal",
        ThemeFamily::DeveloperIde => "developer_ide",
        ThemeFamily::MaterialSketch => "material_sketch",
        ThemeFamily::Cjk => "cjk",
    }
}

pub fn list_themes_json_impl() -> String {
    let themes = builtin_themes();
    let families: Vec<Value> = ThemeFamily::ALL
        .iter()
        .map(|&family| {
            let items: Vec<Value> = themes
                .iter()
                .filter(|t| t.family == family)
                .map(|t| {
                    let c = t.contrast_report();
                    json!({
                        "name": t.name,
                        "aliases": t.aliases,
                        "mode": t.mode_badge(),
                        "style": match t.style {
                            ThemeStyle::HandDrawn(_) => "hand-drawn",
                            ThemeStyle::Crisp => "crisp",
                        },
                        "description_en": t.description_en,
                        "description_zh": t.description_zh,
                        "wcag_aa": c.passes_wcag(),
                        "contrast": {
                            "node_text": round2(c.node_text),
                            "edge_text": round2(c.edge_text),
                            "cluster_text": round2(c.cluster_text),
                            "node_border": round2(c.node_border),
                            "connector": round2(c.connector)
                        }
                    })
                })
                .collect();
            json!({
                "family": family_slug(family),
                "title_en": family.title_en(),
                "title_zh": family.title_zh(),
                "themes": items
            })
        })
        .collect();
    json!({
        "default_theme": "default",
        "recommended_default_for_docs": "editorial",
        "total": themes.len(),
        "families": families
    })
    .to_string()
}

#[wasm_bindgen]
pub fn render_svg(mmd: &str, theme: Option<String>) -> Result<String, JsValue> {
    render_svg_impl(mmd, theme.as_deref()).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn render_png(
    mmd: &str,
    theme: Option<String>,
    scale: Option<f64>,
) -> Result<Vec<u8>, JsValue> {
    render_png_impl(mmd, theme.as_deref(), scale).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn lint_json(mmd: &str, theme: Option<String>) -> Result<String, JsValue> {
    lint_json_impl(mmd, theme.as_deref()).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn autofix(mmd: &str, theme: Option<String>) -> Result<String, JsValue> {
    autofix_impl(mmd, theme.as_deref()).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn list_themes_json() -> String {
    list_themes_json_impl()
}

#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_matches_native_engine_byte_for_byte() {
        let src = "flowchart LR\n  subgraph Core[\"核心流程\"]\n    A([开始]) --> B{Valid?}\n    B -->|Yes| C[Render]\n  end";
        for theme in [
            None,
            Some("editorial"),
            Some("cjk-ink"),
            Some("tokyo-night"),
        ] {
            let wasm_svg = render_svg_impl(src, theme).unwrap();
            let mut native = Engine::new();
            if let Some(name) = theme {
                native = native.with_theme(get_theme(name).unwrap());
            }
            let (d, l, _) = native.analyze(src).unwrap();
            let native_svg = native.render_svg(&d, &l);
            assert_eq!(wasm_svg, native_svg, "SVG mismatch for theme {theme:?}");

            let wasm_png = render_png_impl(src, theme, Some(1.0)).unwrap();
            let native_png = native.render_png(&d, &l, 1.0).unwrap();
            assert_eq!(wasm_png, native_png, "PNG mismatch for theme {theme:?}");
        }
    }

    #[test]
    fn lint_autofix_and_themes_wrappers() {
        let src = "flowchart TB\nA[\"A very long node label that should wrap cleanly across lines\"] --> B[End]";
        let lint: Value =
            serde_json::from_str(&lint_json_impl(src, Some("editorial")).unwrap()).unwrap();
        assert!(lint["report"]["summary"]["nodes"].as_u64().unwrap() >= 2);

        let fixed: Value =
            serde_json::from_str(&autofix_impl(src, Some("editorial")).unwrap()).unwrap();
        assert_eq!(fixed["semantics_preserved"], true);
        assert!(fixed["mermaid"].as_str().unwrap().contains("flowchart"));

        let themes: Value = serde_json::from_str(&list_themes_json_impl()).unwrap();
        assert_eq!(themes["total"], 22);
        assert_eq!(themes["families"].as_array().unwrap().len(), 4);

        assert!(render_svg_impl("not_mermaid", None).is_err());
        assert!(render_svg_impl("flowchart LR\nA-->B", Some("nonexistent")).is_err());
        assert!(render_png_impl("flowchart LR\nA-->B", None, Some(99.0)).is_err());
    }
}
