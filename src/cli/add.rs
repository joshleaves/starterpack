use std::path::Path;
use usage_rs::Args;
use usage_rs::Run;

use crate::errors::StarterpackError;
use crate::manifest::Manifest;
use crate::manifest::ManifestPack;
use crate::pack_definition::CommandsType;
use crate::pack_id::PackId;
use crate::repository::Repository;
use crate::variables::Variables;

/// Add a pack to the current project
#[derive(Args)]
pub struct Add {
  /// Pack to add (owner/pack or @owner/pack)
  #[usage()]
  pack: String,

  /// Variable values as NAME=value
  #[usage()]
  variables: Vec<String>,
}

impl Run for Add {
  type Output = Result<(), StarterpackError>;

  fn run(self) -> Result<(), StarterpackError> {
    let pack_id = PackId::parse(&self.pack)?;
    let root = Path::new(".");
    let mut manifest = Manifest::load(root)?;
    if manifest.contains(&pack_id) {
      return Err(StarterpackError::PackAlreadyAdded(pack_id.to_string()));
    }

    log::info!("Adding {pack_id}");
    let repo = Repository::new(pack_id.owner())?;
    repo.sync()?;
    let pack = repo.get_pack(pack_id.name())?;
    log::debug!("Source revision {}", pack.sha);
    let mut variables = Variables::from_definition(&pack.definition);
    variables.apply_args(&self.variables)?;
    variables.prompt_missing()?;

    let written = pack
      .definition
      .write_files(pack.files, root, &repo, &variables)?;
    manifest.insert(
      &pack_id,
      ManifestPack {
        sha: pack.sha,
        update: true,
        variables: variables.values().clone(),
      },
    );
    if let Err(error) = manifest.save(root) {
      return Err(StarterpackError::PackApply(written, Box::new(error)));
    }
    log::info!("Wrote {written} files for {pack_id}");

    pack
      .definition
      .prompt_commands(CommandsType::Add, &variables)
  }
}
