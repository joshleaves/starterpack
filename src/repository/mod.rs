use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::errors::StarterpackError;

mod pack;

pub use pack::RepositoryFile;

pub struct Repository {
  owner: String,
  path: PathBuf,
}

impl Repository {
  /// Creates the cache directory and sets the owner's bare repository path.
  pub fn new(owner: &str) -> Result<Self, StarterpackError> {
    let home = match env::var_os("HOME") {
      Some(home) if !home.is_empty() => home,
      _ => return Err(StarterpackError::HomeMissing),
    };
    let root = PathBuf::from(home).join(".starterpack").join("cache");
    if let Err(source) = fs::create_dir_all(&root) {
      return Err(StarterpackError::CacheCreate(source));
    }
    Ok(Self {
      owner: owner.to_owned(),
      path: root.join(owner),
    })
  }

  /// Clones or refreshes the bare repository and advances its `HEAD`.
  pub fn sync(&self) -> Result<(), StarterpackError> {
    let url = format!("git@github.com:{}/starterpacks.git", self.owner);
    if self.path.exists() {
      log::info!("Fetching packs from @{}", self.owner);
      let mut command = Command::new("git");
      command
        .arg("-C")
        .arg(&self.path)
        .arg("fetch")
        .arg(&url)
        .arg("HEAD");
      Self::run_git("fetch", &mut command)?;

      let mut command = Command::new("git");
      command
        .arg("-C")
        .arg(&self.path)
        .arg("update-ref")
        .arg("HEAD")
        .arg("FETCH_HEAD");
      Self::run_git("update-ref", &mut command)?;
    } else {
      log::info!("Cloning packs from @{}", self.owner);
      let mut command = Command::new("git");
      command.arg("clone").arg("--bare").arg(url).arg(&self.path);
      Self::run_git("clone", &mut command)?;
    }

    Ok(())
  }

  fn run_git(operation: &'static str, command: &mut Command) -> Result<Vec<u8>, StarterpackError> {
    log::debug!("Running {command:?}");
    let output = match command.output() {
      Ok(output) => output,
      Err(source) => return Err(StarterpackError::GitStart(operation, source)),
    };
    if !output.status.success() {
      let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
      let detail = if stderr.is_empty() {
        output.status.to_string()
      } else {
        stderr
      };
      return Err(StarterpackError::GitFailed(operation, detail));
    }
    Ok(output.stdout)
  }
}
