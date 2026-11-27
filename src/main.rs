use std::process::ExitCode;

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
  match cli::StarterPackCli::parse().command.run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(err) => {
      eprintln!("✗ {err}");
      ExitCode::FAILURE
    }
  }
}
