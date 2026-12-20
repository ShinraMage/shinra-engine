//! A plugin lives with the project, not the engine, and only a game that uses
//! it gets its records.

use std::path::{Path, PathBuf};

/// A project with one plugin and one game, `add` put into the game's `control`.
fn project(tag: &str, add: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("plugin_{tag}"));
    let plugin = root.join("plugins/demo");
    let game = root.join("games/one");
    std::fs::create_dir_all(&plugin).unwrap();
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(
        plugin.join("plugin.wit"),
        "package demo:demo;\ninterface control { record probe { seen: u32 } }\n",
    )
    .unwrap();
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/game1.wit");
    let text = std::fs::read_to_string(base).unwrap();
    let from = "interface control {";
    assert!(text.contains(from), "fixture lost `{from}`");
    let wit = game.join("contract.wit");
    std::fs::write(&wit, text.replace(from, &format!("{from}\n{add}"))).unwrap();
    wit
}

fn has_probe(wit: &Path) -> bool {
    let g = se_contract::generate(wit).expect("generates");
    g.contract.records.iter().any(|r| r.name == "probe")
}

#[test]
fn a_game_gets_a_plugin_only_by_using_it() {
    assert!(!has_probe(&project("unused", "")));
    assert!(has_probe(&project("used", "  use demo:demo/control.{probe};")));
}
