use usage_rs::Cli;
use usage_rs::Subcommands;

mod add;
mod completion;
mod list;
mod update;
use add::Add;
use completion::Completion;
use list::List;
use update::Update;

// CLI entry point
#[derive(Cli)]
#[usage(bin = "starterpack", version = "0.1.0", completion)]
pub struct StarterPackCli {
  #[usage(subcommand)]
  pub command: Commands,
}

#[derive(Subcommands)]
#[usage(run)] // Generate the match from each variant to its `Run` implementation.
pub enum Commands {
  // starterpack completion [shell]
  Completion(Completion),
  // starterpack add <@owner/pack> [NAME=value ...]
  Add(Add),
  // starterpack update [@owner/pack]
  Update(Update),
  // starterpack list [owner|@owner]
  List(List),
}
