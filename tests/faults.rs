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
        ("data-ignore", "<text x='100' y='300'>All good here</text><text x='1000' y='300' data-ignore>Runs off the side</text>", vec![]),
        ("edge", "<text x='4' y='300'>Too close</text>", vec!["edge"]),
        ("covered", "<text x='100' y='300'>Hidden words</text><rect x='90' y='240' width='200' height='90' fill='#c00'/>", vec!["covered"]),
        ("data-covered", "<text x='100' y='300' data-covered>Hidden words</text><rect x='90' y='240' width='200' height='90' fill='#c00'/>", vec![]),
        ("overlap", "<text x='100' y='300'>First line</text><text x='110' y='320'>Second line</text>", vec!["overlap"]),
        (
            "spill",
            "<rect id='box' x='90' y='240' width='120' height='90' fill='#eee'/><text x='100' y='300' data-in='box'>Too long for it</text>",
            vec!["spill"],
        ),
        ("holder", "<text x='100' y='300' data-in='nope'>A name with no box</text>", vec!["holder"]),
        ("font", "<text x='100' y='300' style='font-family:NoSuchFace'>Fallback</text>", vec!["font"]),
        ("small", "<text x='100' y='300' style='font-size:12px'>Tiny words</text>", vec!["small"]),
        ("contrast", "<text x='100' y='300' style='fill:#ddd'>Pale words</text>", vec!["contrast"]),
        (
            "crosses",
            "<rect width='1200' height='630' fill='#eee'/><rect x='90' y='240' width='80' height='90' fill='#aaf'/><text x='100' y='300'>Words cross over here</text>",
            vec!["crosses"],
        ),
        (
            "data-crosses",
            "<rect width='1200' height='630' fill='#eee'/><rect x='90' y='240' width='80' height='90' fill='#aaf'/><text x='100' y='300' data-crosses>Words cross over here</text>",
            vec![],
        ),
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

/// Serves a stylesheet and its font, and hangs up on the first request for each, as a shaky network would.
/// `tests/box.ttf` is our own one-letter font: "A" is a plain box.
#[test]
fn a_lost_font_request_is_tried_again() {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = server.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut asked = std::collections::HashSet::new();
        for mut c in server.incoming().flatten() {
            let mut b = [0; 4096];
            let n = c.read(&mut b).unwrap_or(0);
            let ask = String::from_utf8_lossy(&b[..n]).into_owned();
            let path = ask.split(' ').nth(1).unwrap_or("").to_owned();
            let (kind, body): (_, &[u8]) = match path.as_str() {
                "/link.css" => ("text/css", b"@font-face{font-family:Box;src:url(/link.ttf)}"),
                "/import.css" => ("text/css", b"@font-face{font-family:Box;src:url(/import.ttf)}"),
                "/link.ttf" | "/import.ttf" => ("font/ttf", include_bytes!("box.ttf")),
                _ => continue, // a connection opened ahead of time, with nothing asked on it
            };
            if !asked.insert(path) {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = c.write_all(head.as_bytes()).and_then(|_| c.write_all(body));
            }
        }
    });
    let d = tempfile::tempdir().unwrap();
    for (name, load) in [
        (
            "link",
            format!(
                "</svg><link rel='stylesheet' href='http://127.0.0.1:{port}/link.css'><svg width='1200' height='630' style='position:absolute;left:0;top:0'>"
            ),
        ),
        ("import", format!("<style>@import url(http://127.0.0.1:{port}/import.css);</style>")),
    ] {
        let svg = format!("{load}<text x='100' y='300' style='font-family:Box'>AAAA</text>");
        assert_eq!(check(d.path(), name, &svg), Vec::<String>::new(), "{name}");
    }
}
