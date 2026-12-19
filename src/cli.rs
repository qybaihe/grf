use grf::theme::{builtin_themes, get_theme, parse_theme_file};
use grf::{Engine, FontSet, Theme, ThemeStyle};
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = r#"grf — pure-Rust Mermaid flowchart renderer & geometry linter

USAGE:
    grf render <input.mmd> [-o <out.svg|out.png>] [--format svg|png] [--scale N] [--lint]
                           [--theme <name>] [--theme-file <custom.json>] [--seed <u64>]
    grf batch <out_dir> <input1.mmd> [input2.mmd ...] [--format svg|png|both] [--scale N]
                           [--theme <name>] [--theme-file <custom.json>] [--seed <u64>]
    grf themes [list]     List all built-in themes and aliases (English + 中文)
    grf lint <input.mmd> [--format text|json]
    grf --lint <input.mmd> [--format text|json]

ARGS:
    <input.mmd>           Path to a Mermaid flowchart file, or '-' for stdin

OPTIONS:
    -o, --output <PATH>   Output file path ('-' for stdout). Defaults to stdout for SVG
                          and <input>.png for PNG.
        --format <FMT>    render: svg | png (inferred from -o extension if omitted)
                          batch:  svg | png | both (default: svg)
                          lint:   text | json (default: text)
        --scale <N>       PNG raster scale factor (default: 2.0)
        --lint            Also run geometry lint during `render` (report on stderr)
        --font <PATH>     Load an extra .ttf/.otf/.ttc font (e.g. full CJK or LXGW WenKai)
        --theme <NAME>    Built-in theme preset (editorial, zinc-light, tokyo-night,
                          catppuccin-mocha, github-dark, sketch, sketch-dark, terminal,
                          cjk-editorial, cjk-ink, ...; run `grf themes` for all 22).
                          Overrides %%{init}%% theme; legacy names work as aliases.
        --theme-file <P>  Custom theme JSON (bg+fg two-color derivation, or extends a preset)
        --seed <U64>      Deterministic seed for hand-drawn sketch strokes
    -h, --help            Print help
    -V, --version         Print version

EXIT CODES:
    0   Success (and no lint errors)
    1   Lint reported geometry errors
    2   Parse, IO, or CLI usage error
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Render,
    Batch,
    Lint,
    Themes,
    Help,
    Version,
}

struct Args {
    cmd: Command,
    input: Option<String>,
    batch_args: Vec<String>,
    output: Option<String>,
    format: Option<String>,
    scale: f64,
    lint: bool,
    fonts: Vec<String>,
    theme: Option<String>,
    theme_file: Option<String>,
    seed: Option<u64>,
}

pub fn run<I, S>(args: I) -> ExitCode
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let raw: Vec<String> = args.into_iter().map(Into::into).skip(1).collect();
    let parsed = match parse_args(&raw) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("error: {msg}\n\nRun `grf --help` for usage.");
            return ExitCode::from(2);
        }
    };
    match parsed.cmd {
        Command::Help => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Command::Version => {
            println!("grf {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Command::Themes => {
            print_themes();
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    if parsed.cmd == Command::Batch {
        return run_batch(&parsed);
    }

    let Some(input_path) = &parsed.input else {
        eprintln!("error: missing <input.mmd>\n\nRun `grf --help` for usage.");
        return ExitCode::from(2);
    };

    let source = match read_input(input_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed to read `{input_path}`: {e}");
            return ExitCode::from(2);
        }
    };

    let engine = match build_engine(&parsed) {
        Ok(e) => e,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::from(2);
        }
    };

    let diagram = match engine.parse(&source) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let layout = engine.layout(&diagram);

    match parsed.cmd {
        Command::Lint => {
            let report = engine.lint(&diagram, &layout);
            let json = parsed.format.as_deref() == Some("json");
            if json {
                println!("{}", report.to_json_pretty());
            } else {
                print!("{}", report.to_text());
            }
            if report.summary.errors > 0 {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Command::Render => {
            let lint_report = if parsed.lint {
                let report = engine.lint(&diagram, &layout);
                if parsed.format.as_deref() == Some("json") && parsed.output.is_none() {
                    eprintln!("{}", report.to_text());
                } else {
                    eprint!("{}", report.to_text());
                }
                Some(report)
            } else {
                None
            };

            let fmt = match resolve_render_format(&parsed) {
                Ok(f) => f,
                Err(msg) => {
                    eprintln!("error: {msg}");
                    return ExitCode::from(2);
                }
            };

            let result = match fmt {
                "svg" => engine.render_svg(&diagram, &layout).into_bytes(),
                "png" => match engine.render_png(&diagram, &layout, parsed.scale) {
                    Ok(bytes) => bytes,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::from(2);
                    }
                },
                _ => unreachable!(),
            };

            let out_path = parsed.output.clone().unwrap_or_else(|| {
                if fmt == "svg" {
                    "-".to_string()
                } else if input_path == "-" {
                    "out.png".to_string()
                } else {
                    let p = Path::new(input_path);
                    p.with_extension("png").to_string_lossy().into_owned()
                }
            });

            if let Err(e) = write_output(&out_path, &result) {
                eprintln!("error: failed to write `{out_path}`: {e}");
                return ExitCode::from(2);
            }

            if let Some(report) = lint_report {
                if report.summary.errors > 0 {
                    return ExitCode::from(1);
                }
            }
            ExitCode::SUCCESS
        }
        _ => unreachable!(),
    }
}

fn run_batch(args: &Args) -> ExitCode {
    if args.batch_args.len() < 2 {
        eprintln!("error: `grf batch` requires <out_dir> and at least one <input.mmd>");
        return ExitCode::from(2);
    }
    let fmt = args.format.as_deref().unwrap_or("svg");
    if !matches!(fmt, "svg" | "png" | "both") {
        eprintln!("error: unsupported batch format `{fmt}` (expected svg|png|both)");
        return ExitCode::from(2);
    }
    let out_dir = Path::new(&args.batch_args[0]);
    if let Err(e) = std::fs::create_dir_all(out_dir) {
        eprintln!("error: failed to create output directory `{out_dir:?}`: {e}");
        return ExitCode::from(2);
    }
    let engine = match build_engine(args) {
        Ok(e) => e,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::from(2);
        }
    };
    for input_path in &args.batch_args[1..] {
        let source = match read_input(input_path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error: failed to read `{input_path}`: {e}");
                return ExitCode::from(2);
            }
        };
        let diagram = match engine.parse(&source) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("error: {input_path}: {e}");
                return ExitCode::from(2);
            }
        };
        let layout = engine.layout(&diagram);
        let stem = Path::new(input_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("diagram");
        if fmt == "svg" || fmt == "both" {
            let out = out_dir.join(format!("{stem}.svg"));
            if let Err(e) = write_output(&out.to_string_lossy(), engine.render_svg(&diagram, &layout).as_bytes()) {
                eprintln!("error: failed to write `{out:?}`: {e}");
                return ExitCode::from(2);
            }
        }
        if fmt == "png" || fmt == "both" {
            let out = out_dir.join(format!("{stem}.png"));
            match engine.render_png(&diagram, &layout, args.scale) {
                Ok(bytes) => {
                    if let Err(e) = write_output(&out.to_string_lossy(), &bytes) {
                        eprintln!("error: failed to write `{out:?}`: {e}");
                        return ExitCode::from(2);
                    }
                }
                Err(e) => {
                    eprintln!("error: {input_path}: {e}");
                    return ExitCode::from(2);
                }
            }
        }
    }
    ExitCode::SUCCESS
}

fn resolve_theme_override(args: &Args) -> Result<Option<Theme>, String> {
    if args.theme.is_none() && args.theme_file.is_none() && args.seed.is_none() {
        return Ok(None);
    }
    let base = match &args.theme {
        Some(name) => Some(get_theme(name).ok_or_else(|| {
            let names: Vec<&str> = builtin_themes().iter().map(|t| t.name).collect();
            format!("unknown theme `{name}` (available: {})", names.join(", "))
        })?),
        None => None,
    };
    let mut theme = match &args.theme_file {
        Some(path) => {
            let raw = std::fs::read_to_string(path)
                .map_err(|e| format!("failed to read theme file `{path}`: {e}"))?;
            parse_theme_file(&raw, base.as_ref())?
        }
        None => match base {
            Some(t) => t,
            None => {
                if let Some(seed) = args.seed {
                    Theme::default().with_seed(seed)
                } else {
                    Theme::default()
                }
            }
        },
    };
    if let Some(seed) = args.seed {
        theme = theme.with_seed(seed);
    }
    Ok(Some(theme))
}

fn build_engine(args: &Args) -> Result<Engine, String> {
    let mut fonts = FontSet::embedded();
    for font_path in &args.fonts {
        let bytes = std::fs::read(font_path)
            .map_err(|e| format!("failed to read font `{font_path}`: {e}"))?;
        fonts
            .add_font_bytes(&bytes)
            .map_err(|e| format!("failed to load font `{font_path}`: {e}"))?;
    }
    let mut engine = Engine::with_fonts(fonts);
    if let Some(theme) = resolve_theme_override(args)? {
        engine = engine.with_theme(theme);
    }
    Ok(engine)
}

fn print_themes() {
    use grf::theme::ThemeFamily;
    println!("Built-in grf themes / 内置主题 (use `grf render <file> --theme <name>`):");
    let themes = builtin_themes();
    for family in ThemeFamily::ALL {
        println!("\n{} / {}", family.title_en(), family.title_zh());
        for t in themes.iter().filter(|t| t.family == family) {
            let kind = match t.style {
                ThemeStyle::HandDrawn(_) => "hand-drawn",
                ThemeStyle::Crisp => "crisp",
            };
            let aliases = if t.aliases.is_empty() {
                String::new()
            } else {
                format!(" (aliases: {})", t.aliases.join(", "))
            };
            let c = t.contrast_report();
            let badge = if c.passes_wcag() { "WCAG AA" } else { "legacy" };
            println!(
                "  {:<18} [{}, {}]{}",
                t.name,
                t.mode_badge(),
                kind,
                aliases
            );
            println!("      EN: {}", t.description_en);
            println!("      中文: {}", t.description_zh);
            println!(
                "      {} · text {:.1}:1 · edge-label {:.1}:1 · border {:.1}:1 · line {:.1}:1",
                badge, c.node_text, c.edge_text, c.node_border, c.connector
            );
        }
    }
}

fn resolve_render_format(args: &Args) -> Result<&'static str, String> {
    if let Some(f) = &args.format {
        return match f.as_str() {
            "svg" => Ok("svg"),
            "png" => Ok("png"),
            other => Err(format!("unsupported render format `{other}` (expected svg|png)")),
        };
    }
    if let Some(out) = &args.output {
        let lower = out.to_ascii_lowercase();
        if lower.ends_with(".png") {
            return Ok("png");
        }
        if lower.ends_with(".svg") {
            return Ok("svg");
        }
        if out != "-" {
            return Err(format!(
                "cannot infer format from output `{out}`; pass --format svg|png"
            ));
        }
    }
    Ok("svg")
}

fn read_input(path: &str) -> std::io::Result<String> {
    if path == "-" {
        use std::io::Read;
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf)?;
        Ok(buf)
    } else {
        std::fs::read_to_string(path)
    }
}

fn write_output(path: &str, bytes: &[u8]) -> std::io::Result<()> {
    if path == "-" {
        use std::io::Write;
        let mut stdout = std::io::stdout().lock();
        stdout.write_all(bytes)?;
        stdout.flush()
    } else {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(path, bytes)
    }
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut args = Args {
        cmd: Command::Render,
        input: None,
        batch_args: Vec::new(),
        output: None,
        format: None,
        scale: 2.0,
        lint: false,
        fonts: Vec::new(),
        theme: None,
        theme_file: None,
        seed: None,
    };
    let mut cmd_set = false;
    let mut i = 0;
    while i < raw.len() {
        let a = raw[i].as_str();
        match a {
            "-h" | "--help" | "help" => {
                args.cmd = Command::Help;
                return Ok(args);
            }
            "-V" | "--version" => {
                args.cmd = Command::Version;
                return Ok(args);
            }
            "render" if !cmd_set && args.input.is_none() => {
                args.cmd = Command::Render;
                cmd_set = true;
            }
            "lint" if !cmd_set && args.input.is_none() => {
                args.cmd = Command::Lint;
                cmd_set = true;
            }
            "batch" if !cmd_set && args.input.is_none() => {
                args.cmd = Command::Batch;
                cmd_set = true;
            }
            "themes" if !cmd_set && args.input.is_none() => {
                args.cmd = Command::Themes;
                cmd_set = true;
            }
            "list" if args.cmd == Command::Themes => {}
            "--lint" => {
                if !cmd_set && args.input.is_none() {
                    args.cmd = Command::Lint;
                    cmd_set = true;
                } else {
                    args.lint = true;
                }
            }
            "-o" | "--output" => {
                i += 1;
                let val = raw.get(i).ok_or_else(|| format!("missing value for `{a}`"))?;
                args.output = Some(val.clone());
            }
            "--format" => {
                i += 1;
                let val = raw.get(i).ok_or_else(|| "missing value for `--format`".to_string())?;
                args.format = Some(val.clone());
            }
            "--scale" => {
                i += 1;
                let val = raw.get(i).ok_or_else(|| "missing value for `--scale`".to_string())?;
                args.scale = val
                    .parse::<f64>()
                    .map_err(|_| format!("invalid --scale value `{val}`"))?;
            }
            "--font" => {
                i += 1;
                let val = raw.get(i).ok_or_else(|| "missing value for `--font`".to_string())?;
                args.fonts.push(val.clone());
            }
            "--theme" => {
                i += 1;
                let val = raw.get(i).ok_or_else(|| "missing value for `--theme`".to_string())?;
                args.theme = Some(val.clone());
            }
            "--theme-file" => {
                i += 1;
                let val = raw.get(i).ok_or_else(|| "missing value for `--theme-file`".to_string())?;
                args.theme_file = Some(val.clone());
            }
            "--seed" => {
                i += 1;
                let val = raw.get(i).ok_or_else(|| "missing value for `--seed`".to_string())?;
                args.seed = Some(val.parse::<u64>().map_err(|_| format!("invalid --seed value `{val}`"))?);
            }
            s if s.starts_with("--format=") => {
                args.format = Some(s["--format=".len()..].to_string());
            }
            s if s.starts_with("--scale=") => {
                let val = &s["--scale=".len()..];
                args.scale = val
                    .parse::<f64>()
                    .map_err(|_| format!("invalid --scale value `{val}`"))?;
            }
            s if s.starts_with("--font=") => {
                args.fonts.push(s["--font=".len()..].to_string());
            }
            s if s.starts_with("--theme=") => {
                args.theme = Some(s["--theme=".len()..].to_string());
            }
            s if s.starts_with("--theme-file=") => {
                args.theme_file = Some(s["--theme-file=".len()..].to_string());
            }
            s if s.starts_with("--seed=") => {
                let val = &s["--seed=".len()..];
                args.seed = Some(val.parse::<u64>().map_err(|_| format!("invalid --seed value `{val}`"))?);
            }
            s if s.starts_with("--output=") => {
                args.output = Some(s["--output=".len()..].to_string());
            }
            "-" => {
                if args.input.is_some() {
                    return Err("multiple input files specified".to_string());
                }
                args.input = Some("-".to_string());
            }
            s if s.starts_with('-') => {
                return Err(format!("unknown option `{s}`"));
            }
            positional => {
                if args.cmd == Command::Batch {
                    args.batch_args.push(positional.to_string());
                } else {
                    if args.input.is_some() {
                        return Err(format!("unexpected extra argument `{positional}`"));
                    }
                    args.input = Some(positional.to_string());
                    if !cmd_set {
                        args.cmd = Command::Render;
                        cmd_set = true;
                    }
                }
            }
        }
        i += 1;
    }
    if !cmd_set {
        args.cmd = Command::Help;
    }
    if args.cmd == Command::Lint {
        if let Some(f) = &args.format {
            if f != "text" && f != "json" {
                return Err(format!("unsupported lint format `{f}` (expected text|json)"));
            }
        }
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_render_args() {
        let a = parse_args(&v(&["render", "in.mmd", "-o", "out.png", "--scale", "3", "--lint"])).unwrap();
        assert_eq!(a.cmd, Command::Render);
        assert_eq!(a.input.as_deref(), Some("in.mmd"));
        assert_eq!(a.output.as_deref(), Some("out.png"));
        assert_eq!(a.scale, 3.0);
        assert!(a.lint);
    }

    #[test]
    fn parses_lint_alias() {
        let a = parse_args(&v(&["--lint", "in.mmd", "--format", "json"])).unwrap();
        assert_eq!(a.cmd, Command::Lint);
        assert_eq!(a.input.as_deref(), Some("in.mmd"));
        assert_eq!(a.format.as_deref(), Some("json"));
    }
}
