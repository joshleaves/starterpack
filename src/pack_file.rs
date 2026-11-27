use std::fs;
use std::io;
use std::io::Write;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use crate::errors::StarterpackError;
use crate::pack_definition::PackDefinition;
use crate::repository::Repository;
use crate::repository::RepositoryFile;
use crate::variables::Variables;

/// A Git file with a validated destination in the local project.
pub struct PackFile {
  source: RepositoryFile,
  destination: PathBuf,
}

impl PackFile {
  pub fn new(source: RepositoryFile, variables: &Variables) -> Result<Self, StarterpackError> {
    let rendered = variables.render(&source.path);
    Self::validate_destination(&rendered)?;
    Ok(Self {
      source,
      destination: PathBuf::from(rendered),
    })
  }

  fn validate_destination(rendered: &str) -> Result<(), StarterpackError> {
    let destination = Path::new(rendered);
    if rendered.contains('\0') || destination.as_os_str().is_empty() {
      return Err(StarterpackError::PackDestinationInvalid(
        rendered.to_owned(),
      ));
    }
    if destination
      .components()
      .any(|part| !matches!(part, Component::Normal(_)))
    {
      return Err(StarterpackError::PackDestinationInvalid(
        rendered.to_owned(),
      ));
    }
    if destination == Path::new("starterpack.toml") || destination.starts_with(".git") {
      return Err(StarterpackError::PackDestinationReserved(
        rendered.to_owned(),
      ));
    }
    Ok(())
  }

  pub fn write(
    &self,
    root: &Path,
    staging: &Path,
    repository: &Repository,
    definition: &PackDefinition,
    variables: &Variables,
  ) -> Result<(), StarterpackError> {
    let content = repository.read_blob(&self.source.oid)?;
    let content = definition.render_content(&self.source.path, content, variables);
    let path = root.join(&self.destination);
    log::trace!(
      "Writing {} ({} bytes)",
      self.destination.display(),
      content.len()
    );

    if path.exists() {
      eprintln!("Overwriting {}", self.destination.display());
    }
    if let Some(Err(source)) = path.parent().map(fs::create_dir_all) {
      return Err(StarterpackError::PackFileWrite(path, source));
    }
    let mut temporary = match tempfile::NamedTempFile::new_in(staging) {
      Ok(temporary) => temporary,
      Err(source) => return Err(StarterpackError::PackFileWrite(path, source)),
    };
    if let Err(source) = temporary.write_all(&content) {
      return Err(StarterpackError::PackFileWrite(path, source));
    }
    #[cfg(unix)]
    {
      let mode = if self.source.executable { 0o755 } else { 0o644 };
      if let Err(source) = temporary
        .as_file()
        .set_permissions(fs::Permissions::from_mode(mode))
      {
        return Err(StarterpackError::PackFileWrite(path, source));
      }
    }
    match temporary.persist(&path) {
      Ok(_) => {}
      Err(error) if error.error.kind() == io::ErrorKind::CrossesDevices => {
        // shortcut: cross-volume copy is not atomic; use destination-volume staging if required.
        if let Err(source) = fs::copy(error.file.path(), &path) {
          return Err(StarterpackError::PackFileCopy(path, source));
        }
      }
      Err(error) => return Err(StarterpackError::PackFileWrite(path, error.error)),
    }
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::PackFile;
  use crate::errors::StarterpackError;
  use crate::pack_definition::PackDefinition;
  use crate::repository::RepositoryFile;
  use crate::variables::Variables;

  #[test]
  fn validates_rendered_destination() {
    let definition = toml::from_str::<PackDefinition>("[variables]\nNAME = ''\n")
      .expect("valid pack definition fixture");
    let mut variables = Variables::from_definition(&definition);
    variables
      .apply_args(&["NAME=../outside".to_owned()])
      .expect("declared variable assignment is valid");
    let source = RepositoryFile {
      path: "{{NAME}}/file.txt".to_owned(),
      oid: String::new(),
      executable: false,
    };
    assert!(matches!(
      PackFile::new(source, &variables),
      Err(StarterpackError::PackDestinationInvalid(_))
    ));

    variables
      .apply_args(&["NAME=.git".to_owned()])
      .expect("declared variable assignment is valid");
    let source = RepositoryFile {
      path: "{{NAME}}/config".to_owned(),
      oid: String::new(),
      executable: false,
    };
    assert!(matches!(
      PackFile::new(source, &variables),
      Err(StarterpackError::PackDestinationReserved(path)) if path == ".git/config"
    ));

    variables
      .apply_args(&["NAME=User".to_owned()])
      .expect("declared variable assignment is valid");
    let source = RepositoryFile {
      path: "src/{{NAME}}.ts".to_owned(),
      oid: String::new(),
      executable: false,
    };
    assert!(PackFile::new(source, &variables).is_ok());
  }
}
