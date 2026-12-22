//! Draws one page with every fault on purpose and checks that each is named, and that marked ones are let through.
use std::process::Command;

fn check(dir: &std::path::Path, name: &str, svg: &str) -> Vec<String> {
    let f = dir.join(format!("{name}.html"));
    let page = format!(
        "<!doctype html><style>*{{margin:0}}text{{font:60px serif;fill:#111}}</style><body><svg width='1200' height='630' viewBox='0 0 1200 630'><rect width='1200' height='630' fill='#fff'/>{svg}</svg>"
    );
    std::fs::write(&f, page).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_fussybowerbird")).args(["check", "--json", "--log"]).arg(dir.join("none.json")).arg(&f).output().unwrap();
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&o.stderr)));
    let mut rules: Vec<String> = v["findings"].as_array().unwrap().iter().map(|f| f["rule"].as_str().unwrap().to_owned()).collect();
    rules.sort();
    rules.dedup();
    assert_eq!(o.status.success(), !o.stdout.windows(4).any(|w| w == b"FAIL"), "exit code and findings disagree");
    rules
}

#[test]
fn every_fault_is_named() {
    let d = tempfile::tempdir().unwrap();
    for (name, svg, want) in [
        ("fine", "<text x='100' y='300'>All good here</text>", vec![]),
        ("cut", "<text x='1000' y='300'>Runs off the side</text>", vec!["cut"]),
        ("bleed", "<text x='1000' y='300' data-bleed>Runs off the side</text>", vec![]),
        ("edge", "<text x='4' y='300'>Too close</text>", vec!["edge"]),
        ("covered", "<text x='100' y='300'>Hidden words</text><rect x='90' y='240' width='200' height='90' fill='#c00'/>", vec!["covered"]),
        ("overlap", "<text x='100' y='300'>First line</text><text x='110' y='320'>Second line</text>", vec!["overlap"]),
        (
            "spill",
            "<rect id='box' x='90' y='240' width='120' height='90' fill='#eee'/><text x='100' y='300' data-in='box'>Too long for it</text>",
            vec!["spill"],
        ),
        ("font", "<text x='100' y='300' style='font-family:NoSuchFace'>Fallback</text>", vec!["font"]),
        ("small", "<text x='100' y='300' style='font-size:12px'>Tiny words</text>", vec!["small"]),
        ("contrast", "<text x='100' y='300' style='fill:#ddd'>Pale words</text>", vec!["contrast"]),
        (
            "light on a dark pattern",
            "<pattern id='p' width='12' height='14' patternUnits='userSpaceOnUse'><rect width='12' height='14' fill='#222'/><rect y='11' width='12' height='3' fill='#111'/></pattern><rect width='1200' height='630' fill='url(#p)'/><text x='100' y='300' style='fill:#fff'>Felt board</text>",
            vec![],
        ),
        (
            "dark on a dark pattern",
            "<pattern id='p' width='12' height='14' patternUnits='userSpaceOnUse'><rect width='12' height='14' fill='#222'/><rect y='11' width='12' height='3' fill='#111'/></pattern><rect width='1200' height='630' fill='url(#p)'/><text x='100' y='300'>Felt board</text>",
            vec!["contrast"],
        ),
        (
            "grain over words",
            "<text x='100' y='300'>Printed words</text><pattern id='p' width='12' height='14' patternUnits='userSpaceOnUse'><rect width='2' height='2' fill='#c00'/></pattern><rect width='1200' height='630' fill='url(#p)'/>",
            vec![],
        ),
        ("empty", "<circle cx='300' cy='300' r='90'/>", vec!["empty"]),
    ] {
        assert_eq!(check(d.path(), name, svg), want, "{name}");
    }
}
