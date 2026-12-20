use grf::scene::DrawGeometry;
use grf::theme::{builtin_themes, get_theme};
use grf::{parse, Engine, FontSet};
use std::path::PathBuf;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn mmd_files(dir: &str) -> Vec<PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(manifest_dir().join(dir))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("mmd"))
        .collect();
    files.sort();
    files
}

#[test]
fn zero_cluster_title_collisions_across_templates_corpus_and_directions() {
    let themes = builtin_themes();
    for p in mmd_files("examples/themes") {
        let d = parse(&std::fs::read_to_string(&p).unwrap()).unwrap();
        for theme in &themes {
            let engine = Engine::new().with_theme(theme.clone());
            let l = engine.layout(&d);
            let r = engine.lint(&d, &l);
            assert!(
                !r.issues
                    .iter()
                    .any(|i| i.rule == "edge_cluster_title_collision"),
                "{} [{}] title collision:\n{}",
                p.display(),
                theme.name,
                r.to_text()
            );
        }
    }

    let engine = Engine::new();
    for p in mmd_files("benches/corpus") {
        let d = parse(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let l = engine.layout(&d);
        let r = engine.lint(&d, &l);
        assert_eq!(r.summary.errors, 0, "{}: {}", p.display(), r.to_text());
        assert!(
            !r.issues
                .iter()
                .any(|i| i.rule == "edge_cluster_title_collision"),
            "{} title collision:\n{}",
            p.display(),
            r.to_text()
        );
    }

    for dir in ["TB", "BT", "LR", "RL"] {
        let src = format!(
            "flowchart {dir}\n\
             Out1[External A] --> N1\n\
             Out2[External B] --> N2\n\
             subgraph S1[Flattened Header Title]\n\
             N1[Node One] --> N2[Node Two]\n\
             end\n\
             subgraph Atomic[Atomic Subgraph Header]\n\
             direction {}\n\
             A1[Atomic One] --> A2[Atomic Two]\n\
             end\n\
             Out1 --> A2",
            if dir == "TB" || dir == "BT" {
                "LR"
            } else {
                "TB"
            }
        );
        let d = parse(&src).unwrap();
        for name in ["default", "editorial", "tokyo-night"] {
            let engine = Engine::new().with_theme(get_theme(name).unwrap());
            let l = engine.layout(&d);
            let r = engine.lint(&d, &l);
            assert!(
                !r.issues
                    .iter()
                    .any(|i| i.rule == "edge_cluster_title_collision"),
                "direction {dir} theme {name}:\n{}",
                r.to_text()
            );
        }
    }
}

#[test]
fn modern_clusters_are_rounded_with_top_left_header_badges_and_default_stays_legacy() {
    let src = "flowchart TB\nA[Outside] --> B\nsubgraph Core[Core Platform]\nB[Service] -->|ok| C[(Store)]\nend";
    let d = parse(src).unwrap();

    let legacy = Engine::new().with_theme(get_theme("mermaid").unwrap());
    let ll = legacy.layout(&d);
    let cl = &ll.clusters["Core"];
    let centered_x = cl.rect.x + (cl.rect.width - cl.title_text.width) * 0.5;
    assert!((cl.title_origin.x - centered_x).abs() < 0.05);
    let ls = legacy.scene(&d, &ll);
    let cluster_shape = ls
        .clusters
        .iter()
        .find(|c| c.id.as_deref() == Some("Core"))
        .unwrap();
    assert!(
        matches!(cluster_shape.geometry, DrawGeometry::Rect { rx, .. } if (rx - 6.0).abs() < 1e-6)
    );
    assert!(cluster_shape.stroke.as_ref().unwrap().dash.is_some());
    let title = ls
        .texts
        .iter()
        .find(|t| t.id.as_deref() == Some("Core:title"))
        .unwrap();
    assert!(title.background.is_none());
    assert!(title.label_border.is_none());

    for name in [
        "editorial",
        "zinc-light",
        "zinc-dark",
        "enterprise",
        "cjk-editorial",
        "cjk-ink",
        "tokyo-night",
        "catppuccin-mocha",
    ] {
        let theme = get_theme(name).unwrap();
        assert!(theme.cluster_radius >= 10.0, "{name} radius");
        assert!(theme.cluster_header_left, "{name} header alignment");
        assert!(theme.cluster_dash.is_none(), "{name} solid modern border");
        let engine = Engine::new().with_theme(theme);
        let l = engine.layout(&d);
        let cl = &l.clusters["Core"];
        assert!(
            cl.title_origin.x < cl.rect.center().x - 20.0,
            "{name} left header"
        );
        let scene = engine.scene(&d, &l);
        let shape = scene
            .clusters
            .iter()
            .find(|c| c.id.as_deref() == Some("Core"))
            .unwrap();
        assert!(matches!(shape.geometry, DrawGeometry::Rect { rx, .. } if rx >= 10.0));
        let title = scene
            .texts
            .iter()
            .find(|t| t.id.as_deref() == Some("Core:title"))
            .unwrap();
        assert!(title.background.is_some(), "{name} header badge fill");
        assert!(
            title.label_pad_x > title.label_pad_y,
            "{name} badge horizontal padding"
        );
        assert!(title.label_border.is_some(), "{name} header badge border");
        let svg = engine.render_svg(&d, &l);
        if scene.sketch.is_some() {
            assert!(
                svg.contains("class=\"label-bg\""),
                "{name} sketch pill fill"
            );
            assert!(
                svg.contains("class=\"label-border\""),
                "{name} sketch pill border"
            );
        } else {
            assert!(svg.contains("class=\"cluster\""), "{name} crisp cluster");
        }
        let png = engine.render_png(&d, &l, 1.0).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    }

    let term = Engine::new().with_theme(get_theme("terminal").unwrap());
    let tl = term.layout(&d);
    let ts = term.scene(&d, &tl);
    let shape = ts
        .clusters
        .iter()
        .find(|c| c.id.as_deref() == Some("Core"))
        .unwrap();
    assert!(matches!(shape.geometry, DrawGeometry::Rect { rx, .. } if rx == 0.0));
    assert!(ts.cluster_dots.is_some());
    let title = ts
        .texts
        .iter()
        .find(|t| t.id.as_deref() == Some("Core:title"))
        .unwrap();
    assert_eq!(title.label_radius, 0.0);
}

#[test]
fn edge_labels_render_as_contrast_safe_pills() {
    let src =
        "flowchart TB\nA{Approved?} -->|Yes approved| B[Archive]\nA -.->|Needs revision| C[Edit]";
    let d = parse(src).unwrap();
    let fonts = FontSet::embedded();

    for theme in builtin_themes() {
        let engine = Engine::new().with_theme(theme.clone());
        let l = engine.layout(&d);
        let scene = engine.scene(&d, &l);
        let labels: Vec<_> = scene
            .texts
            .iter()
            .filter(|t| t.id.as_deref().is_some_and(|id| id.starts_with("edge:")))
            .collect();
        assert_eq!(labels.len(), 2, "{} edge labels", theme.name);
        for t in labels {
            assert!(
                t.background.is_some_and(|c| c.a >= 230),
                "{} label bg",
                theme.name
            );
            if theme.name == "default" {
                assert_eq!(t.label_pad_x, 0.0);
                assert_eq!(t.label_pad_y, 0.0);
            } else {
                assert!(
                    t.label_pad_x >= t.label_pad_y + 3.0,
                    "{} pill x padding",
                    theme.name
                );
                if theme.name == "terminal" {
                    assert_eq!(t.label_radius, 0.0);
                } else if theme.name == "blueprint" {
                    assert!(t.label_radius >= 5.0);
                } else {
                    assert!(t.label_radius >= 8.5, "{} pill radius", theme.name);
                }
            }
        }
        let report = engine.lint(&d, &l);
        assert!(
            !report.issues.iter().any(|i| i.rule == "low_contrast"),
            "{} pill contrast:\n{}",
            theme.name,
            report.to_text()
        );
        let svg = engine.render_svg(&d, &l);
        if theme.style.is_hand_drawn() {
            assert!(
                svg.contains("class=\"label-border\""),
                "{} sketch pill",
                theme.name
            );
        }
        let _ = fonts;
    }
}

#[test]
fn theme_variables_configure_cluster_radius_header_alignment_and_label_radius() {
    let src = r##"%%{init: {"theme": "editorial", "themeVariables": {"clusterRadius": "16px", "clusterHeaderLeft": "false", "labelRadius": "7px"}}}%%
flowchart TB
subgraph S[Group]
A[One] -->|go| B[Two]
end"##;
    let engine = Engine::new();
    let d = engine.parse(src).unwrap();
    let theme = engine.theme_for(&d);
    assert_eq!(theme.cluster_radius, 16.0);
    assert!(!theme.cluster_header_left);
    assert_eq!(theme.label_radius, 7.0);
    let l = engine.layout(&d);
    let cl = &l.clusters["S"];
    let centered_x = cl.rect.x + (cl.rect.width - cl.title_text.width) * 0.5;
    assert!((cl.title_origin.x - centered_x).abs() < 0.05);
    let scene = engine.scene(&d, &l);
    let shape = scene
        .clusters
        .iter()
        .find(|c| c.id.as_deref() == Some("S"))
        .unwrap();
    assert!(matches!(shape.geometry, DrawGeometry::Rect { rx, .. } if (rx - 16.0).abs() < 1e-6));
}
