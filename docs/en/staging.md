# Getting it staged

Once the play is written, Dactile helps with rehearsals too.

## The board

**Ctrl+G** opens the board: each scene a card.

![The board](../board.png)

- Drag a card anywhere. The play's order stays as it is; to move a scene in the
  play, drag it in the list beside the writing.
- Pull from pin to pin for a thread. Click a thread to write on it, colour it or put
  it behind the cards; pull at it and it swings.
- Double-click an empty place, or press **+ Note**, for a note of your own.
- Click a pin for the scene's colour and summary. A summary is never printed.
- Double-click a card to go to its scene.
- **Cork** is the same board on a cork wall, with pins and strings.

## Casting

**F9**, or **Characters**, shows who is in which scene: scenes as wide as they are
long, a full bar where a character speaks, a thin line where they are silent.

- Write the actor under the character's name. A play can have several castings, an A
  and a B lineup.
- A name opens that character's own page.
- On the right are each one's lines, time and share.

Actors' names never reach the play's own PDF.

## Actor copies

Under **Characters**, **Actors' copies** builds a PDF for each actor, in `oyun-kopyalar/`:

| | |
|---|---|
| **Full** | Their lines in bold, the rest faint, the scenes they are not in down to headings |
| **Rehearsal** | Room for notes where the others' words were |
| **Rehearsal light** | The first one to three words of each of the others' lines |

These copies need XeLaTeX; a site has it.

The cover has the actor's name, their scenes with pages, and how much they say.

## Memorizing

**Memorize**, beside each character, shows the cues before each of the role's lines and hides the line.
Space shows the first letters of its words, then all of it, then goes on.

## Notes

Notes from a workshop, a reader or an AI are kept in the play's own file, and go where it
goes. A note finds its place by what it quotes, so lines added above it don't lose it. A
small dot sits in the margin of a line with notes: hover it to read the note, click it to
open the panel there.

In a shared play the notes are everyone's. Who wrote each is beside it, and a new one shows
up at once for all who have the play open. Whoever may leave notes can delete their own;
closing notes and applying corrections are for those who write.

**Ctrl+N** opens the notes, each beside its line; **Alt+N** starts one on the selection.
A note's own buttons apply its correction (`“wrong” → right`; Ctrl+Z undoes it), reply,
mark it done, and under **More** archive, hide or delete it. **Apply all** makes every
correction together. **Choose** takes several notes at once (so does a click with Ctrl or
Shift), to mark done, archive or delete together. With the list of notes in hand, keys work too: ↑↓ go between them,
`n` is a new one, `r` reply, ␣ done, `u` apply, `h` hide, `a` archive, Esc back to the play.

Under the top line's **More**:

- **Clipboard** and **From a file** take notes from elsewhere; each numbered item is a note.
  Loading the same file twice doesn't double them.
- **PDF with notes** is a copy with the open notes in its margin (`oyun - notlu.pdf`).
- **Word with notes** has them as Word comments, beside their lines (`oyun - notlu.docx`).

Nothing changes the play by itself.
