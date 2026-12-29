// A book's own pages: its cover and its contents. The plays come after, each
// as `tiyatro.typ` has it, with the place of its first page as "part-0".

#let front(fonts, title, author, contents, parts) = {
  set document(title: title, author: author)
  set page("a4", margin: (x: 3cm, y: 2.5cm))
  set text(font: fonts, size: 12pt, hyphenate: false)
  align(center, {
    v(30%)
    text(size: 24.9pt, weight: "bold", title)
    if author != "" { v(1.5em, weak: true); text(size: 17.3pt, author) }
  })
  pagebreak()
  block(below: 1.5em, text(size: 17.3pt, weight: "bold", contents))
  for (i, name) in parts.enumerate() {
    let at = label("part-" + str(i))
    block(above: 0pt, below: 1em, link(at, text(weight: "bold", {
      name
      h(1fr)
      context counter(page).at(at).first()
    })))
  }
}
