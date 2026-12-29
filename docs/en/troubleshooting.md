# Troubleshooting

## A line isn't a speech

Only those on the list of characters speak. Add the name: press Tab on it while it is
grey. The name and its colon must be at the line's start.

## The PDF won't build

| What happens | What to do |
|---|---|
| No actors' copy, copy with notes or book | These need XeLaTeX: install `texlive-xetex` and `texlive-latexextra` |
| An error in an old `.tex` play | Look at the line it names, or put the play into the new format |
| Letters missing in the PDF | A broken character (`�`) in the text, usually left by an import; correct it there |

## A play opens read-only

It is open in another Dactile window: close that one. A lock left by a crash does no harm.
In a shared play, you may have been given reading alone.

## My plays are gone

Look in the **Archive** under the list, then at the plays' folder in Settings.

## Going back to an earlier version

Earlier versions are under `~/.local/share/dactile/history`, in a folder with the play's
name. They hold the text alone; the notes and the board are in the play's own file.

## Spell checking doesn't work

`tr_TR.aff` and `tr_TR.dic` must be in `~/.local/share/hunspell` or
`/usr/share/hunspell`.

## A scanned PDF reads badly

Try **Read again with OCR** in the preview. If it is still poor, mark the parts by hand
under Document.

## Windows warns

We have no signing certificate. **More info › Run anyway**. If the file drops to 0 KB, an
antivirus has quarantined it: Windows Security › Protection history › **Restore**.

## Files

| File | What it is |
|---|---|
| `oyun.dakt` | The whole play: text, notes, board, castings, how it is printed |
| `oyun.pdf` | The PDF F5 writes |
| `oyun-0.2.dakt` | A draft |
| `oyun-kopyalar/` | Actors' copies |
| `oyun-tablo.csv`, `oyun-tablo.pdf` | The scene and role table |
| `.oyun.dakt.dactile-lock` | The lock while the play is open |
| `.arsiv/` | Archived plays, in the plays' folder |
| `~/.config/dactile/config.toml` | Settings |
| `~/.config/dactile/templates` | Your own templates |

A `.dakt` is a zip file. It opens without Dactile, and the text in it is plain.
