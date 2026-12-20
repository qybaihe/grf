use grf::scene::Color;
use grf::theme::{
    builtin_themes, contrast_ratio, get_theme, mix_linear, mix_srgb, parse_theme_file,
    relative_luminance, resolve_theme, NodeRole, SketchConfig, SketchFill, Theme, ThemeDerivation,
    ThemeFamily, ThemeStyle,
};
use grf::{
    layout_with_theme, parse, render_png_with_theme, render_svg, render_svg_with_theme, Engine,
    FontSet,
};
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_grf")
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("grf-theme-test-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn all_builtin_themes_and_aliases_resolve() {
    let themes = builtin_themes();
    assert!(
        themes.len() >= 22,
        "expected at least 22 built-in themes, got {}",
        themes.len()
    );
    let expected = [
        "default",
        "editorial",
        "zinc-light",
        "zinc-dark",
        "graphite",
        "enterprise",
        "github-light",
        "github-dark",
        "tokyo-night",
        "tokyo-night-storm",
        "catppuccin-mocha",
        "catppuccin-latte",
        "nord",
        "dracula",
        "solarized-light",
        "solarized-dark",
        "sketch",
        "sketch-dark",
        "blueprint",
        "terminal",
        "cjk-editorial",
        "cjk-ink",
    ];
    for name in expected {
        let t = get_theme(name).unwrap_or_else(|| panic!("missing theme {name}"));
        assert_eq!(t.name, name);
        assert!(!t.description_en.is_empty());
        assert!(!t.description_zh.is_empty());
    }
    for (alias, canonical) in [
        ("hand-drawn", "sketch"),
        ("excalidraw", "sketch"),
        ("minimal", "zinc-light"),
        ("notion", "zinc-light"),
        ("swiss", "editorial"),
        ("mono-print", "graphite"),
        ("neutral", "graphite"),
        ("dark", "github-dark"),
        ("midnight", "github-dark"),
        ("catppuccin", "catppuccin-mocha"),
        ("mocha", "catppuccin-mocha"),
        ("latte", "catppuccin-latte"),
        ("chalkboard", "sketch-dark"),
        ("redux-color", "enterprise"),
        ("colorful", "enterprise"),
        ("classic", "default"),
        ("mermaid", "default"),
        ("zh-clean", "cjk-editorial"),
        ("chinese-editorial", "cjk-editorial"),
        ("shuimo", "cjk-ink"),
        ("ink-wash", "cjk-ink"),
        ("Tokyo-Night", "tokyo-night"),
        ("SKETCH", "sketch"),
        ("CJK-Ink", "cjk-ink"),
    ] {
        assert_eq!(
            get_theme(alias).map(|t| t.name),
            Some(canonical),
            "alias {alias}"
        );
    }
    assert!(get_theme("does-not-exist").is_none());
    assert!(get_theme("sketch").unwrap().style.is_hand_drawn());
    assert!(get_theme("sketch-dark").unwrap().style.is_hand_drawn());
    assert!(get_theme("sketch-dark").unwrap().is_dark());
    assert!(get_theme("cjk-ink").unwrap().style.is_hand_drawn());
    assert!(get_theme("blueprint").unwrap().grid.is_some());
    let term = get_theme("terminal").unwrap();
    assert_eq!(term.corner_radius, 0.0);
    assert!(term.outer_frame.is_some());
    assert!(term.cluster_dots.is_some());
    assert_eq!(term.family, ThemeFamily::MaterialSketch);
    assert!((get_theme("cjk-editorial").unwrap().line_height - 1.52).abs() < 1e-6);
    assert!(get_theme("cjk-ink").unwrap().padding >= 17.0);
}

#[test]
fn wcag_contrast_contract_holds_for_every_builtin_theme() {
    assert!((relative_luminance(Color::rgb(0, 0, 0))).abs() < 1e-9);
    assert!((relative_luminance(Color::rgb(255, 255, 255)) - 1.0).abs() < 1e-9);
    assert!((contrast_ratio(Color::rgb(0, 0, 0), Color::rgb(255, 255, 255)) - 21.0).abs() < 1e-9);
    assert!(
        (contrast_ratio(Color::rgb(0x77, 0x88, 0x99), Color::rgb(0x77, 0x88, 0x99)) - 1.0).abs()
            < 1e-9
    );

    for t in builtin_themes() {
        let c = t.contrast_report();
        assert!(
            c.node_text >= 4.5,
            "{}: node text contrast {:.2}:1 < 4.5:1",
            t.name,
            c.node_text
        );
        assert!(
            c.edge_text >= 4.5,
            "{}: edge-label text contrast {:.2}:1 < 4.5:1",
            t.name,
            c.edge_text
        );
        assert!(
            c.cluster_text >= 4.5,
            "{}: cluster title contrast {:.2}:1 < 4.5:1",
            t.name,
            c.cluster_text
        );
        assert!(
            c.node_border >= 3.0,
            "{}: node border contrast {:.2}:1 < 3.0:1",
            t.name,
            c.node_border
        );
        assert!(
            c.connector >= 3.0,
            "{}: connector contrast {:.2}:1 < 3.0:1",
            t.name,
            c.connector
        );
        assert!(c.passes_wcag(), "{} failed WCAG contract: {:?}", t.name, c);
    }
}

#[test]
fn two_color_derivation_from_bg_fg_and_custom_json() {
    let bg = Color::rgb(0x1a, 0x1b, 0x26);
    let fg = Color::rgb(0xa9, 0xb1, 0xd6);
    let accent = Color::rgb(0x7a, 0xa2, 0xf7);
    let surface = Color::rgb(0x24, 0x28, 0x3b);
    let t = Theme::from_bg_fg(
        bg,
        fg,
        ThemeDerivation {
            accent: Some(accent),
            surface: Some(surface),
            ..ThemeDerivation::default()
        },
    );
    assert_eq!(t.background, bg);
    assert_eq!(t.node_text(), fg);
    assert_eq!(t.node_fill(), surface);
    assert_eq!(t.arrow_color, Some(accent));
    assert_eq!(t.cluster_fill, mix_srgb(bg, fg, 0.05));
    assert!(t.contrast_report().passes_wcag());

    // Pure bg+fg derivation without optional overrides.
    let minimal = Theme::from_bg_fg(
        Color::rgb(255, 255, 255),
        Color::rgb(20, 24, 32),
        ThemeDerivation::default(),
    );
    assert_eq!(
        minimal.node_fill(),
        mix_srgb(Color::rgb(255, 255, 255), Color::rgb(20, 24, 32), 0.04)
    );
    assert!(minimal.contrast_report().passes_wcag());

    // Linear-light mixing differs from gamma sRGB mixing at midpoint.
    assert_ne!(
        mix_srgb(Color::rgb(0, 0, 0), Color::rgb(255, 255, 255), 0.5),
        mix_linear(Color::rgb(0, 0, 0), Color::rgb(255, 255, 255), 0.5)
    );

    // Two-color custom theme via --theme-file JSON.
    let parsed = parse_theme_file(
        r##"{"bg": "#fdf6e3", "fg": "#586e75", "accent": "#268bd2", "line": "#268bd2"}"##,
        None,
    )
    .unwrap();
    assert_eq!(parsed.background, Color::rgb(0xfd, 0xf6, 0xe3));
    assert_eq!(parsed.node_text(), Color::rgb(0x58, 0x6e, 0x75));
    assert!(parsed.contrast_report().passes_wcag());

    // Two-color custom theme via %%{init}%% themeVariables.
    let d = parse(
        r##"%%{init: {"themeVariables": {"bg": "#1e1e2e", "fg": "#cdd6f4", "accent": "#cba6f7"}}}%%
flowchart LR
  A[Hello] -->|go| B{OK?}
"##,
    )
    .unwrap();
    let resolved = resolve_theme(None, &d.config.theme_variables, None);
    assert_eq!(resolved.background, Color::rgb(0x1e, 0x1e, 0x2e));
    assert!(resolved.contrast_report().passes_wcag());
}

#[test]
fn sketch_dark_determinism_and_terminal_frame_rendering() {
    let src =
        std::fs::read_to_string(manifest_dir().join("examples/themes/shape_showcase.mmd")).unwrap();
    let d = parse(&src).unwrap();
    let fonts = FontSet::embedded();
    let sk = get_theme("sketch-dark").unwrap();
    let l = layout_with_theme(&d, &fonts, &sk);
    let svg1 = render_svg_with_theme(&d, &l, &sk);
    let svg2 = render_svg_with_theme(&d, &l, &sk);
    let png1 = render_png_with_theme(&d, &l, &sk, 1.0).unwrap();
    let png2 = render_png_with_theme(&d, &l, &sk, 1.0).unwrap();
    assert_eq!(svg1, svg2);
    assert_eq!(png1, png2);
    let sk_other = sk.clone().with_seed(987);
    assert_ne!(svg1, render_svg_with_theme(&d, &l, &sk_other));
    assert_ne!(png1, render_png_with_theme(&d, &l, &sk_other, 1.0).unwrap());

    let term = get_theme("terminal").unwrap();
    let lt = layout_with_theme(&d, &fonts, &term);
    let tsvg = render_svg_with_theme(&d, &lt, &term);
    assert!(tsvg.contains("class=\"outer-frame\""));
    assert!(tsvg.contains("class=\"cluster-dots\""));
    assert!(tsvg.contains("monospace"));
    let tpng = render_png_with_theme(&d, &lt, &term, 1.0).unwrap();
    assert!(tiny_skia::Pixmap::decode_png(&tpng).is_ok());
}

#[test]
fn semantic_roles_differ_in_semantic_themes_but_default_is_uniform() {
    let def = get_theme("default").unwrap();
    assert_eq!(
        def.node_colors(NodeRole::Default),
        def.node_colors(NodeRole::Decision)
    );
    let ent = get_theme("enterprise").unwrap();
    let roles = [
        ent.node_colors(NodeRole::Default).fill,
        ent.node_colors(NodeRole::Terminal).fill,
        ent.node_colors(NodeRole::Decision).fill,
        ent.node_colors(NodeRole::Datastore).fill,
        ent.node_colors(NodeRole::Subroutine).fill,
    ];
    for i in 0..roles.len() {
        for j in (i + 1)..roles.len() {
            assert_ne!(
                roles[i], roles[j],
                "enterprise roles {i} and {j} should have distinct fills"
            );
        }
    }
}

#[test]
fn init_theme_and_mermaid_theme_variables_parse_and_apply() {
    let src = r##"%%{init: {"theme": "dark", "themeVariables": {"background": "#101418", "primaryColor": "#1f6feb", "primaryBorderColor": "#58a6ff", "primaryTextColor": "#f0f6fc", "lineColor": "#79c0ff", "secondaryColor": "#238636", "tertiaryColor": "#8957e5", "clusterBkg": "#161b22", "clusterBorder": "#30363d", "edgeLabelBackground": "#0d1117", "fontFamily": "Menlo, monospace", "fontSize": "17px", "style": "hand-drawn", "roughness": 1.6, "lineHeight": 1.6, "padding": 20}}}%%
flowchart LR
  A[开始 Start] -->|运行| B{OK?}
"##;
    let d = parse(src).unwrap();
    assert_eq!(d.config.theme.as_deref(), Some("dark"));
    let theme = resolve_theme(d.config.theme.as_deref(), &d.config.theme_variables, None);
    assert_eq!(theme.background, Color::rgb(0x10, 0x14, 0x18));
    assert_eq!(theme.node_fill(), Color::rgb(0x1f, 0x6f, 0xeb));
    assert_eq!(theme.node_stroke(), Color::rgb(0x58, 0xa6, 0xff));
    assert_eq!(theme.node_text(), Color::rgb(0xf0, 0xf6, 0xfc));
    assert_eq!(theme.edge_stroke, Color::rgb(0x79, 0xc0, 0xff));
    assert_eq!(theme.roles.terminal.fill, Color::rgb(0x23, 0x86, 0x36));
    assert_eq!(theme.roles.datastore.fill, Color::rgb(0x89, 0x57, 0xe5));
    assert_eq!(theme.cluster_fill, Color::rgb(0x16, 0x1b, 0x22));
    assert_eq!(theme.cluster_stroke, Color::rgb(0x30, 0x36, 0x3d));
    assert_eq!(theme.label_background, Color::rgb(0x0d, 0x11, 0x17));
    assert_eq!(theme.font_family, "Menlo, monospace");
    assert!((theme.font_size - 17.0).abs() < 1e-6);
    assert!((theme.line_height - 1.6).abs() < 1e-6);
    assert!((theme.padding - 20.0).abs() < 1e-6);
    match theme.style {
        ThemeStyle::HandDrawn(SketchConfig { roughness, .. }) => {
            assert!((roughness - 1.6).abs() < 1e-6)
        }
        ThemeStyle::Crisp => panic!("expected hand-drawn style from themeVariables"),
    }

    let engine = Engine::new();
    let l = engine.layout(&d);
    let svg = engine.render_svg(&d, &l);
    assert!(svg.contains("#101418"));
    assert!(svg.contains("Menlo, monospace"));

    // CLI --theme overrides the diagram's init theme name while honoring explicit themeVariables.
    let override_theme = get_theme("minimal").unwrap();
    let resolved = resolve_theme(
        d.config.theme.as_deref(),
        &d.config.theme_variables,
        Some(&override_theme),
    );
    assert_eq!(resolved.name, "zinc-light");
    assert_eq!(resolved.background, Color::rgb(0x10, 0x14, 0x18));
}

#[test]
fn lenient_single_quoted_init_and_grf_extension_block() {
    let src = "%%{init: {'theme': 'cjk-editorial', 'themeVariables': {'fontSize': '15px'}, 'grf': {'style': 'hand-drawn', 'seed': 99, 'fillStyle': 'hachure'}}}%%\nflowchart TB\n  A[测试] --> B[完成]\n";
    let d = parse(src).unwrap();
    let t = resolve_theme(d.config.theme.as_deref(), &d.config.theme_variables, None);
    assert_eq!(t.name, "cjk-editorial");
    assert!((t.font_size - 15.0).abs() < 1e-6);
    match t.style {
        ThemeStyle::HandDrawn(cfg) => {
            assert_eq!(cfg.seed, 99);
            assert_eq!(cfg.fill_style, SketchFill::Hachure);
        }
        ThemeStyle::Crisp => panic!("expected hand-drawn style"),
    }
}

#[test]
fn sketch_determinism_same_seed_identical_different_seed_changes_strokes() {
    let src =
        std::fs::read_to_string(manifest_dir().join("examples/themes/shape_showcase.mmd")).unwrap();
    let d = parse(&src).unwrap();
    let base = get_theme("sketch").unwrap();
    let fonts = FontSet::embedded();
    let l1 = layout_with_theme(&d, &fonts, &base);
    let svg_a1 = render_svg_with_theme(&d, &l1, &base);
    let svg_a2 = render_svg_with_theme(&d, &l1, &base);
    let png_a1 = render_png_with_theme(&d, &l1, &base, 1.0).unwrap();
    let png_a2 = render_png_with_theme(&d, &l1, &base, 1.0).unwrap();
    assert_eq!(svg_a1, svg_a2, "same seed SVG must be byte-identical");
    assert_eq!(png_a1, png_a2, "same seed PNG must be byte-identical");

    let seeded = base.clone().with_seed(7777);
    let svg_b = render_svg_with_theme(&d, &l1, &seeded);
    let png_b = render_png_with_theme(&d, &l1, &seeded, 1.0).unwrap();
    assert_ne!(
        svg_a1, svg_b,
        "different seed must produce different strokes"
    );
    assert_ne!(
        png_a1, png_b,
        "different seed must produce different raster"
    );
    assert_eq!(svg_b, render_svg_with_theme(&d, &l1, &seeded));

    // SplitMix64 PRNG sanity: deterministic sequence and well-distributed bits.
    let mut r1 = grf::render::sketch::SplitMix64(123);
    let mut r2 = grf::render::sketch::SplitMix64(123);
    for _ in 0..32 {
        assert_eq!(r1.next_u64(), r2.next_u64());
    }
}

#[test]
fn svg_validity_and_png_rendering_across_all_themes_and_shapes() {
    let src =
        std::fs::read_to_string(manifest_dir().join("tests/fixtures/02_all_shapes.mmd")).unwrap();
    let d = parse(&src).unwrap();
    let fonts = FontSet::embedded();
    for theme in builtin_themes() {
        let variants = vec![theme.clone(), theme.clone().with_seed(7)];
        for t in variants {
            let l = layout_with_theme(&d, &fonts, &t);
            let svg = render_svg_with_theme(&d, &l, &t);
            assert!(svg.starts_with("<svg xmlns="), "{}: svg header", t.name);
            assert!(svg.trim_end().ends_with("</svg>"), "{}: svg footer", t.name);
            assert_eq!(
                svg.matches("<g ").count(),
                svg.matches("</g>").count(),
                "{}: balanced <g>",
                t.name
            );
            assert_eq!(svg.matches("<svg").count(), svg.matches("</svg>").count());
            assert!(!svg.contains("NaN"), "{}: NaN in SVG", t.name);
            assert!(!svg.contains("inf"), "{}: inf in SVG", t.name);
            if t.style.is_hand_drawn() {
                assert!(svg.contains("stroke-linecap=\"round\" stroke-linejoin=\"round\""));
            }

            let png = render_png_with_theme(&d, &l, &t, 1.0).unwrap();
            assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
            let decoded = tiny_skia::Pixmap::decode_png(&png)
                .unwrap_or_else(|e| panic!("{}: invalid PNG: {e}", t.name));
            let scene = grf::build_scene_with_theme(&d, &l, &t);
            assert_eq!(decoded.width(), scene.width.ceil() as u32);
            assert_eq!(decoded.height(), scene.height.ceil() as u32);
            let bg = decoded.pixel(0, 0).unwrap();
            assert_eq!(bg.red(), t.background.r);
            assert_eq!(bg.green(), t.background.g);
            assert_eq!(bg.blue(), t.background.b);
            let distinct_colors: std::collections::BTreeSet<_> = decoded
                .pixels()
                .iter()
                .map(|p| (p.red(), p.green(), p.blue()))
                .collect();
            assert!(
                distinct_colors.len() > 8,
                "{}: expected rich rendered pixels",
                t.name
            );
        }
    }
}

#[test]
fn hachure_and_zigzag_fill_modes_render_cleanly() {
    let d = parse("flowchart LR\n  A[开始 Start] --> B{OK?}\n  B --> C[(DB)]\n  B --> D[[Sub]]\n")
        .unwrap();
    let fonts = FontSet::embedded();
    for mode in ["hachure", "zigzag"] {
        let mut t = get_theme("sketch").unwrap();
        t.apply_vars(&[("fillStyle".to_string(), mode.to_string())]);
        let l = layout_with_theme(&d, &fonts, &t);
        let svg = render_svg_with_theme(&d, &l, &t);
        assert!(
            svg.contains("node-hatch"),
            "expected hatch strokes for {mode}"
        );
        assert!(!svg.contains("NaN"));
        let png = render_png_with_theme(&d, &l, &t, 1.0).unwrap();
        assert!(tiny_skia::Pixmap::decode_png(&png).is_ok());
    }
}

#[test]
fn backward_compatible_default_api_signatures() {
    let d = parse("flowchart LR\n  A[中文 Mixed] --> B{OK?}\n  B -->|Yes| C([Done])\n").unwrap();
    let l = grf::layout(&d);
    let svg = render_svg(&d, &l);
    let explicit_default = render_svg_with_theme(&d, &l, &grf::Theme::default());
    assert_eq!(
        svg, explicit_default,
        "default render_svg must match Theme::default()"
    );
    let png = grf::render_png(&d, &l, 1.5).unwrap();
    let png_default = render_png_with_theme(&d, &l, &grf::Theme::default(), 1.5).unwrap();
    assert_eq!(png, png_default);
}

#[test]
fn cjk_typography_line_height_and_padding_affect_layout() {
    let d = parse("flowchart TB\n  A[\"第一行中文 Mixed<br/>第二行内容\"] --> B[\"完成 Done\"]\n")
        .unwrap();
    let fonts = FontSet::embedded();
    let def_l = layout_with_theme(&d, &fonts, &get_theme("default").unwrap());
    let cjk_l = layout_with_theme(&d, &fonts, &get_theme("cjk-editorial").unwrap());
    let a_def = &def_l.nodes["A"];
    let a_cjk = &cjk_l.nodes["A"];
    assert!(a_cjk.text.line_height > a_def.text.line_height + 3.0);
    assert!(a_cjk.rect.width > a_def.rect.width + 10.0);
    assert!(a_cjk.rect.height > a_def.rect.height + 8.0);
    assert_eq!(grf::lint(&d, &cjk_l).summary.errors, 0);
}

#[test]
fn cli_themes_list_theme_flag_seed_and_custom_theme_file() {
    let out = Command::new(bin()).args(["themes"]).output().unwrap();
    assert!(out.status.success());
    let list_stdout = String::from_utf8_lossy(&out.stdout);
    for family_header in [
        "Editorial & Minimal",
        "Developer IDE",
        "Material & Sketch",
        "CJK / Chinese",
    ] {
        assert!(
            list_stdout.contains(family_header),
            "grf themes missing family {family_header}"
        );
    }
    for name in [
        "default",
        "editorial",
        "zinc-light",
        "zinc-dark",
        "graphite",
        "tokyo-night",
        "catppuccin-mocha",
        "catppuccin-latte",
        "nord",
        "dracula",
        "solarized-light",
        "solarized-dark",
        "github-light",
        "github-dark",
        "sketch",
        "sketch-dark",
        "blueprint",
        "terminal",
        "enterprise",
        "cjk-editorial",
        "cjk-ink",
        "WCAG AA",
    ] {
        assert!(list_stdout.contains(name), "grf themes missing {name}");
    }
    assert!(list_stdout.contains("水墨宣纸"));
    let list2 = Command::new(bin())
        .args(["themes", "list"])
        .output()
        .unwrap();
    assert!(list2.status.success());
    assert_eq!(out.stdout, list2.stdout);

    let dir = scratch_dir("cli");
    let input = manifest_dir().join("examples/themes/shape_showcase.mmd");
    let svg1 = dir.join("s1.svg");
    let svg2 = dir.join("s2.svg");
    let svg3 = dir.join("s3.svg");
    assert!(Command::new(bin())
        .args([
            "render",
            input.to_str().unwrap(),
            "--theme",
            "sketch",
            "--seed",
            "42",
            "-o",
            svg1.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    assert!(Command::new(bin())
        .args([
            "render",
            input.to_str().unwrap(),
            "--theme=hand-drawn",
            "--seed=42",
            "-o",
            svg2.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    assert!(Command::new(bin())
        .args([
            "render",
            input.to_str().unwrap(),
            "--theme",
            "sketch",
            "--seed",
            "99",
            "-o",
            svg3.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    assert_eq!(
        std::fs::read_to_string(&svg1).unwrap(),
        std::fs::read_to_string(&svg2).unwrap()
    );
    assert_ne!(
        std::fs::read_to_string(&svg1).unwrap(),
        std::fs::read_to_string(&svg3).unwrap()
    );

    let custom = dir.join("custom.json");
    std::fs::write(
        &custom,
        r##"{"extends": "sketch", "background": "#fdf2f8", "primaryColor": "#fbcfe8", "roughness": 0.6}"##,
    )
    .unwrap();
    let parsed = parse_theme_file(&std::fs::read_to_string(&custom).unwrap(), None).unwrap();
    assert_eq!(parsed.background, Color::rgb(0xfd, 0xf2, 0xf8));
    assert_eq!(parsed.node_fill(), Color::rgb(0xfb, 0xcf, 0xe8));
    let svg4 = dir.join("custom.svg");
    assert!(Command::new(bin())
        .args([
            "render",
            input.to_str().unwrap(),
            "--theme-file",
            custom.to_str().unwrap(),
            "-o",
            svg4.to_str().unwrap()
        ])
        .status()
        .unwrap()
        .success());
    assert!(std::fs::read_to_string(&svg4).unwrap().contains("#fdf2f8"));

    let bad = Command::new(bin())
        .args(["render", input.to_str().unwrap(), "--theme", "nonexistent"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn theme_templates_lint_clean_and_embedded_fonts_cover_labels() {
    let dir = manifest_dir().join("examples/themes");
    let fonts = FontSet::embedded();
    let mut count = 0;
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().and_then(|s| s.to_str()) != Some("mmd") {
            continue;
        }
        count += 1;
        let src = std::fs::read_to_string(&p).unwrap();
        let d = parse(&src).unwrap();
        let labels = d
            .nodes
            .iter()
            .map(|n| ("node", n.id.as_str(), n.label.as_str()))
            .chain(
                d.subgraphs
                    .iter()
                    .map(|s| ("subgraph", s.id.as_str(), s.title.as_str())),
            )
            .chain(
                d.edges
                    .iter()
                    .filter_map(|e| e.label.as_deref().map(|l| ("edge", "", l))),
            );
        for (kind, id, label) in labels {
            for ch in label.chars() {
                if !ch.is_whitespace() && !fonts.has_glyph(ch) {
                    missing.push(format!(
                        "{}: {kind} `{id}` char `{ch}` (U+{:04X}) not in embedded fonts",
                        p.display(),
                        ch as u32
                    ));
                }
            }
        }
        for theme in builtin_themes() {
            let engine = Engine::new().with_theme(theme.clone());
            let l = engine.layout(&d);
            let report = engine.lint(&d, &l);
            assert_eq!(
                report.summary.errors,
                0,
                "{} with {} produced lint errors:\n{}",
                p.display(),
                theme.name,
                report.to_text()
            );
            assert!(
                !report
                    .issues
                    .iter()
                    .any(|i| i.rule == "low_contrast" || i.rule == "text_overflow"),
                "{} with {} produced contrast/overflow issues:\n{}",
                p.display(),
                theme.name,
                report.to_text()
            );
        }
    }
    assert!(
        count >= 5,
        "expected at least 5 theme templates, found {count}"
    );
    assert!(
        missing.is_empty(),
        "uncovered template glyphs:\n{}",
        missing.join("\n")
    );
}

#[test]
fn stripped_release_binary_under_two_million_bytes() {
    let exe = manifest_dir().join("target/release/grf");
    if let Ok(meta) = std::fs::metadata(&exe) {
        let size = meta.len();
        assert!(
            size < 2_000_000,
            "release binary must be < 2,000,000 bytes, found {size} (run `cargo build --release` first)"
        );
    }
}

#[test]
fn low_contrast_flags_custom_styles_and_suggests_accessible_colors() {
    let src = r#"flowchart TB
    subgraph sg[Cluster Title]
        A[Yellow Text]
        B[Faint Border]:::faint
    end
    A -->|pale edge label| C[Readable]
    B --> D[Readable 2]
    D ~~~ E[Hidden Link]
    F[No Border]
    style sg fill:#ffffff,color:#ffff00
    style A fill:#ffffff,color:#ffff00
    classDef faint fill:#ffffff,stroke:#eeeeee
    style F fill:#ffffff,stroke:none
    linkStyle 0 color:#ffff00
    linkStyle 1 stroke:#f0f0f0
"#;
    let d = parse(src).unwrap();
    let engine = Engine::new();
    let l = engine.layout(&d);
    let r = engine.lint(&d, &l);
    let lc: Vec<_> = r
        .issues
        .iter()
        .filter(|i| i.rule == "low_contrast")
        .collect();
    let mut kinds: Vec<&str> = lc
        .iter()
        .map(|i| i.fix.params["element"].as_str().unwrap())
        .collect();
    kinds.sort_unstable();
    assert_eq!(
        kinds,
        vec![
            "connector",
            "edge_label",
            "node_border",
            "node_label",
            "subgraph_title"
        ],
        "unexpected low_contrast findings:\n{}",
        r.to_text()
    );
    for issue in &lc {
        assert_eq!(issue.severity, grf::Severity::Warning);
        assert_eq!(issue.fix.action, "adjust_theme_contrast");
        let actual = issue.fix.params["actual_ratio"].as_f64().unwrap();
        let required = issue.fix.params["required_ratio"].as_f64().unwrap();
        assert!(actual < required);
        let suggested =
            Color::parse(issue.fix.params["suggested_color"].as_str().unwrap()).unwrap();
        let bg = Color::parse(issue.fix.params["background"].as_str().unwrap()).unwrap();
        assert!(
            contrast_ratio(suggested, bg) >= required,
            "suggested color {} still below {} against {} in {:?}",
            suggested.to_css(),
            required,
            bg.to_css(),
            issue.fix.params
        );
        assert!(issue.fix.params["recommended_theme"].as_str().is_some());
    }

    // Dark active theme catches low-contrast custom overrides on dark surfaces.
    let dark_src =
        "flowchart LR\nA[Dim Text] --> B[Good]\nstyle A fill:#1a1b26,color:#2a2c3d,stroke:#1f2130";
    let dd = parse(dark_src).unwrap();
    let dark_engine = Engine::new().with_theme(get_theme("tokyo-night").unwrap());
    let dl = dark_engine.layout(&dd);
    let dr = dark_engine.lint(&dd, &dl);
    let dlc: Vec<_> = dr
        .issues
        .iter()
        .filter(|i| i.rule == "low_contrast")
        .collect();
    assert_eq!(
        dlc.len(),
        2,
        "dark theme contrast findings:\n{}",
        dr.to_text()
    );
    assert!(dlc
        .iter()
        .all(|i| i.fix.params["recommended_theme"] == "zinc-dark"));
}

#[test]
fn compact_init_reader_parses_two_color_theme_derivation() {
    let strict = r##"%%{init: {"theme": "editorial", "themeVariables": {"bg": "#1a1b26", "fg": "#a9b1d6", "accent": "#7aa2f7", "fontSize": "18px"}, "flowchart": {"nodeSpacing": 45}}}%%
flowchart LR
A[Start] -->|go| B{Decision}"##;
    let d = parse(strict).unwrap();
    assert_eq!(d.config.theme.as_deref(), Some("editorial"));
    assert!((d.config.font_size - 18.0).abs() < 1e-6);
    assert!((d.config.node_spacing - 45.0).abs() < 1e-6);
    let t = resolve_theme(d.config.theme.as_deref(), &d.config.theme_variables, None);
    assert_eq!(t.background, Color::rgb(0x1a, 0x1b, 0x26));
    assert!(t.contrast_report().passes_wcag());
    let engine = Engine::new();
    let l = engine.layout(&d);
    let r = engine.lint(&d, &l);
    assert_eq!(r.summary.errors, 0, "{}", r.to_text());
    assert!(
        !r.issues.iter().any(|i| i.rule == "low_contrast"),
        "{}",
        r.to_text()
    );

    let lenient = "%%{init: {'themeVariables': {'bg': '#faf7f2', 'fg': '#1c1917', 'accent': '#bf4520'}}}%%\nflowchart TB\nX[One] --> Y[Two]";
    let dl = parse(lenient).unwrap();
    let tl = resolve_theme(dl.config.theme.as_deref(), &dl.config.theme_variables, None);
    assert_eq!(tl.background, Color::rgb(0xfa, 0xf7, 0xf2));
    assert!(tl.contrast_report().passes_wcag());

    // Explicit poor themeVariables colors are caught by --lint.
    let bad = r##"%%{init: {"themeVariables": {"primaryColor": "#ffffff", "primaryTextColor": "#ffff00"}}}%%
flowchart TB
A[Barely Visible] --> B[Next]"##;
    let db = parse(bad).unwrap();
    let lb = engine.layout(&db);
    let rb = engine.lint(&db, &lb);
    assert!(rb
        .issues
        .iter()
        .any(|i| i.rule == "low_contrast" && i.elements == vec!["A"]));
}

#[test]
fn cli_theme_lint_and_autofix_work_together() {
    let dir = scratch_dir("theme-lint-autofix");
    let chain = dir.join("chain.mmd");
    std::fs::write(
        &chain,
        "flowchart LR\nA[Step One] --> B[Step Two] --> C[Step Three] --> D[Step Four] --> E[Step Five] --> F[Step Six] --> G[Step Seven] --> H[Step Eight]\n",
    )
    .unwrap();
    let svg_out = dir.join("chain.svg");
    let out = Command::new(bin())
        .args([
            "render",
            chain.to_str().unwrap(),
            "--theme",
            "cjk-ink",
            "--autofix",
            "--lint",
            "-o",
            svg_out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "render --theme --autofix --lint failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("semantics_preserved=true"), "{stderr}");
    assert!(!stderr.contains("low_contrast"), "{stderr}");

    for theme in [
        "default",
        "editorial",
        "sketch",
        "sketch-dark",
        "tokyo-night",
        "terminal",
        "cjk-ink",
    ] {
        let tmpl = manifest_dir().join("examples/themes/cjk_order_architecture.mmd");
        let res = Command::new(bin())
            .args([
                "lint",
                tmpl.to_str().unwrap(),
                "--theme",
                theme,
                "--format",
                "json",
            ])
            .output()
            .unwrap();
        let val: serde_json::Value = serde_json::from_slice(&res.stdout).unwrap();
        assert_eq!(val["summary"]["errors"], 0, "{theme}: {val}");
        assert!(
            !val["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["rule"] == "low_contrast"),
            "{theme} emitted low_contrast: {val}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn corpus_charts_have_zero_false_positive_low_contrast() {
    let corpus = manifest_dir().join("benches/corpus");
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(corpus.join("manifest.json")).unwrap())
            .unwrap();
    for entry in manifest.as_array().unwrap() {
        let file = entry["file"].as_str().unwrap();
        let d = parse(&std::fs::read_to_string(corpus.join(file)).unwrap()).unwrap();
        let engine = Engine::new();
        let l = engine.layout(&d);
        let r = engine.lint(&d, &l);
        let lc: Vec<_> = r
            .issues
            .iter()
            .filter(|i| i.rule == "low_contrast")
            .collect();
        match file {
            // Upstream verbatim custom styles with genuine WCAG failures:
            // OpenSearch title `#000000` on `#005eb8` (3.29:1) and Velora decision
            // borders `#f9a825` on `#ffffff` (1.97:1). Everything else must be clean.
            "01_otel_demo_ja.mmd" => {
                assert_eq!(lc.len(), 1, "{file}:\n{}", r.to_text());
                assert_eq!(lc[0].fix.params["element"], "subgraph_title");
                assert_eq!(lc[0].elements, vec!["os:title"]);
            }
            "16_velora_order_fulfillment.mmd" => {
                assert_eq!(lc.len(), 6, "{file}:\n{}", r.to_text());
                assert!(lc.iter().all(|i| i.fix.params["element"] == "node_border"));
            }
            _ => assert!(lc.is_empty(), "{file} unexpected low_contrast:\n{:?}", lc),
        }
    }
}
