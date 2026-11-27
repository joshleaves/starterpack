use std::process::ExitCode;

use log::LevelFilter;
use usage_rs::Run;

mod cli;
mod errors;
mod manifest;
mod pack_definition;
mod pack_file;
mod pack_id;
mod repository;
mod variables;

fn main() -> ExitCode {
  let cli = cli::StarterPackCli::parse();
  let level = match cli.verbose {
    0 => LevelFilter::Warn,
    1 => LevelFilter::Info,
    2 => LevelFilter::Debug,
    _ => LevelFilter::Trace,
  };
  env_logger::Builder::new()
    .filter_module("starterpack", level)
    .format_timestamp(None)
    .format_target(false)
    .init();

  match cli.command.run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(err) => {
      eprintln!("✗ {err}");
      ExitCode::FAILURE
    }
  }
}
