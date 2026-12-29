# Writing

A play is written in plain text. Names stand in the margin and the speech keeps one
edge. There are no commands to learn, only a few marks.

![The writer](../writer.png)

## Speech and directions

| Type | You get |
|---|---|
| `ada:` at a line's start | Ada speaks; the name is spelled as the list has it |
| The first letters of a name | The characters it may be, whoever would answer first; Enter or Tab takes one |
| Enter after a speech | The turn of the one who answers |
| Enter with nothing said | Out of the talk |
| Tab before the words | Another speaker |
| `(` on an empty line | A direction: *(Lights up.)* |
| `(` within a speech | How it is said: *(laughing)* |
| `> … <` | A direction in the middle |
| `> …` | A direction on the right |

A speech runs on over the lines under it, up to an empty one, and each line is a line on
paper too, so verse and songs need nothing extra. Parentheses and quotes close by
themselves.

Only those on the list of characters speak. `Note: it will snow` is not a speech, it is
prose.

## Characters

Under the `Characters:` line at the play's start, each line is a person:

```text
Characters:
ADA* — The miller
BARAN (Old Baran) — Her nephew
Villagers:
  CEM
  DENİZ — A shepherd
(VOICE)
Others: Soldiers, children
```

| Written | Means |
|---|---|
| `ADA — The miller` | A name and a description |
| `ADA*` | A lead, named on the final copy's cover too |
| `BARAN (Old Baran)` | The name the cast page shows |
| `Villagers:` and those set in under it | A group |
| `(VOICE)` | Speaks, but isn't on the cast page |
| `Others: …` | Those named only together |

Write a name that isn't on the list and Dactile asks about it in grey; Tab adds them.

**Characters** draws each one's scenes as long as they run. A name there opens that
character's own page.

![The characters](../cast.png)

## Headings

A `#` at a line's start shows what it may open.

| Type | What it does |
|---|---|
| `## The mill — Evening` | A scene; its number comes by itself |
| `## [2.1] The mill` | A scene with a number you give it |
| `## Prologue: The square` | A prologue, with no number |
| `# While It Snows` | An act |
| `# Preface` | A preface on a page of its own |
| `# Notes` | Notes for the director, on a page of their own |

Dactile finds who is in a scene, and prints them under its heading.

## Within the text

| Type | You get |
|---|---|
| `*italic*`, `**bold**`, `_underlined_` | Ctrl+I, Ctrl+B and Ctrl+U do it too |
| `^[a footnote]` | A footnote |
| `===` on a line of its own | A new page |
| `\*` | The star itself; so for every mark |

The app has all of these too: **More › How it is written**.

## The cover

The lines under the title are the cover: `By:`, `Edited by:`, `Draft:`, `Copyright:`,
`Address:`, `Email:`, `Phone:`. All are optional. How it looks on paper, a contents page
and the side the headings stand on are under **More › Cover and cast**.

## The screen

Along the top are the play's three parts (**Text**, **Board**, **Characters**) and what
is used while writing. **More**, or Alt alone, has every command, with a search.

The scenes stand on the left, and again as a strip down the right where each is as tall
as it is long. A click goes there; dragged in the list, a scene moves in the play; a
right click gives it a colour.

- **One scene** (F4) hides the others.
- **Names above** puts the names over the speech.
- **Typewriter** (F3) keeps the line you write at one height on the screen.
- **Dim** (F8) fades all but where you are.
- **F7** is the A4 page view.

## The look

**F6** goes between day and night. **Look** has the themes for each (pointing at one tries
it), the font, and the text's size, spacing and width.

![Look](../look.png)

## Tablets and phones

A writing bar stands over the keyboard: who speaks (those in the scene first),
**Direction** and **Scene**. Before the words, touching the speaker's name changes who
speaks. Only touching the text opens the keyboard.

## Keys

| Key | |
|---|---|
| Alt, Ctrl+P | Every command |
| F1 | The keys worth knowing |
| Ctrl+S | Save (it saves by itself too) |
| Ctrl+K | Pick who speaks |
| Ctrl+F | Find and replace |
| F3, F4, F8 | Typewriter, one scene, dim the rest |
| F5, F12 | Build the PDF; the PDF beside the writing |
| F6, F7 | Day and night, page view |
| F9 | Characters and casting |
| Ctrl+G | The board |
| Ctrl+N, Alt+N | Notes; a note on the selection |
| Ctrl+O | The cast |
| Alt+E | The scene's summary (never printed) |
| Alt+B, Alt+J | Split the scene at the cursor; join it with the next |
| Alt+S | Spelling suggestions |
| Ctrl + / − / 0 | The page larger, smaller, as it was |

## The start screen

The play you left off stands first, with its last lines; the others are under it. A
**right click** on a play gives open, new draft, copy, rename, show in the file manager
and archive.

**Archive** takes a play off the list; it doesn't delete it. Under the list, **Archive**
brings it back or erases it for good. Its notes and earlier versions go and come with it.

## Old `.tex` plays

Earlier versions of Dactile kept plays as TeX files. They still open, and as one opens
you are asked, once, whether to put it into the new format. Say yes and a `.dakt` file is
written beside it; the `.tex` is not touched. To do it later, **More › Put into the new
format**. The old way of writing is on the [tiyatro class](tiyatro-class.md) page.
