mod browser;
mod record;

use anyhow::{Context, Result, bail};
use base64::{Engine, prelude::BASE64_STANDARD};
use clap::{Args, Parser, Subcommand};
use image::{RgbImage, imageops};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Render, check and log one-off cover images written as HTML.
/// Needs Chrome, Chromium or Edge (set CHROME to its path if it is not found).
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Args)]
struct Page {
    /// Picture size
    #[arg(long, default_value = "1200x630", value_parser = size)]
    size: (u32, u32),
    /// The record of past covers
    #[arg(long, default_value = "covers.json")]
    log: PathBuf,
}

#[derive(Subcommand)]
enum Cmd {
    /// Draw each cover to webp (full size and 800 wide), then check it
    Render {
        #[arg(required = true)]
        covers: Vec<PathBuf>,
        #[arg(long, default_value = "covers")]
        out: PathBuf,
        /// Also save a png at twice the size
        #[arg(long)]
        png: bool,
        #[command(flatten)]
        page: Page,
    },
    /// Look for cut, hidden or overlapping words, missing fonts and repeated looks
    Check {
        #[arg(required = true)]
        covers: Vec<PathBuf>,
        /// Print JSON, one object per line
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        page: Page,
    },
    /// Add a finished cover to the record
    Log {
        cover: PathBuf,
        /// The object the cover is built from, for example "till receipt"
        #[arg(long)]
        object: String,
        /// What you looked at for direction, or "none"
        #[arg(long)]
        reference: String,
        #[command(flatten)]
        page: Page,
    },
    /// List the objects already used, or ask whether one is free: used till receipt (exits 1 when taken)
    Used {
        /// Words to look for in the objects
        word: Vec<String>,
        /// Show faces and colours too
        #[arg(long)]
        all: bool,
        #[arg(long, default_value = "covers.json")]
        log: PathBuf,
    },
    /// Build one page that shows every cover in a folder, for sign-off
    Preview {
        folder: PathBuf,
        /// Folder of current covers with the same names, shown beside the new ones
        #[arg(long)]
        old: Option<PathBuf>,
        #[arg(long, default_value = "New covers")]
        title: String,
    },
}

/// What the probe script reads in the page.
#[derive(Deserialize)]
pub struct Seen {
    out: Vec<Finding>,
    fonts: Vec<String>,
    words: usize,
}

#[derive(Serialize, Deserialize)]
pub struct Finding {
    level: String,
    rule: String,
    text: String,
    why: String,
}

fn size(s: &str) -> Result<(u32, u32), String> {
    s.split_once('x')
        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
        .filter(|(w, h)| (200..=4000).contains(w) && (200..=4000).contains(h))
        .ok_or_else(|| "use WIDTHxHEIGHT between 200 and 4000, for example 1200x630".into())
}

fn stem(p: &Path) -> String {
    p.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

fn webp(im: &RgbImage, w: u32, h: u32, quality: f32, to: &Path) -> Result<()> {
    let s = imageops::thumbnail(im, w, h);
    std::fs::write(to, &*webp::Encoder::from_rgb(s.as_raw(), w, h).encode(quality))?;
    Ok(())
}

fn save(im: &RgbImage, name: &str, Draw { out, png }: Draw, (w, h): (u32, u32)) -> Result<()> {
    if png {
        im.save(out.join(format!("{name}@2x.png")))?;
    }
    webp(im, w, h, 90.0, &out.join(format!("{name}.webp")))?;
    if w > 800 {
        webp(im, 800, (800 * h + w / 2) / w, 86.0, &out.join(format!("{name}-800w.webp")))?;
    }
    Ok(())
}

/// One line per rule, worst first, so forty slips of one kind cost one line and not forty.
fn report(name: &str, found: &[Finding]) -> String {
    let mut groups: Vec<(&Finding, usize)> = vec![];
    for f in found {
        match groups.iter_mut().find(|(g, _)| g.level == f.level && g.rule == f.rule) {
            Some(g) => g.1 += 1,
            None => groups.push((f, 0)),
        }
    }
    if groups.is_empty() {
        return format!("{name}: clean");
    }
    let fails = found.iter().filter(|f| f.level == "FAIL").count();
    let mut out = format!("{name}: {fails} to fix, {} to look at", found.len() - fails);
    for (f, more) in groups {
        let text = if f.text.is_empty() { String::new() } else { format!("\"{}\" ", f.text) };
        out += &format!("\n  {} {}: {text}{}", f.level, f.rule, f.why);
        if more > 0 {
            out += &format!(" (+{more} more)");
        }
    }
    out
}

/// What `run` does with each cover.
#[derive(Clone, Copy)]
struct Draw<'a> {
    out: &'a Path,
    png: bool,
}

/// Opens every cover in one browser, draws it when asked, and reports. True when nothing fails.
fn run(covers: &[PathBuf], page: &Page, draw: Option<Draw>, as_json: bool) -> Result<bool> {
    let mut past = record::load(&page.log)?;
    if let Some(d) = draw {
        std::fs::create_dir_all(d.out)?;
    }
    let mut chrome = browser::Browser::open(page.size, draw.is_some())?;
    let mut good = true;
    std::thread::scope(|s| {
        let mut saving = None::<std::thread::ScopedJoinHandle<Result<()>>>;
        for c in covers {
            let (im, seen) = chrome.look(c).with_context(|| c.display().to_string())?;
            let (name, colours) = (stem(c), record::palette(&im));
            // encode this one while the browser loads the next; never more than one waiting
            if let Some(j) = saving.take() {
                j.join().expect("the saving thread stopped")?;
            }
            if let Some(d) = draw {
                let name = name.clone();
                saving = Some(s.spawn(move || save(&im, &name, d, page.size)));
            }
            let mut found = seen.out;
            found.extend(record::repeats(&name, &colours, &seen.fonts, &past));
            if seen.words > 45 {
                found.push(Finding {
                    level: "WARN".into(),
                    rule: "words".into(),
                    text: String::new(),
                    why: format!("{} words; a cover is read in a second", seen.words),
                });
            }
            found.sort_by(|a, b| a.level.cmp(&b.level));
            good &= found.iter().all(|f| f.level != "FAIL");
            if as_json {
                println!("{}", serde_json::json!({"cover": name, "findings": found, "fonts": seen.fonts, "words": seen.words, "colours": colours}));
            } else {
                println!("{}", report(&name, &found));
            }
            // the covers of one batch must differ from each other too
            past.retain(|p| p.cover != name);
            past.push(record::Cover { cover: name, object: String::new(), reference: String::new(), date: String::new(), fonts: seen.fonts, colours });
        }
        saving.map_or(Ok(()), |j| j.join().expect("the saving thread stopped"))
    })?;
    Ok(good)
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn data_uri(p: &Path) -> Result<String> {
    let kind = match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "jpg" | "jpeg" => "jpeg",
        e => e,
    };
    Ok(format!("data:image/{kind};base64,{}", BASE64_STANDARD.encode(std::fs::read(p)?)))
}

fn preview(folder: &Path, old: Option<&Path>, title: &str) -> Result<()> {
    let mut covers: Vec<PathBuf> = std::fs::read_dir(folder)
        .with_context(|| folder.display().to_string())?
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "webp") && !stem(p).ends_with("-800w"))
        .collect();
    covers.sort();
    if covers.is_empty() {
        bail!("no .webp covers in {}; run render first", folder.display());
    }
    let mut items = String::new();
    for p in &covers {
        let name = stem(p);
        let small = folder.join(format!("{name}-800w.webp"));
        let was = old.and_then(|o| ["webp", "png", "jpg", "jpeg"].iter().map(|e| o.join(format!("{name}.{e}"))).find(|q| q.is_file()));
        let was = match was {
            Some(q) => format!("<figure><img src=\"{}\" alt=\"Current cover\"><figcaption>Now</figcaption></figure>", data_uri(&q)?),
            None => String::new(),
        };
        let n = escape(&name);
        items += &format!(
            "<article><img class=\"new\" src=\"{}\" alt=\"Proposed cover for {n}\"><h2>{n}</h2><label><input type=\"checkbox\" value=\"{n}\"> Change this one</label>{was}</article>\n",
            data_uri(if small.is_file() { &small } else { p })?
        );
    }
    let html = include_str!("preview.html").replace("{{title}}", &escape(title)).replace("{{items}}", &items);
    let to = folder.join("preview.html");
    std::fs::write(&to, html)?;
    println!("{}: {} covers", to.display(), covers.len());
    Ok(())
}

fn act(cmd: Cmd) -> Result<bool> {
    match cmd {
        Cmd::Render { covers, out, png, page } => return run(&covers, &page, Some(Draw { out: &out, png }), false),
        Cmd::Check { covers, json, page } => return run(&covers, &page, None, json),
        Cmd::Log { cover, object, reference, page } => {
            let (im, seen) = browser::Browser::open(page.size, false)?.look(&cover).with_context(|| cover.display().to_string())?;
            let n = record::add(
                &page.log,
                record::Cover { cover: stem(&cover), object, reference, date: record::today(), fonts: seen.fonts, colours: record::palette(&im) },
            )?;
            println!("{} logged, {n} covers in {}", stem(&cover), page.log.display());
        }
        Cmd::Used { word, all, log } => {
            let past = record::load(&log)?;
            let hit = |c: &&record::Cover| word.iter().all(|w| c.object.to_lowercase().contains(&w.to_lowercase()));
            let hits: Vec<_> = past.iter().filter(hit).collect();
            if all || !word.is_empty() {
                for c in &hits {
                    let colours: Vec<&str> = c.colours.iter().take(3).map(|c| c.0.as_str()).collect();
                    println!("{}: {} | {} | {}", c.cover, c.object, c.fonts.join(", "), colours.join(" "));
                }
                if hits.is_empty() {
                    println!("free");
                } else if !word.is_empty() {
                    return Ok(false); // taken: exit 1 so scripts can branch
                }
            } else {
                println!("{} objects used: {}", hits.len(), hits.iter().map(|c| c.object.as_str()).collect::<Vec<_>>().join("; "));
            }
        }
        Cmd::Preview { folder, old, title } => preview(&folder, old.as_deref(), &title)?,
    }
    Ok(true)
}

fn main() -> ExitCode {
    match act(Cli::parse().cmd) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_per_rule() {
        let f = |level: &str, rule: &str, text: &str| Finding { level: level.into(), rule: rule.into(), text: text.into(), why: "why".into() };
        let r = report("a", &[f("FAIL", "cut", "x"), f("FAIL", "cut", "y"), f("WARN", "edge", "z")]);
        assert_eq!(r, "a: 2 to fix, 1 to look at\n  FAIL cut: \"x\" why (+1 more)\n  WARN edge: \"z\" why");
        assert_eq!(report("a", &[]), "a: clean");
    }
}
