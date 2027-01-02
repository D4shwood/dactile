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
  answer it. You write as you would anywhere; there are no marks to learn. If you are
  stuck, **Do it for me** comes up. Left midway, it goes on from there; **Leave the
  rehearsal** and it isn't brought up again.
- **Start a new play:** a blank page. Your first one asks for its name, the scene and the
  first words in turn. **Skip** leaves that.
- **Bring in from Word or PDF:** a play you have. It asks a few questions and does the
  rest. Under it are a sample Word file and a sample PDF to try it on first.

![The start screen](../start.png)

## Your first play

Write as you would in Word. Dactile sees what it is and sets it out:

1. Write the play's name and press Enter.
2. Write `Scene 1`, press Enter, write the place. `Scene 2: The garden` and `Act 1` do too.
3. Write `Deniz: Still awake?` and Deniz speaks, and joins the characters. If it got that
   wrong, press **Undo** beside it. A name in capitals on a line of its own does as well.
4. Enter gives the turn to the one who answers; Tab changes who speaks.
5. What somebody does goes in parentheses: `(A knock at the door.)`

A play copied from Word can be pasted onto the page too.

It comes to a play like this; in the file a scene has `##` before it:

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

The buttons over the page do the same (on a phone they are under it). Write a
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
