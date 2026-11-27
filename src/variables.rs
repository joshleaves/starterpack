use std::collections::BTreeMap;
use std::io;
use std::io::IsTerminal;

use indexmap::IndexMap;
use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;

use crate::errors::StarterpackError;
use crate::manifest::ManifestPack;
use crate::pack_definition::PackDefinition;

/// Required values declared by a pack and supplied by the user.
pub struct Variables {
  descriptions: IndexMap<String, String>,
  values: BTreeMap<String, String>,
  prefix: String,
  suffix: String,
}

impl Variables {
  pub fn from_definition(definition: &PackDefinition) -> Self {
    Self {
      descriptions: definition.variables.clone(),
      values: BTreeMap::new(),
      prefix: definition.prefix.clone(),
      suffix: definition.suffix.clone(),
    }
  }

  /// Reuses values still declared by the current pack definition.
  pub fn from_manifest(definition: &PackDefinition, pack: &ManifestPack) -> Self {
    let mut variables = Self::from_definition(definition);
    for name in variables.descriptions.keys() {
      if let Some(value) = pack.variables.get(name)
        && !value.trim().is_empty()
      {
        variables.values.insert(name.clone(), value.clone());
      }
    }
    variables
  }

  /// Applies `NAME=value` arguments, rejecting duplicate names in one call.
  pub fn apply_args(&mut self, args: &[String]) -> Result<(), StarterpackError> {
    let mut supplied = BTreeMap::new();
    for arg in args {
      let Some((name, value)) = arg.split_once('=') else {
        return Err(StarterpackError::VariableAssignmentInvalid(arg.clone()));
      };
      if name.is_empty() {
        return Err(StarterpackError::VariableAssignmentInvalid(arg.clone()));
      }
      if !self.descriptions.contains_key(name) {
        return Err(StarterpackError::VariableUnknown(name.to_owned()));
      }
      if value.trim().is_empty() {
        return Err(StarterpackError::VariableEmpty(name.to_owned()));
      }
      if supplied.insert(name.to_owned(), value.to_owned()).is_some() {
        return Err(StarterpackError::VariableDuplicate(name.to_owned()));
      }
    }
    self.values.extend(supplied);
    Ok(())
  }

  /// Prompts for every value that was not supplied as an argument.
  pub fn prompt_missing(&mut self) -> Result<(), StarterpackError> {
    let missing: Vec<&String> = self
      .descriptions
      .keys()
      .filter(|name| !self.values.contains_key(*name))
      .collect();
    if missing.is_empty() {
      return Ok(());
    }
    if !io::stdin().is_terminal() {
      return Err(StarterpackError::VariablesNeedInput(
        missing.into_iter().cloned().collect::<Vec<_>>().join(", "),
      ));
    }

    let mut editor = match DefaultEditor::new() {
      Ok(editor) => editor,
      Err(source) => return Err(StarterpackError::VariablePrompt(source)),
    };
    for (name, description) in &self.descriptions {
      if self.values.contains_key(name) {
        continue;
      }
      println!("{description}");
      loop {
        let value = match editor.readline(&format!("{name}: ")) {
          Ok(value) => value,
          Err(ReadlineError::Interrupted | ReadlineError::Eof) => {
            return Err(StarterpackError::VariablePromptCancelled);
          }
          Err(source) => return Err(StarterpackError::VariablePrompt(source)),
        };
        if value.trim().is_empty() {
          eprintln!("A value is required for {name}.");
          continue;
        }
        self.values.insert(name.clone(), value);
        break;
      }
    }
    Ok(())
  }

  pub const fn values(&self) -> &BTreeMap<String, String> {
    &self.values
  }

  /// Replaces declared keys in pack order.
  pub fn render(&self, input: &str) -> String {
    let mut rendered = input.to_owned();
    for name in self.descriptions.keys() {
      let Some(value) = self.values.get(name) else {
        continue;
      };
      let key = format!("{}{name}{}", self.prefix, self.suffix);
      rendered = rendered.replace(&key, value);
    }
    rendered
  }
}

#[cfg(test)]
mod tests {
  use std::collections::BTreeMap;

  use super::Variables;
  use crate::manifest::ManifestPack;
  use crate::pack_definition::PackDefinition;

  #[test]
  fn reuses_only_current_nonempty_manifest_values() {
    let definition = toml::from_str::<PackDefinition>("[variables]\nKEEP = ''\nNEW = ''\n")
      .expect("valid pack definition fixture");
    let pack = ManifestPack {
      sha: "old".to_owned(),
      update: true,
      variables: BTreeMap::from([
        ("KEEP".to_owned(), "previous".to_owned()),
        ("NEW".to_owned(), " ".to_owned()),
        ("REMOVED".to_owned(), "stale".to_owned()),
      ]),
    };

    let variables = Variables::from_manifest(&definition, &pack);
    assert_eq!(
      variables.values(),
      &BTreeMap::from([("KEEP".to_owned(), "previous".to_owned())])
    );
  }

  #[test]
  fn applies_declared_nonempty_values() {
    let definition = toml::from_str::<PackDefinition>(
      "[variables]\nPROJECT = 'Project name'\nCLASS = 'Class name'\n",
    )
    .expect("valid pack definition fixture");
    let mut variables = Variables::from_definition(&definition);
    variables
      .apply_args(&[
        "PROJECT=demo=one".to_owned(),
        "CLASS=Example".to_owned(),
      ])
      .expect("declared variable assignments are valid");
    assert_eq!(
      variables.values(),
      &BTreeMap::from([
        ("CLASS".to_owned(), "Example".to_owned()),
        ("PROJECT".to_owned(), "demo=one".to_owned()),
      ])
    );
    assert!(variables.apply_args(&["UNKNOWN=x".to_owned()]).is_err());
    assert!(variables.apply_args(&["PROJECT= ".to_owned()]).is_err());
    assert!(
      variables
        .apply_args(&[
          "PROJECT=first".to_owned(),
          "PROJECT=second".to_owned()
        ])
        .is_err()
    );
    assert_eq!(variables.values()["PROJECT"], "demo=one");
    assert_eq!(variables.render("{{PROJECT}}"), "demo=one");
  }

  #[test]
  fn renders_declared_keys_in_pack_order() {
    let definition = toml::from_str::<PackDefinition>(
      "prefix = 'AA'\nsuffix = 'ZZ'\n[variables]\nNEXT = ''\nCLASS = ''\nCLASS_SQL = ''\n",
    )
    .expect("valid pack definition fixture");
    let mut variables = Variables::from_definition(&definition);
    variables
      .apply_args(&[
        "CLASS=User".to_owned(),
        "CLASS_SQL=users".to_owned(),
        "NEXT=AACLASSZZ".to_owned(),
      ])
      .expect("declared variable assignments are valid");

    assert_eq!(
      variables.render("AANEXTZZ AACLASS_SQLZZ AACLASSZZ AACLASSICZZ AA"),
      "User users User AACLASSICZZ AA"
    );
  }
}
