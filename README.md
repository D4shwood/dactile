# <picture><source media="(prefers-color-scheme: dark)" srcset="docs/logo/gece.svg"><img alt="Dactile" src="docs/logo/gunduz.svg" height="72"></picture>

**Dynamic Stagewright**

[Türkçe](README.tr.md)

Dactile is an app for writing stage plays, on the desktop and in the
browser. You write the play in the syntax of the **tiyatro** XeLaTeX class, and the macros come alive as you type: `\se Amca`
turns into `SELİN   Amca` on the spot, `\sahne` asks for a place and a time
and opens a numbered scene, and the characters who appear in a scene gather
under its heading by themselves.

The file stays a plain `.tex` that compiles with XeLaTeX, so a play written in
Dactile still opens in any TeX editor, and Dactile opens plays written
elsewhere.

![The writer](docs/writer.png)

> Beta. Every change is an edit of the text itself, saved atomically, with
> earlier versions kept; but the app is new, so keep a copy of anything
> precious.

```latex
\karakter*[Selin][Köy öğretmeni]{SELİN}{se}
\karakter[Ozan Usta][Değirmenci]{OZAN}{oz}

#perde Kar Yağarken
#sahne İç, Değirmen — Akşam

\se Amca, yine mi taş durdu?
\oz Durdu kızım. \ic{elini taşa koyar} Soğuk her şeyi durdurur.
\sedo\ozdo Birbirlerine bakarlar.
```

See [examples/ornek-oyun.tex](examples/ornek-oyun.tex) for every feature, and
[the documentation](docs/README.md) for a guide to all of it.

## Install

On Linux, from [Releases](https://github.com/D4shwood/dactile/releases):

```sh
chmod +x Dactile-*-x86_64.AppImage
./Dactile-*-x86_64.AppImage
```

On Arch, the AUR's `dactile-bin` gives the `dactile` command and a menu entry.

From source, it needs WebKitGTK and Node.js: in `app/`, `npm install`, then
`npm run tauri dev`.

**Dactile Light**, the same writer in a terminal, is retired: its last
version is 0.3.0-beta.2, on that release's page, and it gets no more
changes. It still opens the same plays. From source:
`git checkout v0.3.0-beta.2`, `cargo install --path tui`, then
`dactile-light install`; `dactile-light uninstall` removes it, and your
plays and settings stay.

- **Spell checking** needs a Turkish Hunspell dictionary (`tr_TR.aff` and
  `tr_TR.dic`) in `~/.local/share/hunspell` or `/usr/share/hunspell`; on
  Arch, `paru -S hunspell-tr`. Without one, everything else works.
- **PDFs** need nothing on the desktop: F5 sets the play with the
  [Typst](https://typst.app) built into it, writes `oyun.pdf` beside the
  play and shows it, with jumps between the text and the PDF. If it has TeX
  that Typst has no word for, F5 builds with XeLaTeX instead
  (`texlive-xetex` and `texlive-latexextra`, or a full TeX Live); without
  one, that TeX is printed as written and named. File → "PDF with XeLaTeX"
  always uses XeLaTeX, and so do copies with notes, actors' copies, books
  and the web version.

## Using it

With no plays yet, Dactile offers a rehearsal: a short play that teaches it
in three minutes: you write a line and the characters answer. After that the start screen shows the
play you left off, with its last lines and its scenes drawn as long as they
run.

![The start screen](docs/start.png)

The writer has one line of words along the top and the play under it: names
in the margin, the speech at one edge, the line you are on marked. The scenes
stand on the left and again as a strip down the right, each as tall as it is
long; a click goes there.

- **Text**, **Board** and **Characters** are the play's three parts.
- **More** (or Alt alone) has every command, with a search.
- **One scene** (F4) hides the others. **Names above** puts the names over
  the speech.
- **Look** has the themes, by day and by night, and the text's font, size
  and width.
- **F5** builds the PDF and shows it beside the writing; **F1** shows the
  keys worth knowing.

| Type | You get |
|---|---|
| `\se ` (an alias and a space) | a line for SELİN; an alias nobody declared opens the new-character form |
| Enter after a line | the next line, for the one who answers; Tab changes who |
| `\sedo ` | a direction, `(Selin …)`, with the verbs this play uses most |
| `\` | the suggestion menu: characters (those in the scene first), commands, macros |
| `#` at a line's start | the headings: `#sahne`, `#önsahne` (a prologue), `#perde`, `#önsöz` (a preface), `#notlar` (notes for the director) |
| `SELİN:` at a line's start | a line for SELİN |
| `(` on an empty line | a direction, `\action{…}` |
| `((` | a direction inside a line, `\ic{…}` |

On the board the scenes hang as cards wherever you put them, with notes
of your own and threads from pin to pin; the play's order stays as it is.
Under Characters each one's scenes are drawn as long as they run, and a name
opens that character's own page.

![The board](docs/board.png)

![The characters](docs/cast.png)

The guides have the rest: [writing](docs/en/writing.md),
[importing](docs/en/importing.md) a Word file, a PDF or a whole book,
[getting it staged](docs/en/staging.md) with the board, casting, actors'
copies and notes, and [troubleshooting](docs/en/troubleshooting.md).

Next to a play Dactile keeps `oyun.dactile.toml` (the characters' pages, the
scenes' summaries, the board, the castings, the play's own words for the
spell checker), `oyun.notlar.md` (the notes) and, while the play is open,
`.oyun.tex.dactile-lock`, so a second Dactile opens it read-only. Earlier
versions go to `~/.local/share/dactile/history`.

## The tiyatro class

[tex/](tex/) holds the class, which Dactile carries inside itself:

- characters with aliases: `\karakter`, groups (`\karaktergrubu` or
  `\chargroup`, their members `\gkarakter`), characters
  left out of the cast table (`\secretcharacter`), and the name used inside a
  line (`\setinlinename`), and those the cast page doesn't name, under the
  list (`\digerkisiler{Köylüler, müzisyenler.}`, or `\othercast`)
- footnotes in lines and directions: `\dipnot{…}`, or `\footnote`
- a line of dialogue runs on over the source lines under it, each one a line
  of its own in print, up to a blank line or a line that starts with a
  command or a `#`; the name is in a column of its own, and a `%` at the end
  of a line joins the next one to it
- directions: `\aliasdo` chains, `\action`, `\stagedir`, `\middir`, `\ic`, `\beat`;
  entrances and exits, `\girer{se,oz}` → (SELİN ile OZAN girerler.), `\cikar{se}`
- acts and scenes with automatic numbers. Each scene heading lists who appears
  in it; this needs a second run.
- headings as `#` lines: `#perde Title`, `#sahne Place — Time`,
  `#sahne[2.1] Place`, `#önsöz`, `#notlar` (also `#act`, `#scene`, `#preface`,
  `#notes`). `\#` prints a `#`; `\perde[…]` and `\sahne[…]` work as before.
- a prologue: `#önsahne Place` (or `#prologue`, `\onsahne[Place]`) prints an
  unnumbered "Ön Sahne" heading; the next `#sahne` is still Scene 1.
- a preface (`\onsoz`) and notes for the director (`\notlar`), each on a page
  of its own
- the cast table (`\kisiler`) and a cover
- **draft** and **final** modes:

  | Mode | Font | Spacing | Margin | Cover |
  |---|---|---|---|---|
  | draft | serif | 1.15× | one number per line of dialogue or direction | "TASLAK" |
  | final | serif | single | none | the starred characters |

- `\scenetitleflush[left]` in the preamble sets the scene headings to a side
  (`right`, or `center`, the default).
- options: `nohash` makes `#` an ordinary character again; `nonotes` leaves the
  director's notes out of a copy. A `#` line ends at the end of the source
  line, or at a `%` comment on it.
- actor copies, written by Dactile into a copy of the play's preamble:
  `\tiyatrocopy{se}{Actor}` puts that role's lines in bold and fades the
  rest (the `xcolor` package), `\tiyatromark` before a direction makes it
  bold, `\tiyatrocopycover{…}` adds to the cover, `\tiyatrogap{n}` leaves n
  lines' room where a line's words were.
- a copy with notes: `\tiyatronotes` in the preamble widens the right
  margin, `\tiyatronote{RRGGBB}{Who}{n}{text}` puts note n there beside its
  line, `\tiyatronoted{RRGGBB}{words}` colours what it is about, and
  `\tiyatronoteslist{Title}{…}` lists them all after the end, with
  `\tiyatronoteitem` and `\tiyatronotereply`.

```sh
xelatex oyun.tex
```

Who is in each scene, under its heading, the class only learns at the scene's
end, so it keeps the casts in the `.aux` for the next run. Dactile writes them
there before each F5, and on every save once there is an `.aux`, so one run is
enough; after editing elsewhere, the class
warns "Rerun to get them right", and a second run fixes it.

The class grew out of [tiyatro-latex](https://github.com/D4shwood/tiyatro-latex)
and was rewritten for Dactile. The idea of characters as commands comes from
[theatre.cls](https://github.com/DavideFauri/theatre) by Davide Fauri; none of
its code is used here.

## Roadmap

A 1.0 with a bug round and an AUR package, then doubling and a continuity
check: see [TODO.md](TODO.md).

## License

GPL-3.0-or-later, the app and the class alike. See [LICENSE](LICENSE).
