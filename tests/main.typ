// The tinymist test entry, run with
//
//   nu scripts/main.nu test
//
// or directly with
//
//   tinymist test tests/main.typ --root . --font-path fonts --ignore-system-fonts
//
// The plugin is loaded from the packaged `release/` directory, and the
// font files are read from the git-ignored `fonts/` directory, so both
// must be present first (the script above does the packaging).
//
// The font information itself is already regression-tested against
// typst-library on the Rust side (`cargo test`); these tests cover the
// typst-facing container API of the wasm plugin instead.

#import "../release/lib.typ": *
#import "example-fake-bold.typ"
#import "example-glyphs.typ"

#let cormorant = read("../fonts/CormorantGaramond-Regular.ttf", encoding: none)
#let noto = read("../fonts/NotoSansCJKsc-Regular.otf", encoding: none)

// One transition loads both fonts into a named container; every face of a
// file is loaded.
#let fonts = load-fonts((cormorant: cormorant, noto: noto))

// Extending appends to the container without rebuilding it: the same bytes
// may be loaded again under a different name (fonts are never compared).
#let chained = load-fonts((noto-2: noto), previous: fonts)

#let test-container() = {
  assert.eq(fonts.fonts-count, 2)
  assert.eq(fonts.face-counts, (cormorant: 1, noto: 1))
  assert.eq(font-names(fonts), ("cormorant", "noto"))
  assert.eq(chained.fonts-count, 3)
  assert.eq(font-names(chained), ("cormorant", "noto", "noto-2"))
  assert.eq(chained.face-counts, (cormorant: 1, noto: 1, noto-2: 1))
  // The same bytes loaded under different names yield identical data.
  assert.eq(font-info-at(chained, "noto"), font-info-at(chained, "noto-2"))
}

#let test-query-fonts() = {
  // Every face matches the identity filter, ordered by name then
  // collection index.
  let all = query-fonts(chained, _ => true)
  assert.eq(all.len(), 3)
  assert.eq(all.map(m => m.name), ("cormorant", "noto", "noto-2"))
  assert.eq(all.map(m => m.index), (0, 0, 0))
  assert.eq(all.at(1).info, font-info-at(chained, "noto"))

  // Query by typst family name, as needed to look up `text.font` at
  // runtime.
  let by-family = query-fonts(
    chained,
    info => info.typst.info.family == "Cormorant Garamond",
  )
  assert.eq(by-family.map(m => m.name), ("cormorant",))

  // A serif renaissance font is never monospace.
  assert.eq(
    query-fonts(chained, info => info.typst.info.is_monospace).len(),
    0,
  )

  // The name and index of a match can be passed back to the query
  // functions.
  let match = by-family.at(0)
  assert.eq(
    glyphs-info-at(
      chained,
      match.name,
      ("J".to-unicode(),),
      index: match.index,
    ),
    glyphs-info-at(chained, "cormorant", ("J".to-unicode(),)),
  )
}

#let test-glyph-shapes() = {
  // The default styles fill every placeholder of the SVG template.
  let shape = glyphs-shapes-at(fonts, "noto", ("好".to-unicode(),)).at(0)
  assert(shape != none)
  assert(shape.starts-with("<svg"))
  assert(shape.contains("<path"))
  assert(not shape.contains("{"))

  // A codepoint with no glyph in the font yields `none`, not an error,
  // and `contains` reports it, too.
  assert.eq(
    glyphs-shapes-at(fonts, "cormorant", ("你".to-unicode(),)).at(0),
    none,
  )
  assert.eq(
    contains(font-info-at(fonts, "cormorant"), "你".to-unicode()),
    false,
  )
  assert.eq(contains(font-info-at(fonts, "noto"), "好".to-unicode()), true)
}

// Loading a name that already exists in the container is rejected before
// reaching the plugin.
#let panic-on-name-collision() = {
  load-fonts((cormorant: cormorant), previous: chained)
}

// A `styles` that is neither `auto`, a dictionary nor a function is
// rejected.
#let panic-on-bad-styles() = {
  glyphs-shapes-at(fonts, "cormorant", ("J".to-unicode(),), styles: 42)
}
