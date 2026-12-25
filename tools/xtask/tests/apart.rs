//! The game that players get holds nothing that is only for making and trying it.
use std::process::Command;

fn tree(args: &[&str]) -> String {
    let cargo = std::env::var("CARGO").unwrap_or("cargo".into());
    let out = Command::new(cargo)
        .args(["tree", "--offline", "--locked", "--prefix", "none", "-p", "app"])
        .args(args)
        .output()
        .expect("cargo runs");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}
#[test]
fn no_tool_goes_into_the_game() {
    let game = tree(&["-e", "normal,build"]);
    let named = |n: &str| game.lines().any(|l| l.starts_with(&format!("{n} v")));
    assert!(["sim", "data", "ui", "scene", "words", "gpu"].into_iter().all(named), "{game}");
    let tools: Vec<String> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .unwrap()
        .map(|d| d.unwrap().file_name().into_string().unwrap())
        .collect();
    assert!(tools.len() >= 5, "{tools:?}");
    let inside: Vec<_> = tools.iter().filter(|t| named(t)).collect();
    assert!(inside.is_empty(), "the game links {inside:?}");
}
/// The notes and ways in for tests lie behind the feature `proof`.
#[test]
fn no_way_in_for_tests_goes_into_the_game() {
    let with = |more: &[&str]| {
        let all = tree(&[&["-e", "normal", "-f", "{p} [{f}]"], more].concat());
        all.lines().filter(|l| l.contains("[proof") || l.contains(",proof")).map(String::from).collect::<Vec<_>>()
    };
    assert_eq!(with(&[]), [""; 0]);
    assert!(!with(&["--features", "ui/proof"]).is_empty(), "this test can see it when it is there");
}
