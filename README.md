# <picture><source media="(prefers-color-scheme: dark)" srcset="docs/logo/gece.svg"><img alt="Dactile" src="docs/logo/gunduz.svg" height="72"></picture>

[Türkçe](README.tr.md)

Dactile is an app for writing stage plays, on Linux, on Windows and in the browser.

You write plain text. Names stand in the margin, speech keeps one edge, scenes number
themselves, and Enter gives the turn to whoever answers. What is on the page is what is in
the file: there are no commands to learn.

![The writer](docs/writer.png)

```text
## The mill — Evening

(Wind. The door is ajar.)

ADA: Who left the door open?
BARAN: (shivering) The wind did, and brought the snow in.
```

## What it does

- **Writes with you.** Grey words show what goes where on a blank page; a rehearsal teaches
  the app in three minutes, inside a short play.
- **Keeps the whole play in sight.** The scenes as a strip, each as tall as it is long; a
  board of cards; a page for every character.
- **Prints.** F5 sets the play as a PDF beside the writing, with nothing else to install.
  Word documents, actors' copies and copies with notes too.
- **Shares.** On a Dactile site a play is shared by name or by a link, read or written live
  by several people, with notes in its margin.
- **Brings plays in.** From Word, PDF, scanned pages, Markdown or text, and whole volumes.
- **Keeps them safe.** It saves by itself, keeps earlier versions, and archives instead of
  deleting. Linked to a site, it keeps your plays there too, and puts together what was
  written in two places.

![The board](docs/board.png)

## Install

From [Releases](https://github.com/D4shwood/dactile/releases):

- **Linux:** `Dactile-…-x86_64.AppImage`. Make it executable (`chmod +x`) and open it.
- **Windows:** `Dactile-…-kurulum.exe`, or the `…-tasinabilir.zip` to install nothing. It
  isn't signed, so Windows warns: **More info › Run anyway**.
- **Browser:** through an invitation to a Dactile site. Running one of your own is in
  [docs/web.md](docs/web.md) (in Turkish).

Nothing else is needed: the Turkish dictionary and what sets the PDFs are inside. XeLaTeX
(`texlive-xetex`, `texlive-latexextra`) is only for old `.tex` plays with TeX of their own
in them.

## The guide

[Getting started](docs/en/getting-started.md) ·
[Writing](docs/en/writing.md) ·
[Sharing](docs/en/sharing.md) ·
[Getting it staged](docs/en/staging.md) ·
[Importing](docs/en/importing.md) ·
[Troubleshooting](docs/en/troubleshooting.md)

## The file

A `.dakt` holds the whole play: its text, notes, board, castings and how it is printed. It
is a zip with plain text inside, so it can be read without Dactile. Plays written before
2.0 are `.tex` files; they still open, and go into the new format when you say so, with the
old file left as it is.

Those are written in the **tiyatro** XeLaTeX class, which is in [tex/](tex/) and
[has a page of its own](docs/en/tiyatro-class.md). The class grew out of
[tiyatro-latex](https://github.com/D4shwood/tiyatro-latex); the idea of characters as
commands comes from [theatre.cls](https://github.com/DavideFauri/theatre) by Davide Fauri,
none of whose code is used here.

## From source

Rust, Node.js and WebKitGTK; then in `app/`, `npm install` and `npm run tauri dev`. How the
code is laid out is in [CLAUDE.md](CLAUDE.md). `mcp/` lets an AI agent read the plays, leave
notes and, unless started with `--read-only`, change them.

The terminal version, Dactile Light, is retired; its last release is
[0.3.0-beta.2](https://github.com/D4shwood/dactile/releases/tag/v0.3.0-beta.2).

## License

GPL-3.0-or-later, the app and the class alike. See [LICENSE](LICENSE).
