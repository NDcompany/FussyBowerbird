<p align="center"><img src="assets/logo/logo-256.png" alt="FussyBowerbird: an engraved crested bowerbird holding a button, on violet" width="160" height="160"></p>

<h1 align="center">FussyBowerbird</h1>

<p align="center"><strong>Blog covers and share images that never repeat, made by your coding agent and checked by a fast Rust CLI.</strong></p>

<p align="center">
  <a href="https://github.com/NDcompany/FussyBowerbird/actions/workflows/ci.yml"><img src="https://github.com/NDcompany/FussyBowerbird/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/NDcompany/FussyBowerbird/releases/latest"><img src="https://img.shields.io/github/v/release/NDcompany/FussyBowerbird" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-blue" alt="MIT licence"></a>
  <a href="https://github.com/NDcompany/FussyBowerbird/wiki"><img src="https://img.shields.io/badge/docs-wiki-8a5cf6" alt="Wiki"></a>
</p>

<p align="center"><img src="assets/hero.webp" alt="A collector's tray of blue objects, with an empty space marked 'your next one'" width="820"></p>

FussyBowerbird is the cover pipeline we built at [N&D Co.](https://ndcompany.in) for our own publications. It ran in-house on every cover we shipped, and we have now released it as open source.

It has two parts:

- **An agent skill** that tells Claude Code, Codex, OpenCode and other coding agents how to design a cover: pick one real object from the story and build the image around it in plain HTML and SVG.
- **A Rust CLI** that renders the cover with headless Chrome, checks it for layout faults, refuses repeats and builds a sign-off page.

No image model, no API key and no templates. Every cover is an editable file in your repo.

## Why

Generated covers drift towards the same look: the same gradient, the same robot, the same headline face. Hand-made ones break in quieter ways: a word cut off at the edge, a label hidden behind a shape, a web font that never loaded. FussyBowerbird handles both. The skill keeps every design different, and the CLI catches the faults before anyone sees them.

## Features

| | |
|---|---|
| **One story, one object** | A post on runaway API costs becomes a till receipt; a post on security becomes a row of door locks. The skill includes an idea list for when the agent is stuck. |
| **Never repeats** | `covers.json` records the object, fonts and colours of every cover. A reused object is refused, and a cover that shares its palette and headline face with an earlier one fails the check. |
| **Layout check** | Runs inside the rendered page and names each fault: text cut off, covered, overlapping or spilling out of its label, a font that failed to load, type too small or too pale. |
| **Sign-off page** | `preview` puts every cover on one page with tick boxes and copies your answer in a form the agent can act on. |
| **CI-ready** | Exit codes 0 (clean), 1 (needs fixing) and 2 (error), plus `--json` output. |
| **75-design gallery** | Each design has an ID, name, fonts, colours, sample and HTML source. Ask for "a cover in the style of FB-012" and the agent borrows that layout for a new object. |

<p align="center"><img src="assets/gallery.webp" alt="Twelve covers made with FussyBowerbird, each built around a different object" width="820"></p>

<p align="center"><a href="gallery/GALLERY.md"><strong>Browse the gallery</strong></a> · <code>gallery/catalog.json</code> for scripts</p>

## Quick start

You need Chrome, Chromium or Edge.

**1. Install the CLI**

```sh
cargo install --git https://github.com/NDcompany/FussyBowerbird --locked
```

Or with Homebrew or Scoop:

```bash
brew install oceanofanything/tap/fussybowerbird        # macOS and Linux
```

```powershell
scoop bucket add ndco https://github.com/OCEANOFANYTHING/homebrew-tap   # Windows
scoop install ndco/fussybowerbird
```

Or download a prebuilt binary for Windows, macOS (Intel and Apple silicon) or Linux (x86-64 and ARM64) from [Releases](https://github.com/NDcompany/FussyBowerbird/releases) and put it on your `PATH`.

**2. Add the skill to your agent**

```sh
npx skills add NDcompany/FussyBowerbird
```

Claude Code users can install it as a plugin instead:

```
/plugin marketplace add NDcompany/FussyBowerbird
/plugin install fussy-bowerbird@fussy-bowerbird
```

**3. Ask for a cover**

> Make a cover for posts/my-post.md.

The agent designs the cover, renders it, fixes whatever the check reports and logs it. The [wiki](https://github.com/NDcompany/FussyBowerbird/wiki) walks through a full run with screenshots.

### Make a cover by hand

```sh
# copy the example
curl -LO https://raw.githubusercontent.com/NDcompany/FussyBowerbird/main/skills/fussy-bowerbird/examples/billboard.html
cp billboard.html cover.html

# edit the <text ...> lines in cover.html, then render it
fussybowerbird render cover.html

# make one mistake on purpose: push a line off the page, then check
sed -i.bak 's/x="120" y="170"/x="1400" y="170"/' cover.html
fussybowerbird check cover.html

# fix it and render again
mv cover.html.bak cover.html
fussybowerbird render cover.html
```

## CLI

```sh
fussybowerbird render cover.html          # covers/cover.webp + covers/cover-800w.webp, then the check
fussybowerbird check *.html               # check only; add --json for scripts
fussybowerbird used receipt               # has this object been used? prints "free" (exit 0) or the match (exit 1)
fussybowerbird log cover.html --object "till receipt" --reference "none"
fussybowerbird preview covers             # one sign-off page for a batch
```

Options: `--size 1080x1080` for other formats, `--png` on `render` for a PNG at twice the size.

A report reads like this:

```
receipt: 2 to fix, 1 to look at
  FAIL cut: "tool call" runs off the picture by 41px (+1 more)
  WARN small: "thank you" 14px type will be unreadable on a card
```

When a fault is intended, mark the element with `data-bleed`, `data-covered`, `data-crosses` or `data-ignore`. Add `data-in="label"` to text that must stay inside the shape with that id. Every rule and threshold is listed on the wiki page [The check](https://github.com/NDcompany/FussyBowerbird/wiki/The-check).

## Performance

Measured on Windows 10 against a minimal [Playwright](https://playwright.dev) script that opens the same files in one browser and saves a PNG of each, which is how four of the six public cover skills we read take their screenshots. Both used the same headless Chromium build. FussyBowerbird's times include the full check and two WebP files per cover. Medians of five runs; memory is the peak of the whole process tree, browser included.

| Covers | FussyBowerbird, first run | FussyBowerbird, fonts cached | Playwright script |
|---|---|---|---|
| 1 | 1.5 s, 114 MB | 1.2 s, 119 MB | 1.3 s, 271 MB |
| 10 | 4.7 s, 159 MB | 2.7 s, 172 MB | 5.0 s, 325 MB |
| 68 | 23.2 s, 287 MB | 12.4 s, 301 MB | 23.7 s, 505 MB |

About the same time for one cover, roughly half the time for a batch once fonts are cached, and 40 to 58% less memory. For the smallest footprint, install `chrome-headless-shell` (`npx @puppeteer/browsers install chrome-headless-shell`) and point the `CHROME` variable at it. Reproduce with `cargo run --release --example peak -- <command>`.

It is light on agent tokens too. `SKILL.md` is 3.7 KB, against 5.5 to 26 KB for those six skills. The check prints one line per kind of fault (5 KB for a 68-cover batch). The agent only looks at the image once the check is clean, so it doesn't spend image tokens on faults the CLI can find.

## Limits

- The check reads live text. Text converted to outlines or baked into an image is invisible to it.
- It finds layout faults, not bad taste. Look at the result.
- Web fonts need a network connection the first time they are used. A font or stylesheet request that gets lost is tried again before the check calls the font missing.

## Contributing

Cover designs, bug reports, testing and code are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) shows how to start, and the [good first issues](https://github.com/NDcompany/FussyBowerbird/contribute) say which file to open and how to test.

## Contributors

People who have helped, listed with their permission. The list starts empty: [be the first](CONTRIBUTING.md).

## Licence and credits

MIT. FussyBowerbird is owned by [N&D Co.](https://ndcompany.in) and built with [ScriptXeno](https://github.com/ScriptXeno) and [oceanofanything](https://github.com/OCEANOFANYTHING). Brand marks that appear inside sample covers belong to their owners.
