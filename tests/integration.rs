use grf::ast::{ArrowHead, Direction, EdgeLine, NodeShape};
use grf::{build_scene, layout, lint, parse, render_png, render_svg, Engine, FontSet};
use std::path::PathBuf;

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn load_fixture(name: &str) -> String {
    std::fs::read_to_string(fixture_dir().join(name))
        .unwrap_or_else(|e| panic!("failed to read fixture {name}: {e}"))
}

fn all_fixtures() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(fixture_dir())
        .unwrap()
        .filter_map(|e| {
            let p = e.ok()?.path();
            if p.extension()?.to_str()? == "mmd" {
                p.file_name()?.to_str().map(str::to_string)
            } else {
                None
            }
        })
        .collect();
    names.sort();
    names
}

#[test]
fn parser_all_shapes_and_headers() {
    let d = parse(&load_fixture("02_all_shapes.mmd")).unwrap();
    assert_eq!(d.direction, Direction::TB);
    assert_eq!(d.nodes.len(), 14);
    assert_eq!(d.subgraphs.len(), 2);
    let expected = [
        ("Bare", NodeShape::Rect),
        ("Rect", NodeShape::Rect),
        ("Round", NodeShape::Round),
        ("Stadium", NodeShape::Stadium),
        ("Sub", NodeShape::Subroutine),
        ("Cyl", NodeShape::Cylinder),
        ("Circ", NodeShape::Circle),
        ("Flag", NodeShape::Asymmetric),
        ("Dia", NodeShape::Diamond),
        ("Hex", NodeShape::Hexagon),
        ("Para", NodeShape::Parallelogram),
        ("ParaAlt", NodeShape::ParallelogramAlt),
        ("Trap", NodeShape::Trapezoid),
        ("TrapAlt", NodeShape::TrapezoidAlt),
    ];
    for (id, shape) in expected {
        let n = d.nodes.iter().find(|n| n.id == id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(n.shape, shape, "wrong shape for {id}");
    }

    let g = parse("graph TD; A-->B").unwrap();
    assert_eq!(g.direction, Direction::TD);
    let g = parse("flowchart BT\nA-->B").unwrap();
    assert_eq!(g.direction, Direction::BT);
    let g = parse("flowchart RL\nA-->B").unwrap();
    assert_eq!(g.direction, Direction::RL);
    let g = parse("flowchart LR\nA-->B").unwrap();
    assert_eq!(g.direction, Direction::LR);
}

#[test]
fn parser_entities_labels_and_chains() {
    let src = r#"
%% comment line
flowchart TB
    A["Rock &amp; Roll &lt;tag&gt; #9829; &#x2713;<br/>第二行"] -- 批准 &amp; 审核 --> B{OK?}
    B -. 重试 .-> C[(DB)]
    B ==>|fast path| D[[Sub]]
    A & C --> D & E[End]; E --- F
    F -.- G; F ==> H; G --o I; H --x J; I <--> J
"#;
    let d = parse(src).unwrap();
    let a = d.nodes.iter().find(|n| n.id == "A").unwrap();
    assert_eq!(a.label, "Rock & Roll <tag> ♥ ✓\n第二行");
    assert_eq!(d.edges[0].label.as_deref(), Some("批准 & 审核"));
    assert_eq!(d.edges[0].line, EdgeLine::Solid);
    assert_eq!(d.edges[0].head_end, ArrowHead::Arrow);
    assert_eq!(d.edges[1].line, EdgeLine::Dotted);
    assert_eq!(d.edges[1].label.as_deref(), Some("重试"));
    assert_eq!(d.edges[2].line, EdgeLine::Thick);
    assert_eq!(d.edges[2].label.as_deref(), Some("fast path"));
    // A & C --> D & E expands to 4 edges.
    let group_edges: Vec<_> = d.edges.iter().filter(|e| ["A", "C"].contains(&e.from.as_str()) && ["D", "E"].contains(&e.to.as_str())).collect();
    assert_eq!(group_edges.len(), 4);
    let bi = d.edges.iter().find(|e| e.from == "I" && e.to == "J").unwrap();
    assert_eq!(bi.head_start, ArrowHead::Arrow);
    assert_eq!(bi.head_end, ArrowHead::Arrow);
    let circ = d.edges.iter().find(|e| e.from == "G" && e.to == "I").unwrap();
    assert_eq!(circ.head_end, ArrowHead::Circle);
    let cross = d.edges.iter().find(|e| e.from == "H" && e.to == "J").unwrap();
    assert_eq!(cross.head_end, ArrowHead::Cross);
}

#[test]
fn parser_nested_subgraphs_and_styles() {
    let d = parse(&load_fixture("03_nested_subgraphs.mmd")).unwrap();
    assert_eq!(d.subgraphs.len(), 3);
    let backend = d.subgraphs.iter().find(|s| s.id == "Backend").unwrap();
    assert_eq!(backend.title, "Backend Services");
    assert_eq!(backend.direction, Some(Direction::LR));
    let storage = d.subgraphs.iter().find(|s| s.id == "Storage").unwrap();
    assert_eq!(storage.parent.as_deref(), Some("Backend"));
    assert_eq!(storage.direction, Some(Direction::TB));
    // Edge Backend -> Notify references a subgraph ID without creating a phantom node.
    assert!(!d.nodes.iter().any(|n| n.id == "Backend"));
    assert!(d.edges.iter().any(|e| e.from == "Backend" && e.to == "Notify"));

    let styled = parse(&load_fixture("09_styling_edges.mmd")).unwrap();
    let a_style = styled.node_style("A");
    assert_eq!(a_style.fill.as_deref(), Some("#dcfce7"));
    assert_eq!(a_style.stroke_width, Some(2.0));
    let d_style = styled.node_style("D");
    assert_eq!(d_style.fill.as_deref(), Some("#fef3c7"));
    let b_style = styled.node_style("B");
    assert_eq!(b_style.fill.as_deref(), Some("#e0f2fe"));
    assert_eq!(styled.edge_styles[&1].stroke.as_deref(), Some("#dc2626"));
    assert_eq!(styled.edge_styles[&3].stroke_dasharray.as_deref(), Some("6 3"));
}

#[test]
fn parser_init_config() {
    let d = parse(&load_fixture("11_init_config.mmd")).unwrap();
    assert_eq!(d.config.node_spacing, 60.0);
    assert_eq!(d.config.rank_spacing, 65.0);
    assert_eq!(d.config.curve, "basis");
    assert_eq!(d.config.font_size, 15.0);
    assert_eq!(d.edges.len(), 4);
}

#[test]
fn parser_subgraph_without_id_and_direction_variants() {
    let d = parse("flowchart LR\nsubgraph My Cluster\n direction TB\n A --> B\nend\nC --> A").unwrap();
    assert_eq!(d.subgraphs.len(), 1);
    assert_eq!(d.subgraphs[0].title, "My Cluster");
    assert_eq!(d.effective_direction(Some("My Cluster")), Direction::TB);
}

#[test]
fn layout_invariants_all_fixtures() {
    let engine = Engine::new();
    for name in all_fixtures() {
        let src = load_fixture(&name);
        let d = engine.parse(&src).unwrap();
        let l = engine.layout(&d);
        let report = engine.lint(&d, &l);
        assert_eq!(
            report.summary.errors, 0,
            "fixture {name} produced lint errors: {}",
            report.to_text()
        );

        // Orientation invariant on non-reversed single-scope edges.
        for e in &l.edges {
            let (Some(a), Some(b)) = (l.nodes.get(&e.from), l.nodes.get(&e.to)) else {
                continue;
            };
            if a.scope != b.scope {
                continue;
            }
            let dir = d.effective_direction(a.scope.as_deref());
            let ca = a.rect.center();
            let cb = b.rect.center();
            match dir {
                Direction::LR => assert!(cb.x >= ca.x - 1.0 || e.reversed_for_layout, "{name}: LR violated"),
                Direction::RL => assert!(cb.x <= ca.x + 1.0 || e.reversed_for_layout, "{name}: RL violated"),
                Direction::TB | Direction::TD => assert!(cb.y >= ca.y - 1.0 || e.reversed_for_layout, "{name}: TB violated"),
                Direction::BT => assert!(cb.y <= ca.y + 1.0 || e.reversed_for_layout, "{name}: BT violated"),
            }
        }

        // Subgraph containment invariant.
        for nl in l.nodes.values() {
            if let Some(parent) = &nl.scope {
                let cl = &l.clusters[parent];
                assert!(
                    cl.rect.contains_rect(&nl.rect),
                    "{name}: node {} outside cluster {}",
                    nl.id, parent
                );
            }
        }
    }
}

#[test]
fn clean_fixtures_have_zero_lint_false_positives() {
    let clean_fixtures = [
        "02_all_shapes.mmd",
        "03_nested_subgraphs.mmd",
        "04_cjk_mixed.mmd",
        "06_direction_bt.mmd",
        "08_dense_fan.mmd",
        "11_init_config.mmd",
    ];
    for name in clean_fixtures {
        let src = load_fixture(name);
        let d = parse(&src).unwrap();
        let l = layout(&d);
        let r = lint(&d, &l);
        assert!(
            r.clean,
            "expected zero lint issues on {name}, got:\n{}",
            r.to_text()
        );
    }
}

#[test]
fn deterministic_svg_and_png_across_runs() {
    for name in ["03_nested_subgraphs.mmd", "04_cjk_mixed.mmd", "08_dense_fan.mmd"] {
        let src = load_fixture(name);
        let d = parse(&src).unwrap();
        let l1 = layout(&d);
        let svg1 = render_svg(&d, &l1);
        let png1 = render_png(&d, &l1, 2.0).unwrap();
        for _ in 0..4 {
            let d2 = parse(&src).unwrap();
            let l2 = layout(&d2);
            assert_eq!(svg1, render_svg(&d2, &l2), "SVG nondeterminism on {name}");
            assert_eq!(png1, render_png(&d2, &l2, 2.0).unwrap(), "PNG nondeterminism on {name}");
        }
    }
}

#[test]
fn svg_and_png_outputs_valid_for_all_fixtures() {
    for name in all_fixtures() {
        let src = load_fixture(&name);
        let d = parse(&src).unwrap();
        let l = layout(&d);
        let scene = build_scene(&d, &l);
        let svg = render_svg(&d, &l);
        assert!(svg.starts_with("<svg xmlns="));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert_eq!(svg.matches("<svg").count(), svg.matches("</svg>").count());
        assert_eq!(svg.matches("<g ").count(), svg.matches("</g>").count());
        assert!(!svg.contains("&amp;amp;"), "double-escaped XML in {name}");

        let scale = 1.5;
        let png = render_png(&d, &l, scale).unwrap();
        assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n", "bad PNG magic on {name}");
        let w = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(png[20..24].try_into().unwrap());
        assert_eq!(w, (scene.width * scale).ceil() as u32);
        assert_eq!(h, (scene.height * scale).ceil() as u32);
        let mut pos = 8usize;
        let mut saw_ihdr = false;
        let mut idat = Vec::new();
        while pos + 12 <= png.len() {
            let clen = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
            let ctype = &png[pos + 4..pos + 8];
            let cdata = &png[pos + 8..pos + 8 + clen];
            match ctype {
                b"IHDR" => {
                    assert_eq!(u32::from_be_bytes(cdata[0..4].try_into().unwrap()), w);
                    assert_eq!(u32::from_be_bytes(cdata[4..8].try_into().unwrap()), h);
                    assert_eq!(cdata[8], 8);
                    assert_eq!(cdata[9], 6);
                    saw_ihdr = true;
                }
                b"IDAT" => idat.extend_from_slice(cdata),
                _ => {}
            }
            pos += 12 + clen;
        }
        assert!(saw_ihdr, "missing IHDR");
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&idat).expect("valid zlib IDAT");
        assert_eq!(raw.len(), (w as usize * 4 + 1) * h as usize);
        let stride = w as usize * 4 + 1;
        let has_ink = (0..h as usize).any(|r| {
            raw[r * stride + 1..(r + 1) * stride]
                .as_chunks::<4>().0.iter()
                .any(|px| px[0] < 200 || px[1] < 200)
        });
        assert!(has_ink, "expected rendered ink pixels");
    }
}

#[test]
fn font_strategy_no_default_features_fallback() {
    let empty = FontSet::empty();
    assert_eq!(empty.glyph_advance_em('中'), 1.0);
    assert_eq!(empty.glyph_advance_em('。'), 1.0);
    assert!((empty.glyph_advance_em('a') - 0.6).abs() < 1e-6);
    assert_eq!(empty.glyph_advance_em('\u{0301}'), 0.0);
    let embedded = FontSet::embedded();
    assert!((embedded.glyph_advance_em('中') - 1.0).abs() < 1e-6);
    // Widths agree between empty fallback and embedded CJK for full-width ideographs.
    assert_eq!(
        empty.measure_str("中文测试", 16.0),
        embedded.measure_str("中文测试", 16.0)
    );
}

#[test]
fn crossing_minimization_improves_tangled_graph() {
    let src = "flowchart TB\nA --> D\nA --> E\nB --> C\nB --> D\nC --> F\nD --> G\nE --> F";
    let d = parse(src).unwrap();
    let l = layout(&d);
    let r = lint(&d, &l);
    assert!(r.summary.total_edge_crossings <= 1);
    assert_eq!(r.summary.errors, 0);
}
