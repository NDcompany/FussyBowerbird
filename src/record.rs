//! The record of past covers, and the colour maths that spots a repeat.
use crate::Finding;
use anyhow::{Context, Result, bail};
use image::{RgbImage, imageops};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub type Palette = Vec<(String, f64)>;

#[derive(Serialize, Deserialize)]
pub struct Cover {
    pub cover: String,
    pub object: String,
    pub reference: String,
    pub date: String,
    pub fonts: Vec<String>,
    pub colours: Palette,
}

fn lab([r, g, b]: [u8; 3]) -> [f64; 3] {
    let f = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (f(r), f(g), f(b));
    let h = |v: f64| if v > 0.008856 { v.cbrt() } else { 7.787 * v + 16.0 / 116.0 };
    let x = h((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
    let y = h(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = h((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// CIE76 distance: about 2 is just visible, 10 is a clearly different shade.
fn dist(a: [u8; 3], b: [u8; 3]) -> f64 {
    lab(a).iter().zip(lab(b)).map(|(p, q)| (p - q).powi(2)).sum::<f64>().sqrt()
}

fn hex(s: &str) -> Option<[u8; 3]> {
    let v = u32::from_str_radix(s.strip_prefix('#')?, 16).ok()?;
    (s.len() == 7).then_some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// The five largest flat colours with their share of the picture.
pub fn palette(im: &RgbImage) -> Palette {
    let small = imageops::thumbnail(im, 240, 126);
    let mut bins = std::collections::HashMap::<[u8; 3], (u32, [u32; 3])>::new();
    for p in small.pixels() {
        let b = bins.entry(p.0.map(|v| v >> 3)).or_default();
        b.0 += 1;
        for i in 0..3 {
            b.1[i] += p.0[i] as u32;
        }
    }
    let mut bins: Vec<_> = bins.into_values().map(|(n, s)| (n, s.map(|v| (v / n) as u8))).collect();
    bins.sort_by(|a, b| b.cmp(a));
    let mut out: Vec<(u32, [u8; 3])> = vec![];
    for (n, c) in bins {
        match out.iter_mut().find(|o| dist(o.1, c) < 14.0) {
            Some(o) => o.0 += n,
            None => out.push((n, c)),
        }
    }
    out.sort_by(|a, b| b.cmp(a));
    let total = (small.width() * small.height()) as f64;
    out.iter().take(5).map(|(n, [r, g, b])| (format!("#{r:02x}{g:02x}{b:02x}"), (*n as f64 / total * 1000.0).round() / 1000.0)).collect()
}

/// Two covers look alike at a glance when the ground and the second colour are both close.
fn alike(a: &Palette, b: &Palette) -> bool {
    let close = |i: usize, max: f64| match (a.get(i).and_then(|c| hex(&c.0)), b.get(i).and_then(|c| hex(&c.0))) {
        (Some(p), Some(q)) => dist(p, q) < max,
        _ => false,
    };
    close(0, 10.0) && close(1, 16.0)
}

pub fn load(log: &Path) -> Result<Vec<Cover>> {
    if !log.exists() {
        return Ok(vec![]);
    }
    serde_json::from_str(&std::fs::read_to_string(log)?).with_context(|| format!("{} is not a valid record", log.display()))
}

pub fn repeats(name: &str, colours: &Palette, fonts: &[String], past: &[Cover]) -> Vec<Finding> {
    let mut out = vec![];
    for c in past.iter().filter(|c| c.cover != name) {
        let face = fonts.first().filter(|f| c.fonts.first() == Some(f));
        let (level, rule, why) = match (alike(colours, &c.colours), face) {
            (true, Some(f)) => ("FAIL", "repeat", format!("same colours and the same headline face ({f}) as this past cover")),
            (true, None) => ("WARN", "colours", "ground and second colour are close to this past cover".into()),
            (false, Some(f)) => ("WARN", "face", format!("{f} already led this past cover")),
            _ => continue,
        };
        out.push(Finding { level: level.into(), rule: rule.into(), text: c.cover.clone(), why });
    }
    out
}

pub fn add(log: &Path, new: Cover) -> Result<usize> {
    let mut all = load(log)?;
    if let Some(c) = all.iter().find(|c| c.cover != new.cover && c.object.eq_ignore_ascii_case(&new.object)) {
        bail!("\"{}\" was already used for {}; one story, one object, so pick another", new.object, c.cover);
    }
    all.retain(|c| c.cover != new.cover);
    all.push(new);
    std::fs::write(log, serde_json::to_string_pretty(&all)? + "\n")?;
    Ok(all.len())
}

/// Today's date in UTC, from the days since 1970 (Howard Hinnant's civil_from_days).
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    civil((secs / 86400) as i64)
}

fn civil(days: i64) -> String {
    let z = days + 719468;
    let (era, doe) = (z.div_euclid(146097), z.rem_euclid(146097));
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cover(name: &str, object: &str, font: &str, c: [&str; 2]) -> Cover {
        Cover {
            cover: name.into(),
            object: object.into(),
            reference: "test".into(),
            date: civil(0),
            fonts: vec![font.into()],
            colours: vec![(c[0].into(), 0.6), (c[1].into(), 0.2)],
        }
    }

    #[test]
    fn dates() {
        assert_eq!(civil(0), "1970-01-01");
        assert_eq!(civil(19782), "2024-02-29");
        assert_eq!(civil(20804), "2026-12-17");
    }

    #[test]
    fn repeats_need_colour_and_face() {
        let past = [cover("a", "x", "Anton", ["#ffffff", "#cc0000"])];
        let rule = |font: &str, c: [&str; 2]| {
            let n = cover("b", "y", font, c);
            repeats("b", &n.colours, &n.fonts, &past).first().map(|f| f.rule.clone()).unwrap_or_default()
        };
        assert_eq!(rule("Anton", ["#fefefe", "#c80404"]), "repeat");
        assert_eq!(rule("Lora", ["#fefefe", "#c80404"]), "colours");
        assert_eq!(rule("Anton", ["#003366", "#ffcc00"]), "face");
        assert_eq!(rule("Lora", ["#003366", "#ffcc00"]), "");
    }

    #[test]
    fn one_object_once() {
        let d = tempfile::tempdir().unwrap();
        let log = d.path().join("covers.json");
        assert_eq!(add(&log, cover("a", "Till receipt", "A", ["#fff000", "#000000"])).unwrap(), 1);
        assert_eq!(add(&log, cover("a", "till receipt", "A", ["#fff000", "#000000"])).unwrap(), 1);
        assert!(add(&log, cover("b", "till receipt", "B", ["#000000", "#ffffff"])).is_err());
    }

    #[test]
    fn palette_orders_by_area() {
        let im = RgbImage::from_fn(240, 126, |x, _| image::Rgb(if x < 180 { [255, 0, 0] } else { [0, 0, 255] }));
        let p = palette(&im);
        assert_eq!((p[0].0.as_str(), p[1].0.as_str()), ("#ff0000", "#0000ff"));
        assert_eq!(p[0].1, 0.75);
    }
}
