//! Plugins: what the engine can do but does not do for every game.
//!
//! A plugin is a directory with a `plugin.wit` (the control vars it adds) and a
//! host crate that fills them in. None ship with the engine: a project keeps
//! its own in a `plugins/` directory at or above its games, so writing or
//! changing one needs no engine release. A game asks for
//! one the way WIT already spells a dependency, by `use`ing from it:
//!
//! ```text
//! interface control {
//!   use shinra:xr/control.{face};
//! }
//! ```
//!
//! and only then are all of that plugin's records part of its contract.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use wit_parser::{PackageId, Resolve, Type, TypeDefKind, TypeOwner};

/// The `plugin.wit`s of the nearest `plugins/` directory at or above the game
/// that holds any, in name order.
fn installed(game: &Path) -> Result<Vec<PathBuf>> {
    let game = std::fs::canonicalize(game)
        .with_context(|| format!("reading {}", game.display()))?;
    for dir in game.ancestors().skip(1) {
        let Ok(entries) = std::fs::read_dir(dir.join("plugins")) else {
            continue;
        };
        let mut wits: Vec<PathBuf> = entries
            .filter_map(|e| Some(e.ok()?.path().join("plugin.wit")))
            .filter(|p| p.is_file())
            .collect();
        if !wits.is_empty() {
            wits.sort();
            return Ok(wits);
        }
    }
    Ok(Vec::new())
}

/// Make the packages of the plugins installed for `game` known.
pub(super) fn push(resolve: &mut Resolve, game: &Path) -> Result<Vec<PackageId>> {
    installed(game)?
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p)
                .with_context(|| format!("reading {}", p.display()))?;
            resolve
                .push_str(p, &text)
                .with_context(|| format!("reading the plugin {}", p.display()))
        })
        .collect()
}

/// The plugins `game` takes a type from.
pub(super) fn used(resolve: &Resolve, game: PackageId, plugins: &[PackageId]) -> Result<Vec<PackageId>> {
    let mut used = Vec::new();
    for iid in resolve.packages[game].interfaces.values() {
        for &tid in resolve.interfaces[*iid].types.values() {
            let TypeDefKind::Type(Type::Id(_)) = resolve.types[tid].kind else {
                continue;
            };
            let TypeOwner::Interface(owner) = resolve.types[super::chase(resolve, tid)?].owner else {
                continue;
            };
            if let Some(p) = resolve.interfaces[owner].package {
                if plugins.contains(&p) && !used.contains(&p) {
                    used.push(p);
                }
            }
        }
    }
    Ok(used)
}
