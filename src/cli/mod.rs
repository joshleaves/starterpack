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
  /// Show more detail (-vv for Git commands, -vvv for files)
  #[usage(short = 'v', long, count, global)]
  pub verbose: u8,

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

#[cfg(test)]
mod tests {
  use std::ffi::OsStr;

  use super::StarterPackCli;

  #[test]
  fn counts_verbosity_before_and_after_subcommand() {
    let before = ["-vv", "list"].map(OsStr::new);
    let after = ["list", "-vvvv"].map(OsStr::new);
    let after_add = [
      "add",
      "owner/pack",
      "NAME=value",
      "-vv",
    ]
    .map(OsStr::new);

    assert_eq!(
      StarterPackCli::parse_from(&before)
        .expect("global verbosity parses before a subcommand")
        .verbose,
      2
    );
    assert_eq!(
      StarterPackCli::parse_from(&after)
        .expect("global verbosity parses after a subcommand")
        .verbose,
      4
    );
    assert_eq!(
      StarterPackCli::parse_from(&after_add)
        .expect("global verbosity parses after add variables")
        .verbose,
      2
    );
  }
}
