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
`…-tasinabilir.zip` into a folder. We have no
signing certificate, so Windows warns the first time: **More info › Run anyway**.

**Browser:** open the invitation link you were sent. There is nothing to install, and it
works on tablets and phones.

The Turkish dictionary and what sets the PDFs are inside the app. **XeLaTeX**
(`texlive-xetex` and `texlive-latexextra`) is needed only by old `.tex` plays with TeX
commands of their own in them.

## The first run

With no plays yet, there are three ways to begin:

- **Learn it in three minutes:** a short play opens. You write a line and the characters
  answer it. There are no marks to know: who speaks, a direction and a scene are buttons
  under the page. If you are stuck, **Do it for me** comes up. Left midway, it goes on
  from there; **Leave the rehearsal** and it isn't brought up again.
- **Start a new play:** a blank page. Your first one is asked for a part at a time: its
  name, its people, the scene and the first words. **Skip** leaves that.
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

None of it has to be learnt by heart: the buttons under the page do the same. Write a
line with no name, press a name, and the words are theirs; press **Direction** and they
get their parentheses. The buttons are there in your first play; **Close** puts them
away, **Settings › Writing buttons** brings them back.

What you see on the page is what is in the file. Dactile saves by itself and keeps
earlier versions.

## Your first PDF

**F5** writes the PDF beside the play and shows it beside the writing. For a Word
document, **More › Export and open in Word**.

## Next

- [Writing](writing.md): everything that helps as you write
- [Importing](importing.md): bringing in a play written elsewhere
- [Sharing](sharing.md): reading and writing with others
