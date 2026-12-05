// A visual regression of the glyph shapes: the SVG path of each glyph is
// rendered blue, with the real text rendering overlaid in yellow at the
// same pen origin; the ink should coincide, and no ink may be clipped.
// Compiled and snapshot-compared by `tinymist test`.

#import "../release/lib.typ": *
#import "@preview/oxifmt:1.0.0": strfmt

#set page(margin: 10pt, width: auto, height: auto)

#let shape-styles = svg-path-styles(
  fill: blue.transparentize(40%),
  fill-opacity: 50%,
  stroke-width: 0pt,
  scale: 1.0,
)

// Extract the formatted SVG and the offset from the viewBox left edge to
// the pen origin (with `scale: 1.0` one font unit is one pt at `em * 1pt`
// text size).
#let shape-extractor = (template, metrics) => (
  svg: strfmt(
    template,
    ..shape-styles,
    ..metrics
      .keys()
      .zip(metrics.values().map(k => k * shape-styles.scale))
      .to-dict(),
  ),
  dx: -metrics.x_origin * 1pt,
)

// Blue: SVG image of the glyph shape, yellow: real text rendering for
// reference. Their pen origins are aligned, so the ink should coincide,
// and no part of the glyph may be clipped.
#let compare(parsed, shape, ch) = {
  if shape == none {
    block[No glyph for #ch in #parsed.typst.info.family.]
  } else {
    block[
      #align(left + top, image(bytes(shape.svg)))

      #place(left + top, move(dx: shape.dx, text(
        size: parsed.metrics.em * 1pt,
        fill: yellow.transparentize(50%),
        font: parsed.typst.info.family,
        weight: parsed.typst.info.variant.weight,
        style: parsed.typst.info.variant.style,
        stretch: parsed.typst.info.variant.stretch / 1000 * 100%,
        box(stroke: 1pt, text(top-edge: "bounds", bottom-edge: "bounds")[#ch]),
      )))
    ]
  }
}

#let cormorant = read("../fonts/CormorantGaramond-Regular.ttf", encoding: none)
#let noto = read("../fonts/NotoSansCJKsc-Regular.otf", encoding: none)
#let fonts = load-fonts((cormorant: cormorant, noto: noto))

// "J" of Cormorant Garamond has a negative left side bearing (ink to the
// left of the glyph origin), it used to be clipped.
#compare(
  font-info-at(fonts, "cormorant"),
  glyphs-shapes-at(
    fonts,
    "cormorant",
    ("J".to-unicode(),),
    styles: shape-extractor,
  ).at(0),
  "J",
)

#v(12pt)

// "J" of Noto Sans CJK SC has vertical metrics, it used to get a viewBox
// as wide as the vertical advance.
#compare(
  font-info-at(fonts, "noto"),
  glyphs-shapes-at(
    fonts,
    "noto",
    ("J".to-unicode(),),
    styles: shape-extractor,
  ).at(0),
  "J",
)

#v(12pt)

// Cormorant Garamond has no CJK glyphs: the shape yields `none`.
#compare(
  font-info-at(fonts, "cormorant"),
  glyphs-shapes-at(
    fonts,
    "cormorant",
    ("你".to-unicode(),),
    styles: shape-extractor,
  ).at(0),
  "你",
)

#v(12pt)

#compare(
  font-info-at(fonts, "noto"),
  glyphs-shapes-at(
    fonts,
    "noto",
    ("好".to-unicode(),),
    styles: shape-extractor,
  ).at(0),
  "好",
)
