# Getting it staged

Once the play is written, Dactile helps with rehearsals too.

## The corkboard

**Ctrl+G** opens the corkboard: each scene a card on its pin.

![The corkboard](../board.png)

- Drag a card anywhere. The play's order stays as it is; to move a scene in the
  play, drag it in the list beside the writing.
- Pull from pin to pin for a thread. Click a thread to write on it, colour it or put
  it behind the cards; pull at it and it swings.
- Double-click an empty place, or press **+ Note**, for a note of your own.
- Click a pin for the scene's colour and summary. A summary is never printed.
- Double-click a card to go to its scene.
- **Plain** is the same board without the cork.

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

The cover has the actor's name, their scenes with pages, and how much they say.

## Memorizing

**Memorize**, beside each character, shows the cues before each of the role's lines and hides the line.
Space shows the first letters of its words, then all of it, then goes on.

## Notes

Notes from a workshop, a reader or an AI live beside the play in `oyun.notlar.md`,
a Markdown task list that editors such as Obsidian read too:

```text
## Spelling

- [ ] 139 · **Workshop** · “Gaztesi” → Gazetesi ^k2m9qa
  - **Deniz**: the same in act two
- [x] 20 · **Reader** · “loş bir bir ışığın”: “bir” twice ^7d0xre
```

`[ ]` is open, `[x]` done, `[-]` hidden. A note finds its place by what it quotes, so
lines added above it don't lose it. The `^k2m9qa` at the end is the note's id:
Obsidian hides it, Dactile knows the note by it, and gives one to a note written by hand.

A small dot sits in the margin of a line with notes. Hover it to read the note, click
it to open the panel at that note.

### Together on a site

On a project's play the notes are everyone's, with no file to pass around:

- Notes and replies go in under the name of whoever is signed in.
- A note shows up at once for everyone with the play open. With the panel closed, the
  Notes button counts the new ones.
- **Readers** add notes and reply too, and delete their own. Closing, hiding and
  archiving notes, and applying corrections, are for those who write the play.

Loading a notes file from elsewhere (**More › From a file**) **merges** it: a note already here doesn't
come twice, only its new replies do. Loading the same file twice breaks nothing.

**Ctrl+N** opens the notes, each beside its line; **Alt+N** starts one on the selection.
A note's own buttons apply its correction (`“wrong” → right`; Ctrl+Z undoes it), reply,
mark it done, and under **More** archive, hide or delete it. **Apply all** makes every
correction together. With the list of notes in hand, keys work too: ↑↓ go between them,
`n` is a new one, `r` reply, ␣ done, `u` apply, `h` hide, `a` archive, Esc back to the play.

Under the top line's **More**:

- **Clipboard** and **From a file** take notes from elsewhere; each numbered item is a note.
- **PDF with notes** is a copy with the open notes in its margin (`oyun - notlu.pdf`).
- **Word with notes** has them as Word comments, beside their lines (`oyun - notlu.docx`).

Nothing changes the play by itself.
