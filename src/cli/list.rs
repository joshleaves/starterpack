use std::path::Path;

use usage_rs::Args;
use usage_rs::Run;

use crate::errors::StarterpackError;
use crate::manifest::Manifest;
use crate::pack_id::PackId;
use crate::repository::Repository;

/// List project packs, or available packs from one GitHub owner
#[derive(Args)]
pub struct List {
  /// Remote owner to list (owner or @owner)
  #[usage()]
  owner: Option<String>,
}

impl Run for List {
  type Output = Result<(), StarterpackError>;

  fn run(self) -> Result<(), StarterpackError> {
    if let Some(input) = self.owner {
      let owner = PackId::parse_owner(&input)?;
      let repo = Repository::new(owner)?;
      repo.sync()?;
      for (pack, description) in repo.list_packs()? {
        match description {
          Some(description) if !description.trim().is_empty() => {
            println!("{pack}  {}", description.trim());
          }
          _ => println!("{pack}"),
        }
      }
    } else {
      let manifest = Manifest::load(Path::new("."))?;
      for id in manifest.packs.keys() {
        println!("{id}");
      }
    }

    Ok(())
  }
}
