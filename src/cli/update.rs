use std::path::Path;

use usage_rs::Args;
use usage_rs::Run;

use crate::errors::StarterpackError;
use crate::manifest::Manifest;
use crate::pack_definition::CommandsType;
use crate::pack_id::PackId;
use crate::repository::Repository;
use crate::variables::Variables;

/// Update one pack or every active pack in the current project
#[derive(Args)]
pub struct Update {
  /// Pack to update (owner/pack or @owner/pack); omit for all active packs
  #[usage()]
  pack: Option<String>,
}

impl Run for Update {
  type Output = Result<(), StarterpackError>;

  fn run(self) -> Result<(), StarterpackError> {
    let root = Path::new(".");
    let mut manifest = Manifest::load(root)?;
    let selected = if let Some(pack) = self.pack {
      let id = PackId::parse(&pack)?;
      let Some(stored) = manifest.packs.get(&id.to_string()) else {
        return Err(StarterpackError::PackNotAdded(id.to_string()));
      };
      vec![(id, stored.clone())]
    } else {
      let selected: Vec<_> = manifest
        .packs
        .iter()
        .filter(|(_, pack)| pack.update)
        .map(|(id, stored)| Ok((PackId::parse(id)?, stored.clone())))
        .collect::<Result<_, _>>()?;
      if selected.is_empty() {
        println!("No packs to update");
        return Ok(());
      }
      selected
    };

    for (pack_id, mut stored) in selected {
      println!("Updating {pack_id}");
      let repo = Repository::new(pack_id.owner())?;
      repo.sync()?;
      let pack = repo.get_pack(pack_id.name())?;
      log::debug!("Source revision {} (previous {})", pack.sha, stored.sha);
      let mut variables = Variables::from_manifest(&pack.definition, &stored);
      variables.prompt_missing()?;

      let written = pack
        .definition
        .write_files(pack.files, root, &repo, &variables)?;
      stored.sha = pack.sha;
      stored.variables = variables.values().clone();
      manifest.insert(&pack_id, stored);
      if let Err(error) = manifest.save(root) {
        return Err(StarterpackError::PackApply(written, Box::new(error)));
      }
      log::info!("Wrote {written} files for {pack_id}");

      pack
        .definition
        .prompt_commands(CommandsType::Update, &variables)?;
    }

    Ok(())
  }
}
