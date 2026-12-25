// The look of tiyatro.cls, for Typst. `typst.rs` puts two lines before this
// (`draft`, `body-size`) and the play after it, as one file.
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

#let column = state("column", 0pt)     // the names' width
#let gap = 0.5 * bls                   // \parskip in a scene
#let entry(n, inset: 0pt, body) = block(width: 100%, above: 0pt, below: gap, inset: (y: inset), {
  if draft and n != none {
    place(left, dx: -38pt, box(width: 38pt - 8 * tp, align(right,
      text(size: 6 * tp, font: ("DejaVu Sans Mono", "Liberation Mono", "Consolas"), str(n)))))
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

// ---------------------------------------------------------------- headings

// For the contents and the PDF's own outline; prints nothing here.
#let mark(level, body) = { show heading: none; heading(level: level, body) }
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
  counter(page).update(1)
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
  outline(title: none)
  pagebreak()
  counter(page).update(1)
}

// ---------------------------------------------------------------- the page

#let play(title: "", author: "", fonts: (), lang: "tr", body) = {
  set document(title: title, author: author)
  set page("a4", margin: (x: 3cm, y: 2.5cm), header-ascent: 25 * tp - 9.45pt,
    header: context if query(<quiet>).all(q => q.location().page() != here().page()) {
      align(right, counter(page).display())
    })
  set text(font: fonts, size: body-size * tp, lang: lang, hyphenate: true, ..edges(bls))
  set par(leading: 0pt, spacing: gap, justify: true)
  set underline(offset: 2.2pt, stroke: 0.4pt, evade: false)
  set smartquote(enabled: false)
  show footnote.entry: set text(size: 10 * tp, ..edges(12 * tp))
  context column.update(calc.min(
    calc.max(0pt, ..people.values().map(p => measure(namefont(p, p.speaker)).width)) + 1.5 * body-size * tp,
    0.3 * 15cm))
  body
}
