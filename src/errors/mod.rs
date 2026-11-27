use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::str::Utf8Error;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum StarterpackError {
  #[error("Invalid pack ID {0:?}; expected owner/pack or @owner/pack")]
  InvalidPackId(String),
  #[error("Invalid owner {0:?}; expected owner or @owner")]
  InvalidOwner(String),
  #[error("Pack {0} is already in starterpack.toml")]
  PackAlreadyAdded(String),
  #[error("Pack {0} is not in starterpack.toml")]
  PackNotAdded(String),
  #[error("Noncanonical pack ID {0:?} in starterpack.toml")]
  NoncanonicalManifestPack(String),
  #[error("Could not read starterpack.toml: {0}")]
  ManifestRead(#[source] io::Error),
  #[error("Invalid starterpack.toml: {0}")]
  ManifestParse(#[source] toml::de::Error),
  #[error("Could not encode starterpack.toml: {0}")]
  ManifestEncode(#[source] toml::ser::Error),
  #[error("Could not write starterpack.toml: {0}")]
  ManifestWrite(#[source] io::Error),
  #[error("$HOME is not set")]
  HomeMissing,
  #[error("Could not create $HOME/.starterpack/cache: {0}")]
  CacheCreate(#[source] io::Error),
  #[error("Could not start git {0}: {1}")]
  GitStart(&'static str, #[source] io::Error),
  #[error("git {0} failed: {1}")]
  GitFailed(&'static str, String),
  #[error("git {0} returned malformed output")]
  GitOutputInvalid(&'static str),
  #[error("Pack {0} was not found in the source repository")]
  PackNotFound(String),
  #[error("Pack {0} has no pack.toml")]
  PackDefinitionMissing(String),
  #[error("Pack pack.toml is not UTF-8: {0}")]
  PackDefinitionEncoding(#[source] Utf8Error),
  #[error("Invalid pack.toml: {0}")]
  PackDefinitionInvalid(#[source] toml::de::Error),
  #[error("Pack {0} declares an empty variable name")]
  PackDefinitionEmptyVariable(String),
  #[error("Pack {0} declares a command without an executable")]
  PackDefinitionEmptyCommand(String),
  #[error("Pack file path is not UTF-8: {0}")]
  PackPathInvalid(#[source] Utf8Error),
  #[error("Invalid rendered pack path {0:?}")]
  PackDestinationInvalid(String),
  #[error("Reserved path: {0}")]
  PackDestinationReserved(String),
  #[error("Could not write pack file {0}: {1}")]
  PackFileWrite(PathBuf, #[source] io::Error),
  #[error("Could not copy pack file {0} across volumes; destination may be incomplete: {1}")]
  PackFileCopy(PathBuf, #[source] io::Error),
  #[error("Could not create pack staging directory: {0}")]
  PackStaging(#[source] io::Error),
  #[error("Pack failed after writing {0} file(s): {1}")]
  PackApply(usize, #[source] Box<Self>),
  #[error("Could not read command approval: {0}")]
  CommandApproval(#[source] io::Error),
  #[error("Could not start command {0:?}: {1}")]
  CommandStart(String, #[source] io::Error),
  #[error("Command {0:?} failed with {1}")]
  CommandFailed(String, ExitStatus),
  #[error("Invalid variable assignment {0:?}; expected NAME=value")]
  VariableAssignmentInvalid(String),
  #[error("Unknown variable {0:?}")]
  VariableUnknown(String),
  #[error("Variable {0:?} was supplied more than once")]
  VariableDuplicate(String),
  #[error("Variable {0:?} requires a nonempty value")]
  VariableEmpty(String),
  #[error("Missing variables in non-interactive input: {0}")]
  VariablesNeedInput(String),
  #[error("Variable input was cancelled")]
  VariablePromptCancelled,
  #[error("Could not read variable input: {0}")]
  VariablePrompt(#[source] rustyline::error::ReadlineError),
  #[error("Could not read variable $SHELL: {0}")]
  ShellEnvVarMissing(String),
  #[error("Unknown shell in variable $SHELL: {0}")]
  ShellEnvVarInvalid(String),
}
