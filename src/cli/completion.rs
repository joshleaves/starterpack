use usage_rs::Args;
use usage_rs::Run;

use super::StarterPackCli;
use crate::errors::StarterpackError;

/// Print a completion script
#[derive(Args)]
pub struct Completion {
  /// Which shell to generate for
  #[usage(choices("bash", "fish", "powershell", "zsh"))]
  shell: Option<String>,
}

impl Run for Completion {
  type Output = Result<(), StarterpackError>;
  fn run(self) -> Result<(), StarterpackError> {
    let shell = match self.shell {
      Some(shell) => shell,
      None => match std::env::var("SHELL") {
        Ok(shell) => shell,
        Err(_) => return Err(StarterpackError::ShellEnvVarMissing("SHELL".to_owned())),
      },
    };
    let shell = shell.rsplit('/').next().unwrap_or_default();
    let shell_completion = match shell {
      "bash" => usage_rs::complete::Shell::Bash,
      "fish" => usage_rs::complete::Shell::Fish,
      "powershell" => usage_rs::complete::Shell::PowerShell,
      "zsh" => usage_rs::complete::Shell::Zsh,
      _ => return Err(StarterpackError::ShellEnvVarInvalid(shell.to_owned())),
    };
    print!("{}", StarterPackCli::completion_script(shell_completion));
    Ok(())
  }
}
