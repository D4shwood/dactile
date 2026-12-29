# Getting started

Dactile is an app for writing stage plays. It lives on your computer, or on a Dactile
site in the browser; the screen is the same in both.

## Install

**Linux:** get the AppImage from
[Releases](https://github.com/D4shwood/dactile/releases), make it executable, open it:

```sh
chmod +x Dactile-*-x86_64.AppImage
./Dactile-*-x86_64.AppImage
```

**Windows:** `Dactile-…-kurulum.exe` on the same page. To install nothing, unpack
`…-tasinabilir.zip` into a folder. On Windows, Dactile opens only the plays of a
Dactile site for now; link to it with its address under **Online**. We have no
signing certificate, so Windows warns the first time: **More info › Run anyway**.

**Browser:** open the invitation link you were sent. There is nothing to install, and it
works on tablets and phones.

Optional, on Linux:

- **A Turkish Hunspell dictionary for spell checking.** On Arch, `paru -S hunspell-tr`.
- **XeLaTeX** (`texlive-xetex` and `texlive-latexextra`). The play's PDF doesn't need it;
  actors' copies, copies with notes and books do.

## The first run

With no plays yet, there are three ways to begin:

- **Learn it in three minutes:** a short play opens. You write a line and the characters
  answer it. Left midway, it goes on from there.
- **Start a new play:** a blank page, or a skeleton to fill.
- **Import** a Word file, a PDF, Markdown or plain text you have.

![The start screen](../start.png)

## Your first play

On a blank page, grey words say what goes where. They leave as you write, and never
reach paper.

1. Write the play's name and press Enter. Then the author, then the characters.
2. In the list of characters, write one name a line.
3. `##` and a space open a scene. Beside it, write the place and the time.
4. Write `ada:` and Ada speaks. Enter gives the turn to the one who answers; Tab changes
   who speaks.

```text
A Tale of Snow
By: Sample Writer

Characters:
ADA — The miller
BARAN — Her nephew

## The mill — Evening

(Wind. The door is ajar.)

ADA: Who left the door open?
BARAN: (shivering) The wind did, and brought the snow in.
```

What you see on the page is what is in the file. Dactile saves by itself and keeps
earlier versions.

## Your first PDF

**F5** writes the PDF beside the play and shows it beside the writing. For a Word
document, **More › Export and open in Word**.

## Next

- [Writing](writing.md): everything that helps as you write
- [Importing](importing.md): bringing in a play written elsewhere
- [Sharing](sharing.md): reading and writing with others
