use std::process::Command;

use crate::errors::StarterpackError;
use crate::pack_definition::PackDefinition;
use crate::pack_id::PackId;

use super::Repository;

/// A pack's definition and its template paths in one source commit.
pub struct RepositoryPack {
  pub sha: String,
  pub definition: PackDefinition,
  pub files: Vec<RepositoryFile>,
}

pub struct RepositoryFile {
  pub path: String,
  pub oid: String,
  pub executable: bool,
}

fn parse_tree_entry(entry: &[u8]) -> Result<Option<(&str, &[u8])>, StarterpackError> {
  if !entry.starts_with(b"100755 blob ") && !entry.starts_with(b"100644 blob ") {
    return Ok(None);
  }
  let Some(separator) = entry.iter().position(|byte| *byte == b'\t') else {
    return Err(StarterpackError::GitOutputInvalid("ls-tree"));
  };
  let oid = match std::str::from_utf8(&entry[12..separator]) {
    Ok(oid) if !oid.is_empty() => oid,
    _ => return Err(StarterpackError::GitOutputInvalid("ls-tree")),
  };
  Ok(Some((oid, &entry[separator + 1..])))
}

fn parse_definition(name: &str, bytes: &[u8]) -> Result<PackDefinition, StarterpackError> {
  let text = std::str::from_utf8(bytes).map_err(StarterpackError::PackDefinitionEncoding)?;
  let definition: PackDefinition =
    toml::from_str(text).map_err(StarterpackError::PackDefinitionInvalid)?;
  if definition.variables.contains_key("") {
    return Err(StarterpackError::PackDefinitionEmptyVariable(
      name.to_owned(),
    ));
  }
  if definition
    .commands_add
    .iter()
    .chain(&definition.commands_update)
    .any(|command| command.first().is_none_or(String::is_empty))
  {
    return Err(StarterpackError::PackDefinitionEmptyCommand(
      name.to_owned(),
    ));
  }
  Ok(definition)
}

impl Repository {
  /// Lists top-level packs with a regular `pack.toml` at the current `HEAD`.
  pub fn list_packs(&self) -> Result<Vec<(PackId, Option<String>)>, StarterpackError> {
    let mut command = Command::new("git");
    command
      .arg("-C")
      .arg(&self.path)
      .arg("ls-tree")
      .arg("-r")
      .arg("-z")
      .arg("HEAD");
    let entries = Self::run_git("ls-tree", &mut command)?;

    let mut packs = Vec::new();
    for entry in entries.split(|byte| *byte == 0) {
      let Some((oid, path)) = parse_tree_entry(entry)? else {
        continue;
      };
      let Some(name) = path.strip_suffix(b"/pack.toml") else {
        continue;
      };
      if name.contains(&b'/') {
        continue;
      }
      let Ok(name) = std::str::from_utf8(name) else {
        continue;
      };
      let Ok(id) = PackId::parse(&format!("{}/{name}", self.owner)) else {
        continue;
      };
      let bytes = self.read_blob(oid)?;
      let definition = parse_definition(name, &bytes)?;
      packs.push((id, definition.description));
    }
    packs.sort_by(|left, right| left.0.name().cmp(right.0.name()));
    Ok(packs)
  }

  /// Reads a pack from the bare repository's current `HEAD`.
  pub fn get_pack(&self, name: &str) -> Result<RepositoryPack, StarterpackError> {
    let mut command = Command::new("git");
    command
      .arg("-C")
      .arg(&self.path)
      .arg("rev-parse")
      .arg("HEAD");
    let output = Self::run_git("rev-parse", &mut command)?;
    let sha = String::from_utf8_lossy(&output).trim().to_owned();

    let mut command = Command::new("git");
    command
      .arg("-C")
      .arg(&self.path)
      .arg("ls-tree")
      .arg("-r")
      .arg("-z")
      .arg(format!("{sha}:{name}"));
    let entries = match Self::run_git("ls-tree", &mut command) {
      Ok(entries) => entries,
      Err(StarterpackError::GitFailed(..)) => {
        return Err(StarterpackError::PackNotFound(name.to_owned()));
      }
      Err(error) => return Err(error),
    };

    let mut files = Vec::new();
    let mut definition_oid = None;
    for entry in entries.split(|byte| *byte == 0) {
      let Some((oid, path)) = parse_tree_entry(entry)? else {
        continue;
      };
      let path = match std::str::from_utf8(path) {
        Ok(path) => path,
        Err(source) => return Err(StarterpackError::PackPathInvalid(source)),
      };
      if path == "pack.toml" {
        definition_oid = Some(oid);
      } else if path != "starterpack.toml" && path != ".git" && !path.starts_with(".git/") {
        files.push(RepositoryFile {
          path: path.to_owned(),
          oid: oid.to_owned(),
          executable: entry.starts_with(b"100755 blob "),
        });
      }
    }
    let Some(definition_oid) = definition_oid else {
      return Err(StarterpackError::PackDefinitionMissing(name.to_owned()));
    };
    files.sort_by(|left, right| left.path.cmp(&right.path));

    let bytes = self.read_blob(definition_oid)?;
    let definition = parse_definition(name, &bytes)?;

    Ok(RepositoryPack {
      sha,
      definition,
      files,
    })
  }

  /// Reads an object from the pinned source snapshot.
  pub fn read_blob(&self, oid: &str) -> Result<Vec<u8>, StarterpackError> {
    let mut command = Command::new("git");
    command
      .arg("-C")
      .arg(&self.path)
      .arg("cat-file")
      .arg("blob")
      .arg(oid);
    Self::run_git("cat-file", &mut command)
  }
}

#[cfg(test)]
mod tests {
  use super::{parse_definition, parse_tree_entry};
  use crate::errors::StarterpackError;

  #[test]
  fn parses_regular_git_files() {
    let (oid, path) = parse_tree_entry(b"100755 blob abc123\tbin/tool")
      .expect("valid tree entry can be parsed")
      .expect("regular file is included");
    assert_eq!(oid, "abc123");
    assert_eq!(path, b"bin/tool");
    assert!(
      parse_tree_entry(b"120000 blob abc123\tlink")
        .expect("symlink entry can be parsed")
        .is_none()
    );
    assert!(matches!(
      parse_tree_entry(b"100644 blob \tfile"),
      Err(StarterpackError::GitOutputInvalid("ls-tree"))
    ));
  }

  #[test]
  fn rejects_definitions_that_cannot_be_added() {
    assert!(matches!(
      parse_definition("demo", b"commands_add = [[]]"),
      Err(StarterpackError::PackDefinitionEmptyCommand(name)) if name == "demo"
    ));
    assert!(matches!(
      parse_definition("demo", b"[variables]\n'' = 'empty'"),
      Err(StarterpackError::PackDefinitionEmptyVariable(name)) if name == "demo"
    ));
    assert!(parse_definition("demo", b"description = 'Ready'").is_ok());
  }
}
