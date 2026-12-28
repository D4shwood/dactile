# Getting started

Dactile is an app for writing stage plays. It comes in two forms:

| | Command | How it works |
|---|---|---|
| **Dactile** | `dactile` | The app: on the desktop and in the browser |
| **Dactile Light** | `dactile-light` | The same writer in a terminal, retired: no more changes |

Both use the same plays and settings. A play is always a plain `.tex` file: it
opens in any TeX editor and compiles with XeLaTeX.

## Install

On Linux, get the AppImage from
[Releases](https://github.com/D4shwood/dactile/releases):

```sh
chmod +x Dactile-*-x86_64.AppImage
./Dactile-*-x86_64.AppImage
```

On Arch, the AUR's `dactile-bin` gives the `dactile` command, a menu entry and
Dactile Light.

For Dactile Light:

```sh
tar xzf dactile-light-*-x86_64-linux.tar.gz
cd dactile-light-*-x86_64-linux
./dactile-light install
```

`dactile-light uninstall` removes what it added; plays and settings stay.

**Optional:**

- **XeLaTeX:** `texlive-xetex` and `texlive-latexextra`, or a full TeX Live. The
  desktop app makes PDFs without it; actors' copies, copies with notes and books need it.
- **A Turkish Hunspell dictionary for spell checking:** on Arch,
  `paru -S hunspell-tr`. Everything else works without one.

![The start screen](../start.png)

## The first run

With no plays yet, there are three ways to begin: **Learn it in three minutes**
opens a short play: you write a line, the characters answer it, and it is finished
together; **Start a new play**; **Import** one you have. Left midway, the lesson goes
on from there; Settings › Help opens it again. The plays' folder, your name and the language are in the settings too.

## Your first play

1. Choose **New play**: a blank page, or a skeleton to fill.
2. Add a character. Typing an alias nobody declared, such as `\se ` (backslash,
   alias, space), opens the new-character form.
3. Type `#sahne`, and beside it the place and time.
4. Start writing. Enter gives the answer to the other one; Tab changes who speaks:

```latex
#sahne İç, Değirmen — Akşam

\se Amca, yine mi taş durdu?
\oz Durdu kızım. \ic{elini taşa koyar} Soğuk her şeyi durdurur.
```

Dactile saves by itself and keeps earlier versions.

## Your first PDF

**F5** builds the PDF next to the play and shows it beside the writing.
From the command line, in Dactile Light:

```sh
dactile-light pdf oyun.tex --open
```

For a Word document: **More › Export and open in Word** in Dactile, "Export and open in Word" on Ctrl+P
in Dactile Light, `dactile-light docx oyun.tex` on the command line. It lands next to
the play; someone else's document of that name stays. Footnotes stay in the text, in
brackets.

If it fails, see [Troubleshooting](troubleshooting.md).

## Next

- [Writing](writing.md): everything that helps as you write
- [Importing](importing.md): bringing in a play written elsewhere
- [examples/ornek-oyun.tex](../../examples/ornek-oyun.tex): a made-up play showing every feature
