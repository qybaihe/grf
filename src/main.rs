mod cli;
mod doctor;
mod mcp;
mod setup;

fn main() -> std::process::ExitCode {
    cli::run(std::env::args())
}
