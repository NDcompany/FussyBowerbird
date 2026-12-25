//! One headless Chrome for the whole run, driven over the DevTools protocol.
use anyhow::{Context, Result, bail};
use base64::{Engine, prelude::BASE64_STANDARD};
use image::RgbImage;
use serde_json::{Value, json};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tungstenite::{Message, WebSocket, protocol::WebSocketConfig};

const WAIT: Duration = Duration::from_secs(60);

/// One page at a time needs one renderer and no helpers: this halves the memory of a stock launch.
const FLAGS: [&str; 18] = [
    "--headless=new",
    "--remote-debugging-port=0",
    "--in-process-gpu",
    "--disable-gpu",
    "--renderer-process-limit=1",
    "--disable-site-isolation-trials",
    "--disable-features=SpareRendererForSitePerProcess,BackForwardCache",
    "--enable-features=NetworkServiceInProcess2",
    "--disable-extensions",
    "--disable-sync",
    "--disable-background-networking",
    "--disable-component-update",
    "--disable-default-apps",
    "--disable-breakpad",
    "--mute-audio",
    "--hide-scrollbars",
    "--no-first-run",
    "--no-default-browser-check",
];

/// Web fonts stay here between runs, so only the first cover with a face waits for the network.
fn cache() -> PathBuf {
    std::env::temp_dir().join("fussybowerbird-cache")
}

pub struct Browser {
    child: Child,
    ws: WebSocket<TcpStream>,
    session: String,
    id: u64,
    size: (u32, u32),
    draw: bool,
    /// A stylesheet or font of the open page never arrived.
    lost: bool,
    /// Second looks left for the whole run, so a batch without a network does not wait on every cover.
    retries: u32,
    profile: Option<tempfile::TempDir>,
}

/// chrome-headless-shell is the same engine without the browser around it, and needs about half the memory.
/// Playwright, Puppeteer and `npx @puppeteer/browsers install chrome-headless-shell` all leave one behind.
fn headless_shells() -> Vec<PathBuf> {
    let names: &[&str] = &["chrome-headless-shell", "chrome-headless-shell.exe", "headless_shell", "headless_shell.exe"];
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let mut roots: Vec<PathBuf> = std::env::var_os("PLAYWRIGHT_BROWSERS_PATH").map(PathBuf::from).into_iter().collect();
    if let Some(h) = home {
        roots.extend(["AppData/Local/ms-playwright", ".cache/ms-playwright", "Library/Caches/ms-playwright"].map(|d| h.join(d)));
        roots.push(h.join(".cache/puppeteer/chrome-headless-shell"));
    }
    let dirs = |d: &Path| -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        v.sort();
        v.reverse(); // newest build first
        v
    };
    let mut out = vec![];
    for build in roots.iter().flat_map(|r| dirs(r)).filter(|b| {
        let p = b.to_string_lossy();
        p.contains("headless") || p.contains("puppeteer")
    }) {
        out.extend(dirs(&build).iter().flat_map(|d| names.iter().map(|n| d.join(n))));
    }
    out
}

fn find() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("CHROME") {
        return Ok(p.into());
    }
    let mut guesses = headless_shells();
    guesses.extend([
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into(),
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge".into(),
        "/Applications/Chromium.app/Contents/MacOS/Chromium".into(),
    ]);
    for root in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"].iter().filter_map(std::env::var_os) {
        guesses.push(Path::new(&root).join("Google/Chrome/Application/chrome.exe"));
        guesses.push(Path::new(&root).join("Microsoft/Edge/Application/msedge.exe"));
    }
    for dir in std::env::var_os("PATH").iter().flat_map(std::env::split_paths) {
        for n in ["chrome-headless-shell", "google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge"] {
            guesses.push(dir.join(n));
        }
    }
    guesses.into_iter().find(|p| p.is_file()).context("no Chrome, Chromium or Edge found; set the CHROME environment variable to its path")
}

impl Browser {
    pub fn open(size: (u32, u32), draw: bool) -> Result<Self> {
        let profile = tempfile::tempdir()?;
        let exe = find()?;
        let mut child = Command::new(&exe)
            .args(FLAGS)
            .arg(format!("--user-data-dir={}", profile.path().display()))
            .arg(format!("--disk-cache-dir={}", cache().display()))
            .arg("about:blank")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("could not start {}", exe.display()))?;
        match connect(&mut child, profile.path()) {
            Ok(ws) => {
                let mut b = Browser { child, ws, session: String::new(), id: 0, size, draw, lost: false, retries: 10, profile: Some(profile) };
                let t = b.call("Target.createTarget", json!({"url": "about:blank"}))?;
                let s = b.call("Target.attachToTarget", json!({"targetId": t["targetId"], "flatten": true}))?;
                b.session = s["sessionId"].as_str().context("Chrome gave no session")?.into();
                b.call("Page.enable", json!({}))?;
                b.call("Network.enable", json!({}))?;
                b.call(
                    "Emulation.setDeviceMetricsOverride",
                    json!({"width": size.0, "height": size.1, "deviceScaleFactor": if draw { 2 } else { 1 }, "mobile": false}),
                )?;
                Ok(b)
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                Err(e)
            }
        }
    }

    fn read(&mut self) -> Result<Value> {
        loop {
            match self.ws.read().context("Chrome stopped answering")? {
                Message::Text(t) => {
                    let m: Value = serde_json::from_str(&t)?;
                    self.lost |= lost(&m);
                    return Ok(m);
                }
                Message::Close(_) => bail!("Chrome closed the connection"),
                _ => {}
            }
        }
    }

    fn send(&mut self, method: &str, params: Value) -> Result<u64> {
        self.id += 1;
        let mut m = json!({"id": self.id, "method": method, "params": params});
        if !self.session.is_empty() {
            m["sessionId"] = self.session.clone().into();
        }
        self.ws.send(Message::text(m.to_string()))?;
        Ok(self.id)
    }

    /// Waits for the answer to `id`, and for the page load event too when `load` is set.
    fn answer(&mut self, id: u64, mut load: bool) -> Result<Value> {
        let mut got = None;
        loop {
            let m = self.read()?;
            if m["id"] == id {
                if let Some(e) = m["error"]["message"].as_str() {
                    bail!("Chrome: {e}");
                }
                if let Some(e) = m["result"]["errorText"].as_str() {
                    bail!("the page did not open: {e}");
                }
                got = Some(m["result"].clone());
            } else if m["method"] == "Page.loadEventFired" {
                load = false;
            }
            if let Some(v) = got.take_if(|_| !load) {
                return Ok(v);
            }
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.send(method, params)?;
        self.answer(id, false)
    }

    fn eval(&mut self, js: &str) -> Result<Value> {
        let r = self.call("Runtime.evaluate", json!({"expression": js, "awaitPromise": true, "returnByValue": true}))?;
        if let Some(e) = r.get("exceptionDetails") {
            bail!("script error in the page: {}", e["exception"]["description"].as_str().unwrap_or("unknown"));
        }
        Ok(r["result"]["value"].clone())
    }

    /// Opens a cover, then returns its picture (twice the size to draw it, a quarter to check it) and what the probe read.
    pub fn look(&mut self, cover: &Path) -> Result<(RgbImage, crate::Seen)> {
        let full = std::path::absolute(cover)?;
        if !full.is_file() {
            bail!("no such file");
        }
        // one lost request would otherwise draw a fallback face and blame the cover for it
        for last in [false, false, true] {
            self.lost = false;
            let id = self.send("Page.navigate", json!({"url": file_url(&full)}))?;
            self.answer(id, true)?;
            self.eval("document.fonts.ready.then(() => Promise.all([...document.images].map(i => i.decode().catch(() => {})))).then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))).then(() => 1)")?;
            if !self.lost || last || self.retries == 0 {
                break;
            }
            self.retries -= 1;
            std::thread::sleep(Duration::from_secs(1));
        }
        let shot = self.call(
            "Page.captureScreenshot",
            json!({"format": "png", "optimizeForSpeed": true, "clip": {"x": 0, "y": 0, "width": self.size.0, "height": self.size.1, "scale": if self.draw { 1.0 } else { 0.25 }}}),
        )?;
        let png = BASE64_STANDARD.decode(shot["data"].as_str().context("Chrome sent no picture")?)?;
        let seen = self.eval(include_str!("probe.js"))?;
        let seen = serde_json::from_str(seen.as_str().context("the check read nothing")?)?;
        Ok((image::load_from_memory(&png)?.to_rgb8(), seen))
    }
}

/// True for a stylesheet or font that the network lost or a server was too busy to send. A 404 stays a 404, so it is not one.
fn lost(m: &Value) -> bool {
    let p = &m["params"];
    let busy = |s: u64| s == 429 || s >= 500;
    matches!(p["type"].as_str(), Some("Stylesheet" | "Font"))
        && (m["method"] == "Network.loadingFailed" || m["method"] == "Network.responseReceived" && p["response"]["status"].as_u64().is_some_and(busy))
}

/// Chrome writes the port it chose into its profile folder.
fn connect(child: &mut Child, profile: &Path) -> Result<WebSocket<TcpStream>> {
    let start = Instant::now();
    let (port, path) = loop {
        if let Ok(t) = std::fs::read_to_string(profile.join("DevToolsActivePort"))
            && let Some((port, path)) = t.trim().split_once('\n')
        {
            break (port.trim().to_owned(), path.trim().to_owned());
        }
        if let Some(s) = child.try_wait()? {
            bail!("Chrome stopped at once ({s})");
        }
        if start.elapsed() > WAIT {
            bail!("Chrome did not start within a minute");
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    let tcp = TcpStream::connect(format!("127.0.0.1:{port}"))?;
    tcp.set_read_timeout(Some(WAIT))?;
    let cfg = WebSocketConfig::default().max_message_size(None).max_frame_size(None);
    let (ws, _) = tungstenite::client::client_with_config(format!("ws://127.0.0.1:{port}{path}"), tcp, Some(cfg))
        .map_err(|e| anyhow::anyhow!("could not talk to Chrome: {e}"))?;
    Ok(ws)
}

fn file_url(p: &Path) -> String {
    let mut u = String::from(if cfg!(windows) { "file:///" } else { "file://" });
    for b in p.to_string_lossy().replace('\\', "/").bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'_' | b'.' | b'~' => u.push(b as char),
            _ => u.push_str(&format!("%{b:02X}")),
        }
    }
    u
}

impl Drop for Browser {
    fn drop(&mut self) {
        self.session.clear();
        let _ = self.send("Browser.close", json!({}));
        let end = Instant::now() + Duration::from_secs(5);
        while Instant::now() < end && matches!(self.child.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        // Windows can hold the profile's files for a moment after Chrome ends
        if let Some(p) = self.profile.take() {
            let dir = p.keep();
            for _ in 0..20 {
                if std::fs::remove_dir_all(&dir).is_ok() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn urls_escape_spaces_and_hashes() {
        let u = super::file_url(std::path::Path::new("/a b/c#1.html"));
        assert!(u.ends_with("/a%20b/c%231.html"), "{u}");
    }
}
