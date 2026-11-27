# starterpack

GitHub-backed packs added and updated with explicit provenance.

## Install (macOS)

```bash
brew tap joshleaves/tap
brew install starterpack
```

## Usage

```bash
starterpack add @owner/pack NAME=value
starterpack update
starterpack update @owner/pack
starterpack list @owner
starterpack list
starterpack -vv update
```

- Packs live in `github.com/<owner>/starterpacks`. `add` and `update` accept
  `owner/pack` or `@owner/pack`; the canonical identity is `@owner/pack`.
- Pack definitions live in `<pack>/pack.toml`; the project manifest is
  `./starterpack.toml`.
- Pack definitions choose placeholder markers; values are prompted and stored.
  Text files are rendered as UTF-8. Invalid UTF-8 files and paths listed in
  `binary_files` keep their original contents.
- Sources are cloned as bare Git repositories in `$HOME/.starterpack/cache/<owner>`;
  GitHub API access is not used. Git connects over SSH using local authentication.
- Updates re-render and overwrite, never delete; review with `git diff`.
  `update = false` skips a pack in a global update; a named update still runs.
  Stored variables are reused, and newly declared variables are prompted for.
- `commands_add` runs after add; `commands_update` runs after every update.
  Each command is an argument list and requires approval.
- `list` prints packs in the current project; `list owner` and `list @owner`
  print pack addresses and available descriptions from that owner's repository.
- `-v` shows progress; `-vv` also shows Git commands; `-vvv` and above show file writes.

Tests: `cargo test`. Lint: `cargo clippy --all-targets --all-features -- -D warnings`.
