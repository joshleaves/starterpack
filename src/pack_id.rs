use std::fmt;

use crate::errors::StarterpackError;

/// A pack address, displayed in its canonical `@owner/pack` form.
#[derive(Debug, Eq, PartialEq)]
pub struct PackId {
  owner: String,
  name: String,
}

impl PackId {
  /// Accepts `owner/pack` or `@owner/pack`.
  #[allow(clippy::option_if_let_else)]
  pub fn parse(input: &str) -> Result<Self, StarterpackError> {
    let address = match input.strip_prefix('@') {
      Some(stripped) => stripped,
      None => input,
    };
    let Some((owner, name)) = address.split_once('/') else {
      return Err(StarterpackError::InvalidPackId(input.to_owned()));
    };

    if !Self::is_valid(owner, name) {
      return Err(StarterpackError::InvalidPackId(input.to_owned()));
    }

    Ok(Self {
      owner: owner.to_owned(),
      name: name.to_owned(),
    })
  }

  /// Accepts a remote owner with or without the leading `@`.
  #[allow(clippy::option_if_let_else)]
  pub fn parse_owner(input: &str) -> Result<&str, StarterpackError> {
    let owner = match input.strip_prefix('@') {
      Some(stripped) => stripped,
      None => input,
    };
    if !Self::is_valid_owner(owner) {
      return Err(StarterpackError::InvalidOwner(input.to_owned()));
    }
    Ok(owner)
  }

  fn is_valid(owner: &str, name: &str) -> bool {
    if !Self::is_valid_owner(owner) {
      return false;
    }
    if matches!(name, "" | "." | "..") {
      return false;
    }
    if name
      .chars()
      .any(|c| matches!(c, '/' | '\\') || c.is_control())
    {
      return false;
    }

    true
  }

  fn is_valid_owner(owner: &str) -> bool {
    if matches!(owner, "" | "." | "..") {
      return false;
    }
    if owner
      .chars()
      .any(|c| matches!(c, '@' | '/' | '\\') || c.is_control())
    {
      return false;
    }

    true
  }

  /// GitHub owner without the leading `@`.
  pub fn owner(&self) -> &str {
    &self.owner
  }

  /// Directory name of the pack in its owner's repository.
  pub fn name(&self) -> &str {
    &self.name
  }
}

impl fmt::Display for PackId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "@{}/{}", self.owner(), self.name())
  }
}

#[cfg(test)]
mod tests {
  use super::PackId;

  #[test]
  fn accepts_both_forms_with_one_identity() {
    let prefixed = PackId::parse("@owner/pack").expect("prefixed pack ID is valid");
    let plain = PackId::parse("owner/pack").expect("plain pack ID is valid");

    assert_eq!(prefixed, plain);
    assert_eq!(plain.to_string(), "@owner/pack");
    assert_eq!(plain.owner(), "owner");
    assert_eq!(plain.name(), "pack");
  }

  #[test]
  fn rejects_invalid_addresses() {
    for input in [
      "owner",
      "@/pack",
      "owner/pack/extra",
      "owner/..",
      "@@owner/pack",
    ] {
      assert!(PackId::parse(input).is_err(), "{input:?}");
    }
  }

  #[test]
  fn parses_remote_owner_argument() {
    let prefixed = PackId::parse_owner("@owner").expect("prefixed remote owner is valid");
    let plain = PackId::parse_owner("owner").expect("plain remote owner is valid");
    assert_eq!(prefixed, plain);
    assert_eq!(plain, "owner");
    for input in [
      "",
      "@",
      "@..",
      "@owner/pack",
      "@@owner",
      "@owner\\x",
    ] {
      assert!(PackId::parse_owner(input).is_err(), "{input:?}");
    }
  }
}
