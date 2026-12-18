<p align="center"><img src="assets/logo/logo-256.png" alt="FussyBowerbird: an engraved crested bowerbird holding a button, on violet" width="180" height="180"></p>

# FussyBowerbird

FussyBowerbird is an agent skill and a small Rust program for making blog covers and share images that never repeat. Your coding agent picks a real object from the story, draws the cover around it in HTML and SVG, and the program turns it into an image, checks it for mistakes and remembers it.

![A collector's tray of blue objects, with an empty space marked "your next one"](assets/hero.webp)

A male satin bowerbird decorates his bower with blue things he has collected. This does the same for covers.

![Twelve covers made this way, each built from a different object](assets/gallery.webp)

These are 12 of the 68 covers we redrew for [ScriptXeno](https://scriptxeno.github.io) in December 2026. The rules in the skill are what we learned doing it.

**[See all of them in the gallery](gallery/GALLERY.md).** Every design has an ID (`FB-001` to `FB-075`), a name, its fonts and colours, a sample, the HTML source and the post it was made for. `gallery/catalog.json` has the same for scripts. Ask your agent for "a cover in the style of FB-012" and it borrows that layout for a new object.

## What it does

- **One story, one object.** A post on runaway costs becomes a till receipt. A post on security becomes a row of door locks. The skill has a list of ideas for when you are stuck.
- **It remembers.** `covers.json` holds the object, faces and colours of every cover. Using an object twice is refused, and a cover with the same colours and headline face as an old one fails the check.
- **It reads the picture for you.** The check runs inside the page and names each fault: words cut off, hidden, overlapping or spilling out of their label, a font that did not load, text too small or too pale.
- **You approve.** `preview` builds one page with every cover on it and tick boxes for the ones to change.

No image model, no API key and no design templates. Covers are plain files you can edit.

## Install

You need Chrome, Chromium or Edge. Then the program:

```sh
cargo install --git https://github.com/NDcompany/FussyBowerbird
```

or download it from [Releases](https://github.com/NDcompany/FussyBowerbird/releases) and put it on your PATH.

Then the skill. For most agents:

```sh
npx skills add NDcompany/FussyBowerbird
```

For Claude Code as a plugin:

```
/plugin marketplace add NDcompany/FussyBowerbird
/plugin install fussy-bowerbird@fussy-bowerbird
```

Now ask your agent: *"Make a cover for posts/my-post.md."*

The [wiki](https://github.com/NDcompany/FussyBowerbird/wiki) has a full run with screenshots, every command and check rule, and troubleshooting.

## The program on its own

```sh
fussybowerbird render cover.html          # covers/cover.webp and covers/cover-800w.webp, then the check
fussybowerbird check *.html               # only the check; --json for scripts
fussybowerbird used receipt               # has anyone had a receipt? prints "free" if not
fussybowerbird log cover.html --object "till receipt" --reference "none"
fussybowerbird preview covers             # one page for sign-off
```

Other sizes: `--size 1080x1080`. Add `--png` to `render` for a PNG at twice the size. It exits with 0 when clean, 1 when something needs fixing and 2 on an error, so it works in CI.

A report looks like this:

```
receipt: 2 to fix, 1 to look at
  FAIL cut: "tool call" runs off the picture by 41px (+1 more)
  WARN small: "thank you" 14px type will be unreadable on a card
```

If it was meant, say so on the element: `data-bleed`, `data-covered`, `data-crosses` or `data-ignore`. Put `data-in="label"` on words that must stay inside the shape with that id.

## Speed, memory and tokens

Measured on 17 December 2026 on Windows 10 against a short [Playwright](https://playwright.dev) script that opens the same files in one browser and saves a PNG of each. Playwright took the screenshots in four of the six public cover skills we read. Both used the same headless Chromium build. Our times include the checks and two WebP files per cover. Each figure is the median of five runs; memory is the peak of the whole process tree, browser included.

| Covers | FussyBowerbird, first run | FussyBowerbird, fonts cached | Playwright script |
|---|---|---|---|
| 1 | 1.5 s, 114 MB | 1.2 s, 119 MB | 1.3 s, 271 MB |
| 10 | 4.7 s, 159 MB | 2.7 s, 172 MB | 5.0 s, 325 MB |
| 68 | 23.2 s, 287 MB | 12.4 s, 301 MB | 23.7 s, 505 MB |

So: about the same time for one cover, about half the time for a batch once the fonts are on disk, and 40 to 58% less memory. With ordinary Chrome in place of `chrome-headless-shell` it needs more memory; `npx @puppeteer/browsers install chrome-headless-shell` gets the small one, and `CHROME` can point to it. Repeat the measurement on Windows with `cargo run --release --example peak -- <command>`.

It is also light on tokens:

- `SKILL.md` is 3.7 KB. The main instruction files of those six skills run from 5.5 to 26 KB.
- A check prints one line per kind of fault. The report on all 68 covers was 5 KB.
- The agent looks at the picture after the check is clean, and at the 800 px copy, so it spends fewer image tokens on faults a program can find.

## Limits

- The check reads live text. Words turned into outlines or sitting inside a picture are invisible to it.
- It finds faults, not bad taste. Look at the cover.
- Web fonts need a connection the first time.

## Who makes it

FussyBowerbird belongs to [N&D Co.](https://ndcompany.in) and is built with [ScriptXeno](https://github.com/ScriptXeno) and [oceanofanything](https://github.com/OCEANOFANYTHING). MIT licence. Brand marks shown in covers belong to their owners.
