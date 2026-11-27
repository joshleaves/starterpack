use std::io;
use std::io::IsTerminal;
use std::io::Write;
use std::path::Path;
use std::process::Command;

use indexmap::IndexMap;
use serde::Deserialize;

use crate::errors::StarterpackError;
use crate::pack_file::PackFile;
use crate::repository::Repository;
use crate::repository::RepositoryFile;
use crate::variables::Variables;

/// Declarations from a pack's `pack.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackDefinition {
  pub description: Option<String>,
  #[serde(default = "default_prefix")]
  pub prefix: String,
  #[serde(default = "default_suffix")]
  pub suffix: String,
  #[serde(default)]
  pub variables: IndexMap<String, String>,
  #[serde(default)]
  pub binary_files: Vec<String>,
  #[serde(default)]
  pub commands_add: Vec<Vec<String>>,
  #[serde(default)]
  pub commands_update: Vec<Vec<String>>,
}

/// Command phase selected from a pack definition.
#[derive(Clone, Copy)]
pub enum CommandsType {
  Add,
  Update,
}

impl PackDefinition {
  /// Validates all destinations, then writes each file from the source snapshot.
  pub fn write_files(
    &self,
    sources: Vec<RepositoryFile>,
    root: &Path,
    repository: &Repository,
    variables: &Variables,
  ) -> Result<usize, StarterpackError> {
    let files: Vec<PackFile> = sources
      .into_iter()
      .map(|source| PackFile::new(source, variables))
      .collect::<Result<_, _>>()?;
    let staging = tempfile::tempdir().map_err(StarterpackError::PackStaging)?;
    for (written, file) in files.iter().enumerate() {
      if let Err(error) = file.write(root, staging.path(), repository, self, variables) {
        return Err(StarterpackError::PackApply(written, Box::new(error)));
      }
    }
    Ok(files.len())
  }

  /// Proposes and runs a pack's commands in order.
  pub fn prompt_commands(
    &self,
    command_type: CommandsType,
    variables: &Variables,
  ) -> Result<(), StarterpackError> {
    let commands = match command_type {
      CommandsType::Add => &self.commands_add,
      CommandsType::Update => &self.commands_update,
    };
    for (index, argv) in commands.iter().enumerate() {
      let mut command = Command::new(&argv[0]);
      command.args(argv[1..].iter().map(|arg| variables.render(arg)));
      if !io::stdin().is_terminal() {
        eprintln!("Skipping {command:?} (non-interactive)");
        continue;
      }
      print!("Run {command:?}? [y/N] ");
      if let Err(source) = io::stdout().flush() {
        return Err(StarterpackError::CommandApproval(source));
      }
      let mut approval = String::new();
      if let Err(source) = io::stdin().read_line(&mut approval) {
        return Err(StarterpackError::CommandApproval(source));
      }
      if !matches!(approval.trim(), "y" | "Y") {
        continue;
      }
      let error = match command.status() {
        Ok(status) if status.success() => continue,
        Ok(status) => StarterpackError::CommandFailed(argv[0].clone(), status),
        Err(source) => StarterpackError::CommandStart(argv[0].clone(), source),
      };
      let remaining = &commands[index + 1..];
      if !remaining.is_empty() {
        eprintln!("Commands not run:");
        for argv in remaining {
          let mut command = Command::new(&argv[0]);
          command.args(argv[1..].iter().map(|arg| variables.render(arg)));
          eprintln!("  {command:?}");
        }
      }
      return Err(error);
    }
    Ok(())
  }

  /// Renders UTF-8 content unless the source path is marked binary.
  pub fn render_content(
    &self,
    source_path: &str,
    content: Vec<u8>,
    variables: &Variables,
  ) -> Vec<u8> {
    if self.binary_files.iter().any(|path| path == source_path) {
      return content;
    }
    match String::from_utf8(content) {
      Ok(text) => variables.render(&text).into_bytes(),
      Err(error) => error.into_bytes(),
    }
  }
}

fn default_prefix() -> String {
  "{{".to_owned()
}

fn default_suffix() -> String {
  "}}".to_owned()
}

#[cfg(test)]
mod tests {
  use super::PackDefinition;
  use crate::variables::Variables;

  #[test]
  fn renders_utf8_except_declared_binary_and_copies_invalid_utf8() {
    let definition =
      toml::from_str::<PackDefinition>("binary_files = ['{{NAME}}.bin']\n[variables]\nNAME = ''\n")
        .expect("valid pack definition fixture");
    let mut variables = Variables::from_definition(&definition);
    variables
      .apply_args(&["NAME=output".to_owned()])
      .expect("declared variable assignment is valid");

    assert_eq!(
      definition.render_content("{{NAME}}.bin", b"{{NAME}}".to_vec(), &variables),
      b"{{NAME}}"
    );
    assert_eq!(
      definition.render_content("file.txt", b"{{NAME}}".to_vec(), &variables),
      b"output"
    );
    assert_eq!(
      definition.render_content("file.bin", b"\xff{{NAME}}".to_vec(), &variables),
      b"\xff{{NAME}}"
    );
  }
}
