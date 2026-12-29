// The look of tiyatro.cls, for Typst. `typst.rs` puts a few lines before
// this (`draft`, `body-size`, `mine`: whose copy it is, `noted`: a copy with
// notes, `part-of`: which part of a book) and the play after it, as one file.
//
// The spaces above and below headings are what the class's PDF measures:
// TeX's own come from glue this has no word for.

#let tp = 72pt / 72.27                 // TeX's point
#let stretch = if draft { 1.15 } else { 1 }
#let sizes = (
  tiny: (6, 7), scriptsize: (8, 9.5), footnotesize: (10, 12), small: (10.95, 13.6),
  normal: (body-size, if body-size == 12 { 14.5 } else { body-size * 1.2 }),
  large: (14.4, 18), Large: (17.28, 22), LARGE: (20.74, 25),
  huge: (24.88, 30), Huge: (24.88, 30),
)
#let bls = sizes.normal.at(1) * tp * stretch
#let ex = 0.45 * body-size * tp

// Lines as high as TeX's: .7 of the baseline skip above, .3 below.
#let edges(b) = (top-edge: 0.7 * b, bottom-edge: -0.3 * b)
#let sized(name, body) = {
  let (s, b) = sizes.at(name)
  set text(size: s * tp, ..edges(b * tp * stretch))
  body
}
#let it(body) = text(style: "italic", body)
#let paren(body) = it({ "("; body; ")" })
#let styled(style, body) = {
  let b = if style in ("bold", "bolditalic", "boldsmallcaps") { text(weight: "bold", body) } else { body }
  if style in ("italic", "bolditalic") { it(b) }
  else if style in ("smallcaps", "boldsmallcaps") { smallcaps(b) }
  else { b }
}
// Names and headings aren't cut.
#let whole(body) = text(hyphenate: false, body)
#let namefont(p, body) = whole(styled(if p.star { "boldsmallcaps" } else { "smallcaps" }, body))

// ---------------------------------------------------------------- lines

// A place whose page something else says.
#let spot(name) = [#metadata(none)#label(name)]
#let page-of(name) = context {
  let at = query(label(name))
  if at.len() > 0 { str(counter(page).at(at.first().location()).first()) } else { "?" }
}

#let column = state("column", 0pt)     // the names' width
#let gap = 0.5 * bls                   // \parskip in a scene
#let entry(n, inset: 0pt, body) = block(width: 100%, above: 0pt, below: gap, inset: (y: inset), {
  if n != none {
    place(left, dx: -38pt, box(width: 38pt - 8 * tp, align(right, {
      if noted { spot("line-" + str(n)) }
      text(size: 6 * tp, font: ("DejaVu Sans Mono", "Liberation Mono", "Consolas"), str(n)) })))
  }
  body
})
#let speak(alias, n, body) = entry(n, context grid(
  columns: (column.get(), 1fr),
  pad(right: 1.5 * body-size * tp, par(justify: false, namefont(people.at(alias), people.at(alias).speaker))),
  body,
))
#let direction(n, body) = entry(n, inset: 0.5 * ex, paren(body))
#let stagedir(n, body) = entry(n, inset: 1.5 * ex, align(center, body))
#let middir(n, body) = entry(n, inset: 1.5 * ex, align(right, it(body)))
#let beat(body) = entry(none, paren(body))
#let cast-names(who) = who.map(a => namefont(people.at(a), people.at(a).script)).join(", ")

// ---------------------------------------------------------------- an actor's copy

// Their own lines, and all that isn't theirs.
#let own(body) = { set text(weight: "bold"); body }
#let faint(body) = { set text(fill: luma(58%)); body }
// Where someone else's words were: the first of them, and lines to write on.
#let room(head, lines) = {
  head
  "\u{a0}"
  for _ in range(lines - 1) { linebreak(); "\u{a0}" }
}

// ---------------------------------------------------------------- a copy with notes

#let margin-gap = 0.7cm
#let margin-width = 5.2cm
// A note's number at its place; its words go beside it (`margin-notes`).
#let note(n, color, who, words) = {
  [#metadata((n, color, who, words))<note>]
  spot("note-" + str(n))
  super(text(weight: "bold", fill: rgb(color), str(n)))
}
#let lit(color, body) = { set text(fill: rgb(color)); body }
// This page's notes, each at its line's height or under the one before it, and
// all of them up from the page's foot if they would pass it.
#let margin-notes(left, height) = context {
  let here-page = here().page()
  let said = query(<note>).filter(m => m.location().page() == here-page).map(m => {
    let (n, color, who, words) = m.value
    let body = block(width: margin-width, {
      set par(justify: false, leading: 0pt, spacing: 0pt)
      set text(size: 8 * tp, ..edges(9.5 * tp))
      text(weight: "bold", fill: rgb(color), str(n) + "\u{a0}" + who)
      if words != "" { linebreak(); words }
    })
    (body: body, y: m.location().position().y - 0.7 * bls, h: measure(body).height)
  })
  let at = ()
  let free = 0pt
  for s in said {
    at.push(calc.max(s.y, free))
    free = at.last() + s.h + 2pt
  }
  let foot = height - 1cm
  for i in range(said.len()).rev() {
    at.at(i) = calc.min(at.at(i), foot - said.at(i).h)
    foot = at.at(i) - 2pt
  }
  for (i, s) in said.enumerate() { place(top + std.left, dx: left, dy: at.at(i), s.body) }
}
// All of them after the play's end, each with where it is and its answers.
#let notes-list(title, items) = {
  pagebreak(weak: true)
  set par(justify: false)
  align(center, sized("large", text(weight: "bold", title)))
  v(1.5em)
  for (color, n, who, place, words, answers) in items {
    block(width: 100%, above: 0pt, below: 0.6em + gap, {
      block(above: 0pt, below: 0pt, sticky: true, {
        text(weight: "bold", fill: rgb(color), str(n) + "\u{a0}" + who)
        h(1em)
        sized("small", it(place))
      })
      block(above: 0pt, below: 0pt, words)
      for (color, who, words) in answers {
        block(above: 0.2em, below: 0pt, inset: (left: 1.5em), {
          text(fill: rgb(color), it(who + ":"))
          "\u{a0}"
          words
        })
      }
    })
  }
}

// ---------------------------------------------------------------- headings

// For the contents and the PDF's own outline; prints nothing here.
// A book's outline has its plays, and its pages are numbered through.
#let mark(level, body) = { show heading: none; heading(level: level, bookmarked: part-of == none, body) }
#let from-one() = if part-of == none { counter(page).update(1) }
#let curtain(body) = block(width: 100%, above: 0pt, below: gap,
  inset: (top: 1.6 * ex), align(center, smallcaps(body)))

#let perde(plain, head, title) = {
  pagebreak(weak: true)
  mark(1, plain)
  block(width: 100%, above: 0pt, below: 0pt, sticky: true,
    inset: (top: bls + 22.15pt, bottom: bls + 4.82pt), {
      set align(center)
      block(above: 0pt, below: 0.25 * bls, sized("Large", smallcaps(head)))
      if title != none { block(above: 0pt, below: 2.1pt, sized("Large", smallcaps(title))) }
    })
}
#let sahne(side, plain, shown, who) = {
  mark(2, plain)
  block(width: 100%, above: 0pt, below: 0pt, sticky: true,
    inset: (top: bls - 2.28pt, bottom: bls + 7.5pt), {
      set align(side)
      set par(justify: false)
      set text(hyphenate: false)
      block(above: 0pt, below: gap, sized("large", smallcaps(shown)))
      sized("small", smallcaps(cast-names(who)))
    })
}
#let section(first, plain, shown) = {
  pagebreak(weak: true)
  mark(1, plain)
  block(width: 100%, above: 0pt, below: 1cm + gap - 2.25pt, sticky: true,
    inset: (top: if first { 18.54pt } else { 25.76pt }),
    align(center, sized("Large", smallcaps(shown))))
}

// ---------------------------------------------------------------- cover, cast

// This page has no number on it.
#let quiet = [#metadata(none)<quiet>]
#let part(side, size, style, before, after, body) = {
  v(before)
  block(width: 100%, above: 0pt, below: 0pt, {
    set par(justify: false)
    align(side, whole(sized(size, styled(style, body))))
  })
  v(after)
}
#let cover(..parts) = {
  quiet
  v(22.2pt)
  v(1fr)
  parts.pos().join()
  v(-4.07pt)
  pagebreak()
  from-one()
}
// On an actor's copy: whose it is, and where they are on.
#let whose(actor, who, what, listed, page-word, scenes, said) = {
  set align(center)
  set par(justify: false)
  v(1.5cm)
  if actor != "" {
    block(above: 0pt, below: 0.3cm, sized("LARGE", text(weight: "bold", actor)))
  }
  block(above: 0pt, below: 0.8cm, sized("Large", cast-names(who)))
  sized("small", {
    if what != "" { block(above: 0pt, below: 6 * tp, it(what)) }
    block(above: 0pt, below: 6 * tp, if listed {
      grid(columns: 3, column-gutter: 12pt, align: (left, left, right),
        ..scenes.map(((name, place, at)) => (name, place, { page-word; "\u{a0}"; page-of(at) })).flatten())
    } else {
      scenes.map(((name, place, at)) => { name; " ("; page-word; "\u{a0}"; page-of(at); ")" }).join(" · ")
    })
    said
  })
}
#let brace(height) = box(width: 5pt, height: height, {
  let (w, m, h) = (5pt, height / 2, height)
  place(curve(stroke: 0.6pt,
    curve.move((0pt, 0pt)),
    curve.cubic((w * 0.7, 0pt), (w * 0.4, m * 0.95), (w, m)),
    curve.cubic((w * 0.4, m * 1.05), (w * 0.7, h), (0pt, h))))
})
// rows: ((names), description); a group has more than one name, or `group`.
#let kisiler(own-page, title, rows, others) = {
  pagebreak(weak: true)
  quiet
  v(25.76pt)
  title
  set par(justify: false)
  pad(left: 1.5cm + 6 * tp, {
    for r in rows {
      block(width: 100%, above: 0pt, below: 10 * tp, breakable: false,
        grid(columns: (33% + 12 * tp + 3.91pt, 1fr), align: horizon,
          if r.group {
            let names = stack(..r.names)
            context grid(columns: 2, column-gutter: 1pt, names, brace(measure(names).height))
          } else { r.names.first() },
          r.desc))
    }
    others
  })
  if own-page { pagebreak(weak: true) }
}
#let contents(title) = {
  quiet
  block(above: 0pt, below: 49 * tp, inset: (top: 72 * tp),
    sized("Huge", text(weight: "bold", title)))
  show outline.entry.where(level: 1): e => {
    block(width: 100%, above: body-size * tp, below: 0pt, link(e.element.location(),
      text(weight: "bold", { e.body(); h(1fr); e.page() })))
  }
  show outline.entry.where(level: 2): e => block(width: 100%, above: 0pt, below: 0pt,
    link(e.element.location(), { h(1.5 * body-size * tp); e.body(); h(6pt)
      box(width: 1fr, repeat(gap: 5pt, ".")); h(6pt); e.page() }))
  outline(title: none, target: if part-of == none { heading } else {
    selector(heading).after(label("from-" + str(part-of.at(0)))).before(label("to-" + str(part-of.at(0))))
  })
  pagebreak()
  from-one()
}

// ---------------------------------------------------------------- the page

#let play(title: "", author: "", fonts: (), lang: "tr", body) = {
  set document(title: title, author: author) if part-of == none
  set page("a4", margin: if noted { (left: 2.2cm, right: 6.6cm, y: 2.5cm) } else { (x: 3cm, y: 2.5cm) },
    background: if noted { margin-notes(21cm - 6.6cm + margin-gap, 29.7cm) },
    header-ascent: 25 * tp - 9.45pt,
    header: context if query(<quiet>).all(q => q.location().page() != here().page()) {
      align(right, counter(page).display())
    })
  set text(font: fonts, size: body-size * tp, lang: lang, hyphenate: true, ..edges(bls))
  set par(leading: 0pt, spacing: gap, justify: true)
  set underline(offset: 2.2pt, stroke: 0.4pt, evade: false)
  set smartquote(enabled: false)
  show footnote.entry: set text(size: 10 * tp, ..edges(12 * tp))
  context column.update(calc.min(
    calc.max(0pt, ..people.pairs().map(((a, p)) =>
      measure(text(weight: if a in mine { "bold" } else { "regular" }, namefont(p, p.speaker))).width))
      + 1.5 * body-size * tp,
    0.3 * if noted { 12.2cm } else { 15cm }))
  if part-of == none { body } else {
    let (i, name) = part-of
    [#{ show heading: none; heading(level: 1, bookmarked: true, name) }]
    spot("part-" + str(i))
    spot("from-" + str(i))
    body
    spot("to-" + str(i))
  }
}
