# Writing

A play is written in the syntax of the [tiyatro class](tiyatro-class.md). The
commands come alive as you type: `\se Amca` turns into `SELİN   Amca` on the spot.

![The writer](../writer.png)

## Characters

Each character has a name and an alias:

```latex
\karakter*[Selin][Köy öğretmeni]{SELİN}{se}
\karakter[Ozan Usta][Değirmenci]{OZAN}{oz}
```

- `{SELİN}`: the name over the lines.
- `{se}`: what you type, `\se`.
- `*`: a lead, stressed in the table and on the final version's cover.

Every form is on the [tiyatro class](tiyatro-class.md#characters) page.

The cast panel (**Ctrl+O**) is the easier way: edit, rename an alias everywhere,
order. **Characters**, along the top, draws each one's scenes as long as they run;
a name there opens that character's own page.

![The characters](../cast.png)

## Lines and directions

| Type | You get |
|---|---|
| `\se ` | A line for SELİN; an unknown alias opens the new-character form |
| `\sedo ` | A direction, `(Selin …)`, with the verbs this play uses most |
| `\` | The suggestion menu: characters (those in the scene first), commands, macros; Tab or Enter takes one |
| `SELİN:` at a line's start | A line for SELİN, under any of the names |
| Enter after a line | The next line, for the one who answers |
| Tab at a line's start | Another speaker |
| `(` on an empty line | A direction, `\action{…}` |
| `((` | A direction inside a line, `\ic{…}` |
| Ctrl+V at a line's start | A pasted draft: `NAME: …` become lines, `(…)` directions, `#…` headings |

Parentheses and quotes close by themselves. Typing the closing one goes over it,
Backspace takes both while there is nothing between, and words selected go inside.

A line runs on over the source lines under it, up to a blank line. Each source
line is a line in print too, so verse and songs need nothing extra.

## Headings

A `#` at a line's start opens the headings menu:

| Type | What it does |
|---|---|
| `#perde Kar Yağarken` | An act |
| `#sahne İç, Değirmen — Akşam` | A numbered scene |
| `#önsahne Place` | An unnumbered prologue; the next `#sahne` is still 1 |
| `#önsöz` | A preface, on a page of its own |
| `#notlar` | Notes for the director, on a page of their own |

Who appears in a scene gathers under its heading by itself.

## The screen

Along the top are the play's parts (**Text**, **Board**, **Characters**) and what
is used while writing. **More**, or Alt alone, has every command, with a search.

The scenes stand on the left, and again as a strip down the right where each is as
tall as it is long. A click goes there; dragged in the list, a scene moves in the
play; a right click gives it a colour.

**One scene** (F4) hides the others. **Names above** puts the names over the speech.

## The look

**F6** goes between day and night. **Look** has the themes for each (pointing at one
tries it), Noto Sans or Literata, and the text's size, spacing and width.

![Look](../look.png)

**F7** is the A4 page view: sheets break where the PDF breaks.

## Keys

On a tablet or a phone a writing bar stands over the keyboard: who speaks (those in
the scene first), **Direction** and **Scene**. Tapping a speaker's name twice changes
who speaks too. Everything else is under **More**.

| Key | |
|---|---|
| Ctrl+S | Save (it saves by itself anyway) |
| Alt, Ctrl+P | Every command |
| F1 | The keys worth knowing |
| F2 | All of the source |
| F3, F4, F8 | Typewriter, one scene, dim the rest |
| F5, F12 | Build the PDF; the PDF beside the writing |
| F6, F7 | Day and night, page view |
| F9 | Characters and casting |
| Ctrl+F | Find and replace |
| Ctrl+G | The board |
| Ctrl+K | Characters and commands |
| Ctrl+N, Alt+N | Notes; a note on the selection |
| Ctrl+O | The cast |
| Alt+E | The scene's summary (never printed) |
| Alt+B, Alt+J | Split the scene at the cursor; join it with the next |
| Alt+S | Spelling suggestions |
| Ctrl + / − / 0 | The page larger, smaller, as it was |

## The start screen

The play you left off stands first, with its last lines; the others are under it. A
**right click** on a play gives open, rename, copy, new draft, show in the file
manager and trash. For a book, its PDF is there too. **Files** has each play's drafts,
PDFs and copies.

Drafts stand next to the play: `kar-masali-0.2.tex`.
