// Who is on in which scene: a scene per row, a role per column with its actor
// under it. `typst.rs` puts the one call after this.

#let speaks = box(width: 0.75em, height: 0.75em, fill: black)
#let on = box(width: 0.75em, height: 0.75em, stroke: 0.4pt)

#let roles(fonts, size, title, what, signs, heads, people, rows) = {
  set document(title: title)
  set page("a4", flipped: true, margin: 1.5cm, footer: context align(center, counter(page).display()))
  set text(font: fonts, size: 11pt, hyphenate: false)
  block(below: 9pt, { text(size: 14.4pt, smallcaps(title)); h(1fr); what })
  block(below: 12pt, text(size: 10pt, { speaks; " " + signs.at(0); h(1.5em); on; " " + signs.at(1) }))
  set text(size: size)
  let line = 0.4pt + black
  table(
    columns: (auto, 4.2cm) + (1fr,) * people.len(),
    align: (x, y) => (if x < 2 { left } else { center }) + (if y == 0 { bottom } else { horizon }),
    inset: (x: 3pt, y: 0.45em),
    stroke: none,
    table.header(..heads, ..people.map(((name, actor)) => {
      smallcaps(name)
      if actor != "" { linebreak(); emph(actor) }
    }), table.hline(stroke: line)),
    ..rows.map(((first, name, place, there)) => {
      (if first { (table.hline(stroke: line),) } else { () }
        + (name, place) + there.map(p => if p == 2 { speaks } else if p == 1 { on } else { [] }))
    }).flatten(),
  )
}
