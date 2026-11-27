use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::Deserialize;
use serde::Serialize;

use crate::errors::StarterpackError;
use crate::pack_id::PackId;

const FILE_NAME: &str = "starterpack.toml";

/// Packs already added to the current project.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub(crate) packs: BTreeMap<String, ManifestPack>,
}

/// State needed to update one pack.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestPack {
  pub sha: String,
  #[serde(default = "default_update")]
  pub update: bool,
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub variables: BTreeMap<String, String>,
}

const fn default_update() -> bool {
  true
}

impl Manifest {
  /// Returns an empty manifest if the project has none yet.
  pub fn load(root: &Path) -> Result<Self, StarterpackError> {
    let path = root.join(FILE_NAME);
    let text = match fs::read_to_string(&path) {
      Ok(text) => text,
      Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
      Err(source) => return Err(StarterpackError::ManifestRead(source)),
    };
    let manifest: Self = match toml::from_str(&text) {
      Ok(manifest) => manifest,
      Err(source) => return Err(StarterpackError::ManifestParse(source)),
    };

    for key in manifest.packs.keys() {
      let Ok(id) = PackId::parse(key) else {
        return Err(StarterpackError::NoncanonicalManifestPack(key.clone()));
      };
      if id.to_string() != *key {
        return Err(StarterpackError::NoncanonicalManifestPack(key.clone()));
      }
    }

    Ok(manifest)
  }

  /// Checks the canonical identity, regardless of how it was entered on the CLI.
  pub fn contains(&self, pack_id: &PackId) -> bool {
    self.packs.contains_key(&pack_id.to_string())
  }

  pub fn insert(&mut self, pack_id: &PackId, pack: ManifestPack) {
    self.packs.insert(pack_id.to_string(), pack);
  }

  /// Saves the manifest after pack files have been written.
  pub fn save(&self, root: &Path) -> Result<(), StarterpackError> {
    let path = root.join(FILE_NAME);
    let text = toml::to_string_pretty(self).map_err(StarterpackError::ManifestEncode)?;
    fs::write(path, text).map_err(StarterpackError::ManifestWrite)
  }
}

#[cfg(test)]
mod tests {
  use std::collections::BTreeMap;
  use std::fs;

  use super::{FILE_NAME, Manifest, ManifestPack};
  use crate::pack_id::PackId;

  #[test]
  fn missing_manifest_is_empty() {
    let root = tempfile::tempdir().expect("temporary project can be created");
    let manifest = Manifest::load(root.path()).expect("missing manifest loads as empty");
    let pack_id = PackId::parse("owner/pack").expect("pack ID fixture is valid");
    assert!(!manifest.contains(&pack_id));
  }

  #[test]
  fn omitted_update_defaults_to_true() {
    let root = tempfile::tempdir().expect("temporary project can be created");
    fs::write(
      root.path().join(FILE_NAME),
      "[packs.\"@owner/pack\"]\nsha = \"abc123\"\n",
    )
    .expect("test manifest can be written");
    let manifest = Manifest::load(root.path()).expect("manifest can be loaded");
    assert!(manifest.packs["@owner/pack"].update);
  }

  #[test]
  fn saves_and_loads_packs() {
    let root = tempfile::tempdir().expect("temporary project can be created");
    let mut manifest = Manifest::default();
    manifest.packs.insert(
      "@owner/pack".to_owned(),
      ManifestPack {
        sha: "abc123".to_owned(),
        update: true,
        variables: BTreeMap::new(),
      },
    );
    manifest.packs.insert(
      "@owner/other".to_owned(),
      ManifestPack {
        sha: "def456".to_owned(),
        update: false,
        variables: BTreeMap::from([("MY_PROJECT_NAME".to_owned(), "demo".to_owned())]),
      },
    );

    manifest.save(root.path()).expect("manifest can be saved");
    let text = fs::read_to_string(root.path().join(FILE_NAME)).expect("saved manifest can be read");
    assert!(!text.contains("[packs.\"@owner/pack\".variables]"));
    let loaded = Manifest::load(root.path()).expect("saved manifest can be loaded");
    let pack_id = PackId::parse("owner/pack").expect("pack ID fixture is valid");
    assert!(loaded.contains(&pack_id));
    assert_eq!(
      loaded.packs["@owner/other"].variables["MY_PROJECT_NAME"],
      "demo"
    );
  }

  #[test]
  fn rejects_unknown_fields_and_noncanonical_keys() {
    let root = tempfile::tempdir().expect("temporary project can be created");
    let path = root.path().join(FILE_NAME);
    fs::write(&path, "unexpected = true\n").expect("test manifest can be written");
    assert!(Manifest::load(root.path()).is_err());

    fs::write(
      &path,
      "[packs.\"owner/pack\"]\nsha = \"abc123\"\nupdate = true\n",
    )
    .expect("test manifest can be rewritten");
    assert!(Manifest::load(root.path()).is_err());
  }
}
