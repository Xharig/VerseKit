// VerseKit — companion for Star Citizen.
// Copyright (C) 2026 Xharig
//
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! The blueprints of the other accounts, one list each, in `bestand-konten.json` beside the collection:
//!
//! ```json
//! {"version": 1, "konten": [
//!   {"handle": "Zweit", "kennung": "12345",
//!    "bauplaene": {"kragen": {"name": "Kragen", "quelle": "log", "zeit": "…"}}}
//! ]}
//! ```
//!
//! The list of the own account stays the collection (`bestand.json`): nothing here is read by the Basetool sync,
//! the high-water mark or the shrinkage warning. An account is found again by its number where both sides know
//! one, else by its handle (case aside); a number learned later is written to its entry.
//!
//! ⚠ The handles and numbers are the player's: the file is never attached to a report, and the handles are
//! among the names the report redacts ([`crate::logsource::known_accounts`]).

use crate::collection::{self, Collection};
use crate::jsonio::{self, Map, Value};
use crate::logscan::Identity;
use crate::paths::Paths;

/// The file beside the collection.
pub const FILE_NAME: &str = "bestand-konten.json";

/// One account of the file: handle, number and its blueprints.
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub handle: String,
    pub id: Option<String>,
    /// The blueprints in the form of the collection: `{"bauplaene": {key: entry}}`.
    pub data: Map,
}

impl Account {
    /// How many blueprints the account has.
    pub fn count(&self) -> usize {
        collection::count(&self.data)
    }

    /// Is this the account of `identity`? By number where both know one, else by handle.
    pub fn is(&self, identity: &Identity) -> bool {
        match (&self.id, &identity.id) {
            (Some(mine), Some(theirs)) => mine == theirs,
            _ => identity.handle.as_deref().is_some_and(|h| h.eq_ignore_ascii_case(&self.handle)),
        }
    }
}

/// The lists of all other accounts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccountStock {
    pub accounts: Vec<Account>,
}

/// The path of the file in the data folder.
pub fn path(paths: &Paths) -> String {
    paths.app_file(FILE_NAME)
}

fn text(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()).map(str::to_string)
}

impl AccountStock {
    /// The file; a missing or unreadable one gives no account.
    pub fn load(paths: &Paths) -> AccountStock {
        let Ok(root) = jsonio::read_json(&path(paths)) else { return AccountStock::default() };
        let Some(Value::Array(items)) = root.get("konten") else { return AccountStock::default() };
        let accounts = items
            .iter()
            .filter_map(|item| {
                let handle = text(item.get("handle"))?;
                let blueprints = match item.get("bauplaene") {
                    Some(value @ Value::Object(_)) => value.clone(),
                    _ => Value::Object(Map::new()),
                };
                Some(Account { handle, id: text(item.get("kennung")), data: vec![("bauplaene".into(), blueprints)] })
            })
            .collect();
        AccountStock { accounts }
    }

    /// Writes the file whole, without leaving partial files. The caller holds [`jsonio::lock_saves`].
    pub fn save(&self, paths: &Paths) -> std::io::Result<()> {
        let items = self
            .accounts
            .iter()
            .map(|account| {
                let blueprints = account.data.iter().find(|(k, _)| k == "bauplaene").map(|(_, v)| v.clone());
                Value::Object(vec![
                    ("handle".into(), Value::str(&account.handle)),
                    ("kennung".into(), account.id.as_deref().map_or(Value::Null, Value::str)),
                    ("bauplaene".into(), blueprints.unwrap_or_else(|| Value::Object(Map::new()))),
                ])
            })
            .collect();
        let root = Value::Object(vec![("version".into(), Value::int(1)), ("konten".into(), Value::Array(items))]);
        let target = path(paths);
        jsonio::make_dirs(&paths.host.flavor.dirname(&target))?;
        jsonio::write_text_atomic(&target, &jsonio::dumps(&root, Some(1), false), jsonio::Newline::Keep)
    }

    /// The account of `identity`, `None` without a handle.
    pub fn find(&self, identity: &Identity) -> Option<&Account> {
        self.accounts.iter().find(|a| a.is(identity))
    }

    /// The account of this handle (case aside).
    pub fn by_handle(&self, handle: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.handle.eq_ignore_ascii_case(handle))
    }

    /// The account of `identity`, made where it is not there yet; a number or a new handle the log tells is
    /// written to it. `None` without a handle.
    fn entry(&mut self, identity: &Identity) -> Option<&mut Account> {
        let handle = identity.handle.as_deref().map(str::trim).filter(|h| !h.is_empty())?;
        let at = match self.accounts.iter().position(|a| a.is(identity)) {
            Some(at) => at,
            None => {
                self.accounts.push(Account {
                    handle: handle.to_string(),
                    id: identity.id.clone(),
                    data: vec![("bauplaene".into(), Value::Object(Map::new()))],
                });
                self.accounts.len() - 1
            }
        };
        let account = &mut self.accounts[at];
        if account.id.is_none() {
            account.id.clone_from(&identity.id);
        }
        if !account.handle.eq_ignore_ascii_case(handle) {
            account.handle = handle.to_string();
        }
        Some(account)
    }

    /// Adds a find of the account of `identity`, as the collection adds one (catalog name, best source, the time
    /// `when` or now). True if the account's list changed.
    pub fn add(
        &mut self,
        collection: &Collection,
        identity: &Identity,
        name: &str,
        source: &str,
        when: Option<&str>,
    ) -> bool {
        let Some(account) = self.entry(identity) else { return false };
        collection.add(&mut account.data, name, source, when)
    }

    /// Takes a blueprint of the account with this handle out of its list (unticked by hand).
    pub fn remove(&mut self, handle: &str, name: &str) -> bool {
        let identity = Identity { handle: Some(handle.to_string()), id: None };
        match self.entry(&identity) {
            Some(account) => collection::remove(&mut account.data, name),
            None => false,
        }
    }

    /// The handles of the accounts with their count, in the order of the file.
    pub fn summary(&self) -> Vec<(String, usize)> {
        self.accounts.iter().map(|a| (a.handle.clone(), a.count())).collect()
    }

    /// The handles of all accounts of the file.
    pub fn handles(paths: &Paths) -> Vec<String> {
        AccountStock::load(paths).accounts.into_iter().map(|a| a.handle).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::{NoCatalog, NoExports};
    use crate::paths::Host;
    use crate::phrases::{BackRoute, NoArchive};
    use crate::pypath::Flavor;

    fn paths(name: &str) -> (Paths, String) {
        let dir = std::env::temp_dir().join(format!("versekit-konten-{name}-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.to_string_lossy().into_owned();
        (Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, &dir)], &dir)), dir)
    }

    fn who(handle: &str, id: Option<&str>) -> Identity {
        Identity { handle: Some(handle.into()), id: id.map(str::to_string) }
    }

    #[test]
    fn each_account_has_its_own_list_found_again_by_number_or_handle() {
        let (paths, dir) = paths("liste");
        let names = BackRoute { paths: &paths, archive: &NoArchive };
        let collection = Collection {
            paths: &paths,
            catalog: &NoCatalog,
            names: &names,
            exports: &NoExports,
            clock: || "2026-12-07 20:00:00".into(),
        };
        let mut stock = AccountStock::load(&paths);
        assert!(stock.accounts.is_empty(), "no file: no account");
        assert!(stock.add(&collection, &who("Zweit", None), "Kragen", "log", None));
        assert!(!stock.add(&collection, &who("zweit", None), "Kragen", "nachlese", None), "the same blueprint once");
        // The number the log tells later goes to the entry of the handle; a new handle follows the number.
        assert!(stock.add(&collection, &who("ZWEIT", Some("42")), "V60-26", "log", None));
        assert!(stock.add(&collection, &who("Umbenannt", Some("42")), "Helm", "log", None));
        assert!(stock.add(&collection, &who("Dritt", None), "Kragen", "log", None));
        assert!(!stock.add(&collection, &Identity::default(), "Kragen", "log", None), "nobody: nothing");
        assert_eq!(stock.summary(), [("Umbenannt".to_string(), 3), ("Dritt".to_string(), 1)]);
        let _lock = jsonio::lock_saves();
        stock.save(&paths).unwrap();
        let again = AccountStock::load(&paths);
        assert_eq!(again, stock);
        assert_eq!(again.find(&who("x", Some("42"))).map(|a| a.handle.as_str()), Some("Umbenannt"));
        assert!(again.by_handle("dritt").is_some());
        assert_eq!(AccountStock::handles(&paths), ["Umbenannt", "Dritt"]);
        // The report redacts them: they are among the known accounts.
        let known = crate::logsource::known_accounts(&paths);
        assert!(known.iter().any(|k| k == "Umbenannt") && known.iter().any(|k| k == "Dritt"), "{known:?}");
        // The collection of the own account is not touched.
        assert!(!std::path::Path::new(&collection.path()).exists());
        let mut again = again;
        assert!(again.remove("Dritt", "Kragen"));
        assert_eq!(again.by_handle("Dritt").map(Account::count), Some(0));
        let _ = std::fs::remove_dir_all(dir);
    }
}
