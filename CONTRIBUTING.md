# Contributing to FussyBowerbird

Thanks for looking. You can help without writing Rust: draw a cover for the gallery, find a cover the check gets wrong, test it on your system, fix a sentence in the guide.

## Find something to do

- [Good first issues](https://github.com/NDcompany/FussyBowerbird/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22): small, with the files to start in and how to test them.
- [Help wanted](https://github.com/NDcompany/FussyBowerbird/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22): bigger, or needs hardware we don't have.
- Found a bug or have an idea? [Open an issue](https://github.com/NDcompany/FussyBowerbird/issues/new/choose) before you write a lot of code, so nobody builds something that can't be merged.

To take an issue, write "I'll take this" in it. It is yours for 14 days. After that somebody else may ask for it. If you get stuck, say so in the issue. That is fine, and it helps the next person.

## Set up

You need stable [Rust](https://rustup.rs), 1.88 or newer, and Chrome, Chromium or Edge. You don't need an AI agent: the command line works by itself, and a cover is one HTML file.

```bash
git clone https://github.com/<you>/FussyBowerbird
cd FussyBowerbird
cargo run -- check skills/fussy-bowerbird/examples/*.html
```

| You are changing | Folder | Run before you open a pull request |
| --- | --- | --- |
| A cover design (no Rust) | `gallery`, `skills/fussy-bowerbird/examples` | `cargo run -- render <file>.html`, and look at the picture |
| The check | `src/probe.js` | `cargo test`, then `cargo run -- check skills/fussy-bowerbird/examples/*.html assets/hero.html` |
| Command line, browser and pictures | `src/main.rs`, `src/browser.rs` | `cargo test` |
| Record of used designs | `src/record.rs` | `cargo test` |
| The skill for AI agents | `skills/fussy-bowerbird` | make one cover with it in your agent, and add the picture |
| Guide | the [wiki](https://github.com/NDcompany/FussyBowerbird/wiki) | send the new text in an issue; the wiki takes no pull requests |

For any Rust change, also run `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`. The automatic checks run the same commands.

How a cover is drawn is in [`drawing.md`](skills/fussy-bowerbird/references/drawing.md).

## Open a pull request

1. Fork the repository and make a branch in your fork.
2. Change one thing per pull request. Small ones get reviewed first.
3. Add or change a test when you change behaviour.
4. For anything visible, add a screenshot from before and after. For the check, add the page that shows the fault.
5. Fill in the short form that opens with the pull request.

A few rules keep the tool safe:

- A cover you send is your own drawing. Don't trace or copy somebody else's work, and use fonts whose licence allows it. If you used a reference, link it.
- A page we render can be hostile. It must not be able to start a program or write outside the output folder.
- A new fault needs a page in `tests/faults.rs` that has it and a page that doesn't.
- `SKILL.md` stays short: every agent reads all of it, every time.
- A new crate needs a reason in the pull request.
- A large or risky feature goes in switched off, behind an option, until people have tried it.
- AI tools are fine. Say that you used one, read every line yourself and test it. We close pull requests that nobody has run.

## What happens next

1. The first time you contribute, a maintainer starts the automatic checks by hand.
2. We read the change and try it. For check changes we run it on all 75 gallery designs and compare.
3. We answer within 7 days, with a yes, with questions, or with a no and the reason.
4. Every merged pull request becomes one commit on `main`, so a change that causes trouble can be taken out again without touching the others.
5. Your change ships in the next release, and the release notes name you.

## Credit

There is no money in this today. What you get is credit, for code and also for testing, design, translation and documentation: in the release notes, in the contributors list in the [README](README.md#contributors), and on the [ScriptXeno](https://scriptxeno.github.io) blog.

We only list people who say yes. Choose the name and link in the pull request form, and ask us at any time to change or remove them.

## Licence

FussyBowerbird is free under the [MIT licence](LICENSE). By contributing you agree that your work, cover designs included, is published under the same licence. You keep the copyright, and there is no agreement to sign.

## Security problems

Please don't open a public issue. Follow [SECURITY.md](SECURITY.md).

## Behaviour

The [code of conduct](CODE_OF_CONDUCT.md) applies everywhere in this project.
