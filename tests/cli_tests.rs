use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_grf")
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn scratch_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("grf-test-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cli_render_svg_and_png() {
    let dir = scratch_dir("render");
    let svg_out = dir.join("out.svg");
    let png_out = dir.join("out.png");
    let input = fixture("03_nested_subgraphs.mmd");

    let status = Command::new(bin())
        .args([
            "render",
            input.to_str().unwrap(),
            "-o",
            svg_out.to_str().unwrap(),
            "--lint",
        ])
        .status()
        .unwrap();
    assert!(status.success());
    let svg = std::fs::read_to_string(&svg_out).unwrap();
    assert!(svg.contains("<svg"));

    let status = Command::new(bin())
        .args([
            "render",
            input.to_str().unwrap(),
            "-o",
            png_out.to_str().unwrap(),
            "--scale",
            "2",
        ])
        .status()
        .unwrap();
    assert!(status.success());
    let png = std::fs::read(&png_out).unwrap();
    assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_lint_text_json_and_alias() {
    let input = fixture("08_dense_fan.mmd");
    let out = Command::new(bin())
        .args(["lint", input.to_str().unwrap(), "--format", "json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["clean"], true);

    let alias = Command::new(bin())
        .args(["--lint", input.to_str().unwrap(), "--format", "json"])
        .output()
        .unwrap();
    assert!(alias.status.success());
    assert_eq!(out.stdout, alias.stdout);

    let text = Command::new(bin())
        .args(["lint", input.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(text.status.success());
    assert!(String::from_utf8_lossy(&text.stdout).contains("grf lint: clean"));
}

#[test]
fn cli_batch_svg_and_both() {
    let dir = scratch_dir("batch");
    let out_dir = dir.join("out");
    let f1 = fixture("03_nested_subgraphs.mmd");
    let f2 = fixture("04_cjk_mixed.mmd");
    let status = Command::new(bin())
        .args([
            "batch",
            out_dir.to_str().unwrap(),
            f1.to_str().unwrap(),
            f2.to_str().unwrap(),
            "--format",
            "both",
            "--scale",
            "1",
        ])
        .status()
        .unwrap();
    assert!(status.success());
    for stem in ["03_nested_subgraphs", "04_cjk_mixed"] {
        assert!(out_dir.join(format!("{stem}.svg")).exists());
        assert!(out_dir.join(format!("{stem}.png")).exists());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_parse_error_and_usage_exit_codes() {
    let dir = scratch_dir("bad");
    let bad = dir.join("bad.mmd");
    std::fs::write(&bad, "not_a_diagram\nA --> B\n").unwrap();
    let out = Command::new(bin())
        .args(["render", bad.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));

    let out = Command::new(bin())
        .args(["render", "--unknown-flag"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));

    let help = Command::new(bin()).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("USAGE:"));
    let _ = std::fs::remove_dir_all(&dir);
}
