// The README "Fake Bold" example, over the local test fonts: a stroke is
// added to the text, and the tracking is adjusted by whether the current
// font is monospace. Compiled and snapshot-compared by `tinymist test`.

#import "../release/lib.typ": *

#set page(margin: 10pt, width: auto, height: auto)

#let cormorant = read("../fonts/CormorantGaramond-Regular.ttf", encoding: none)
#let noto = read("../fonts/NotoSansCJKsc-Regular.otf", encoding: none)

#let fonts = load-fonts((cormorant: cormorant, noto: noto))

// A dictionary to look up the parsed font info by family name, like the
// README example does.
#let parsed-fonts = {
  query-fonts(fonts, _ => true)
    .map(match => (lower(match.info.typst.info.family), match.info))
    .to-dict()
}

// A "fake bold" effect by adding a stroke, intelligently adjusting the
// tracking for non-monospace fonts.
// Original idea: https://github.com/typst/typst/issues/2157#issuecomment-1635393083
#let fakebold(txt, stroke: 1) = {
  context {
    let font-info = parsed-fonts.at(lower(text.font), default: none)
    let is-mono = if font-info != none {
      font-info.typst.info.is_monospace
    } else {
      false
    }

    text(
      tracking: if is-mono { 0em } else { stroke * 0.001em },
      stroke: (stroke * 0.001em) + text.fill,
      txt,
    )
  }
}

#set text(font: "Cormorant Garamond")

#fakebold("Hello, World!", stroke: 20) \
#fakebold("Hello, World!", stroke: 50)

#v(4pt)

#set text(font: "Noto Sans CJK SC")

#fakebold("你好，世界！", stroke: 20) \
#fakebold("你好，世界！", stroke: 50)
