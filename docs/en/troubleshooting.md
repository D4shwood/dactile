# Troubleshooting

## A line isn't a speech

Only those on the list of characters speak. Add the name: press Tab on it while it is
grey. The name and its colon must be at the line's start.

## The PDF won't build

| What happens | What to do |
|---|---|
| An old `.tex` play asks for XeLaTeX | It has TeX commands of its own: put it into the new format, or install `texlive-xetex` and `texlive-latexextra` |
| An error in an old `.tex` play | Look at the line it names, or put the play into the new format |
| Letters missing in the PDF | A broken character (`�`) in the text, usually left by an import; correct it there |

## A play opens read-only

It is open in another Dactile window: close that one. A lock left by a crash does no harm.
In a shared play, you may have been given reading alone.

## My plays are gone

Look in the **Archive** under the list, then at the plays' folder in Settings.

## Going back to an earlier version

Earlier versions are under `~/.local/share/dactile/history` (on Windows,
`%APPDATA%\dactile\history`), in a folder with the play's name. The `.dakt` ones are the
whole play, notes and board too. Those kept before 2.1 are the text alone.

## Spell checking doesn't work

The dictionary takes a few seconds to load as the app opens. Only Turkish plays are
checked. To use a dictionary of your own, put `tr_TR.aff` and `tr_TR.dic` in
`~/.local/share/hunspell`.

## A play doesn't reach the site

See the words beside it. "Waiting": the site doesn't answer now; it is tried again. "In the
old format, not kept in step": put the play into the new format. "A second copy": there are
two files of one play, and only one is kept in step.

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
